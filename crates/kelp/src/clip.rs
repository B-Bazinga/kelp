//! Clipboard history, and dragging things in and out.
use crate::{bus::{Bus, Event}, sys};
use kelp_core::pouch::{classify, Item, Kind, Pouch};
use kelp_ui::{gfx::{decode, save_png, Pixels}, host};
use std::cell::Cell;
use windows::core::{implement, w, Ref, Result, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::System::{Com::*, DataExchange::*, Memory::*, Ole::*, SystemServices::MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::{Common::ITEMIDLIST, *};

thread_local!(static OURS: Cell<u32> = const { Cell::new(0) });
/// Marks the clipboard as something Kelp put there, so it is not recorded twice.
fn ours() { OURS.with(|o| o.set(unsafe { GetClipboardSequenceNumber() })); }

unsafe fn bytes(fmt: u32) -> Option<Vec<u8>> { let h = GetClipboardData(fmt).ok()?; let g = HGLOBAL(h.0); let n = GlobalSize(g); if n == 0 || n > 64 << 20 { return None; } let p = GlobalLock(g) as *const u8; if p.is_null() { return None; } let v = std::slice::from_raw_parts(p, n).to_vec(); let _ = GlobalUnlock(g); Some(v) }
unsafe fn files(h: HDROP) -> Vec<String> { (0..DragQueryFileW(h, u32::MAX, None)).take(500).map(|i| { let n = DragQueryFileW(h, i, None) as usize; let mut b = vec![0u16; n + 1]; DragQueryFileW(h, i, Some(&mut b)); String::from_utf16_lossy(&b[..n]) }).collect() }

/// A copy as it came: a picture still has to be unpacked, which takes a moment and so happens away from the window.
pub enum Got { Ready(Item), Picture(Vec<u8>, bool) }
impl Got { pub fn finish(self) -> Option<Item> { match self { Got::Ready(i) => Some(i), Got::Picture(b, bare) => picture(Item { kind: Kind::Image, ..Default::default() }, &if bare { bmp(b) } else { b }) } } }
/// Does slow work with pictures on a thread of its own.
pub fn aside(f: impl FnOnce() + Send + 'static) { std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } f() }); }
/// Reads the newest copy. Returns nothing for passwords and anything else its app asked to keep private.
pub fn read(h: HWND, skip: &[String]) -> Option<Got> {
    unsafe {
        if GetClipboardSequenceNumber() == OURS.with(|o| o.get()) { return None; }
        let f = |n| RegisterClipboardFormatW(n); let has = |f| IsClipboardFormatAvailable(f).is_ok();
        if has(f(w!("ExcludeClipboardContentFromMonitorProcessing"))) || has(f(w!("Clipboard Viewer Ignore"))) { return None; }
        if let Some(p) = GetClipboardOwner().ok().and_then(sys::program_of) { if skip.iter().any(|s| s.eq_ignore_ascii_case(&p)) { return None; } }
        let (hist, png) = (f(w!("CanIncludeInClipboardHistory")), f(w!("PNG")));
        for i in 0..6 { if OpenClipboard(Some(h)).is_ok() { break; } if i == 5 { return None; } std::thread::sleep(std::time::Duration::from_millis(12)); }
        let r = (|| {
            if has(hist) && bytes(hist).is_some_and(|b| b.len() >= 4 && b[..4] == [0; 4]) { return None; }
            if has(CF_HDROP.0 as u32) { let v = files(HDROP(GetClipboardData(CF_HDROP.0 as u32).ok()?.0)); return (!v.is_empty()).then(|| Got::Ready(Item { kind: Kind::Files, files: v, ..Default::default() })); }
            if has(CF_UNICODETEXT.0 as u32) { let b = bytes(CF_UNICODETEXT.0 as u32)?; let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).take(200_000).collect(); let t = String::from_utf16_lossy(&u); return (!t.trim().is_empty()).then(|| Got::Ready(Item { kind: classify(&t), text: t, ..Default::default() })); }
            if has(png) { bytes(png).map(|b| Got::Picture(b, false)) } else if has(CF_DIB.0 as u32) { bytes(CF_DIB.0 as u32).map(|b| Got::Picture(b, true)) } else { None }
        })(); let _ = CloseClipboard(); r
    }
}
/// A .bmp file is a clipboard picture with 14 bytes in front.
fn bmp(d: Vec<u8>) -> Vec<u8> {
    let u = |i: usize| d.get(i..i + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])); let (head, bits, comp, used) = (u(0), u(12) >> 16, u(16), u(32));
    let pal = if bits <= 8 { (if used == 0 { 1 << bits } else { used }) * 4 } else if comp == 3 && head == 40 { 12 } else { 0 }; let mut o = b"BM".to_vec(); o.extend((14 + d.len() as u32).to_le_bytes()); o.extend([0; 4]); o.extend((14 + head + pal).to_le_bytes()); o.extend(d); o
}
pub fn picture(mut i: Item, b: &[u8]) -> Option<Item> {
    let mut px = decode(b, 8192)?; if px.data.chunks_exact(4).all(|p| p[3] == 0) { for p in px.data.chunks_exact_mut(4) { p[3] = 255; } }
    let name = format!("clips/{:016x}.bin", kelp_ui::gfx::key((&px.data, px.w))); i.size = (px.w, px.h); static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); let tmp = sys::home().join("clips").join(format!("new{}.tmp.png", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); let _ = std::fs::create_dir_all(tmp.parent()?);
    save_png(&px, &tmp.to_string_lossy()).ok()?; let png = std::fs::read(&tmp).ok()?; let _ = std::fs::remove_file(&tmp); if !sys::write(&name, &sys::lock(&png)?) { return None; } i.image = Some(name); Some(i)
}
pub fn image(name: &str) -> Option<Vec<u8>> { sys::unlock(&sys::read(name)?) }
pub fn thumb(i: &Item) -> Option<Pixels> {
    if let Some(n) = &i.image { return decode(&image(n)?, 360); } let f = i.files.first()?; let e = f.rsplit('.').next()?.to_lowercase();
    (matches!(e.as_str(), "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "tif" | "tiff" | "heic" | "avif") && std::fs::metadata(f).is_ok_and(|m| m.len() < 40 << 20)).then(|| kelp_ui::gfx::decode_file(f, 360)).flatten()
}

pub fn load() -> Pouch { sys::read("pouch.bin").and_then(|b| sys::unlock(&b)).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
pub fn save(p: &Pouch) {
    if let Some(b) = serde_json::to_vec(p).ok().and_then(|j| sys::lock(&j)) { sys::write("pouch.bin", &b); }
    // Pictures nobody refers to any more. A new one may still be on its way into the list.
    let old = |f: &std::fs::DirEntry| f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() > 60));
    if let Ok(d) = std::fs::read_dir(sys::home().join("clips")) { for f in d.flatten() { let n = format!("clips/{}", f.file_name().to_string_lossy()); if n.ends_with(".bin") && !p.uses(&n) && old(&f) { let _ = std::fs::remove_file(f.path()); } } }
}

/// A picture in both forms that programs ask for.
pub struct Ready { png: Vec<u8>, dib: Vec<u8> }
pub fn ready(i: &Item) -> Option<Ready> {
    let png = image(i.image.as_ref()?)?; let px = decode(&png, 8192)?; let mut dib = Vec::with_capacity(px.data.len() + 40); for v in [40u32, px.w, (-(px.h as i32)) as u32, 1 | 32 << 16, 0, px.data.len() as u32, 0, 0, 0, 0] { dib.extend(v.to_le_bytes()); } dib.extend(&px.data); Some(Ready { png, dib })
}
pub fn place(r: &Ready) -> bool { unsafe { if OpenClipboard(host::hwnd("island")).is_err() { return false; } let _ = EmptyClipboard(); put(RegisterClipboardFormatW(w!("PNG")), &r.png); put(CF_DIB.0 as u32, &r.dib); let _ = CloseClipboard(); } ours(); true }
/// Puts an item back on the clipboard.
pub fn copy(i: &Item) -> bool {
    let ok = match i.kind {
        Kind::Files => data(i).and_then(|d| unsafe { OleSetClipboard(&d).and_then(|_| OleFlushClipboard()).ok() }).is_some(),
        Kind::Image => return ready(i).is_some_and(|r| place(&r)),
        _ => host::copy_text(&i.text),
    }; ours(); ok
}
unsafe fn mem(b: &[u8]) -> Option<HGLOBAL> { let m = GlobalAlloc(GMEM_MOVEABLE, b.len()).ok()?; let p = GlobalLock(m) as *mut u8; if p.is_null() { return None; } p.copy_from_nonoverlapping(b.as_ptr(), b.len()); let _ = GlobalUnlock(m); Some(m) }
unsafe fn put(f: u32, b: &[u8]) { if let Some(m) = mem(b) { let _ = SetClipboardData(f, Some(HANDLE(m.0))); } }

/// What other programs receive when an item is dragged or copied.
fn data(i: &Item) -> Option<IDataObject> {
    unsafe {
        let paths: Vec<String> = match i.kind {
            Kind::Files => i.files.iter().filter(|f| std::path::Path::new(f).exists()).cloned().collect(),
            // A picture from the clipboard has no file yet, so make one to drag.
            Kind::Image => { let d = std::env::temp_dir().join("Kelp"); std::fs::create_dir_all(&d).ok()?; let f = d.join(format!("picture-{}.png", i.id)); std::fs::write(&f, image(i.image.as_ref()?)?).ok()?; vec![f.to_string_lossy().into_owned()] }
            _ => { let d: IDataObject = SHCreateDataObject(None, None, None).ok()?; let u: Vec<u8> = i.text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect(); let f = FORMATETC { cfFormat: CF_UNICODETEXT.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }; let m = STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: mem(&u)? }, pUnkForRelease: std::mem::ManuallyDrop::new(None) }; d.SetData(&f, &m, true).ok()?; return Some(d); }
        };
        if paths.is_empty() { return None; } let ids: Vec<*mut ITEMIDLIST> = paths.iter().map(|p| ILCreateFromPathW(&HSTRING::from(p))).filter(|p| !p.is_null()).collect(); let c: Vec<*const ITEMIDLIST> = ids.iter().map(|p| *p as _).collect();
        let a = SHCreateShellItemArrayFromIDLists(&c).ok().and_then(|a| a.BindToHandler(None, &BHID_DataObject).ok()); for p in ids { ILFree(Some(p)); } a
    }
}
/// Runs until the person lets go. Must not be called while drawing.
pub fn drag_out(i: &Item) { if let Some(d) = data(i) { unsafe { let _ = SHDoDragDrop(None, &d, None, DROPEFFECT_COPY | DROPEFFECT_LINK); } } }

// ---------------------------------------------------------------- dropping in
#[implement(IDropTarget)]
struct Target { bus: Bus, good: Cell<bool> }
pub fn accept(h: HWND, bus: Bus) { let t: IDropTarget = Target { bus, good: Cell::new(false) }.into(); unsafe { let _ = RegisterDragDrop(h, &t); } }
fn etc(f: u16) -> FORMATETC { FORMATETC { cfFormat: f, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 } }
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, e: *mut DROPEFFECT) -> Result<()> { let ok = d.as_ref().is_some_and(|d| unsafe { d.QueryGetData(&etc(CF_HDROP.0)).is_ok() || d.QueryGetData(&etc(CF_UNICODETEXT.0)).is_ok() }); self.good.set(ok); unsafe { *e = effect(ok, *e); } if ok { self.bus.send(Event::Drag(true)); } Ok(()) }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, e: *mut DROPEFFECT) -> Result<()> { unsafe { *e = effect(self.good.get(), *e); } Ok(()) }
    fn DragLeave(&self) -> Result<()> { self.bus.send(Event::Drag(false)); Ok(()) }
    fn Drop(&self, d: Ref<'_, IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        unsafe { *e = effect(self.good.get(), *e); let Some(d) = d.as_ref() else { return Ok(()) };
            let item = if let Ok(mut m) = d.GetData(&etc(CF_HDROP.0)) { let v = files(HDROP(m.u.hGlobal.0)); ReleaseStgMedium(&mut m); Some(Item { kind: Kind::Files, files: v, ..Default::default() }) }
                else if let Ok(mut m) = d.GetData(&etc(CF_UNICODETEXT.0)) { let g = m.u.hGlobal; let p = GlobalLock(g) as *const u16; let n = GlobalSize(g) / 2; let t = if p.is_null() { String::new() } else { String::from_utf16_lossy(&std::slice::from_raw_parts(p, n).iter().copied().take_while(|c| *c != 0).take(200_000).collect::<Vec<_>>()) }; let _ = GlobalUnlock(g); ReleaseStgMedium(&mut m); (!t.trim().is_empty()).then(|| Item { kind: classify(&t), text: t, ..Default::default() }) } else { None };
            self.bus.send(Event::Dropped(item)); } Ok(())
    }
}
fn effect(ok: bool, allowed: DROPEFFECT) -> DROPEFFECT { if !ok { DROPEFFECT_NONE } else if allowed.0 & DROPEFFECT_COPY.0 != 0 { DROPEFFECT_COPY } else { DROPEFFECT_LINK } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_this_account_can_read_history() { let b = sys::lock(b"a secret copy").unwrap(); assert!(!b.windows(6).any(|w| w == b"secret")); assert_eq!(sys::unlock(&b).unwrap(), b"a secret copy"); assert!(sys::unlock(b"junk").is_none()); }
    #[test]
    fn clipboard_picture_becomes_a_bitmap_file() {
        kelp_ui::host::init(); let mut d = vec![]; for v in [40u32, 2, 2, 1 | 32 << 16, 0, 16, 0, 0, 0, 0] { d.extend(v.to_le_bytes()); } d.extend([0, 0, 255, 255].repeat(4)); let px = decode(&bmp(d), 100).unwrap(); assert_eq!((px.w, px.h), (2, 2)); assert_eq!(&px.data[..3], &[0, 0, 255]);
    }
    /// Hands the drop target the same kind of object Explorer does.
    /// How long a 4K screenshot takes. `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn big_picture_time() {
        kelp_ui::host::init(); let (w, h) = (3840u32, 2160u32); let mut n = 7u32; let data = (0..w * h).flat_map(|i| { if i % 9 == 0 { n = n.wrapping_mul(1664525).wrapping_add(1013904223); } let v = n >> 24; [v as u8, (i % w / 16) as u8, (i / w / 9) as u8, 255] }).collect::<Vec<u8>>();
        let mut d = vec![]; for v in [40u32, w, h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { d.extend(v.to_le_bytes()); } d.extend(data); let t = std::time::Instant::now(); let i = picture(Item { kind: Kind::Image, ..Default::default() }, &bmp(d)).unwrap(); println!("keep {} ms", t.elapsed().as_millis()); let t = std::time::Instant::now(); thumb(&i).unwrap(); println!("show {} ms", t.elapsed().as_millis());
    }
    #[test]
    fn catches_files_and_text() {
        std::thread::spawn(|| unsafe {
            host::init(); let (bus, rx) = Bus::new(); let t: IDropTarget = Target { bus, good: Cell::new(false) }.into(); let me = std::env::current_exe().unwrap().to_string_lossy().into_owned(); let at = POINTL::default();
            for i in [Item { kind: Kind::Files, files: vec![me.clone()], ..Default::default() }, Item { kind: Kind::Text, text: "mooring 日本".into(), ..Default::default() }] {
                let d = data(&i).unwrap(); let mut e = DROPEFFECT(DROPEFFECT_COPY.0 | DROPEFFECT_MOVE.0); t.DragEnter(&d, MODIFIERKEYS_FLAGS(0), at, &mut e).unwrap(); assert_eq!(e, DROPEFFECT_COPY, "never move someone's file"); assert!(matches!(rx.try_recv(), Ok(Event::Drag(true))));
                let mut e = DROPEFFECT(DROPEFFECT_COPY.0 | DROPEFFECT_MOVE.0); t.Drop(&d, MODIFIERKEYS_FLAGS(0), at, &mut e).unwrap(); assert_eq!(e, DROPEFFECT_COPY); let Ok(Event::Dropped(Some(got))) = rx.try_recv() else { panic!("nothing dropped") }; assert_eq!((got.kind, got.files, got.text), (i.kind, i.files, i.text));
            }
        }).join().unwrap();
    }
    /// Copies and reads back for real, on a clipboard of our own, so the one in use is left alone.
    #[test]
    fn copies_come_back_the_same() {
        use windows::Win32::System::StationsAndDesktops::*; let home = std::env::temp_dir().join("kelp-clip-test"); std::env::set_var("KELP_HOME", &home);
        std::thread::spawn(move || unsafe {
            let s = CreateWindowStationW(None, 0, 0x37F, None).unwrap(); SetProcessWindowStation(s).unwrap(); let d = CreateDesktopW(w!("kelp"), None, None, DESKTOP_CONTROL_FLAGS(0), 0x1FF, None).unwrap(); SetThreadDesktop(d).unwrap();
            // Windows can refuse even this clipboard for a while, as it did with the screen off. Nobody holds it then, so waiting does not help, and the one in use stays out of bounds.
            if OpenClipboard(None).is_err() && GetOpenClipboardWindow().is_err() { eprintln!("NOT CHECKED: Windows refuses the spare clipboard just now. Run this again with the screen on and unlocked."); return; } let _ = CloseClipboard(); host::init();
            host::open("island", host::Spec { title: "test", w: 10.0, h: 10.0, layered: true, origin: (0, 0), scale: 1.0, caption: 0.0, cover: false }, false); let h = host::hwnd("island").unwrap(); let again = |i: &Item| { assert!(copy(i), "{i:?}"); assert!(read(h, &[]).is_none(), "Kelp must not record its own copy"); OURS.with(|o| o.set(0)); read(h, &[]).and_then(Got::finish).unwrap() };
            let t = Item { kind: Kind::Text, text: "mooring \u{1F9A6} 日本".into(), ..Default::default() }; assert_eq!(again(&t).text, t.text);
            let f = Item { kind: Kind::Files, files: vec![std::env::current_exe().unwrap().to_string_lossy().into_owned()], ..Default::default() }; let r = again(&f); assert_eq!((r.kind, r.files), (Kind::Files, f.files));
            let mut px = Pixels::new(3, 2); for i in 0..6 { px.set(i % 3, i / 3, kelp_ui::theme::GOLD); } let tmp = home.join("in.png"); std::fs::create_dir_all(&home).unwrap(); save_png(&px, &tmp.to_string_lossy()).unwrap(); let p = picture(Item { kind: Kind::Image, ..Default::default() }, &std::fs::read(&tmp).unwrap()).unwrap(); let r = again(&p); assert_eq!((r.kind, r.size, &r.image), (Kind::Image, (3, 2), &p.image));
            // A password manager marks its copies; they must be left alone.
            assert!(copy(&t)); OURS.with(|o| o.set(0)); OpenClipboard(Some(h)).unwrap(); put(RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")), &[0]); CloseClipboard().unwrap(); assert!(read(h, &[]).is_none()); let _ = std::fs::remove_dir_all(&home);
        }).join().unwrap();
    }
}
