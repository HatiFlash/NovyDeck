//! Couleur de la barre de titre sous Windows 10. Windows retient le thème demandé, mais laisse la
//! barre à l'ancienne couleur tant que son cadre n'est pas redessiné ; seul un changement
//! d'activation du cadre y parvient (ni `SetWindowPos`, ni `RedrawWindow`).
#![cfg(windows)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetForegroundWindow, IsWindowVisible, WM_NCACTIVATE,
};

/// Le thème demandé pendant une image n'est posé qu'après elle, et la fenêtre apparaît ensuite.
const FRAMES: u8 = 3;

#[derive(Default)]
pub struct TitleBar {
    /// Thème et visibilité à la dernière image.
    seen: Option<(bool, bool)>,
    left: u8,
}
impl TitleBar {
    /// Faut-il redessiner le cadre à cette image ?
    fn due(&mut self, dark: bool, visible: bool) -> bool {
        if self.seen.replace((dark, visible)) != Some((dark, visible)) {
            self.left = FRAMES;
            return false;
        }
        if !visible || self.left == 0 {
            return false;
        }
        self.left -= 1;
        true
    }
    /// À appeler à chaque image, depuis le fil de la fenêtre.
    pub fn update(&mut self, ctx: &eframe::egui::Context, window: &eframe::Frame, dark: bool) {
        let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
            return;
        };
        let hwnd = handle.hwnd.get() as HWND;
        let visible = unsafe { IsWindowVisible(hwnd) } != 0;
        if self.due(dark, visible) {
            // Directement au cadre : l'application ne voit pas de perte de focus, et l'état final est
            // l'état réel de la fenêtre.
            let active = unsafe { GetForegroundWindow() } == hwnd;
            for state in [!active, active] {
                unsafe { DefWindowProcW(hwnd, WM_NCACTIVATE, state as usize, 0) };
            }
        }
        if visible && self.left > 0 {
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn count(bar: &mut TitleBar, dark: bool, visible: bool) -> usize {
        (0..20).filter(|_| bar.due(dark, visible)).count()
    }
    #[test]
    fn frame_is_redrawn_at_start_on_theme_change_and_when_shown_again() {
        let mut bar = TitleBar::default();
        assert_eq!(count(&mut bar, true, false), 0, "fenêtre cachée");
        assert_eq!(count(&mut bar, true, true), FRAMES as usize);
        assert_eq!(count(&mut bar, true, true), 0, "rien ensuite");
        assert_eq!(count(&mut bar, false, true), FRAMES as usize);
        assert_eq!(count(&mut bar, false, false), 0);
        assert_eq!(count(&mut bar, false, true), FRAMES as usize);
    }
}
