#[cfg(target_os = "windows")]
mod win32 {
    use chrono::Local;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        Arc as GdiArc, BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse,
        EndPaint, FillRect, InvalidateRect, LineTo, MoveToEx, PAINTSTRUCT, PS_SOLID, Polygon,
        RoundRect, SelectObject, SetBkMode, SetTextColor, TRANSPARENT, DT_CENTER, DT_END_ELLIPSIS,
        DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FW_BOLD, FW_NORMAL, SRCCOPY,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, MSG, PostQuitMessage,
        RegisterClassW, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST,
        IDC_HAND, LWA_ALPHA, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_SHOWWINDOW, SW_SHOW, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN,
        WM_LBUTTONDOWN, WM_NCCREATE, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const VK_RETURN: u16 = 0x0D;
    const VK_ESCAPE: u16 = 0x1B;
    const VK_SPACE: u16 = 0x20;
    const TIMER_ID: usize = 1;
    const FRAME_MS: u32 = 16;

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum OverlayTheme {
        Alarm,
        PomodoroBreak,
        Prayer,
    }

    struct OverlayState {
        label: String,
        theme: OverlayTheme,
        stop: Arc<AtomicBool>,
        started_at: Instant,
        width: i32,
        height: i32,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
        let clamped = t.clamp(0.0, 1.0);
        (a as f32 + (b as f32 - a as f32) * clamped).round() as u8
    }

    pub fn show_alarm_overlay(label: &str, theme: OverlayTheme, stop: Arc<AtomicBool>) {
        unsafe {
            let hinstance = GetModuleHandleW(null());
            let class_name = to_wide("RustAlarmCuteFullscreenOverlay");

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

            let width = GetSystemMetrics(SM_CXSCREEN).max(640);
            let height = GetSystemMetrics(SM_CYSCREEN).max(480);

            let state = Box::new(OverlayState {
                label: label.to_string(),
                theme,
                stop,
                started_at: Instant::now(),
                width,
                height,
            });
            let state_ptr = Box::into_raw(state);

            let title = to_wide("Alarm!");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                width,
                height,
                null_mut(),
                null_mut(),
                hinstance,
                state_ptr as *const _,
            );

            if hwnd.is_null() {
                drop(Box::from_raw(state_ptr));
                return;
            }

            SetLayeredWindowAttributes(hwnd, 0, 238, LWA_ALPHA);
            ShowWindow(hwnd, SW_SHOW);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                width,
                height,
                SWP_SHOWWINDOW | SWP_NOACTIVATE,
            );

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
                    SetTimer(hwnd, TIMER_ID, FRAME_MS, None);
                    0
                }
                WM_ERASEBKGND => 1,
                WM_TIMER => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
                    if !state_ptr.is_null() {
                        let state = &*state_ptr;
                        if state.stop.load(Ordering::SeqCst) {
                            DestroyWindow(hwnd);
                            return 0;
                        }
                        SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                        );
                        InvalidateRect(hwnd, null(), 0);
                    }
                    0
                }
                WM_LBUTTONDOWN => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
                    if !state_ptr.is_null() {
                        (*state_ptr).stop.store(true, Ordering::SeqCst);
                    }
                    DestroyWindow(hwnd);
                    0
                }
                WM_KEYDOWN => {
                    let key = wparam as u16;
                    if key == VK_ESCAPE || key == VK_RETURN || key == VK_SPACE {
                        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
                        if !state_ptr.is_null() {
                            (*state_ptr).stop.store(true, Ordering::SeqCst);
                        }
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
                    if !state_ptr.is_null() {
                        paint_fullscreen_cute(hdc, &*state_ptr);
                    }
                    EndPaint(hwnd, &ps);
                    0
                }
                WM_DESTROY => {
                    KillTimer(hwnd, TIMER_ID);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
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

    unsafe fn draw_filled_circle(
        dc: *mut core::ffi::c_void,
        cx: i32,
        cy: i32,
        r: i32,
        fill: COLORREF,
        stroke: COLORREF,
        stroke_width: i32,
    ) {
        unsafe {
            let brush = CreateSolidBrush(fill);
            let pen = CreatePen(PS_SOLID as i32, stroke_width, stroke);
            let old_brush = SelectObject(dc, brush);
            let old_pen = SelectObject(dc, pen);
            Ellipse(dc, cx - r, cy - r, cx + r, cy + r);
            SelectObject(dc, old_pen);
            SelectObject(dc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    unsafe fn draw_star(
        dc: *mut core::ffi::c_void,
        cx: i32,
        cy: i32,
        outer_r: i32,
        inner_r: i32,
        angle: f32,
        color: COLORREF,
    ) {
        unsafe {
            let mut pts = [POINT { x: 0, y: 0 }; 10];
            for (i, pt) in pts.iter_mut().enumerate() {
                let r = if i % 2 == 0 { outer_r } else { inner_r } as f32;
                let a = angle + (i as f32) * std::f32::consts::PI / 5.0;
                pt.x = cx + (a.cos() * r).round() as i32;
                pt.y = cy + (a.sin() * r).round() as i32;
            }
            let brush = CreateSolidBrush(color);
            let pen = CreatePen(PS_SOLID as i32, 1, color);
            let old_brush = SelectObject(dc, brush);
            let old_pen = SelectObject(dc, pen);
            Polygon(dc, pts.as_ptr(), 10);
            SelectObject(dc, old_pen);
            SelectObject(dc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    unsafe fn paint_fullscreen_cute(hdc: *mut core::ffi::c_void, state: &OverlayState) {
        unsafe {
            let w = state.width;
            let h = state.height;
            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let t = state.started_at.elapsed().as_secs_f32();
            let fade_in = (t / 0.35).clamp(0.0, 1.0);
            let pulse = (t * 5.0).sin() * 0.5 + 0.5;

            // Background palette by theme
            let bg_color = match state.theme {
                OverlayTheme::Alarm => rgb(
                    lerp_u8(24, 38, pulse * 0.6),
                    lerp_u8(20, 26, pulse * 0.6),
                    lerp_u8(48, 68, pulse * 0.6),
                ),
                OverlayTheme::PomodoroBreak => rgb(
                    lerp_u8(16, 24, pulse * 0.6),
                    lerp_u8(46, 66, pulse * 0.6),
                    lerp_u8(52, 72, pulse * 0.6),
                ),
                OverlayTheme::Prayer => rgb(
                    lerp_u8(12, 18, pulse * 0.6),
                    lerp_u8(56, 78, pulse * 0.6),
                    lerp_u8(42, 58, pulse * 0.6),
                ),
            };
            let full_rect = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            };
            let bg_brush = CreateSolidBrush(bg_color);
            FillRect(mem_dc, &full_rect, bg_brush);
            DeleteObject(bg_brush);

            let cx = w / 2;
            let cy = h / 2 - 40;

            // Expanding pastel halo rings behind the mascot
            for i in 0..3 {
                let phase = (t * 0.85 + i as f32 * 0.33).fract();
                let ring_r = (110.0 + phase * 220.0).round() as i32;
                let ring_color = match i {
                    0 => rgb(255, 118, 168),
                    1 => rgb(255, 209, 102),
                    _ => rgb(118, 224, 255),
                };
                let pen = CreatePen(PS_SOLID as i32, 3, ring_color);
                let null_brush = windows_sys::Win32::Graphics::Gdi::GetStockObject(
                    windows_sys::Win32::Graphics::Gdi::NULL_BRUSH as i32,
                );
                let old_pen = SelectObject(mem_dc, pen);
                let old_brush = SelectObject(mem_dc, null_brush);
                Ellipse(mem_dc, cx - ring_r, cy - ring_r, cx + ring_r, cy + ring_r);
                SelectObject(mem_dc, old_brush);
                SelectObject(mem_dc, old_pen);
                DeleteObject(pen);
            }

            // Floating twinkling stars around the screen
            let star_colors = [
                rgb(255, 222, 115),
                rgb(255, 145, 190),
                rgb(138, 235, 255),
                rgb(185, 255, 175),
            ];
            for i in 0..16 {
                let fi = i as f32;
                let base_x = ((i * 197 + 120) % (w - 160).max(1)) + 80;
                let float_y = (((i * 131 + 90) as f32 - t * (35.0 + (i % 4) as f32 * 12.0))
                    .rem_euclid((h - 100).max(1) as f32)
                    + 50.0)
                    .round() as i32;
                let sway_x = base_x + ((t * 1.8 + fi).sin() * 18.0).round() as i32;
                let twinkle = ((t * 4.0 + fi * 1.3).sin() * 0.5 + 0.5) * 0.6 + 0.4;
                let outer_r = (14.0 * twinkle * fade_in).round() as i32;
                let inner_r = (outer_r / 2).max(2);
                draw_star(
                    mem_dc,
                    sway_x,
                    float_y,
                    outer_r.max(4),
                    inner_r,
                    t * 1.2 + fi,
                    star_colors[(i as usize) % star_colors.len()],
                );
            }

            // Cute bouncing kawaii alarm clock mascot
            let bounce_y = ((t * 7.5).sin().abs() * -24.0 * fade_in).round() as i32;
            let wiggle_x = ((t * 22.0).sin() * 5.0).round() as i32;
            let mx = cx + wiggle_x;
            let my = cy + bounce_y;

            // Little feet
            let foot_color = rgb(255, 140, 105);
            draw_filled_circle(mem_dc, mx - 46, my + 84, 16, foot_color, rgb(60, 35, 55), 3);
            draw_filled_circle(mem_dc, mx + 46, my + 84, 16, foot_color, rgb(60, 35, 55), 3);

            // Jiggly top bells (ears)
            let ear_jiggle = ((t * 28.0).sin() * 6.0).round() as i32;
            let bell_color = rgb(255, 118, 168);
            draw_filled_circle(
                mem_dc,
                mx - 62,
                my - 68 + ear_jiggle,
                26,
                bell_color,
                rgb(60, 35, 55),
                4,
            );
            draw_filled_circle(
                mem_dc,
                mx + 62,
                my - 68 - ear_jiggle,
                26,
                bell_color,
                rgb(60, 35, 55),
                4,
            );

            // Top handle arc
            let handle_pen = CreatePen(PS_SOLID as i32, 6, rgb(255, 209, 102));
            let old_hpen = SelectObject(mem_dc, handle_pen);
            GdiArc(
                mem_dc,
                mx - 36,
                my - 112,
                mx + 36,
                my - 60,
                mx + 36,
                my - 86,
                mx - 36,
                my - 86,
            );
            SelectObject(mem_dc, old_hpen);
            DeleteObject(handle_pen);

            // Clock outer body (warm pastel yellow)
            draw_filled_circle(
                mem_dc,
                mx,
                my,
                92,
                rgb(255, 214, 102),
                rgb(60, 35, 55),
                5,
            );
            // Clock inner face (soft cream)
            draw_filled_circle(
                mem_dc,
                mx,
                my + 2,
                72,
                rgb(255, 248, 232),
                rgb(245, 180, 90),
                2,
            );

            // Cute rosy cheeks
            let cheek_color = rgb(255, 150, 175);
            draw_filled_circle(mem_dc, mx - 38, my + 18, 11, cheek_color, cheek_color, 1);
            draw_filled_circle(mem_dc, mx + 38, my + 18, 11, cheek_color, cheek_color, 1);

            // Cute big eyes + white sparkles
            let eye_color = rgb(48, 36, 58);
            draw_filled_circle(mem_dc, mx - 24, my - 4, 10, eye_color, eye_color, 1);
            draw_filled_circle(mem_dc, mx + 24, my - 4, 10, eye_color, eye_color, 1);
            draw_filled_circle(mem_dc, mx - 27, my - 8, 3, rgb(255, 255, 255), rgb(255, 255, 255), 1);
            draw_filled_circle(mem_dc, mx + 21, my - 8, 3, rgb(255, 255, 255), rgb(255, 255, 255), 1);

            // Singing / happy mouth (opens & closes with beat!)
            let mouth_open = ((t * 10.0).sin() * 0.5 + 0.5) > 0.45;
            if mouth_open {
                draw_filled_circle(
                    mem_dc,
                    mx,
                    my + 24,
                    11,
                    rgb(255, 107, 138),
                    eye_color,
                    2,
                );
            } else {
                let smile_pen = CreatePen(PS_SOLID as i32, 3, eye_color);
                let old_spen = SelectObject(mem_dc, smile_pen);
                GdiArc(
                    mem_dc,
                    mx - 12,
                    my + 12,
                    mx + 12,
                    my + 30,
                    mx - 12,
                    my + 21,
                    mx + 12,
                    my + 21,
                );
                SelectObject(mem_dc, old_spen);
                DeleteObject(smile_pen);
            }

            // Clock hands waving on top-right of face
            let hand_pen = CreatePen(PS_SOLID as i32, 3, rgb(255, 120, 150));
            let old_cpen = SelectObject(mem_dc, hand_pen);
            let hand_angle = t * 6.0;
            MoveToEx(mem_dc, mx, my - 36, null_mut());
            LineTo(
                mem_dc,
                mx + (hand_angle.cos() * 22.0).round() as i32,
                my - 36 + (hand_angle.sin() * 22.0).round() as i32,
            );
            SelectObject(mem_dc, old_cpen);
            DeleteObject(hand_pen);

            // Typography below mascot
            SetBkMode(mem_dc, TRANSPARENT as i32);
            let font_face = to_wide("Segoe UI");

            let title_font = CreateFontW(
                48,
                0,
                0,
                0,
                FW_BOLD as i32,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                font_face.as_ptr(),
            );
            let msg_font = CreateFontW(
                30,
                0,
                0,
                0,
                FW_BOLD as i32,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                font_face.as_ptr(),
            );
            let hint_font = CreateFontW(
                18,
                0,
                0,
                0,
                FW_NORMAL as i32,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                font_face.as_ptr(),
            );

            let prev_font = SelectObject(mem_dc, title_font);
            let title_color = rgb(
                lerp_u8(255, 255, pulse),
                lerp_u8(130, 215, pulse),
                lerp_u8(175, 110, pulse),
            );
            SetTextColor(mem_dc, title_color);
            let mut title_rect = RECT {
                left: 40,
                top: cy + 118,
                right: w - 40,
                bottom: cy + 174,
            };
            let now_str = Local::now().format("%H:%M:%S").to_string();
            let mut title_text = to_wide(&format!(
                "{}  {now_str}",
                match state.theme {
                    OverlayTheme::Alarm => "DING DONG!",
                    OverlayTheme::PomodoroBreak => "WAKTUNYA ISTIRAHAT!",
                    OverlayTheme::Prayer => "WAKTUNYA SHOLAT!",
                }
            ));
            DrawTextW(
                mem_dc,
                title_text.as_mut_ptr(),
                -1,
                &mut title_rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );

            SelectObject(mem_dc, msg_font);
            SetTextColor(mem_dc, rgb(248, 250, 255));
            let mut label_rect = RECT {
                left: 80,
                top: cy + 180,
                right: w - 80,
                bottom: cy + 226,
            };
            let mut label_text = to_wide(&state.label);
            DrawTextW(
                mem_dc,
                label_text.as_mut_ptr(),
                -1,
                &mut label_rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );

            // Cute pill button at bottom
            let pill_w = 480;
            let pill_h = 46;
            let pill_x = cx - pill_w / 2;
            let pill_y = cy + 246;
            let pill_brush = CreateSolidBrush(rgb(255, 118, 168));
            let pill_pen = CreatePen(PS_SOLID as i32, 2, rgb(255, 214, 102));
            let old_pb = SelectObject(mem_dc, pill_brush);
            let old_pp = SelectObject(mem_dc, pill_pen);
            RoundRect(
                mem_dc,
                pill_x,
                pill_y,
                pill_x + pill_w,
                pill_y + pill_h,
                pill_h,
                pill_h,
            );
            SelectObject(mem_dc, old_pp);
            SelectObject(mem_dc, old_pb);
            DeleteObject(pill_pen);
            DeleteObject(pill_brush);

            SelectObject(mem_dc, hint_font);
            SetTextColor(mem_dc, rgb(28, 22, 42));
            let mut hint_rect = RECT {
                left: pill_x,
                top: pill_y,
                right: pill_x + pill_w,
                bottom: pill_y + pill_h,
            };
            let mut hint_text = to_wide("Klik di mana saja atau tekan ENTER / ESC untuk mematikan");
            DrawTextW(
                mem_dc,
                hint_text.as_mut_ptr(),
                -1,
                &mut hint_rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );

            SelectObject(mem_dc, prev_font);
            DeleteObject(title_font);
            DeleteObject(msg_font);
            DeleteObject(hint_font);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OverlayTheme {
    Alarm,
    PomodoroBreak,
    Prayer,
}

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub fn show(label: &str, theme: OverlayTheme, stop: Arc<AtomicBool>) {
    #[cfg(target_os = "windows")]
    {
        let wt = match theme {
            OverlayTheme::Alarm => win32::OverlayTheme::Alarm,
            OverlayTheme::PomodoroBreak => win32::OverlayTheme::PomodoroBreak,
            OverlayTheme::Prayer => win32::OverlayTheme::Prayer,
        };
        win32::show_alarm_overlay(label, wt, stop);
    }

    #[cfg(not(target_os = "windows"))]
    let _ = (label, theme, stop);
}
