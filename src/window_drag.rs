//! Déplacement fluide de la fenêtre.
//!
//! Pendant un déplacement, Windows fait tourner sa propre boucle dans le fil de l'interface : tant
//! qu'une image se dessine (attente du verrou de l'application, synchronisation verticale), la
//! fenêtre ne suit plus la souris. winit annonce chaque pixel parcouru et egui redessinait alors
//! toute la fenêtre. Déplacer une fenêtre ne change pourtant rien à son contenu : tant qu'elle
//! bouge, aucune image n'est dessinée. Dès qu'elle s'arrête, même bouton enfoncé, les animations
//! reprennent.
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::{RedrawWindow, RDW_NOINTERNALPAINT, RDW_VALIDATE},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            DefWindowProcW, KillTimer, SetTimer, SWP_NOMOVE, SWP_NOSIZE, WINDOWPOS,
            WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_NCDESTROY, WM_PAINT, WM_TIMER,
            WM_WINDOWPOSCHANGED,
        },
    },
};

const ID: usize = 0x4e44_5247;
/// Sans nouveau déplacement pendant ce délai, la fenêtre est considérée comme arrêtée.
const STILL: Duration = Duration::from_millis(80);
/// La boucle de Windows ne sert pas les réveils différés d'egui : ce minuteur les remplace.
const WAKE_MS: u32 = 33;

struct Drag {
    active: Cell<bool>,
    moved: Cell<Option<Instant>>,
    repaint: Box<dyn Fn()>,
}

impl Drag {
    fn moving(&self) -> bool {
        self.active.get() && self.moved.get().is_some_and(|at| at.elapsed() < STILL)
    }
}

/// À appeler depuis le fil de la fenêtre ; `repaint` demande une nouvelle image.
pub fn install(hwnd: isize, repaint: impl Fn() + 'static) {
    let drag = Box::into_raw(Box::new(Drag {
        active: Cell::new(false),
        moved: Cell::new(None),
        repaint: Box::new(repaint),
    }));
    unsafe {
        if SetWindowSubclass(hwnd as HWND, Some(procedure), ID, drag as usize) == 0 {
            drop(Box::from_raw(drag));
        }
    }
}

unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    let drag = &*(data as *const Drag);
    match message {
        WM_ENTERSIZEMOVE => {
            drag.active.set(true);
            SetTimer(hwnd, ID, WAKE_MS, None);
        }
        WM_EXITSIZEMOVE => {
            drag.active.set(false);
            drag.moved.set(None);
            KillTimer(hwnd, ID);
            (drag.repaint)();
        }
        // Déplacement pur : winit n'en sait rien, donc aucune image n'est demandée. Un changement
        // de taille ou d'échelle suit son chemin habituel.
        WM_WINDOWPOSCHANGED if drag.active.get() => {
            let flags = (*(lparam as *const WINDOWPOS)).flags;
            if flags & SWP_NOSIZE != 0 {
                if flags & SWP_NOMOVE == 0 {
                    drag.moved.set(Some(Instant::now()));
                }
                return DefWindowProcW(hwnd, message, wparam, lparam);
            }
        }
        // Image demandée par une animation ou un plugin : reprise par le minuteur à l'arrêt.
        WM_PAINT if drag.moving() => {
            RedrawWindow(
                hwnd,
                std::ptr::null(),
                std::ptr::null_mut(),
                RDW_VALIDATE | RDW_NOINTERNALPAINT,
            );
            return 0;
        }
        WM_TIMER if wparam == ID => {
            if !drag.moving() {
                (drag.repaint)();
            }
            return 0;
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(hwnd, Some(procedure), ID);
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            drop(Box::from_raw(data as *mut Drag));
            return result;
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};
    use windows_sys::Win32::{
        Graphics::Gdi::{UpdateWindow, RDW_INTERNALPAINT},
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, RegisterClassW, SendMessageW, SetWindowPos, ShowWindow,
            SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOWNOACTIVATE, WNDCLASSW, WS_EX_NOACTIVATE,
            WS_EX_TOOLWINDOW, WS_POPUP,
        },
    };

    thread_local!(static SEEN: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) });

    /// Joue le rôle de winit : note ce qui lui parvient.
    unsafe extern "system" fn host(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if matches!(message, WM_WINDOWPOSCHANGED | WM_PAINT) {
            SEEN.with(|seen| seen.borrow_mut().push(message));
        }
        DefWindowProcW(hwnd, message, w, l)
    }

    fn seen(message: u32) -> usize {
        SEEN.with(|seen| {
            let mut seen = seen.borrow_mut();
            let count = seen.iter().filter(|m| **m == message).count();
            seen.clear();
            count
        })
    }

    #[test]
    fn a_dragged_window_never_waits_for_a_frame() {
        let class = "NovyDeckDragTest\0".encode_utf16().collect::<Vec<_>>();
        let repaints = Rc::new(Cell::new(0));
        unsafe {
            let mut definition: WNDCLASSW = std::mem::zeroed();
            definition.lpfnWndProc = Some(host);
            definition.lpszClassName = class.as_ptr();
            RegisterClassW(&definition);
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                40,
                40,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!hwnd.is_null());
            let count = repaints.clone();
            install(hwnd as isize, move || count.set(count.get() + 1));
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            UpdateWindow(hwnd);
            let place = |x: i32, size: i32, flags: u32| {
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    x,
                    0,
                    size,
                    size,
                    flags | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            };
            let paint = || {
                RedrawWindow(
                    hwnd,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    RDW_INTERNALPAINT,
                );
                UpdateWindow(hwnd);
                SendMessageW(hwnd, WM_PAINT, 0, 0);
            };
            seen(0);

            // Hors glisser (raccourci Windows, restauration) : rien ne change.
            place(1, 40, SWP_NOSIZE);
            assert_eq!(seen(WM_WINDOWPOSCHANGED), 1);

            SendMessageW(hwnd, WM_ENTERSIZEMOVE, 0, 0);
            for x in 2..50 {
                place(x, 40, SWP_NOSIZE);
            }
            assert_eq!(seen(WM_WINDOWPOSCHANGED), 0, "aucune image par pixel");
            paint();
            assert_eq!(seen(WM_PAINT), 0, "aucune image tant que ça bouge");
            SendMessageW(hwnd, WM_TIMER, ID, 0);
            assert_eq!(repaints.get(), 0);

            // Bouton enfoncé mais fenêtre immobile : les animations reprennent.
            std::thread::sleep(STILL + Duration::from_millis(20));
            SendMessageW(hwnd, WM_TIMER, ID, 0);
            assert_eq!(repaints.get(), 1);
            paint();
            assert!(seen(WM_PAINT) > 0);

            // Redimensionner passe toujours par winit.
            place(50, 60, 0);
            assert_eq!(seen(WM_WINDOWPOSCHANGED), 1);

            SendMessageW(hwnd, WM_EXITSIZEMOVE, 0, 0);
            assert_eq!(repaints.get(), 2, "image à jour dès qu'on relâche");
            place(51, 60, SWP_NOSIZE);
            assert_eq!(seen(WM_WINDOWPOSCHANGED), 1);
            DestroyWindow(hwnd);
        }
        assert_eq!(
            Rc::strong_count(&repaints),
            1,
            "état libéré avec la fenêtre"
        );
    }
}
