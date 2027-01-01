//! Settings is a regular desktop window, not a transient, topmost Dock panel.
//! Its surface keeps monitor-relative coordinates so existing controls and scrolling still work.
use crate::win::{self, Ev};
use smooth_core::{rect, Rect};
use smooth_platform::util::{hwnd, id};
use std::cell::RefCell;
use std::collections::HashMap;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{ClientToScreen, ScreenToClient};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows_numerics::Vector3;

#[derive(Clone)]
struct Route {
    input: isize,
    origin: (i32, i32),
    scale: f32,
    controls: Vec<Rect>,
}

thread_local! {
    static WINDOWS: RefCell<HashMap<isize, Route>> = RefCell::new(HashMap::new());
}

pub struct SettingsWindow {
    pub hwnd: isize,
    _target: DesktopWindowTarget,
    pub root: ContainerVisual,
    pub visible: bool,
    last: Option<Rect>,
}

impl SettingsWindow {
    pub fn new(c: &Compositor, input: isize, origin: (i32, i32)) -> Result<Self> {
        let h = unsafe {
            CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_APPWINDOW,
                win::CLASS,
                w!("Smooth Plus - Settings"),
                WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
                origin.0,
                origin.1,
                1,
                1,
                None,
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?
        };
        let result = (|| {
            let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(h, false)? };
            let root = c.CreateContainerVisual()?;
            target.SetRoot(&root)?;
            Ok(Self { hwnd: id(h), _target: target, root, visible: false, last: None })
        })();
        if result.is_err() {
            win::destroy(id(h));
        } else {
            WINDOWS.with_borrow_mut(|map| {
                map.insert(id(h), Route { input, origin, scale: 1.0, controls: vec![] });
            });
        }
        result
    }

    pub fn rect(&self, scale: f32) -> Option<Rect> {
        if !self.visible {
            return None;
        }
        if unsafe { IsIconic(hwnd(self.hwnd)).as_bool() } {
            return self.last;
        }
        let route = WINDOWS.with_borrow(|map| map.get(&self.hwnd).cloned())?;
        let mut r = RECT::default();
        unsafe { GetWindowRect(hwnd(self.hwnd), &mut r).ok()? };
        Some(rect((r.left - route.origin.0) as f32 / scale, (r.top - route.origin.1) as f32 / scale, (r.right - r.left) as f32 / scale, (r.bottom - r.top) as f32 / scale))
    }

    pub fn place(&mut self, r: Rect, scale: f32, controls: Vec<Rect>) -> Result<()> {
        let origin = WINDOWS.with_borrow_mut(|map| {
            let route = map.get_mut(&self.hwnd).unwrap();
            route.scale = scale;
            route.controls = controls;
            route.origin
        });
        let x = (r.x * scale).round();
        let y = (r.y * scale).round();
        self.root.SetOffset(Vector3 { X: -x, Y: -y, Z: 0.0 })?;
        unsafe {
            let desired =
                RECT { left: origin.0 + x as i32, top: origin.1 + y as i32, right: origin.0 + x as i32 + (r.w * scale).round() as i32, bottom: origin.1 + y as i32 + (r.h * scale).round() as i32 };
            let mut current = RECT::default();
            let _ = GetWindowRect(hwnd(self.hwnd), &mut current);
            if !IsIconic(hwnd(self.hwnd)).as_bool() && current != desired {
                SetWindowPos(hwnd(self.hwnd), None, desired.left, desired.top, desired.right - desired.left, desired.bottom - desired.top, SWP_NOZORDER | SWP_NOACTIVATE)?;
            }
        }
        self.last = Some(r);
        if !self.visible {
            self.visible = true;
            unsafe {
                let _ = ShowWindow(hwnd(self.hwnd), SW_SHOWNORMAL);
            }
            win::focus(self.hwnd);
        }
        Ok(())
    }

    pub fn hide(&mut self) {
        if self.visible {
            self.visible = false;
            win::visible(self.hwnd, false);
        }
    }

    pub fn minimize(&self) {
        unsafe {
            let _ = ShowWindow(hwnd(self.hwnd), SW_MINIMIZE);
        }
    }
}

impl Drop for SettingsWindow {
    fn drop(&mut self) {
        WINDOWS.with_borrow_mut(|map| map.remove(&self.hwnd));
        win::destroy(self.hwnd);
    }
}

pub fn input(h: isize) -> isize {
    WINDOWS.with_borrow(|map| map.get(&h).map_or(h, |route| route.input))
}

pub fn point(h: isize, x: i32, y: i32) -> (i32, i32) {
    let route = WINDOWS.with_borrow(|map| map.get(&h).cloned());
    let Some(route) = route else { return (x, y) };
    let mut p = POINT { x, y };
    unsafe {
        let _ = ClientToScreen(hwnd(h), &mut p);
    }
    (p.x - route.origin.0, p.y - route.origin.1)
}

/// Captured pointer events must continue arriving from the real settings window.
pub fn capture_target(input: isize) -> isize {
    let front = unsafe { id(GetForegroundWindow()) };
    if self::input(front) == input {
        front
    } else {
        input
    }
}

pub fn client_point(input: isize, x: i32, y: i32) -> (isize, i32, i32) {
    let h = capture_target(input);
    let route = WINDOWS.with_borrow(|map| map.get(&h).cloned());
    let Some(route) = route else { return (input, x, y) };
    let mut p = POINT { x: route.origin.0 + x, y: route.origin.1 + y };
    unsafe {
        let _ = ScreenToClient(hwnd(h), &mut p);
    }
    (h, p.x, p.y)
}

pub fn message(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let route = WINDOWS.with_borrow(|map| map.get(&id(h)).cloned())?;
    unsafe {
        match m {
            WM_MOUSEACTIVATE => Some(LRESULT(MA_ACTIVATE as isize)),
            WM_NCHITTEST => {
                let mut p = POINT { x: (l.0 & 0xffff) as i16 as i32, y: (l.0 >> 16 & 0xffff) as i16 as i32 };
                let _ = ScreenToClient(h, &mut p);
                let (x, y) = (p.x as f32 / route.scale, p.y as f32 / route.scale);
                let drag = title_drag(x, y, &route.controls);
                Some(LRESULT(if drag { HTCAPTION } else { HTCLIENT } as isize))
            }
            WM_CLOSE => {
                win::push(Ev::CloseSettings(route.input));
                Some(LRESULT(0))
            }
            WM_MOVE => {
                win::push(Ev::MoveSettings(route.input));
                Some(LRESULT(0))
            }
            // Keep the current surface scale while dragging between monitors. Rebuilding
            // all Dock overlays here would discard the active settings controls.
            WM_DPICHANGED => Some(LRESULT(0)),
            // Normal Windows move/minimize/restore and Alt+F4 behavior.
            WM_SYSCOMMAND | WM_SYSKEYDOWN | WM_SYSKEYUP => Some(DefWindowProcW(h, m, w, l)),
            _ => None,
        }
    }
}

fn title_drag(x: f32, y: f32, controls: &[Rect]) -> bool {
    x >= crate::views::settings::NAV && (0.0..64.0).contains(&y) && !controls.iter().any(|r| r.contains(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_drags_but_buttons_search_and_body_do_not() {
        let controls = [rect(780.0, 20.0, 34.0, 32.0), rect(742.0, 20.0, 34.0, 32.0), rect(650.0, 20.0, 100.0, 30.0)];
        assert!(title_drag(350.0, 30.0, &controls));
        assert!(!title_drag(100.0, 30.0, &controls));
        assert!(!title_drag(790.0, 30.0, &controls));
        assert!(!title_drag(750.0, 30.0, &controls));
        assert!(!title_drag(700.0, 30.0, &controls));
        assert!(!title_drag(350.0, 100.0, &controls));
    }
}
