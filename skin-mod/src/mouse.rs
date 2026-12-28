//! Mouse nelle coordinate della schermata (1920x1080), solo quando il gioco e' in primo piano.
use windows::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::ScreenToClient,
    System::Threading::GetCurrentProcessId,
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON},
        WindowsAndMessaging::{GetClientRect, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowThreadProcessId, SM_SWAPBUTTON},
    },
};
#[derive(Clone, Copy, Debug)]
pub struct Mouse {
    pub x: f32,
    pub y: f32,
    pub sinistro: bool,
    pub destro: bool,
}
pub fn scala(px: f32, py: f32, l: f32, a: f32) -> (f32, f32) {
    let k = (l / 1920.0).min(a / 1080.0);
    ((px - (l - 1920.0 * k) / 2.0) / k, (py - (a - 1080.0 * k) / 2.0) / k)
}
pub fn leggi() -> Option<Mouse> {
    unsafe {
        let w = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(w, Some(&mut pid));
        if pid != GetCurrentProcessId() {
            return None;
        }
        let (mut p, mut r) = (POINT::default(), RECT::default());
        GetCursorPos(&mut p).ok()?;
        GetClientRect(w, &mut r).ok()?;
        if !ScreenToClient(w, &mut p).as_bool() || r.right <= 0 || r.bottom <= 0 {
            return None;
        }
        let (x, y) = scala(p.x as f32, p.y as f32, r.right as f32, r.bottom as f32);
        let giu = |t: u16| GetAsyncKeyState(t as i32) < 0;
        let (a, b) = (giu(VK_LBUTTON.0), giu(VK_RBUTTON.0));
        let (sinistro, destro) = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { (b, a) } else { (a, b) };
        Some(Mouse { x, y, sinistro, destro })
    }
}
#[cfg(test)]
#[test]
fn scala_schermi() {
    assert_eq!(scala(1280.0, 720.0, 2560.0, 1440.0), (960.0, 540.0));
    assert_eq!(scala(960.0, 600.0, 1920.0, 1200.0), (960.0, 540.0)); // 16:10, bande sopra e sotto
}
