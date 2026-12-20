//! Minimal Win32 chrome for Windows: one window, a slim toolbar (back / forward
//! / reload / address bar), keyboard shortcuts, and the CEF container HWND.

use std::sync::OnceLock;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{LPARAM, WPARAM, *};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, GetKeyState, SetFocus, VK_CONTROL, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{normalize_url, HOMEPAGE};
use crate::cef;

const ID_BACK: usize = 101;
const ID_FWD: usize = 102;
const ID_RELOAD: usize = 103;
const ID_ADDRESS: usize = 104;
const ID_TIMER: usize = 1;
const TOOLBAR_H: i32 = 36;

pub struct Ui {
    pub hwnd: HWND,
    pub container: HWND,
    pub address: HWND,
    pub back: HWND,
    pub forward: HWND,
    pub reload: HWND,
}

// All handles are only used on the main (UI) thread.
unsafe impl Send for Ui {}
unsafe impl Sync for Ui {}

pub static UI: OnceLock<Ui> = OnceLock::new();

impl Ui {
    pub fn cef_parent(&self) -> cef::CefWindowHandle {
        self.container.0 as cef::CefWindowHandle
    }
}

fn child_style() -> WINDOW_STYLE {
    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0)
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { wnd_proc_inner(hwnd, msg, wparam, lparam) }
}

fn wnd_proc_inner(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
    match msg {
        WM_CREATE => {
            unsafe {
                let hinst = GetModuleHandleW(None).unwrap();
                let back = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    &HSTRING::from("BUTTON"),
                    &HSTRING::from("<"),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_PUSHBUTTON as u32),
                    8, 5, 34, 26,
                    hwnd, HMENU(ID_BACK as *mut std::ffi::c_void), hinst, None,
                ).unwrap();
                let fwd = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    &HSTRING::from("BUTTON"),
                    &HSTRING::from(">"),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_PUSHBUTTON as u32),
                    46, 5, 34, 26,
                    hwnd, HMENU(ID_FWD as *mut std::ffi::c_void), hinst, None,
                ).unwrap();
                let reload = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    &HSTRING::from("BUTTON"),
                    &HSTRING::from("R"),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | BS_PUSHBUTTON as u32),
                    84, 5, 34, 26,
                    hwnd, HMENU(ID_RELOAD as *mut std::ffi::c_void), hinst, None,
                ).unwrap();
                let address = CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    &HSTRING::from("EDIT"),
                    &HSTRING::from(HOMEPAGE),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | ES_AUTOHSCROLL as u32),
                    126, 5, 700, 26,
                    hwnd, HMENU(ID_ADDRESS as *mut std::ffi::c_void), hinst, None,
                ).unwrap();
                let container = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    &HSTRING::from("STATIC"),
                    &HSTRING::from(""),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_CLIPSIBLINGS.0 | WS_CLIPCHILDREN.0),
                    0, TOOLBAR_H, 100, 100,
                    hwnd, HMENU(std::ptr::null_mut()), hinst, None,
                ).unwrap();
                SetTimer(hwnd, ID_TIMER, 10, None);
                let _ = UI.set(Ui {
                    hwnd,
                    container,
                    address,
                    back,
                    forward: fwd,
                    reload,
                });
            }
            LRESULT(0)
        }
        WM_SIZE => {
            let w = (lparam.0 as u32 & 0xFFFF) as i32;
            let h = (lparam.0 as u32 >> 16) as i32;
            unsafe {
                if let Some(ui) = UI.get() {
                    SetWindowPos(ui.address, HWND(std::ptr::null_mut()), 126, 5, w - 126 - 16, 26, SWP_NOZORDER);
                    SetWindowPos(ui.container, HWND(std::ptr::null_mut()), 0, TOOLBAR_H, w, h - TOOLBAR_H, SWP_NOZORDER);
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = (wparam.0 as u32 & 0xFFFF) as usize;
            match id {
                ID_BACK => crate::go_back(),
                ID_FWD => crate::go_forward(),
                ID_RELOAD => crate::reload(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl {
                match wparam.0 as u32 {
                    x if x == 0x4C => {
                        if let Some(ui) = UI.get() {
                            unsafe {
                                SetFocus(ui.address);
                                SendMessageW(ui.address, EM_SETSEL, WPARAM(0), LPARAM(-1));
                            }
                        }
                        return LRESULT(0);
                    }
                    x if x == 0x52 => {
                        crate::reload();
                        return LRESULT(0);
                    }
                    _ => {}
                }
            }
            unsafe {
                if wparam.0 as u32 == VK_RETURN.0 as u32 {
                    if let Some(ui) = UI.get() {
                        if GetFocus() == ui.address {
                            let len = GetWindowTextLengthW(ui.address) as usize + 1;
                            let mut buf = vec![0u16; len];
                            GetWindowTextW(ui.address, &mut buf);
                            let text = String::from_utf16_lossy(&buf[..buf.len().saturating_sub(1)]);
                            crate::navigate(&normalize_url(&text));
                            return LRESULT(0);
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_TIMER => {
            if wparam.0 == ID_TIMER {
                unsafe { cef::cef_do_message_loop_work() };
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
    }
}

pub fn build_ui() -> Ui {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap();
        let class = HSTRING::from("PaonWindow");
        let mut wc = WNDCLASSW::default();
        wc.lpfnWndProc = Some(wnd_proc);
        wc.hInstance = HINSTANCE(hinst.0);
        wc.lpszClassName = PCWSTR(class.as_ptr());
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class.as_ptr()),
            &HSTRING::from("Paon"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT, CW_USEDEFAULT, 1100, 760,
            HWND(std::ptr::null_mut()), HMENU(std::ptr::null_mut()), hinst, None,
        )
        .unwrap();
        ShowWindow(hwnd, SW_SHOW);

        // WM_CREATE ran synchronously inside CreateWindowExW and filled UI.
        let ui = UI.get().expect("UI initialized in WM_CREATE");
        Ui {
            hwnd: ui.hwnd,
            container: ui.container,
            address: ui.address,
            back: ui.back,
            forward: ui.forward,
            reload: ui.reload,
        }
    }
}

pub fn run() {
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).as_bool() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

pub fn set_address(text: &str) {
    if let Some(ui) = UI.get() {
        unsafe { SetWindowTextW(ui.address, &HSTRING::from(text)) };
    }
}

pub fn set_title(text: &str) {
    if let Some(ui) = UI.get() {
        let t = if text.is_empty() { "Paon" } else { text };
        unsafe { SetWindowTextW(ui.hwnd, &HSTRING::from(t)) };
    }
}

pub fn set_loading(_loading: bool, can_back: bool, can_fwd: bool) {
    if let Some(ui) = UI.get() {
        unsafe {
            EnableWindow(ui.back, can_back);
            EnableWindow(ui.forward, can_fwd);
        }
    }
}
