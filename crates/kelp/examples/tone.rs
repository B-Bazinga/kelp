//! A little player for trying things out: a window, a very quiet tone, and a name that Windows shows to programs like Kelp.
//! `cargo run -p kelp --example tone`, or with a title, an artist and a length: `... --example tone -- "Shape of You" "Ed Sheeran" 234`
use windows::core::{w, Result, HSTRING};
use windows::Foundation::TimeSpan;
use windows::Media::{Core::MediaSource, MediaPlaybackType, Playback::{MediaPlaybackItem, MediaPlayer}};
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::Win32::{Foundation::*, Graphics::Gdi::*, System::{Com::*, LibraryLoader::GetModuleHandleW}, UI::WindowsAndMessaging::*};

/// A tone at 8 kHz, so quiet that it is hardly there.
fn wav(secs: u32) -> Vec<u8> {
    let n = 8000 * secs; let mut b = vec![]; b.extend(b"RIFF"); b.extend((36 + n * 2).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); for v in [1u16, 1] { b.extend(v.to_le_bytes()); } for v in [8000u32, 16000] { b.extend(v.to_le_bytes()); } for v in [2u16, 16] { b.extend(v.to_le_bytes()); } b.extend(b"data"); b.extend((n * 2).to_le_bytes());
    for i in 0..n { b.extend((((i as f32 * 220.0 * std::f32::consts::TAU / 8000.0).sin() * 40.0) as i16).to_le_bytes()); } b
}
fn play() -> Result<MediaPlayer> {
    let a: Vec<String> = std::env::args().skip(1).collect(); let say = |i: usize, or: &str| HSTRING::from(a.get(i).map_or(or, |s| s));
    let s = InMemoryRandomAccessStream::new()?; let d = DataWriter::CreateDataWriter(&s)?; d.WriteBytes(&wav(a.get(2).and_then(|s| s.parse().ok()).unwrap_or(90)))?; d.StoreAsync()?.get()?; d.DetachStream()?; s.Seek(0)?;
    let item = MediaPlaybackItem::Create(&MediaSource::CreateFromStream(&s, &HSTRING::from("audio/wav"))?)?; let p = item.GetDisplayProperties()?; p.SetType(MediaPlaybackType::Music)?; p.MusicProperties()?.SetTitle(&say(0, "Kelp test tone"))?; p.MusicProperties()?.SetArtist(&say(1, "Nobody"))?; item.ApplyDisplayProperties(&p)?;
    let m = MediaPlayer::new()?; m.SetSource(&item)?; m.SetIsLoopingEnabled(true)?; m.PlaybackSession()?.SetPosition(TimeSpan { Duration: 0 })?; m.Play()?; Ok(m)
}
thread_local!(static PLAYER: std::cell::RefCell<Option<MediaPlayer>> = const { std::cell::RefCell::new(None) });
/// The title says where the song really is, so that a test can compare.
fn tell(h: HWND) { PLAYER.with(|p| if let Some(p) = p.borrow().as_ref() { let at = p.PlaybackSession().and_then(|s| s.Position()).map_or(0.0, |t| t.Duration as f64 / 1e7); let t = std::env::args().nth(1).unwrap_or("Kelp test tone".into()); unsafe { let _ = SetWindowTextW(h, &HSTRING::from(format!("{t} {at:.1}"))); } }); }
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { if m == WM_TIMER { tell(h); } if m == WM_DESTROY { PostQuitMessage(0); } DefWindowProcW(h, m, w, l) }
fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?; let m = play()?; PLAYER.with(|p| *p.borrow_mut() = Some(m.clone())); let inst = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: w!("KelpTone"), hCursor: LoadCursorW(None, IDC_ARROW)?, hbrBackground: HBRUSH(6 as _), ..Default::default() });
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("KelpTone"), w!("Kelp test tone"), WS_OVERLAPPEDWINDOW | WS_VISIBLE, 200, 420, 420, 200, None, None, Some(inst), None)?; SetTimer(Some(h), 1, 200, None);
        let mut g = MSG::default(); while GetMessageW(&mut g, None, 0, 0).as_bool() { let _ = TranslateMessage(&g); DispatchMessageW(&g); } m.Close()?; Ok(())
    }
}
