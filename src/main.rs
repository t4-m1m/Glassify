#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{mem::zeroed, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{CreateSolidBrush, DeleteObject, FillRect, HDC, HGDIOBJ},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};

const TIMER_ID: usize = 1;
const TIMER_MS: u32 = 1200;
const GLASS_ALPHA: u8 = 72;
const EXIT_HOTKEY_ID: i32 = 7;
const VK_X: u32 = 0x58;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn taskbar_rect() -> Option<RECT> {
    unsafe {
        let class = wide("Shell_TrayWnd");
        let taskbar = FindWindowW(class.as_ptr(), null());
        if taskbar.is_null() {
            return None;
        }
        let mut rect: RECT = zeroed();
        if GetWindowRect(taskbar, &mut rect) == 0 {
            return None;
        }
        Some(rect)
    }
}

unsafe fn position_overlay(hwnd: HWND) {
    if let Some(r) = taskbar_rect() {
        let width = r.right - r.left;
        let height = r.bottom - r.top;
        if width > 0 && height > 0 {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                r.left,
                r.top,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    } else {
        ShowWindow(hwnd, SW_HIDE);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            SetTimer(hwnd, TIMER_ID, TIMER_MS, None);
            position_overlay(hwnd);
            0
        }
        WM_TIMER if wparam == TIMER_ID => {
            position_overlay(hwnd);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc: HDC = BeginPaint(hwnd, &mut ps);
            let mut rect: RECT = zeroed();
            GetClientRect(hwnd, &mut rect);
            let brush = CreateSolidBrush(0x002A2118);
            FillRect(hdc, &rect, brush);
            DeleteObject(brush as HGDIOBJ);
            EndPaint(hwnd, &ps);
            0
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            position_overlay(hwnd);
            0
        }
        WM_HOTKEY if wparam == EXIT_HOTKEY_ID as usize => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            UnregisterHotKey(hwnd, EXIT_HOTKEY_ID);
            KillTimer(hwnd, TIMER_ID);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide("GlassifyOverlayWindow");
        let title = wide("Glassify");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            cbClsExtra: 0,
            cbWndExtra: 0,
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }

        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }

        // Emergency exit: Ctrl+Alt+Shift+X. The native Windows taskbar is never modified.
        RegisterHotKey(hwnd, EXIT_HOTKEY_ID, MOD_CONTROL | MOD_ALT | MOD_SHIFT, VK_X);
        SetLayeredWindowAttributes(hwnd, 0, GLASS_ALPHA, LWA_ALPHA);
        position_overlay(hwnd);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
