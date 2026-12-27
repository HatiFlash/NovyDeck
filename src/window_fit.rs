//! Au démarrage, Windows décale chaque nouvelle fenêtre vers le bas : la nôtre pouvait passer sous la
//! barre des tâches. Elle est ramenée dans la zone libre de son écran avant d'être montrée.
#![cfg(windows)]
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, IsIconic, IsZoomed, SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER,
};

/// Position et taille d'un côté : déplacé d'abord, réduit seulement s'il est plus grand que la place.
fn side(start: i32, end: i32, low: i32, high: i32) -> (i32, i32) {
    let length = (end - start).min(high - low);
    (start.clamp(low, high - length), length)
}

pub fn fit(hwnd: isize) {
    let hwnd = hwnd as HWND;
    let empty = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut window = empty;
    let mut monitor = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        rcMonitor: empty,
        rcWork: empty,
        dwFlags: 0,
    };
    unsafe {
        if IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 || GetWindowRect(hwnd, &mut window) == 0 {
            return;
        }
        let screen = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(screen, &mut monitor) == 0 {
            return;
        }
        let work = monitor.rcWork;
        if work.right <= work.left || work.bottom <= work.top {
            return;
        }
        let (x, width) = side(window.left, window.right, work.left, work.right);
        let (y, height) = side(window.top, window.bottom, work.top, work.bottom);
        if (x, y) != (window.left, window.top)
            || (x + width, y + height) != (window.right, window.bottom)
        {
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(hwnd, std::ptr::null_mut(), x, y, width, height, flags);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::side;
    #[test]
    fn window_moves_before_it_shrinks() {
        // Écran 1080p avec barre des tâches de 40 px : 60 px dépassaient.
        assert_eq!(side(169, 1100, 0, 1040), (109, 931));
        assert_eq!(side(50, 900, 0, 1040), (50, 850), "déjà entière");
        assert_eq!(side(40, 971, 0, 728), (0, 728), "plus grande que l'écran");
        assert_eq!(side(-300, 500, 0, 1920), (0, 800));
        // Second écran à gauche du premier.
        assert_eq!(side(-200, 700, -1920, 0), (-900, 900));
    }
}
