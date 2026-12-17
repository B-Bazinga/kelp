//! The camera: a live picture while its panel is open, and a photo when asked. It is off at any other time.
//! Media Foundation is loaded when the camera is first turned on, so that people who never use it pay nothing for it.
use crate::bus::{Bus, Event};
use kelp_ui::Pixels;
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, Arc, Mutex};
use windows::core::{s, w, Interface, Result, GUID, PCSTR, PCWSTR};
use windows::Win32::{Media::MediaFoundation::*, System::{Com::*, LibraryLoader::*}};

/// The last picture, with a number that goes up by one each time.
pub struct Cam { run: Arc<AtomicBool>, last: Arc<Mutex<Option<Pixels>>>, pub n: Arc<AtomicU64> }
impl Drop for Cam { fn drop(&mut self) { self.run.store(false, Relaxed); } }
impl Cam {
    pub fn start(bus: Bus) -> Cam {
        let c = Cam { run: Arc::new(AtomicBool::new(true)), last: Default::default(), n: Default::default() }; let (run, last, n) = (c.run.clone(), c.last.clone(), c.n.clone());
        let _ = std::thread::Builder::new().name("camera".into()).spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let r = film(&run, |px| { *last.lock().unwrap_or_else(|e| e.into_inner()) = Some(px); n.fetch_add(1, Relaxed); bus.send(Event::Camera(None)); });
            if let Err(e) = r { if run.load(Relaxed) { bus.send(Event::Camera(Some(why(&e)))); } } CoUninitialize();
        }); c
    }
    pub fn picture(&self) -> Option<Pixels> { self.last.lock().ok()?.clone() }
    /// A small copy for the panel, the way a mirror shows it.
    pub fn small(&self, w: u32) -> Option<Pixels> { let g = self.last.lock().ok()?; let p = g.as_ref()?; let w = w.min(p.w); let h = (p.h * w / p.w).max(1); let mut o = Pixels::new(w, h); for y in 0..h { let sy = (y * p.h / h) as usize; for x in 0..w { let sx = ((w - 1 - x) * p.w / w) as usize; let (i, j) = ((sy * p.w as usize + sx) * 4, ((y * w + x) * 4) as usize); o.data[j..j + 4].copy_from_slice(&p.data[i..i + 4]); } } Some(o) }
}
fn why(e: &windows::core::Error) -> String { match e.code().0 as u32 { 0x80070005 => "Windows keeps apps from using the camera. Change that in Windows Settings, under Privacy, Camera.".into(), 0xC00D3704 | 0xC00D3EA2 | 0xC00D3E85 => "Another program is using the camera.".into(), 0x80070490 => "No camera was found on this PC.".into(), _ => format!("The camera would not start. {}", e.message()) } }

/// Functions of Media Foundation, found by name.
struct Mf { start: unsafe extern "system" fn(u32, u32) -> windows::core::HRESULT, stop: unsafe extern "system" fn() -> windows::core::HRESULT, attributes: unsafe extern "system" fn(*mut *mut core::ffi::c_void, u32) -> windows::core::HRESULT, kind: unsafe extern "system" fn(*mut *mut core::ffi::c_void) -> windows::core::HRESULT, list: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut Option<IMFActivate>, *mut u32) -> windows::core::HRESULT, from_source: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows::core::HRESULT, from_file: unsafe extern "system" fn(PCWSTR, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows::core::HRESULT }
unsafe fn mf() -> Result<Mf> {
    unsafe fn get<T: Copy>(dll: PCWSTR, name: PCSTR) -> Result<T> { let h = LoadLibraryExW(dll, None, LOAD_LIBRARY_SEARCH_SYSTEM32)?; let p = GetProcAddress(h, name).ok_or_else(windows::core::Error::from_win32)?; Ok(std::mem::transmute_copy(&p)) }
    Ok(Mf { start: get(w!("mfplat.dll"), s!("MFStartup"))?, stop: get(w!("mfplat.dll"), s!("MFShutdown"))?, attributes: get(w!("mfplat.dll"), s!("MFCreateAttributes"))?, kind: get(w!("mfplat.dll"), s!("MFCreateMediaType"))?, list: get(w!("mf.dll"), s!("MFEnumDeviceSources"))?, from_source: get(w!("mfreadwrite.dll"), s!("MFCreateSourceReaderFromMediaSource"))?, from_file: get(w!("mfreadwrite.dll"), s!("MFCreateSourceReaderFromURL"))? })
}
const FIRST: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
fn two(v: u64) -> (u32, u32) { ((v >> 32) as u32, v as u32) }

unsafe fn film(run: &AtomicBool, mut each: impl FnMut(Pixels)) -> Result<()> {
    let m = mf()?; (m.start)(MF_VERSION, MFSTARTUP_LITE).ok()?; let r = (|| {
        let made = |f: &dyn Fn(*mut *mut core::ffi::c_void) -> windows::core::HRESULT| { let mut p = std::ptr::null_mut(); f(&mut p).ok().map(|_| p) };
        let opt = IMFAttributes::from_raw(made(&|p| (m.attributes)(p, 1))?); opt.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        // Tests film a file instead, so that nobody's camera is turned on.
        let mut source = None; let r = if let Some(f) = std::env::var_os("KELP_TEST_CAMERA") { let f = windows::core::HSTRING::from(f.as_os_str()); IMFSourceReader::from_raw(made(&|p| (m.from_file)(PCWSTR(f.as_ptr()), opt.as_raw(), p))?) } else {
            if crate::sys::hands_off() { return Err(windows::core::HRESULT(0x80070490u32 as i32).into()); }
            let want = IMFAttributes::from_raw(made(&|p| (m.attributes)(p, 1))?); want.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)?; let (mut v, mut n) = (std::ptr::null_mut(), 0); (m.list)(want.as_raw(), &mut v, &mut n).ok()?;
            let all: Vec<IMFActivate> = (0..n as usize).filter_map(|i| (*v.add(i)).take()).collect(); CoTaskMemFree(Some(v as _)); let first = all.first().ok_or(windows::core::HRESULT(0x80070490u32 as i32))?; let s: IMFMediaSource = first.ActivateObject()?; let r = IMFSourceReader::from_raw(made(&|p| (m.from_source)(s.as_raw(), opt.as_raw(), p))?); source = Some(s); r
        };
        // The largest picture up to full HD that still moves well.
        let mut best = (0u32, 0); for i in 0.. { let Ok(t) = r.GetNativeMediaType(FIRST, i) else { break }; let (w, h) = two(t.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or(0)); let (a, b) = two(t.GetUINT64(&MF_MT_FRAME_RATE).unwrap_or(0)); if w <= 1920 && b > 0 && a / b >= 20 && w * h > best.0 { best = (w * h, i); } }
        if best.0 > 0 { r.SetCurrentMediaType(FIRST, None, &r.GetNativeMediaType(FIRST, best.1)?)?; }
        let t = IMFMediaType::from_raw(made(&|p| (m.kind)(p))?); t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?; t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32 as *const GUID)?; r.SetCurrentMediaType(FIRST, None, &t)?;
        let t = r.GetCurrentMediaType(FIRST)?; let (w, h) = two(t.GetUINT64(&MF_MT_FRAME_SIZE)?); let step = t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map_or(w as i32 * 4, |s| s as i32); let mut began: Option<(std::time::Instant, i64)> = None;
        while run.load(Relaxed) {
            let (mut flags, mut at, mut s) = (0, 0, None); r.ReadSample(FIRST, 0, None, Some(&mut flags), Some(&mut at), Some(&mut s))?; if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 | MF_SOURCE_READERF_ERROR.0) as u32 != 0 { break; } let Some(s) = s else { continue };
            let b = s.ConvertToContiguousBuffer()?; let (mut p, mut n) = (std::ptr::null_mut(), 0); b.Lock(&mut p, None, Some(&mut n))?; let row = step.unsigned_abs() as usize; let mut px = Pixels::new(w, h);
            if n as usize >= row * h as usize { for y in 0..h as usize { let from = if step < 0 { h as usize - 1 - y } else { y } * row; std::ptr::copy_nonoverlapping(p.add(from), px.data.as_mut_ptr().add(y * w as usize * 4), w as usize * 4); } for p in px.data.chunks_exact_mut(4) { p[3] = 255; } } b.Unlock()?; each(px);
            if source.is_none() { let (t0, a0) = *began.get_or_insert((std::time::Instant::now(), at)); let due = std::time::Duration::from_nanos(((at - a0).max(0) * 100) as u64); std::thread::sleep(due.saturating_sub(t0.elapsed())); }
        }
        drop(r); if let Some(s) = source { let _ = s.Shutdown(); } Ok(())
    })(); let _ = (m.stop)(); r
}

#[cfg(test)]
mod tests {
    /// Runs the whole chain on a short film instead of a real camera.
    #[test]
    fn pictures_arrive() {
        std::env::set_var("KELP_TEST_CAMERA", concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/raw/idle.mp4")); let (bus, _rx) = crate::bus::Bus::new(); let c = super::Cam::start(bus); let t = std::time::Instant::now();
        while c.n.load(std::sync::atomic::Ordering::Relaxed) < 3 && t.elapsed().as_secs() < 15 { std::thread::sleep(std::time::Duration::from_millis(30)); } let p = c.picture().expect("a picture"); assert!(p.w >= 320 && p.h >= 180); let s = c.small(160).unwrap(); assert_eq!(s.w, 160);
        // The films of Pebble have a magenta wall behind them.
        let at = |x: u32, y: u32| { let i = ((y * p.w + x) * 4) as usize; [p.data[i], p.data[i + 1], p.data[i + 2]] }; let c = at(8, 8); assert!(c[0] > 180 && c[1] < 70 && c[2] > 180, "{c:?}");
    }
}
