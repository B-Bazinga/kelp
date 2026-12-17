//! A canvas-like painter. Direct2D draws on the CPU into a bitmap we own, so an idle island needs no graphics memory.
use crate::{icons::Icon, theme::Colour};
use std::{collections::HashMap, hash::{Hash, Hasher}, mem::ManuallyDrop, rc::Rc};
use windows::core::{w, Interface, Result, PCWSTR};
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HMODULE, RECT};
use windows::Win32::Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Direct3D::D3D_DRIVER_TYPE_WARP, Direct3D11::*, Dxgi::{IDXGIDevice, Common::DXGI_FORMAT_B8G8R8A8_UNORM}, Gdi::*, Imaging::*};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Font { Sign, Text, Bold, Time }
const FAMILIES: [PCWSTR; 4] = [w!("KelpSign"), w!("KelpText"), w!("KelpStrong"), w!("KelpTime")];
static FILES: [&[u8]; 4] = [include_bytes!("../../../assets/fonts/sign.ttf"), include_bytes!("../../../assets/fonts/text.ttf"), include_bytes!("../../../assets/fonts/bold.ttf"), include_bytes!("../../../assets/fonts/time.ttf")];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align { Left, Centre, Right }

/// How a piece of text looks. Cheap to copy and tweak.
#[derive(Clone, Copy, Debug)]
pub struct Style { pub font: Font, pub size: f32, pub track: f32, pub align: Align, pub max: f32, pub lines: u32, pub lh: f32, pub strike: bool }
impl Style {
    pub const fn new(font: Font, size: f32) -> Style { Style { font, size, track: 0.0, align: Align::Left, max: 0.0, lines: 1, lh: 0.0, strike: false } }
    pub const fn right(self) -> Style { Style { align: Align::Right, ..self } }
    pub const fn centre(self) -> Style { Style { align: Align::Centre, ..self } }
    /// Longest width before an ellipsis.
    pub const fn max(self, max: f32) -> Style { Style { max, ..self } }
    pub const fn track(self, track: f32) -> Style { Style { track, ..self } }
    /// Wraps into at most `lines` lines of height `lh`.
    pub const fn wrap(self, max: f32, lines: u32, lh: f32) -> Style { Style { max, lines, lh, ..self } }
    pub const fn strike(self, strike: bool) -> Style { Style { strike, ..self } }
}

/// Premultiplied BGRA pixels.
#[derive(Clone, Default)]
pub struct Pixels { pub w: u32, pub h: u32, pub data: Vec<u8> }
impl Pixels {
    pub fn new(w: u32, h: u32) -> Pixels { Pixels { w, h, data: vec![0; (w * h * 4) as usize] } }
    pub fn set(&mut self, x: u32, y: u32, c: Colour) {
        let i = ((y * self.w + x) * 4) as usize;
        for (k, v) in [c.b, c.g, c.r].into_iter().enumerate() { self.data[i + k] = (v * c.a * 255.0 + 0.5) as u8; }
        self.data[i + 3] = (c.a * 255.0 + 0.5) as u8;
    }
    /// Each pixel becomes an n by n block.
    pub fn bigger(&self, n: u32) -> Pixels {
        let mut o = Pixels::new(self.w * n, self.h * n);
        let (sw, ow) = (self.w as usize * 4, o.w as usize * 4);
        for y in 0..o.h as usize {
            let src = &self.data[(y / n as usize) * sw..][..sw];
            for (x, px) in o.data[y * ow..][..ow].chunks_exact_mut(4).enumerate() { let i = x / n as usize * 4; px.copy_from_slice(&src[i..i + 4]); }
        }
        o
    }
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Pixels {
        let (x, y) = (x.min(self.w), y.min(self.h)); let (w, h) = (w.min(self.w - x), h.min(self.h - y)); let mut o = Pixels::new(w, h); let n = w as usize * 4;
        for row in 0..h as usize { let from = ((y as usize + row) * self.w as usize + x as usize) * 4; o.data[row * n..][..n].copy_from_slice(&self.data[from..][..n]); } o
    }
    /// Cuts away the black bars that video thumbnails carry above and below the picture.
    pub fn unbarred(self) -> Pixels {
        let dark = |y: u32| { let row = &self.data[(y * self.w * 4) as usize..][..self.w as usize * 4]; row.chunks_exact(4).step_by(3).all(|p| p[0].max(p[1]).max(p[2]) < 22) };
        let most = self.h / 3; let top = (0..most).take_while(|y| dark(*y)).count() as u32; let low = (0..most).take_while(|y| dark(self.h - 1 - y)).count() as u32;
        if top < self.h / 20 || low < self.h / 20 || top == most || low == most || top.abs_diff(low) > self.h / 20 { return self; } self.crop(0, top, self.w, self.h - top - low)
    }
    /// A soft, dark glow of this picture to sit behind a panel. Slate at the top, so it grows out of the island.
    pub fn backdrop(&self) -> Pixels {
        const W: usize = 68; const H: usize = 24; let k = (W as f32 / self.w as f32).max(H as f32 / self.h as f32); let mut a = vec![[0f32; 3]; W * H];
        for y in 0..H { for x in 0..W { let sx = ((x as f32 + 0.5 - W as f32 / 2.0) / k + self.w as f32 / 2.0).clamp(0.0, self.w as f32 - 1.0) as u32; let sy = ((y as f32 + 0.5 - H as f32 / 2.0) / k + self.h as f32 * 0.55).clamp(0.0, self.h as f32 - 1.0) as u32; let i = ((sy * self.w + sx) * 4) as usize; for c in 0..3 { a[y * W + x][c] = self.data[i + c] as f32 / 255.0; } } }
        // Six box blurs, each way, come out as smooth as a true one.
        for pass in 0..6 { let wide = pass % 2 == 0; let r = if wide { 7i32 } else { 5 }; let mut o = a.clone(); for y in 0..H as i32 { for x in 0..W as i32 { let mut s = [0f32; 3]; for d in -r..=r { let (u, v) = if wide { ((x + d).clamp(0, W as i32 - 1), y) } else { (x, (y + d).clamp(0, H as i32 - 1)) }; for c in 0..3 { s[c] += a[v as usize * W + u as usize][c]; } } o[y as usize * W + x as usize] = s.map(|v| v / (2 * r + 1) as f32); } } a = o; }
        let mut o = Pixels::new(W as u32, H as u32);
        for y in 0..H { for x in 0..W {
            let [b, g, r] = a[y * W + x]; let l = 0.3 * r + 0.59 * g + 0.11 * b; let c = [r, g, b].map(|v| (l + (v - l) * 1.7).clamp(0.0, 1.0)); let top = c[0].max(c[1]).max(c[2]).max(0.01); let dim = (0.30 / top).min(0.62);
            let down = ((y as f32 / H as f32 - 0.13) / 0.5).clamp(0.0, 1.0); let down = down * down * (3.0 - 2.0 * down); let c = Colour { r: c[0] * dim, g: c[1] * dim, b: c[2] * dim, a: 1.0 }; o.set(x as u32, y as u32, crate::theme::SLATE.mix(c, down * 0.92));
        } } o
    }
    /// The colour that stands out in a picture, made bright enough to read on slate.
    pub fn accent(&self) -> Option<Colour> {
        let mut bins = [[0f32; 4]; 24];
        for p in self.data.chunks_exact(4).step_by((self.w * self.h / 4000).max(1) as usize) {
            let (b, g, r) = (p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
            let (mx, mn) = (r.max(g).max(b), r.min(g).min(b)); let d = mx - mn;
            if mx < 0.15 || d < 0.12 { continue; }
            let h = if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
            let w = d * mx; let bin = &mut bins[((h * 4.0) as usize).min(23)];
            bin[0] += r * w; bin[1] += g * w; bin[2] += b * w; bin[3] += w;
        }
        let b = bins.iter().max_by(|a, b| a[3].total_cmp(&b[3]))?; if b[3] < 4.0 { return None; }
        let mut c = Colour { r: b[0] / b[3], g: b[1] / b[3], b: b[2] / b[3], a: 1.0 };
        for _ in 0..24 { if c.contrast(crate::theme::SLATE) >= 7.0 { break; } c = c.mix(crate::theme::FOAM, 0.08); }
        Some(c)
    }
}

#[derive(Clone)]
pub struct Pic { pub bmp: ID2D1Bitmap, pub w: f32, pub h: f32 }

/// `dev` draws on the thread that asks. Direct2D's own software target wakes a thread per processor for every small picture, which costs twice as much.
struct Shared { d2d: ID2D1Factory, dev: Option<ID2D1Device>, dw: IDWriteFactory5, fonts: IDWriteFontCollection1, round: ID2D1StrokeStyle, caps: [f32; 4] }
thread_local!(static WIC: IWICImagingFactory = unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.expect("Windows Imaging is part of Windows"));
fn wic() -> IWICImagingFactory { WIC.with(|w| w.clone()) }
thread_local!(static SHARED: std::cell::RefCell<Option<Rc<Shared>>> = const { std::cell::RefCell::new(None) });
fn shared() -> Rc<Shared> { SHARED.with(|s| s.borrow_mut().get_or_insert_with(|| Rc::new(unsafe { Shared::new() }.expect("Direct2D and DirectWrite are part of Windows 10 and later"))).clone()) }
unsafe fn device(f: &ID2D1Factory1) -> Result<ID2D1Device> {
    let mut d = None; D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_SINGLETHREADED | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, None, D3D11_SDK_VERSION, Some(&mut d), None, None)?;
    f.CreateDevice(&d.ok_or_else(windows::core::Error::empty)?.cast::<IDXGIDevice>()?)
}
/// Where a picture is drawn, and the copy of it that can be read.
struct Sheet2 { dc: ID2D1DeviceContext, target: ID2D1Bitmap1, copy: ID2D1Bitmap1 }
impl Sheet2 {
    unsafe fn new(d: &ID2D1Device, w: u32, h: u32) -> Result<Sheet2> {
        let dc = d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?; let size = D2D_SIZE_U { width: w, height: h }; let p = |o| D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: o, ..Default::default() };
        let target = dc.CreateBitmap(size, None, 0, &p(D2D1_BITMAP_OPTIONS_TARGET))?; let copy = dc.CreateBitmap(size, None, 0, &p(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW))?; dc.SetTarget(&target); Ok(Sheet2 { dc, target, copy })
    }
    unsafe fn read(&self, to: *mut u8, w: usize, h: usize) -> Result<()> { self.copy.CopyFromBitmap(None, &self.target, None)?; let m = self.copy.Map(D2D1_MAP_OPTIONS_READ)?; for y in 0..h { std::ptr::copy_nonoverlapping(m.bits.add(y * m.pitch as usize), to.add(y * w * 4), w * 4); } self.copy.Unmap() }
}
impl Shared {
    unsafe fn new() -> Result<Shared> {
        let f: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?; let dev = if std::env::var_os("KELP_OLD_DRAWING").is_some() { None } else { device(&f).ok() }; let d2d: ID2D1Factory = f.cast()?;
        let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED)?;
        let loader = dw.CreateInMemoryFontFileLoader()?; dw.RegisterFontFileLoader(&loader)?;
        let b = dw.CreateFontSetBuilder()?;
        for f in FILES { b.AddFontFile(&loader.CreateInMemoryFontFileReference(&dw, f.as_ptr() as _, f.len() as u32, None)?)?; }
        let fonts = dw.CreateFontCollectionFromFontSet(&b.CreateFontSet()?)?;
        let mut caps = [0.7; 4];
        for (i, c) in caps.iter_mut().enumerate() {
            let (mut n, mut ok) = (0, false.into()); fonts.FindFamilyName(FAMILIES[i], &mut n, &mut ok)?; debug_assert!(ok.as_bool());
            let mut m = DWRITE_FONT_METRICS1::default(); fonts.GetFontFamily(n)?.GetFont(0)?.GetMetrics(&mut m);
            *c = m.Base.capHeight as f32 / m.Base.designUnitsPerEm as f32;
        }
        let round = d2d.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 4.0, ..Default::default() }, None)?;
        Ok(Shared { d2d, dev, dw, fonts, round, caps })
    }
}

/// Reads a PNG, JPEG or anything else Windows knows, no larger than `most` on its long side.
pub fn decode(bytes: &[u8], most: u32) -> Option<Pixels> {
    let wic = wic();
    unsafe {
        let st = wic.CreateStream().ok()?; st.InitializeFromMemory(bytes).ok()?;
        let d = wic.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        read(&wic, &d, most)
    }
}
pub fn decode_file(path: &str, most: u32) -> Option<Pixels> {
    let wic = wic();
    unsafe { let d = wic.CreateDecoderFromFilename(&windows::core::HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?; read(&wic, &d, most) }
}
unsafe fn read(wic: &IWICImagingFactory, d: &IWICBitmapDecoder, most: u32) -> Option<Pixels> {
    let f = d.GetFrame(0).ok()?; let (mut w, mut h) = (0, 0); f.GetSize(&mut w, &mut h).ok()?;
    if w == 0 || h == 0 { return None; }
    let mut src: IWICBitmapSource = f.cast().ok()?;
    if w.max(h) > most {
        let k = most as f32 / w.max(h) as f32; (w, h) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
        let s = wic.CreateBitmapScaler().ok()?; s.Initialize(&src, w, h, WICBitmapInterpolationModeFant).ok()?; src = s.cast().ok()?;
    }
    let c = wic.CreateFormatConverter().ok()?;
    c.Initialize(&src, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
    let mut p = Pixels::new(w, h); c.CopyPixels(std::ptr::null(), w * 4, &mut p.data).ok()?; Some(p)
}
pub fn save_png(px: &Pixels, path: &str) -> Result<()> {
    let wic = wic();
    unsafe {
        let st = wic.CreateStream()?; st.InitializeFromFilename(&windows::core::HSTRING::from(path), GENERIC_WRITE.0)?;
        let e = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?; e.Initialize(&st, WICBitmapEncoderNoCache)?;
        let (mut f, mut o) = (None, None); e.CreateNewFrame(&mut f, &mut o)?; let f = f.unwrap(); f.Initialize(None)?; f.SetSize(px.w, px.h)?;
        // PNG stores straight alpha, so undo the premultiplication.
        let mut d = px.data.clone();
        for p in d.chunks_exact_mut(4) { let a = p[3] as u32; if a > 0 && a < 255 { for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } } }
        let mut fmt = GUID_WICPixelFormat32bppBGRA; f.SetPixelFormat(&mut fmt)?; f.WritePixels(px.h, px.w * 4, &d)?; f.Commit()?; e.Commit()
    }
}

#[derive(Clone, Copy)]
enum Clip { Rect, Layer }
#[derive(Clone)]
struct State { m: Matrix3x2, a: f32, clips: Vec<Clip> }
struct Laid { layout: IDWriteTextLayout, w: f32, h: f32, base: f32, used: u32 }

pub struct Painter {
    s: Rc<Shared>, dc: HDC, dib: HBITMAP, old: HGDIOBJ, bits: *mut u8, pub pw: i32, pub ph: i32, pub scale: f32,
    rt: ID2D1RenderTarget, own: Option<Sheet2>, brush: ID2D1SolidColorBrush, st: State, stack: Vec<State>,
    icons: HashMap<&'static str, ID2D1PathGeometry>, ready: HashMap<(&'static str, u32), ID2D1GeometryRealization>, text: HashMap<u64, Laid>, pics: HashMap<u64, Pic>, pub(crate) strips: HashMap<&'static str, crate::sprites::Strip>, pub(crate) frames: HashMap<u64, u32>, layers: Vec<ID2D1Layer>, deep: usize, frame: u32,
}
impl Drop for Painter { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.dib.into()); let _ = DeleteDC(self.dc); } } }

pub fn key(x: impl Hash) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); x.hash(&mut h); h.finish() }
fn v(x: f32, y: f32) -> Vector2 { Vector2 { X: x, Y: y } }
fn col(c: Colour, a: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a * a } }
fn rf(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F { D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h } }
fn mat(m11: f32, m12: f32, m21: f32, m22: f32, m31: f32, m32: f32) -> Matrix3x2 { Matrix3x2 { M11: m11, M12: m12, M21: m21, M22: m22, M31: m31, M32: m32 } }
fn rr(x: f32, y: f32, w: f32, h: f32, r: f32) -> D2D1_ROUNDED_RECT { let r = r.min(w / 2.0).min(h / 2.0).max(0.0); D2D1_ROUNDED_RECT { rect: rf(x, y, w, h), radiusX: r, radiusY: r } }

impl Painter {
    /// `w` and `h` are in device-independent pixels.
    pub fn new(w: f32, h: f32, scale: f32) -> Result<Painter> {
        unsafe {
            let s = shared(); let (pw, ph) = ((w * scale).ceil() as i32, (h * scale).ceil() as i32); let dc = CreateCompatibleDC(None);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: pw, biHeight: -ph, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut(); let dib = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0)?; let old = SelectObject(dc, dib.into());
            let own = s.dev.as_ref().and_then(|d| Sheet2::new(d, pw as u32, ph as u32).ok()); let rt: ID2D1RenderTarget = if let Some(o) = &own { o.dc.cast()? } else {
                let rt = s.d2d.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
                rt.BindDC(dc, &RECT { left: 0, top: 0, right: pw, bottom: ph })?; rt.cast()?
            }; rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;
            let st = State { m: mat(scale, 0.0, 0.0, scale, 0.0, 0.0), a: 1.0, clips: vec![] };
            Ok(Painter { s, dc, dib, old, bits: bits as *mut u8, pw, ph, scale, rt, own, brush, st, stack: vec![], icons: HashMap::new(), ready: HashMap::new(), text: HashMap::new(), pics: HashMap::new(), strips: HashMap::new(), frames: HashMap::new(), frame: 0, layers: vec![], deep: 0 })
        }
    }
    pub fn dc(&self) -> HDC { self.dc }
    pub fn begin(&mut self, clear: Option<Colour>) {
        unsafe {
            self.frame += 1; self.rt.BeginDraw(); self.stack.clear();
            self.st = State { m: mat(self.scale, 0.0, 0.0, self.scale, 0.0, 0.0), a: 1.0, clips: vec![] }; self.apply();
            self.rt.Clear(Some(&clear.map(|c| col(c, 1.0)).unwrap_or_default()));
        }
    }
    pub fn end(&mut self) -> bool {
        unsafe {
            while !self.stack.is_empty() { self.restore(); }
            let mut ok = self.rt.EndDraw(None, None).is_ok(); let _ = GdiFlush(); if let Some(o) = &self.own { ok &= o.read(self.bits, self.pw as usize, self.ph as usize).is_ok(); }
            if self.frame % 240 == 0 { let f = self.frame; self.text.retain(|_, l| f - l.used < 240); }
            ok
        }
    }
    /// A copy of what was drawn, for tests and screenshots.
    pub fn pixels(&self) -> Pixels { let n = (self.pw * self.ph * 4) as usize; Pixels { w: self.pw as u32, h: self.ph as u32, data: unsafe { std::slice::from_raw_parts(self.bits, n) }.to_vec() } }

    // ---- state, like a web canvas
    fn apply(&self) { unsafe { self.rt.SetTransform(&self.st.m) } }
    pub fn save(&mut self) { let mut s = self.st.clone(); s.clips = vec![]; self.stack.push(std::mem::replace(&mut self.st, s)); }
    pub fn restore(&mut self) {
        for c in self.st.clips.drain(..).rev() { unsafe { match c { Clip::Rect => self.rt.PopAxisAlignedClip(), Clip::Layer => { self.rt.PopLayer(); self.deep -= 1; } } } }
        if let Some(s) = self.stack.pop() { self.st = s; }
        self.apply();
    }
    fn mul(&mut self, n: Matrix3x2) {
        let o = self.st.m;
        self.st.m = mat(n.M11 * o.M11 + n.M12 * o.M21, n.M11 * o.M12 + n.M12 * o.M22, n.M21 * o.M11 + n.M22 * o.M21, n.M21 * o.M12 + n.M22 * o.M22, n.M31 * o.M11 + n.M32 * o.M21 + o.M31, n.M31 * o.M12 + n.M32 * o.M22 + o.M32);
        self.apply();
    }
    pub fn translate(&mut self, x: f32, y: f32) { self.mul(mat(1.0, 0.0, 0.0, 1.0, x, y)); }
    pub fn zoom(&mut self, x: f32, y: f32) { self.mul(mat(x, 0.0, 0.0, y, 0.0, 0.0)); }
    /// Grows or shrinks around a point.
    pub fn zoom_at(&mut self, cx: f32, cy: f32, k: f32) { self.translate(cx, cy); self.zoom(k, k); self.translate(-cx, -cy); }
    pub fn rotate(&mut self, a: f32) { let (s, c) = a.sin_cos(); self.mul(mat(c, s, -s, c, 0.0, 0.0)); }
    pub fn fade(&mut self, a: f32) { self.st.a *= a.clamp(0.0, 1.0); }
    pub fn alpha(&self) -> f32 { self.st.a }
    /// Where a point in the current space lands, in window units.
    pub fn place(&self, x: f32, y: f32) -> (f32, f32) { let m = &self.st.m; ((x * m.M11 + y * m.M21 + m.M31) / self.scale, (x * m.M12 + y * m.M22 + m.M32) / self.scale) }
    pub fn clip(&mut self, x: f32, y: f32, w: f32, h: f32) { unsafe { self.rt.PushAxisAlignedClip(&rf(x, y, w.max(0.0), h.max(0.0)), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) }; self.st.clips.push(Clip::Rect); }
    pub fn clip_round(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) { unsafe { if let Ok(g) = self.s.d2d.CreateRoundedRectangleGeometry(&rr(x, y, w, h, r)) { if let Ok(g) = g.cast() { self.layer(&g); } } } }
    pub fn clip_shape(&mut self, g: &ID2D1PathGeometry) { if let Ok(g) = g.cast() { self.layer(&g); } }
    fn layer(&mut self, g: &ID2D1Geometry) {
        unsafe {
            let b = 1e6;
            let mut p = D2D1_LAYER_PARAMETERS { contentBounds: D2D_RECT_F { left: -b, top: -b, right: b, bottom: b }, geometricMask: ManuallyDrop::new(Some(g.clone())), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: mat(1.0, 0.0, 0.0, 1.0, 0.0, 0.0), opacity: 1.0, opacityBrush: ManuallyDrop::new(None), layerOptions: D2D1_LAYER_OPTIONS_NONE };
            // The same few layers serve every frame. New ones would mean fresh memory for Windows to clear each time.
            let n = self.deep; self.deep += 1; if self.layers.len() <= n { if let Ok(l) = self.rt.CreateLayer(None) { self.layers.push(l); } }
            self.rt.PushLayer(&p, self.layers.get(n)); ManuallyDrop::drop(&mut p.geometricMask); self.st.clips.push(Clip::Layer);
        }
    }

    // ---- shapes
    fn ink(&self, c: Colour) -> &ID2D1SolidColorBrush { unsafe { self.brush.SetColor(&col(c, self.st.a)) }; &self.brush }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Colour) { unsafe { self.rt.FillRectangle(&rf(x, y, w, h), self.ink(c)) } }
    pub fn round(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Colour) { unsafe { self.rt.FillRoundedRectangle(&rr(x, y, w, h, r), self.ink(c)) } }
    pub fn round_line(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, c: Colour) { unsafe { self.rt.DrawRoundedRectangle(&rr(x, y, w, h, r), self.ink(c), t, None) } }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: Colour) { self.oval(x, y, r, r, c) }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Colour) { unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: v(x, y), radiusX: rx, radiusY: ry }, self.ink(c)) } }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, t: f32, c: Colour) { unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: v(x, y), radiusX: r, radiusY: r }, self.ink(c), t, None) } }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), t: f32, c: Colour) { unsafe { self.rt.DrawLine(v(a.0, a.1), v(b.0, b.1), self.ink(c), t, &self.s.round) } }
    /// Part of a circle, clockwise from the top. `f` runs from 0 to 1.
    pub fn arc(&mut self, x: f32, y: f32, r: f32, f: f32, t: f32, c: Colour) {
        if f >= 0.999 { return self.circle(x, y, r, t, c); }
        if f <= 0.001 { return; }
        let n = (f * 48.0).ceil() as usize;
        let pts: Vec<_> = (0..=n).map(|i| { let a = i as f32 / n as f32 * f * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2; (x + a.cos() * r, y + a.sin() * r) }).collect();
        self.stroke(&pts, t, c);
    }
    fn shape(&self, f: impl FnOnce(&ID2D1GeometrySink)) -> Option<ID2D1PathGeometry> { unsafe { let g = self.s.d2d.CreatePathGeometry().ok()?; let s = g.Open().ok()?; f(&s); s.Close().ok()?; Some(g) } }
    fn lines(&self, pts: &[(f32, f32)], fill: bool) -> Option<ID2D1PathGeometry> {
        if pts.len() < 2 { return None; }
        let r: Vec<_> = pts[1..].iter().map(|p| v(p.0, p.1)).collect();
        self.shape(|s| unsafe { s.BeginFigure(v(pts[0].0, pts[0].1), if fill { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW }); s.AddLines(&r); s.EndFigure(if fill { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN }); })
    }
    pub fn poly(&mut self, pts: &[(f32, f32)], c: Colour) { if let Some(g) = self.lines(pts, true) { self.fill(&g, c); } }
    pub fn stroke(&mut self, pts: &[(f32, f32)], t: f32, c: Colour) { if let Some(g) = self.lines(pts, false) { unsafe { self.rt.DrawGeometry(&g, self.ink(c), t, &self.s.round) } } }
    pub fn fill(&mut self, g: &ID2D1PathGeometry, c: Colour) { unsafe { self.rt.FillGeometry(g, self.ink(c), None) } }
    pub fn trace(&mut self, g: &ID2D1PathGeometry, t: f32, c: Colour) { unsafe { self.rt.DrawGeometry(g, self.ink(c), t, None) } }
    /// The island: hangs from the top edge, with small corners that curve outwards and round ones below.
    /// `free` runs from 0 to 1 as it lets go of the edge: the outward corners draw in, then the top rounds off like the bottom.
    pub fn island(&self, cx: f32, w: f32, h: f32, r: f32, free: f32) -> Option<ID2D1PathGeometry> {
        let (x, r) = (cx - w / 2.0, r.min(h / 2.0).min(w / 2.0).max(0.1)); let c = 14f32.min(h * 0.34) * (1.0 - free * 2.0).max(0.0); let t = r * (free * 2.0 - 1.0).clamp(0.0, 1.0);
        let arc = |s: &ID2D1GeometrySink, x: f32, y: f32, r: f32, cw: bool| unsafe {
            s.AddArc(&D2D1_ARC_SEGMENT { point: v(x, y), size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: if cw { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE }, arcSize: D2D1_ARC_SIZE_SMALL })
        };
        if t > 0.0 { return self.shape(|s| unsafe {
            s.BeginFigure(v(x + t, 0.0), D2D1_FIGURE_BEGIN_FILLED); arc(s, x, t, t, false); s.AddLine(v(x, h - r)); arc(s, x + r, h, r, false); s.AddLine(v(x + w - r, h)); arc(s, x + w, h - r, r, false);
            s.AddLine(v(x + w, t)); arc(s, x + w - t, 0.0, t, false); s.EndFigure(D2D1_FIGURE_END_CLOSED);
        }); }
        self.shape(|s| unsafe {
            s.BeginFigure(v(x - c, -2.0), D2D1_FIGURE_BEGIN_FILLED); s.AddLine(v(x - c, 0.0)); arc(s, x, c, c, true);
            s.AddLine(v(x, h - r)); arc(s, x + r, h, r, false); s.AddLine(v(x + w - r, h)); arc(s, x + w, h - r, r, false);
            s.AddLine(v(x + w, c)); arc(s, x + w + c, 0.0, c, true); s.AddLine(v(x + w + c, -2.0)); s.EndFigure(D2D1_FIGURE_END_CLOSED);
        })
    }

    // ---- icons
    pub fn icon(&mut self, i: &'static Icon, cx: f32, cy: f32, size: f32, c: Colour) {
        if !self.icons.contains_key(i.name) { let Some(g) = self.shape(|s| unsafe { outline(s, i.path) }) else { return }; self.icons.insert(i.name, g); }
        let g = self.icons[i.name].clone();
        self.save(); self.translate(cx - size / 2.0, cy - size / 2.0); self.zoom(size / 1000.0, size / 1000.0);
        // The outline is worked out once for each range of sizes, not at every frame.
        let k = (i.name, (size / 8.0).ceil() as u32); if let Some(d) = self.own.as_ref().and_then(|o| o.dc.cast::<ID2D1DeviceContext1>().ok()) { if !self.ready.contains_key(&k) { if let Ok(r) = unsafe { d.CreateFilledGeometryRealization(&g, 180.0 / (k.1 as f32 * 8.0 * self.scale)) } { self.ready.insert(k, r); } } if let Some(r) = self.ready.get(&k) { unsafe { d.DrawGeometryRealization(r, self.ink(c)); } self.restore(); return; } }
        self.fill(&g, c); self.restore();
    }

    // ---- text
    fn lay(&mut self, t: &str, s: Style) -> Option<&Laid> {
        let k = key((t, s.font, s.size.to_bits(), s.track.to_bits(), s.align, s.max.to_bits(), s.lines, s.lh.to_bits(), s.strike));
        if !self.text.contains_key(&k) { let l = unsafe { self.make(t, s).ok()? }; self.text.insert(k, l); }
        let l = self.text.get_mut(&k)?; l.used = self.frame; Some(l)
    }
    unsafe fn make(&self, t: &str, s: Style) -> Result<Laid> {
        let u: Vec<u16> = t.encode_utf16().collect(); let dw = &self.s.dw; let all = DWRITE_TEXT_RANGE { startPosition: 0, length: u.len() as u32 };
        let f = dw.CreateTextFormat(FAMILIES[s.font as usize], &self.s.fonts, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, s.size, w!("en-us"))?;
        let wide = if s.max > 0.0 { s.max } else { 4000.0 };
        let l = dw.CreateTextLayout(&u, &f, wide, if s.lines > 1 { s.lh * s.lines as f32 + 1.0 } else { 1000.0 })?;
        l.SetWordWrapping(if s.lines > 1 { DWRITE_WORD_WRAPPING_EMERGENCY_BREAK } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
        if s.max > 0.0 { l.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, &dw.CreateEllipsisTrimmingSign(&l)?)?; }
        if s.lines > 1 {
            l.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, s.lh, s.lh * 0.5 + s.size * self.s.caps[s.font as usize] / 2.0)?;
            if s.align != Align::Left { l.SetTextAlignment(if s.align == Align::Right { DWRITE_TEXT_ALIGNMENT_TRAILING } else { DWRITE_TEXT_ALIGNMENT_CENTER })?; }
        }
        if s.track != 0.0 { if let Ok(l1) = l.cast::<IDWriteTextLayout1>() { let _ = l1.SetCharacterSpacing(0.0, s.track * s.size, 0.0, all); } }
        if s.strike { l.SetStrikethrough(true, all)?; }
        let mut m = DWRITE_TEXT_METRICS::default(); l.GetMetrics(&mut m)?;
        let mut lm = [DWRITE_LINE_METRICS::default(); 32]; let mut n = 0; let _ = l.GetLineMetrics(Some(&mut lm), &mut n);
        Ok(Laid { w: m.widthIncludingTrailingWhitespace.min(wide), h: m.height, base: lm[0].baseline, layout: l, used: self.frame })
    }
    pub fn width(&mut self, t: &str, s: Style) -> f32 { self.lay(t, s).map_or(0.0, |l| l.w) }
    /// How many lines a wrapped text really needs, up to its limit.
    pub fn height(&mut self, t: &str, s: Style) -> f32 { self.lay(t, s).map_or(0.0, |l| l.h).min(if s.lines > 1 { s.lh * s.lines as f32 } else { 1e6 }) }
    /// One line, with the middle of its capitals on `y`. Returns the width.
    pub fn text(&mut self, x: f32, y: f32, t: &str, s: Style, c: Colour) -> f32 {
        if t.is_empty() { return 0.0; }
        let (cap, a) = (self.s.caps[s.font as usize] * s.size, s.align);
        let Some((l, w, base)) = self.lay(t, Style { align: Align::Left, ..s }).map(|l| (l.layout.clone(), l.w, l.base)) else { return 0.0 };
        let x = match a { Align::Left => x, Align::Centre => x - w / 2.0, Align::Right => x - w };
        unsafe { self.rt.DrawTextLayout(v(x, y + cap / 2.0 - base), &l, self.ink(c), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT) }; w
    }
    /// Wrapped text with its top at `y`. Returns the height.
    pub fn block(&mut self, x: f32, y: f32, t: &str, s: Style, c: Colour) -> f32 {
        if t.is_empty() { return 0.0; }
        let full = s.lh * s.lines as f32;
        let Some((l, h)) = self.lay(t, s).map(|l| (l.layout.clone(), l.h)) else { return 0.0 };
        self.save(); self.clip(x - 2.0, y, s.max + 4.0, full);
        unsafe { self.rt.DrawTextLayout(v(x, y), &l, self.ink(c), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT) };
        self.restore(); h.min(full)
    }

    // ---- pictures
    pub fn pic(&mut self, k: u64, make: impl FnOnce() -> Option<Pixels>) -> Option<Pic> {
        if let Some(p) = self.pics.get(&k) { return Some(p.clone()); }
        let px = make()?; let p = self.upload(&px)?; self.pics.insert(k, p.clone()); Some(p)
    }
    pub fn upload(&self, px: &Pixels) -> Option<Pic> {
        if px.w == 0 || px.data.len() < (px.w * px.h * 4) as usize { return None; }
        let props = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
        unsafe { self.rt.CreateBitmap(D2D_SIZE_U { width: px.w, height: px.h }, Some(px.data.as_ptr() as _), px.w * 4, &props).ok().map(|bmp| Pic { bmp, w: px.w as f32, h: px.h as f32 }) }
    }
    pub fn replace(&self, p: &Pic, px: &Pixels) { if px.w as f32 == p.w && px.h as f32 == p.h { unsafe { let _ = p.bmp.CopyFromMemory(None, px.data.as_ptr() as _, px.w * 4); } } }
    pub fn forget(&mut self, k: u64) { self.pics.remove(&k); }
    /// The nearest size at which one art pixel covers whole screen pixels.
    pub fn crisp(&self, size: f32) -> f32 { (size * self.scale).round().max(1.0) / self.scale }
    pub fn forget_all(&mut self) { self.pics.clear(); self.strips.clear(); self.frames.clear(); self.text.clear(); }
    pub fn image(&mut self, p: &Pic, src: (f32, f32, f32, f32), dst: (f32, f32, f32, f32), crisp: bool) {
        let m = if crisp { D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
        unsafe { self.rt.DrawBitmap(&p.bmp, Some(&rf(dst.0, dst.1, dst.2, dst.3)), self.st.a, m, Some(&rf(src.0, src.1, src.2, src.3))) }
    }
    /// Fills a rounded box with a picture, cropped to fit. `at` picks which part of the spare height shows.
    pub fn cover(&mut self, p: &Pic, x: f32, y: f32, w: f32, h: f32, r: f32, at: f32) {
        let k = (w / p.w).max(h / p.h); let (sw, sh) = (p.w * k, p.h * k);
        if let Some(b) = self.brush_of(p, mat(k, 0.0, 0.0, k, x - (sw - w) * 0.5, y - (sh - h) * at), k * self.scale > 1.6) { unsafe { self.rt.FillRoundedRectangle(&rr(x, y, w, h, r), &b) } }
    }
    /// The same, always smooth, for photographs.
    pub fn cover_smooth(&mut self, p: &Pic, x: f32, y: f32, w: f32, h: f32, r: f32) { let k = (w / p.w).max(h / p.h); if let Some(b) = self.brush_of(p, mat(k, 0.0, 0.0, k, x - (p.w * k - w) * 0.5, y - (p.h * k - h) * 0.5), false) { unsafe { self.rt.FillRoundedRectangle(&rr(x, y, w, h, r), &b) } } }
    /// A picture inside a circle, centred on the origin. Rotate the canvas to spin it.
    pub fn disc(&mut self, p: &Pic, r: f32) {
        let k = r * 2.0 / p.w.min(p.h);
        if let Some(b) = self.brush_of(p, mat(k, 0.0, 0.0, k, -p.w * k / 2.0, -p.h * k / 2.0), false) { unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: v(0.0, 0.0), radiusX: r, radiusY: r }, &b) } }
    }
    fn brush_of(&self, p: &Pic, m: Matrix3x2, crisp: bool) -> Option<ID2D1BitmapBrush> {
        let i = if crisp { D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
        unsafe { let b = self.rt.CreateBitmapBrush(&p.bmp, Some(&D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: i }), None).ok()?; b.SetTransform(&m); b.SetOpacity(self.st.a); Some(b) }
    }
}

unsafe fn outline(s: &ID2D1GeometrySink, d: &str) {
    s.SetFillMode(D2D1_FILL_MODE_WINDING);
    let (mut open, b, mut i) = (false, d.as_bytes(), 0);
    while i < b.len() {
        let op = b[i]; i += 1; let from = i; while i < b.len() && !b[i].is_ascii_alphabetic() { i += 1; }
        let n: Vec<f32> = d[from..i].split(',').filter_map(|x| x.parse().ok()).collect();
        match op {
            b'M' => { if open { s.EndFigure(D2D1_FIGURE_END_CLOSED); } s.BeginFigure(v(n[0], n[1]), D2D1_FIGURE_BEGIN_FILLED); open = true; }
            b'L' => s.AddLine(v(n[0], n[1])),
            b'C' => s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(n[0], n[1]), point2: v(n[2], n[3]), point3: v(n[4], n[5]) }),
            _ => if open { s.EndFigure(D2D1_FIGURE_END_CLOSED); open = false; },
        }
    }
    if open { s.EndFigure(D2D1_FIGURE_END_CLOSED); }
}
