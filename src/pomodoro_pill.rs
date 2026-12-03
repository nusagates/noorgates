use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU8};

pub struct PomodoroShared {
    pub active: AtomicBool,
    pub visible: AtomicBool,
    pub paused: AtomicBool,
    pub stop_requested: AtomicBool,
    pub resume_requested: AtomicBool,
    pub target_epoch: AtomicI64,
    pub remaining_secs: AtomicI64,
    pub phase: AtomicU8, // 0 = Focus, 1 = ShortBreak, 2 = LongBreak
}

impl PomodoroShared {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            active: AtomicBool::new(false),
            visible: AtomicBool::new(true),
            paused: AtomicBool::new(false),
            stop_requested: AtomicBool::new(false),
            resume_requested: AtomicBool::new(false),
            target_epoch: AtomicI64::new(0),
            remaining_secs: AtomicI64::new(0),
            phase: AtomicU8::new(0),
        })
    }
}

#[cfg(target_os = "windows")]
mod win32_pill {
    use super::PomodoroShared;
    use chrono::Local;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
        CreateRoundRectRgn, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse,
        EndPaint, FillRect, InvalidateRect, PAINTSTRUCT, PS_SOLID, RoundRect, SelectObject,
        SetBkMode, SetTextColor, SetWindowRgn, DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
        FW_BOLD, SRCCOPY, TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos,
        GetMessageW, GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, MSG,
        PostQuitMessage, RegisterClassW, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW,
        SetWindowPos, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA,
        HWND_TOPMOST, IDC_HAND, LWA_ALPHA, SM_CXSCREEN, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE,
        SW_SHOWNOACTIVATE, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_NCCREATE,
        WM_PAINT, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP,
    };

    const EXPANDED_W: i32 = 204;
    const EXPANDED_H: i32 = 34;
    const PEEK_W: i32 = 92;
    const PEEK_H: i32 = 6;
    const TIMER_ID: usize = 1;

    struct PillState {
        shared: Arc<PomodoroShared>,
        auto_hide: bool,
        hovered: bool,
        currently_shown: bool,
        last_expanded: bool,
        screen_w: i32,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    pub fn spawn(shared: Arc<PomodoroShared>) {
        std::thread::spawn(move || unsafe {
            let hinstance = GetModuleHandleW(null());
            let class_name = to_wide("NoorGatesPomodoroPill");

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_HAND),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let screen_w = GetSystemMetrics(SM_CXSCREEN).max(640);
            let x = (screen_w - PEEK_W) / 2;
            let state = Box::new(PillState {
                shared,
                auto_hide: true,
                hovered: false,
                currently_shown: false,
                last_expanded: false,
                screen_w,
            });
            let state_ptr = Box::into_raw(state);

            let title = to_wide("NoorGates Pomodoro");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                0,
                PEEK_W,
                PEEK_H,
                null_mut(),
                null_mut(),
                hinstance,
                state_ptr as *const _,
            );

            if hwnd.is_null() {
                drop(Box::from_raw(state_ptr));
                return;
            }

            SetLayeredWindowAttributes(hwnd, 0, 240, LWA_ALPHA);
            let rgn = CreateRoundRectRgn(0, 0, PEEK_W + 1, PEEK_H + 1, 6, 6);
            SetWindowRgn(hwnd, rgn, 1);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }

    fn is_expanded(state: &PillState) -> bool {
        !state.auto_hide || state.hovered
    }

    unsafe fn apply_geometry(hwnd: HWND, state: &mut PillState) {
        unsafe {
            let expanded = is_expanded(state);
            state.last_expanded = expanded;
            let (w, h, y, r) = if expanded {
                (EXPANDED_W, EXPANDED_H, 6, 18)
            } else {
                (PEEK_W, PEEK_H, 0, 6)
            };
            let x = (state.screen_w - w) / 2;
            let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, r, r);
            SetWindowRgn(hwnd, rgn, 1);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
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
                    SetTimer(hwnd, TIMER_ID, 80, None);
                    0
                }
                WM_ERASEBKGND => 1,
                WM_LBUTTONDOWN => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PillState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        let x = (lparam & 0xFFFF) as i16 as i32;
                        if is_expanded(s) {
                            if x >= EXPANDED_W - 28 {
                                // Hide pill ('✕')
                                s.shared.visible.store(false, Ordering::SeqCst);
                                s.currently_shown = false;
                                ShowWindow(hwnd, SW_HIDE);
                            } else if x >= EXPANDED_W - 58 {
                                // Stop Pomodoro ('■')
                                s.shared.stop_requested.store(true, Ordering::SeqCst);
                                s.shared.active.store(false, Ordering::SeqCst);
                                s.currently_shown = false;
                                ShowWindow(hwnd, SW_HIDE);
                            } else if x >= EXPANDED_W - 92 {
                                // Play / Pause toggle ('▶' / '⏸')
                                let was_paused = s.shared.paused.load(Ordering::SeqCst);
                                if was_paused {
                                    let rem = s.shared.remaining_secs.load(Ordering::SeqCst).max(1);
                                    let new_target = Local::now().timestamp() + rem;
                                    s.shared.target_epoch.store(new_target, Ordering::SeqCst);
                                    s.shared.paused.store(false, Ordering::SeqCst);
                                    s.shared.resume_requested.store(true, Ordering::SeqCst);
                                } else {
                                    let now = Local::now().timestamp();
                                    let rem = (s.shared.target_epoch.load(Ordering::SeqCst) - now).max(0);
                                    s.shared.remaining_secs.store(rem, Ordering::SeqCst);
                                    s.shared.paused.store(true, Ordering::SeqCst);
                                }
                                InvalidateRect(hwnd, null(), 0);
                            } else {
                                // Click on timer area: toggle Pin vs Auto-Hide
                                s.auto_hide = !s.auto_hide;
                                apply_geometry(hwnd, s);
                                InvalidateRect(hwnd, null(), 0);
                            }
                        } else {
                            s.auto_hide = false;
                            apply_geometry(hwnd, s);
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    0
                }
                WM_RBUTTONUP => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PillState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        s.shared.visible.store(false, Ordering::SeqCst);
                        s.currently_shown = false;
                        ShowWindow(hwnd, SW_HIDE);
                    }
                    0
                }
                WM_TIMER => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PillState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        let should_show = s.shared.active.load(Ordering::SeqCst)
                            && s.shared.visible.load(Ordering::SeqCst);

                        if should_show && !s.currently_shown {
                            s.currently_shown = true;
                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                            apply_geometry(hwnd, s);
                        } else if !should_show && s.currently_shown {
                            s.currently_shown = false;
                            ShowWindow(hwnd, SW_HIDE);
                        }

                        if s.currently_shown {
                            let mut pt: POINT = std::mem::zeroed();
                            if GetCursorPos(&mut pt) != 0 {
                                let center_x = s.screen_w / 2;
                                let hit_w = if is_expanded(s) { EXPANDED_W / 2 + 16 } else { PEEK_W / 2 + 24 };
                                let hit_h = if is_expanded(s) { 48 } else { 22 };
                                let now_hovered = pt.y >= 0
                                    && pt.y <= hit_h
                                    && pt.x >= center_x - hit_w
                                    && pt.x <= center_x + hit_w;
                                if now_hovered != s.hovered {
                                    s.hovered = now_hovered;
                                    if is_expanded(s) != s.last_expanded {
                                        apply_geometry(hwnd, s);
                                    }
                                }
                            }
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    0
                }
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PillState;
                    if !state_ptr.is_null() {
                        paint_pill(hdc, &*state_ptr);
                    }
                    EndPaint(hwnd, &ps);
                    0
                }
                WM_DESTROY => {
                    KillTimer(hwnd, TIMER_ID);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PillState;
                    if !state_ptr.is_null() {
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

    unsafe fn paint_pill(hdc: *mut core::ffi::c_void, state: &PillState) {
        unsafe {
            let expanded = is_expanded(state);
            let (w, h) = if expanded {
                (EXPANDED_W, EXPANDED_H)
            } else {
                (PEEK_W, PEEK_H)
            };
            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let phase = state.shared.phase.load(Ordering::SeqCst);
            let paused = state.shared.paused.load(Ordering::SeqCst);
            let rem = if paused {
                state.shared.remaining_secs.load(Ordering::SeqCst).max(0)
            } else {
                let target_epoch = state.shared.target_epoch.load(Ordering::SeqCst);
                let now_epoch = Local::now().timestamp();
                (target_epoch - now_epoch).max(0)
            };
            let mins = rem / 60;
            let secs = rem % 60;

            let accent = if paused {
                rgb(148, 163, 184)
            } else {
                match phase {
                    0 => rgb(245, 158, 11),
                    1 => rgb(20, 184, 130),
                    _ => rgb(96, 165, 250),
                }
            };

            if !expanded {
                let full_rect = RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                let peek_brush = CreateSolidBrush(accent);
                FillRect(mem_dc, &full_rect, peek_brush);
                DeleteObject(peek_brush);
            } else {
                let bg_color = rgb(22, 27, 34);
                let full_rect = RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                let bg_brush = CreateSolidBrush(bg_color);
                FillRect(mem_dc, &full_rect, bg_brush);

                let border_pen = CreatePen(PS_SOLID as i32, 2, accent);
                let ob = SelectObject(mem_dc, bg_brush);
                let op = SelectObject(mem_dc, border_pen);
                RoundRect(mem_dc, 2, 2, w - 2, h - 2, 16, 16);
                SelectObject(mem_dc, op);
                SelectObject(mem_dc, ob);
                DeleteObject(border_pen);
                DeleteObject(bg_brush);

                // Status dot
                let dot_brush = CreateSolidBrush(accent);
                let dot_pen = CreatePen(PS_SOLID as i32, 1, accent);
                let ob2 = SelectObject(mem_dc, dot_brush);
                let op2 = SelectObject(mem_dc, dot_pen);
                let cy = h / 2;
                Ellipse(mem_dc, 14, cy - 5, 24, cy + 5);
                SelectObject(mem_dc, op2);
                SelectObject(mem_dc, ob2);
                DeleteObject(dot_pen);
                DeleteObject(dot_brush);

                SetBkMode(mem_dc, TRANSPARENT as i32);
                let face = to_wide("Segoe UI");
                let font_time = CreateFontW(17, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
                let font_btn = CreateFontW(14, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
                let prev_f = SelectObject(mem_dc, font_time);

                // Timer text (MM:SS)
                SetTextColor(mem_dc, rgb(248, 250, 252));
                let pin_dot = if state.auto_hide { "" } else { "•" };
                let mut tr = RECT {
                    left: 30,
                    top: 0,
                    right: w - 94,
                    bottom: h,
                };
                let mut w_txt = to_wide(&format!("{mins:02}:{secs:02}{pin_dot}"));
                DrawTextW(mem_dc, w_txt.as_mut_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                SelectObject(mem_dc, font_btn);

                // Play/Pause button (x = w - 92 .. w - 60)
                SetTextColor(mem_dc, if paused { rgb(74, 222, 128) } else { rgb(250, 204, 21) });
                let mut pp_rect = RECT {
                    left: w - 92,
                    top: 0,
                    right: w - 60,
                    bottom: h,
                };
                let mut w_pp = to_wide(if paused { "▶" } else { "⏸" });
                DrawTextW(mem_dc, w_pp.as_mut_ptr(), -1, &mut pp_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

                // Stop button (x = w - 58 .. w - 30)
                SetTextColor(mem_dc, rgb(248, 113, 113));
                let mut stop_rect = RECT {
                    left: w - 58,
                    top: 0,
                    right: w - 30,
                    bottom: h,
                };
                let mut w_stop = to_wide("■");
                DrawTextW(mem_dc, w_stop.as_mut_ptr(), -1, &mut stop_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

                // Hide button (x = w - 28 .. w - 6)
                SetTextColor(mem_dc, rgb(148, 163, 184));
                let mut cr = RECT {
                    left: w - 28,
                    top: 0,
                    right: w - 6,
                    bottom: h,
                };
                let mut w_close = to_wide("✕");
                DrawTextW(mem_dc, w_close.as_mut_ptr(), -1, &mut cr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

                SelectObject(mem_dc, prev_f);
                DeleteObject(font_time);
                DeleteObject(font_btn);
            }

            let _ = DestroyWindow;

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
        }
    }
}

pub fn spawn(shared: Arc<PomodoroShared>) {
    #[cfg(target_os = "windows")]
    win32_pill::spawn(shared);

    #[cfg(not(target_os = "windows"))]
    let _ = shared;
}
