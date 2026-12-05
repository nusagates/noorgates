#[cfg(target_os = "windows")]
mod win32_widget {
    use crate::imsakiyah::{
        active_location_name, calculate_schedule_for_active, next_prayer_info_for_active,
        prayer_label,
    };
    use chrono::Local;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
        CreateRoundRectRgn, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint,
        FillRect, InvalidateRect, PAINTSTRUCT, SelectObject, SetBkMode, SetTextColor,
        SetWindowRgn, TRANSPARENT, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
        DT_VCENTER, FW_BOLD, FW_NORMAL, SRCCOPY,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, MSG, PostQuitMessage,
        RegisterClassW, SendMessageW, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW,
        ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, IDC_ARROW,
        LWA_ALPHA, SM_CXSCREEN, SW_SHOW, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN,
        WM_NCCREATE, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP,
    };

    const WIDGET_W: i32 = 340;
    const WIDGET_H: i32 = 138;
    const TIMER_ID: usize = 1;
    const WM_NCLBUTTONDOWN: u32 = 0x00A1;
    const HTCAPTION: usize = 2;

    struct WidgetState {
        #[allow(dead_code)]
        city_idx: Arc<AtomicUsize>,
        is_open: Arc<AtomicBool>,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    pub fn show(city_idx: Arc<AtomicUsize>, is_open: Arc<AtomicBool>) {
        if is_open.swap(true, Ordering::SeqCst) {
            return;
        }

        unsafe {
            let hinstance = GetModuleHandleW(null());
            let class_name = to_wide("RustPrayerFloatingWidget");

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let x = (screen_w - WIDGET_W - 24).max(0);
            let y = 24;

            let state = Box::new(WidgetState {
                city_idx,
                is_open: Arc::clone(&is_open),
            });
            let state_ptr = Box::into_raw(state);

            let title = to_wide("NoorGates Widget");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                y,
                WIDGET_W,
                WIDGET_H,
                null_mut(),
                null_mut(),
                hinstance,
                state_ptr as *const _,
            );

            if hwnd.is_null() {
                drop(Box::from_raw(state_ptr));
                is_open.store(false, Ordering::SeqCst);
                return;
            }

            SetLayeredWindowAttributes(hwnd, 0, 242, LWA_ALPHA);
            let rgn = CreateRoundRectRgn(0, 0, WIDGET_W + 1, WIDGET_H + 1, 18, 18);
            SetWindowRgn(hwnd, rgn, 1);
            ShowWindow(hwnd, SW_SHOW);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            match msg {
                WM_NCCREATE => {
                    let cs = &*(lparam as *const windows_sys::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
                    1
                }
                WM_CREATE => {
                    SetTimer(hwnd, TIMER_ID, 500, None);
                    0
                }
                WM_ERASEBKGND => 1,
                WM_LBUTTONDOWN => {
                    let x = (lparam & 0xFFFF) as i16 as i32;
                    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                    if x >= WIDGET_W - 32 && y <= 30 {
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
                    0
                }
                WM_TIMER => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WidgetState;
                    if !state_ptr.is_null() && !(*state_ptr).is_open.load(Ordering::SeqCst) {
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    InvalidateRect(hwnd, null(), 0);
                    0
                }
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WidgetState;
                    if !state_ptr.is_null() {
                        paint_widget(hdc, &*state_ptr);
                    }
                    EndPaint(hwnd, &ps);
                    0
                }
                WM_DESTROY => {
                    KillTimer(hwnd, TIMER_ID);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WidgetState;
                    if !state_ptr.is_null() {
                        (*state_ptr).is_open.store(false, Ordering::SeqCst);
                        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                        drop(Box::from_raw(state_ptr));
                    }
                    PostQuitMessage(0);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    unsafe fn paint_widget(hdc: *mut core::ffi::c_void, _state: &WidgetState) {
        unsafe {
            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, WIDGET_W, WIDGET_H);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let emerald = rgb(20, 138, 101);
            let bottom_bg = rgb(246, 250, 248);
            let white = rgb(255, 255, 255);
            let mint_text = rgb(212, 245, 232);
            let dark_text = rgb(30, 48, 42);

            let top_rect = RECT {
                left: 0,
                top: 0,
                right: WIDGET_W,
                bottom: 98,
            };
            let top_brush = CreateSolidBrush(emerald);
            FillRect(mem_dc, &top_rect, top_brush);
            DeleteObject(top_brush);

            let bot_rect = RECT {
                left: 0,
                top: 98,
                right: WIDGET_W,
                bottom: WIDGET_H,
            };
            let bot_brush = CreateSolidBrush(bottom_bg);
            FillRect(mem_dc, &bot_rect, bot_brush);
            DeleteObject(bot_brush);

            SetBkMode(mem_dc, TRANSPARENT as i32);
            let face = to_wide("Segoe UI");
            let font_small = CreateFontW(14, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_big = CreateFontW(26, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_cd = CreateFontW(17, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_strip = CreateFontW(13, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());

            let loc_name = active_location_name();
            let now = Local::now();
            let sched = calculate_schedule_for_active(now.date_naive());

            let prev_font = SelectObject(mem_dc, font_small);
            SetTextColor(mem_dc, mint_text);
            let mut city_rect = RECT {
                left: 14,
                top: 8,
                right: WIDGET_W - 36,
                bottom: 26,
            };
            let mut city_w = to_wide(&loc_name);
            DrawTextW(mem_dc, city_w.as_mut_ptr(), -1, &mut city_rect, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

            // Close button 'X'
            SetTextColor(mem_dc, white);
            let mut close_rect = RECT {
                left: WIDGET_W - 30,
                top: 6,
                right: WIDGET_W - 8,
                bottom: 26,
            };
            let mut close_w = to_wide("✕");
            DrawTextW(mem_dc, close_w.as_mut_ptr(), -1, &mut close_rect, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);

            // Next prayer + countdown
            if let Ok((name, target_dt, _)) = next_prayer_info_for_active(now) {
                let disp_name = prayer_label(name);
                let rem = target_dt.signed_duration_since(now).num_seconds().max(0);
                let h = rem / 3600;
                let m = (rem % 3600) / 60;
                let s = rem % 60;

                SelectObject(mem_dc, font_big);
                SetTextColor(mem_dc, white);
                let mut prayer_rect = RECT {
                    left: 14,
                    top: 30,
                    right: WIDGET_W - 14,
                    bottom: 64,
                };
                let mut prayer_w = to_wide(&format!("{disp_name} {}", crate::i18n::format_hm(target_dt.time())));
                DrawTextW(mem_dc, prayer_w.as_mut_ptr(), -1, &mut prayer_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                SelectObject(mem_dc, font_cd);
                SetTextColor(mem_dc, mint_text);
                let mut cd_rect = RECT {
                    left: 14,
                    top: 64,
                    right: WIDGET_W - 14,
                    bottom: 88,
                };
                let mut cd_w = to_wide(&format!("- {h:02} : {m:02} : {s:02}"));
                DrawTextW(mem_dc, cd_w.as_mut_ptr(), -1, &mut cd_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }

            // Bottom quick strip
            SelectObject(mem_dc, font_strip);
            SetTextColor(mem_dc, dark_text);
            let strip = format!(
                "{} {}  |  {} {}  |  {} {}  |  {} {}",
                prayer_label("Subuh"),
                crate::i18n::format_hm(sched.subuh),
                prayer_label("Ashar"),
                crate::i18n::format_hm(sched.ashar),
                prayer_label("Maghrib"),
                crate::i18n::format_hm(sched.maghrib),
                prayer_label("Isya'"),
                crate::i18n::format_hm(sched.isya),
            );
            let mut strip_rect = RECT {
                left: 8,
                top: 98,
                right: WIDGET_W - 8,
                bottom: WIDGET_H,
            };
            let mut strip_w = to_wide(&strip);
            DrawTextW(mem_dc, strip_w.as_mut_ptr(), -1, &mut strip_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

            SelectObject(mem_dc, prev_font);
            DeleteObject(font_small);
            DeleteObject(font_big);
            DeleteObject(font_cd);
            DeleteObject(font_strip);

            BitBlt(hdc, 0, 0, WIDGET_W, WIDGET_H, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
        }
    }
}

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize};

pub fn open(city_idx: Arc<AtomicUsize>, is_open: Arc<AtomicBool>) {
    #[cfg(target_os = "windows")]
    win32_widget::show(city_idx, is_open);

    #[cfg(not(target_os = "windows"))]
    let _ = (city_idx, is_open);
}
