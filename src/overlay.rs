#[cfg(target_os = "windows")]
mod win32 {
    use chrono::Local;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        Arc as GdiArc, BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
        CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse,
        EndPaint, FillRect, InvalidateRect, LineTo, MoveToEx, PAINTSTRUCT, PS_SOLID, Polygon,
        RoundRect, SelectObject, SetBkMode, SetTextColor, TRANSPARENT, DT_CENTER, DT_END_ELLIPSIS,
        DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, FW_BOLD, FW_NORMAL, SRCCOPY,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, SetFocus};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow,
        GetMessageW, GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, MSG,
        PostQuitMessage, RegisterClassW, SetForegroundWindow, SetLayeredWindowAttributes, SetTimer,
        SetWindowLongPtrW, SetWindowPos, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW,
        GWLP_USERDATA, HWND_TOPMOST, IDC_HAND, LWA_ALPHA, SM_CXSCREEN, SM_CYSCREEN,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_SHOW, WM_CHAR, WM_CREATE,
        WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_NCCREATE, WM_PAINT, WM_TIMER,
        WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const VK_BACK: u16 = 0x08;
    const VK_RETURN: u16 = 0x0D;
    const VK_SHIFT: u16 = 0x10;
    const VK_CONTROL: u16 = 0x11;
    const VK_ESCAPE: u16 = 0x1B;
    const VK_SPACE: u16 = 0x20;
    const VK_X: u16 = 0x58;
    const TIMER_ID: usize = 1;
    const FRAME_MS: u32 = 40;

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum OverlayTheme {
        Alarm,
        PomodoroBreak,
        Prayer,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum MathTopic {
        Mixed,
        AddSub,
        Multiply,
        Division,
        PowerRoot,
        Integral,
        Matrix,
        CalculusMixed,
    }

    #[derive(Clone, PartialEq, Eq)]
    enum MathVisual {
        Inline(String),
        Integral {
            lower: String,
            upper: String,
            body: String,
        },
        Matrix2x2 {
            prefix: String,
            det_bars: bool,
            vals: [i32; 4],
        },
        Fraction {
            limit_sub: Option<String>,
            num: String,
            den: String,
        },
        Sigma {
            bottom: String,
            top: String,
            expr: String,
        },
        Logarithm {
            base: String,
            arg: String,
        },
        Combination {
            n: String,
            k: String,
        },
        NthRoot {
            root: String,
            radicand: String,
        },
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum OverlayLock {
        Free,
        TimedSeconds(u32),
        MathQuiz(MathTopic),
    }

    #[derive(Clone, Copy)]
    struct KeyRect {
        rect: RECT,
        kind: KeyKind,
    }

    #[derive(Clone, Copy)]
    enum KeyKind {
        Digit(char),
        Backspace,
        Submit,
        Shuffle,
    }

    struct OverlayState {
        label: String,
        theme: OverlayTheme,
        lock: OverlayLock,
        auto_close_secs: Option<u32>,
        stop: Arc<AtomicBool>,
        started_at: Instant,
        width: i32,
        height: i32,
        math_visual: MathVisual,
        math_answer: i32,
        math_input: String,
        math_error_until: Option<Instant>,
        locked_flash_until: Option<Instant>,
        prev_async_down: [bool; 256],
        keypad_rects: Vec<KeyRect>,
        frame_count: u32,
    }

    static QUIZ_NONCE: AtomicU64 = AtomicU64::new(1);

    fn generate_math_quiz(topic: MathTopic) -> (MathVisual, i32) {
        let nanos = Local::now().timestamp_subsec_nanos() as u64;
        let pid = std::process::id() as u64;
        let nonce = QUIZ_NONCE.fetch_add(1, Ordering::Relaxed);
        let mut seed = nanos ^ (pid.wrapping_mul(2654435761)) ^ (nonce.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut next_u32 = || -> u32 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 32) as u32) & 0x7FFF_FFFF
        };
        let resolved = match topic {
            MathTopic::Mixed => match next_u32() % 3 {
                0 => MathTopic::AddSub,
                1 => MathTopic::Multiply,
                _ => MathTopic::Division,
            },
            MathTopic::CalculusMixed => match next_u32() % 4 {
                0 => MathTopic::Integral,
                1 => MathTopic::Matrix,
                2 => MathTopic::PowerRoot,
                _ => MathTopic::CalculusMixed,
            },
            other => other,
        };
        match resolved {
            MathTopic::AddSub | MathTopic::Mixed => {
                if next_u32() % 2 == 0 {
                    let a = (next_u32() % 38) as i32 + 12;
                    let b = (next_u32() % 38) as i32 + 12;
                    (MathVisual::Inline(format!("{a} + {b} = ?")), a + b)
                } else {
                    let a = (next_u32() % 55) as i32 + 30;
                    let b = (next_u32() % 20) as i32 + 8;
                    (MathVisual::Inline(format!("{a} - {b} = ?")), a - b)
                }
            }
            MathTopic::Multiply => {
                let a = (next_u32() % 11) as i32 + 4;
                let b = (next_u32() % 11) as i32 + 4;
                (MathVisual::Inline(format!("{a} × {b} = ?")), a * b)
            }
            MathTopic::Division => {
                let b = (next_u32() % 11) as i32 + 3;
                let q = (next_u32() % 14) as i32 + 3;
                let a = b * q;
                (MathVisual::Inline(format!("{a} ÷ {b} = ?")), q)
            }
            MathTopic::PowerRoot => match next_u32() % 4 {
                0 => {
                    let a = (next_u32() % 11) as i32 + 3;
                    (MathVisual::Inline(format!("{a}² = ?")), a * a)
                }
                1 => {
                    let r = (next_u32() % 14) as i32 + 4;
                    (MathVisual::Inline(format!("√{} = ?", r * r)), r)
                }
                2 => {
                    let (n, r) = match next_u32() % 3 {
                        0 => (3i32, (next_u32() % 4) as i32 + 2),
                        1 => (4i32, (next_u32() % 3) as i32 + 2),
                        _ => (5i32, 2i32),
                    };
                    (
                        MathVisual::NthRoot {
                            root: n.to_string(),
                            radicand: r.pow(n as u32).to_string(),
                        },
                        r,
                    )
                }
                _ => {
                    let base = match next_u32() % 3 {
                        0 => 2i32,
                        1 => 3i32,
                        _ => 5i32,
                    };
                    let exp = match base {
                        2 => (next_u32() % 5) as i32 + 2,
                        3 => (next_u32() % 3) as i32 + 2,
                        _ => (next_u32() % 2) as i32 + 2,
                    };
                    (
                        MathVisual::Logarithm {
                            base: base.to_string(),
                            arg: base.pow(exp as u32).to_string(),
                        },
                        exp,
                    )
                }
            },
            MathTopic::Integral => match next_u32() % 4 {
                0 => {
                    let c = (next_u32() % 7) as i32 + 2;
                    let b = (next_u32() % 6) as i32 + 2;
                    (
                        MathVisual::Integral {
                            lower: "0".to_string(),
                            upper: b.to_string(),
                            body: format!("{c} dx"),
                        },
                        c * b,
                    )
                }
                1 => {
                    let k = (next_u32() % 4) as i32 + 1;
                    let b = (next_u32() % 5) as i32 + 2;
                    (
                        MathVisual::Integral {
                            lower: "0".to_string(),
                            upper: b.to_string(),
                            body: format!("{}x dx", 2 * k),
                        },
                        k * b * b,
                    )
                }
                2 => {
                    let k = (next_u32() % 3) as i32 + 1;
                    let a = (next_u32() % 2) as i32 + 1;
                    let b = a + (next_u32() % 3) as i32 + 2;
                    (
                        MathVisual::Integral {
                            lower: a.to_string(),
                            upper: b.to_string(),
                            body: format!("{}x dx", 2 * k),
                        },
                        k * (b * b - a * a),
                    )
                }
                _ => {
                    let k = (next_u32() % 3) as i32 + 1;
                    let b = (next_u32() % 3) as i32 + 2;
                    (
                        MathVisual::Integral {
                            lower: "0".to_string(),
                            upper: b.to_string(),
                            body: format!("{}x² dx", 3 * k),
                        },
                        k * b * b * b,
                    )
                }
            },
            MathTopic::Matrix => {
                if next_u32() % 2 == 0 {
                    let mut a = (next_u32() % 6) as i32 + 4;
                    let mut d = (next_u32() % 6) as i32 + 4;
                    let mut b = (next_u32() % 5) as i32 + 1;
                    let mut c = (next_u32() % 5) as i32 + 1;
                    if a * d < b * c {
                        std::mem::swap(&mut a, &mut b);
                        std::mem::swap(&mut d, &mut c);
                    }
                    let det = a * d - b * c;
                    (
                        MathVisual::Matrix2x2 {
                            prefix: "det".to_string(),
                            det_bars: true,
                            vals: [a, b, c, d],
                        },
                        det,
                    )
                } else {
                    let a = (next_u32() % 12) as i32 + 3;
                    let b = (next_u32() % 9) as i32 + 1;
                    let c = (next_u32() % 9) as i32 + 1;
                    let d = (next_u32() % 12) as i32 + 3;
                    (
                        MathVisual::Matrix2x2 {
                            prefix: "tr".to_string(),
                            det_bars: false,
                            vals: [a, b, c, d],
                        },
                        a + d,
                    )
                }
            }
            MathTopic::CalculusMixed => match next_u32() % 5 {
                0 => {
                    let a = (next_u32() % 6) as i32 + 2;
                    (
                        MathVisual::Fraction {
                            limit_sub: Some(format!("x→{a}")),
                            num: format!("x² - {}", a * a),
                            den: format!("x - {a}"),
                        },
                        2 * a,
                    )
                }
                1 => {
                    let n = (next_u32() % 4) as i32 + 4;
                    let sum = n * (n + 1) / 2;
                    (
                        MathVisual::Sigma {
                            bottom: "i=1".to_string(),
                            top: n.to_string(),
                            expr: "i".to_string(),
                        },
                        sum,
                    )
                }
                2 => {
                    let n = (next_u32() % 3) as i32 + 5;
                    let k = (next_u32() % 2) as i32 + 2;
                    let ans = if k == 2 {
                        n * (n - 1) / 2
                    } else {
                        n * (n - 1) * (n - 2) / 6
                    };
                    (
                        MathVisual::Combination {
                            n: n.to_string(),
                            k: k.to_string(),
                        },
                        ans,
                    )
                }
                3 => {
                    let base = match next_u32() % 3 {
                        0 => 2i32,
                        1 => 3i32,
                        _ => 5i32,
                    };
                    let exp = match base {
                        2 => (next_u32() % 5) as i32 + 2,
                        3 => (next_u32() % 3) as i32 + 2,
                        _ => (next_u32() % 2) as i32 + 2,
                    };
                    (
                        MathVisual::Logarithm {
                            base: base.to_string(),
                            arg: base.pow(exp as u32).to_string(),
                        },
                        exp,
                    )
                }
                _ => {
                    let a = (next_u32() % 4) as i32 + 1;
                    let b = (next_u32() % 6) as i32 + 2;
                    let x0 = (next_u32() % 4) as i32 + 2;
                    (
                        MathVisual::Inline(format!("f(x) = {a}x² + {b}x,  f'({x0}) = ?")),
                        2 * a * x0 + b,
                    )
                }
            },
        }
    }

    fn math_card_top(height: i32) -> i32 {
        let cy = (height / 2 - 135).max(165);
        (cy + 236).min(height - 260)
    }

    fn build_keypad_rects(cx: i32, height: i32) -> Vec<KeyRect> {
        let mut out = Vec::with_capacity(13);
        let btn_w = 50;
        let btn_h = 34;
        let gap = 8;
        let cols = 6;
        let total_w = cols * btn_w + (cols - 1) * gap;
        let start_x = cx - total_w / 2;
        let card_top = math_card_top(height);
        // "Ganti Soal" button right next to the answer box (cx + 60 .. cx + 170)
        out.push(KeyRect {
            rect: RECT {
                left: cx + 60,
                top: card_top + 100,
                right: start_x + total_w,
                bottom: card_top + 134,
            },
            kind: KeyKind::Shuffle,
        });
        let row1_y = card_top + 142;
        let row2_y = row1_y + btn_h + gap;
        let items = [
            ('1', KeyKind::Digit('1')),
            ('2', KeyKind::Digit('2')),
            ('3', KeyKind::Digit('3')),
            ('4', KeyKind::Digit('4')),
            ('5', KeyKind::Digit('5')),
            ('B', KeyKind::Backspace),
            ('6', KeyKind::Digit('6')),
            ('7', KeyKind::Digit('7')),
            ('8', KeyKind::Digit('8')),
            ('9', KeyKind::Digit('9')),
            ('0', KeyKind::Digit('0')),
            ('S', KeyKind::Submit),
        ];
        for (idx, (_, kind)) in items.iter().enumerate() {
            let row = (idx as i32) / cols;
            let col = (idx as i32) % cols;
            let x = start_x + col * (btn_w + gap);
            let y = if row == 0 { row1_y } else { row2_y };
            out.push(KeyRect {
                rect: RECT {
                    left: x,
                    top: y,
                    right: x + btn_w,
                    bottom: y + btn_h,
                },
                kind: *kind,
            });
        }
        out
    }

    unsafe fn dismiss_overlay(hwnd: HWND, state: &OverlayState) {
        state.stop.store(true, Ordering::SeqCst);
        unsafe {
            DestroyWindow(hwnd);
        }
    }

    fn shuffle_math_question(state: &mut OverlayState) {
        let topic = match state.lock {
            OverlayLock::MathQuiz(t) => t,
            _ => return,
        };
        let prev_vis = state.math_visual.clone();
        let prev_ans = state.math_answer;
        for _ in 0..10 {
            let (vis, ans) = generate_math_quiz(topic);
            if vis != prev_vis || ans != prev_ans {
                state.math_visual = vis;
                state.math_answer = ans;
                break;
            }
        }
        state.math_input.clear();
        state.math_error_until = None;
    }

    fn try_submit_math(state: &mut OverlayState) -> bool {
        if let Ok(ans) = state.math_input.trim().parse::<i32>()
            && ans == state.math_answer
        {
            return true;
        }
        state.math_input.clear();
        state.math_error_until = Some(Instant::now() + std::time::Duration::from_millis(1000));
        false
    }

    unsafe fn emergency_combo_pressed(vk: u16) -> bool {
        if vk != VK_X {
            return false;
        }
        unsafe {
            let ctrl = (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
            let shift = (GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0;
            ctrl && shift
        }
    }

    unsafe fn handle_key_action(hwnd: HWND, state: &mut OverlayState, vk: u16) {
        unsafe {
            if emergency_combo_pressed(vk) {
                dismiss_overlay(hwnd, state);
                return;
            }
            match state.lock {
                OverlayLock::Free => {
                    if vk == VK_ESCAPE || vk == VK_RETURN || vk == VK_SPACE {
                        dismiss_overlay(hwnd, state);
                    }
                }
                OverlayLock::TimedSeconds(total) => {
                    if vk == VK_ESCAPE || vk == VK_RETURN || vk == VK_SPACE {
                        let elapsed = state.started_at.elapsed().as_secs() as u32;
                        if elapsed >= total {
                            dismiss_overlay(hwnd, state);
                        } else {
                            state.locked_flash_until =
                                Some(Instant::now() + std::time::Duration::from_millis(450));
                        }
                    }
                }
                OverlayLock::MathQuiz(_) => {
                    if (0x30..=0x39).contains(&vk) {
                        if state.math_input.len() < 6 {
                            let ch = char::from_u32((vk as u32) - 0x30 + ('0' as u32)).unwrap_or('0');
                            state.math_input.push(ch);
                        }
                    } else if (0x60..=0x69).contains(&vk) {
                        if state.math_input.len() < 6 {
                            let ch = char::from_u32((vk as u32) - 0x60 + ('0' as u32)).unwrap_or('0');
                            state.math_input.push(ch);
                        }
                    } else if vk == VK_BACK {
                        state.math_input.pop();
                    } else if vk == VK_RETURN {
                        if try_submit_math(state) {
                            dismiss_overlay(hwnd, state);
                        }
                    }
                }
            }
        }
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

    pub fn show_alarm_overlay(
        label: &str,
        theme: OverlayTheme,
        lock: OverlayLock,
        auto_close_secs: Option<u32>,
        stop: Arc<AtomicBool>,
    ) {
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
            let topic = match lock {
                OverlayLock::MathQuiz(t) => t,
                _ => MathTopic::Mixed,
            };
            let (math_visual, math_answer) = generate_math_quiz(topic);
            let mut prev_async_down = [false; 256];
            for (vk, slot) in prev_async_down.iter_mut().enumerate() {
                *slot = (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0;
            }

            let state = Box::new(OverlayState {
                label: label.to_string(),
                theme,
                lock,
                auto_close_secs,
                stop,
                started_at: Instant::now(),
                width,
                height,
                math_visual,
                math_answer,
                math_input: String::new(),
                math_error_until: None,
                locked_flash_until: None,
                prev_async_down,
                keypad_rects: build_keypad_rects(width / 2, height),
                frame_count: 0,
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
                SWP_SHOWWINDOW,
            );
            SetForegroundWindow(hwnd);
            SetFocus(hwnd);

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
                        let state = &mut *state_ptr;
                        if state.stop.load(Ordering::SeqCst) {
                            DestroyWindow(hwnd);
                            return 0;
                        }
                        if let Some(limit) = state.auto_close_secs
                            && state.started_at.elapsed().as_secs() >= limit as u64
                        {
                            dismiss_overlay(hwnd, state);
                            return 0;
                        }
                        let is_fg = GetForegroundWindow() == hwnd;
                        let watch_keys: &[u16] = &[
                            VK_ESCAPE, VK_RETURN, VK_SPACE, VK_BACK, VK_X,
                            0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39,
                            0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
                        ];
                        for &vk in watch_keys {
                            let down = (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0;
                            let was_down = state.prev_async_down[vk as usize];
                            state.prev_async_down[vk as usize] = down;
                            if !is_fg && down && !was_down {
                                handle_key_action(hwnd, state, vk);
                                if state.stop.load(Ordering::SeqCst) {
                                    return 0;
                                }
                            }
                        }
                        state.frame_count = state.frame_count.wrapping_add(1);
                        if state.frame_count % 50 == 0 {
                            SetWindowPos(
                                hwnd,
                                HWND_TOPMOST,
                                0,
                                0,
                                0,
                                0,
                                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                            );
                        }
                        InvalidateRect(hwnd, null(), 0);
                    }
                    0
                }
                WM_LBUTTONDOWN => {
                    SetForegroundWindow(hwnd);
                    SetFocus(hwnd);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
                    if !state_ptr.is_null() {
                        let state = &mut *state_ptr;
                        match state.lock {
                            OverlayLock::Free => {
                                dismiss_overlay(hwnd, state);
                            }
                            OverlayLock::TimedSeconds(total) => {
                                let elapsed = state.started_at.elapsed().as_secs() as u32;
                                if elapsed >= total {
                                    dismiss_overlay(hwnd, state);
                                } else {
                                    state.locked_flash_until = Some(
                                        Instant::now() + std::time::Duration::from_millis(450),
                                    );
                                }
                            }
                            OverlayLock::MathQuiz(_) => {
                                let px = (lparam & 0xFFFF) as i16 as i32;
                                let py = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                                let mut hit = None;
                                for kr in &state.keypad_rects {
                                    if px >= kr.rect.left
                                        && px <= kr.rect.right
                                        && py >= kr.rect.top
                                        && py <= kr.rect.bottom
                                    {
                                        hit = Some(kr.kind);
                                        break;
                                    }
                                }
                                match hit {
                                    Some(KeyKind::Digit(ch)) => {
                                        if state.math_input.len() < 6 {
                                            state.math_input.push(ch);
                                        }
                                    }
                                    Some(KeyKind::Backspace) => {
                                        state.math_input.pop();
                                    }
                                    Some(KeyKind::Submit) => {
                                        if try_submit_math(state) {
                                            dismiss_overlay(hwnd, state);
                                        }
                                    }
                                    Some(KeyKind::Shuffle) => {
                                        shuffle_math_question(state);
                                    }
                                    None => {
                                        state.locked_flash_until = Some(
                                            Instant::now() + std::time::Duration::from_millis(450),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    0
                }
                WM_KEYDOWN => {
                    let key = wparam as u16;
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
                    if !state_ptr.is_null() {
                        let state = &mut *state_ptr;
                        state.prev_async_down[(key as usize).min(255)] = true;
                        handle_key_action(hwnd, state, key);
                        return 0;
                    }
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
                WM_CHAR => 0,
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
            let cy = if matches!(state.lock, OverlayLock::MathQuiz(_)) {
                (h / 2 - 135).max(165)
            } else {
                h / 2 - 40
            };
            let mascot_y = cy - 30;

            // Expanding pastel halo rings tightly around the mascot (never overlapping text)
            for i in 0..3 {
                let phase = (t * 0.85 + i as f32 * 0.33).fract();
                let ring_r = (94.0 + phase * 54.0).round() as i32;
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
                Ellipse(mem_dc, cx - ring_r, mascot_y - ring_r, cx + ring_r, mascot_y + ring_r);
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
            let my = mascot_y + bounce_y;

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
                top: cy + 132,
                right: w - 40,
                bottom: cy + 184,
            };
            let now_str = Local::now().format("%H:%M:%S").to_string();
            let mut title_text = to_wide(&format!(
                "{}  {now_str}",
                match state.theme {
                    OverlayTheme::Alarm => crate::i18n::tr("ov.alarm"),
                    OverlayTheme::PomodoroBreak => crate::i18n::tr("ov.break"),
                    OverlayTheme::Prayer => crate::i18n::tr("ov.prayer"),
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
                top: cy + 186,
                right: w - 80,
                bottom: cy + 228,
            };
            let mut label_text = to_wide(&state.label);
            DrawTextW(
                mem_dc,
                label_text.as_mut_ptr(),
                -1,
                &mut label_rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );

            let now_inst = Instant::now();
            let flash_locked = state
                .locked_flash_until
                .map(|until| now_inst < until)
                .unwrap_or(false);

            match state.lock {
                OverlayLock::Free => {
                    let pill_w = 500;
                    let pill_h = 46;
                    let pill_x = cx - pill_w / 2;
                    let pill_y = cy + 246;
                    let pill_brush = CreateSolidBrush(rgb(255, 118, 168));
                    let pill_pen = CreatePen(PS_SOLID as i32, 2, rgb(255, 214, 102));
                    let old_pb = SelectObject(mem_dc, pill_brush);
                    let old_pp = SelectObject(mem_dc, pill_pen);
                    RoundRect(mem_dc, pill_x, pill_y, pill_x + pill_w, pill_y + pill_h, pill_h, pill_h);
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
                    let mut hint_text =
                        to_wide(crate::i18n::tr("ov.free_hint"));
                    DrawTextW(
                        mem_dc,
                        hint_text.as_mut_ptr(),
                        -1,
                        &mut hint_rect,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                }
                OverlayLock::TimedSeconds(total) => {
                    let elapsed = state.started_at.elapsed().as_secs() as u32;
                    let rem = total.saturating_sub(elapsed);
                    let pill_w = 540;
                    let pill_h = 46;
                    let pill_x = cx - pill_w / 2;
                    let pill_y = cy + 246;
                    let fill_col = if rem == 0 {
                        rgb(94, 214, 152)
                    } else if flash_locked {
                        rgb(248, 113, 113)
                    } else {
                        rgb(251, 191, 36)
                    };
                    let pill_brush = CreateSolidBrush(fill_col);
                    let pill_pen = CreatePen(PS_SOLID as i32, 2, rgb(255, 255, 255));
                    let old_pb = SelectObject(mem_dc, pill_brush);
                    let old_pp = SelectObject(mem_dc, pill_pen);
                    RoundRect(mem_dc, pill_x, pill_y, pill_x + pill_w, pill_y + pill_h, pill_h, pill_h);
                    SelectObject(mem_dc, old_pp);
                    SelectObject(mem_dc, old_pb);
                    DeleteObject(pill_pen);
                    DeleteObject(pill_brush);

                    SelectObject(mem_dc, hint_font);
                    SetTextColor(mem_dc, rgb(22, 22, 34));
                    let mut hint_rect = RECT {
                        left: pill_x,
                        top: pill_y,
                        right: pill_x + pill_w,
                        bottom: pill_y + pill_h,
                    };
                    let msg = if rem == 0 {
                        crate::i18n::tr("ov.unlocked_hint").to_string()
                    } else {
                        crate::i18n::tr("ov.locked_fmt").replace("{n}", &rem.to_string())
                    };
                    let mut hint_text = to_wide(&msg);
                    DrawTextW(
                        mem_dc,
                        hint_text.as_mut_ptr(),
                        -1,
                        &mut hint_rect,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                }
                OverlayLock::MathQuiz(_) => {
                    let is_err = state
                        .math_error_until
                        .map(|until| now_inst < until)
                        .unwrap_or(false);
                    let card_w = 540;
                    let card_h = 92;
                    let card_x = cx - card_w / 2;
                    let card_y = math_card_top(h);
                    let card_brush = CreateSolidBrush(rgb(36, 30, 56));
                    let border_col = if is_err || flash_locked {
                        rgb(248, 113, 113)
                    } else {
                        rgb(255, 214, 102)
                    };
                    let card_pen = CreatePen(PS_SOLID as i32, 2, border_col);
                    let old_cb = SelectObject(mem_dc, card_brush);
                    let old_cp = SelectObject(mem_dc, card_pen);
                    RoundRect(mem_dc, card_x, card_y, card_x + card_w, card_y + card_h, 18, 18);
                    SelectObject(mem_dc, old_cp);
                    SelectObject(mem_dc, old_cb);
                    DeleteObject(card_pen);
                    DeleteObject(card_brush);

                    // Draw formatted equation inside the card
                    let eq_mid_y = card_y + card_h / 2;
                    if is_err {
                        SelectObject(mem_dc, msg_font);
                        SetTextColor(mem_dc, rgb(252, 165, 165));
                        let mut r = RECT {
                            left: card_x + 12,
                            top: card_y,
                            right: card_x + card_w - 12,
                            bottom: card_y + card_h,
                        };
                        let mut wt = to_wide(crate::i18n::tr("ov.wrong_math"));
                        DrawTextW(mem_dc, wt.as_mut_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    } else {
                        match &state.math_visual {
                            MathVisual::Inline(eq) => {
                                SelectObject(mem_dc, msg_font);
                                SetTextColor(mem_dc, rgb(255, 238, 150));
                                let mut r = RECT {
                                    left: card_x + 12,
                                    top: card_y,
                                    right: card_x + card_w - 12,
                                    bottom: card_y + card_h,
                                };
                                let mut wt = to_wide(eq);
                                DrawTextW(mem_dc, wt.as_mut_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                            }
                            MathVisual::Integral { lower, upper, body } => {
                                let ui_face = to_wide("Segoe UI");
                                let int_font = CreateFontW(-48, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let bound_font = CreateFontW(-15, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let body_font = CreateFontW(-24, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());

                                let int_x = cx - 108;
                                SelectObject(mem_dc, int_font);
                                SetTextColor(mem_dc, rgb(125, 211, 252));
                                let mut ir = RECT { left: int_x, top: card_y + 8, right: int_x + 42, bottom: card_y + card_h - 8 };
                                let mut iw = to_wide("∫");
                                DrawTextW(mem_dc, iw.as_mut_ptr(), -1, &mut ir, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, bound_font);
                                SetTextColor(mem_dc, rgb(253, 224, 71));
                                let mut ur = RECT { left: int_x + 30, top: card_y + 10, right: int_x + 70, bottom: card_y + 34 };
                                let mut uw = to_wide(upper);
                                DrawTextW(mem_dc, uw.as_mut_ptr(), -1, &mut ur, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                let mut lr = RECT { left: int_x + 26, top: card_y + card_h - 34, right: int_x + 66, bottom: card_y + card_h - 10 };
                                let mut lw = to_wide(lower);
                                DrawTextW(mem_dc, lw.as_mut_ptr(), -1, &mut lr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, body_font);
                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let mut br = RECT { left: int_x + 56, top: card_y, right: card_x + card_w - 16, bottom: card_y + card_h };
                                let mut bw = to_wide(&format!("{body}  =  ?"));
                                DrawTextW(mem_dc, bw.as_mut_ptr(), -1, &mut br, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                DeleteObject(int_font);
                                DeleteObject(bound_font);
                                DeleteObject(body_font);
                            }
                            MathVisual::Matrix2x2 { prefix, det_bars, vals } => {
                                let ui_face = to_wide("Segoe UI");
                                let mat_font = CreateFontW(-24, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());

                                SelectObject(mem_dc, mat_font);
                                SetTextColor(mem_dc, rgb(125, 211, 252));
                                let mut pr = RECT { left: cx - 150, top: card_y, right: cx - 64, bottom: card_y + card_h };
                                let mut pw = to_wide(prefix);
                                DrawTextW(mem_dc, pw.as_mut_ptr(), -1, &mut pr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                let mx0 = cx - 50;
                                let mx1 = cx + 52;
                                let my0 = card_y + 16;
                                let my1 = card_y + card_h - 16;
                                let bpen = CreatePen(PS_SOLID as i32, 2, rgb(255, 214, 102));
                                let obp = SelectObject(mem_dc, bpen);
                                MoveToEx(mem_dc, mx0, my0, null_mut());
                                LineTo(mem_dc, mx0, my1);
                                MoveToEx(mem_dc, mx1, my0, null_mut());
                                LineTo(mem_dc, mx1, my1);
                                if !det_bars {
                                    MoveToEx(mem_dc, mx0, my0, null_mut());
                                    LineTo(mem_dc, mx0 + 8, my0);
                                    MoveToEx(mem_dc, mx0, my1, null_mut());
                                    LineTo(mem_dc, mx0 + 8, my1);
                                    MoveToEx(mem_dc, mx1, my0, null_mut());
                                    LineTo(mem_dc, mx1 - 8, my0);
                                    MoveToEx(mem_dc, mx1, my1, null_mut());
                                    LineTo(mem_dc, mx1 - 8, my1);
                                }
                                SelectObject(mem_dc, obp);
                                DeleteObject(bpen);

                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let cell_rects = [
                                    RECT { left: mx0 + 6, top: my0 + 2, right: cx, bottom: eq_mid_y },
                                    RECT { left: cx, top: my0 + 2, right: mx1 - 6, bottom: eq_mid_y },
                                    RECT { left: mx0 + 6, top: eq_mid_y, right: cx, bottom: my1 - 2 },
                                    RECT { left: cx, top: eq_mid_y, right: mx1 - 6, bottom: my1 - 2 },
                                ];
                                for (idx, mut cr) in cell_rects.into_iter().enumerate() {
                                    let mut cw = to_wide(&vals[idx].to_string());
                                    DrawTextW(mem_dc, cw.as_mut_ptr(), -1, &mut cr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                                }

                                SetTextColor(mem_dc, rgb(255, 232, 130));
                                let mut eqr = RECT { left: mx1 + 14, top: card_y, right: mx1 + 90, bottom: card_y + card_h };
                                let mut eqw = to_wide("=  ?");
                                DrawTextW(mem_dc, eqw.as_mut_ptr(), -1, &mut eqr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                                DeleteObject(mat_font);
                            }
                            MathVisual::Fraction { limit_sub, num, den } => {
                                let ui_face = to_wide("Segoe UI");
                                let frac_font = CreateFontW(-22, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let sub_font = CreateFontW(-14, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                SelectObject(mem_dc, frac_font);
                                if let Some(sub) = limit_sub {
                                    SetTextColor(mem_dc, rgb(125, 211, 252));
                                    let mut pr = RECT { left: cx - 120, top: card_y + 14, right: cx - 44, bottom: eq_mid_y + 4 };
                                    let mut pw = to_wide("lim");
                                    DrawTextW(mem_dc, pw.as_mut_ptr(), -1, &mut pr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                    SelectObject(mem_dc, sub_font);
                                    SetTextColor(mem_dc, rgb(253, 224, 71));
                                    let mut sr = RECT { left: cx - 120, top: eq_mid_y + 2, right: cx - 44, bottom: card_y + card_h - 12 };
                                    let mut sw_t = to_wide(sub);
                                    DrawTextW(mem_dc, sw_t.as_mut_ptr(), -1, &mut sr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                                    SelectObject(mem_dc, frac_font);
                                }

                                let fx0 = cx - 32;
                                let fx1 = cx + 76;
                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let mut nr = RECT { left: fx0, top: card_y + 10, right: fx1, bottom: eq_mid_y - 2 };
                                let mut nw = to_wide(num);
                                DrawTextW(mem_dc, nw.as_mut_ptr(), -1, &mut nr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                let fpen = CreatePen(PS_SOLID as i32, 2, rgb(255, 214, 102));
                                let ofp = SelectObject(mem_dc, fpen);
                                MoveToEx(mem_dc, fx0 + 4, eq_mid_y, null_mut());
                                LineTo(mem_dc, fx1 - 4, eq_mid_y);
                                SelectObject(mem_dc, ofp);
                                DeleteObject(fpen);

                                let mut dr = RECT { left: fx0, top: eq_mid_y + 2, right: fx1, bottom: card_y + card_h - 10 };
                                let mut dw_t = to_wide(den);
                                DrawTextW(mem_dc, dw_t.as_mut_ptr(), -1, &mut dr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SetTextColor(mem_dc, rgb(255, 232, 130));
                                let mut eqr = RECT { left: fx1 + 12, top: card_y, right: fx1 + 88, bottom: card_y + card_h };
                                let mut eqw = to_wide("=  ?");
                                DrawTextW(mem_dc, eqw.as_mut_ptr(), -1, &mut eqr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                                DeleteObject(frac_font);
                                DeleteObject(sub_font);
                            }
                            MathVisual::Sigma { bottom, top, expr } => {
                                let ui_face = to_wide("Segoe UI");
                                let sig_font = CreateFontW(-38, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let bound_font = CreateFontW(-14, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let body_font = CreateFontW(-24, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());

                                let sx0 = cx - 90;
                                let sx1 = cx - 26;
                                SelectObject(mem_dc, bound_font);
                                SetTextColor(mem_dc, rgb(253, 224, 71));
                                let mut tr = RECT { left: sx0, top: card_y + 6, right: sx1, bottom: card_y + 26 };
                                let mut tw = to_wide(top);
                                DrawTextW(mem_dc, tw.as_mut_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, sig_font);
                                SetTextColor(mem_dc, rgb(125, 211, 252));
                                let mut sr = RECT { left: sx0, top: card_y + 22, right: sx1, bottom: card_y + 70 };
                                let mut sw_t = to_wide("∑");
                                DrawTextW(mem_dc, sw_t.as_mut_ptr(), -1, &mut sr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, bound_font);
                                SetTextColor(mem_dc, rgb(253, 224, 71));
                                let mut br = RECT { left: sx0, top: card_y + 66, right: sx1, bottom: card_y + 88 };
                                let mut bw = to_wide(bottom);
                                DrawTextW(mem_dc, bw.as_mut_ptr(), -1, &mut br, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, body_font);
                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let mut er = RECT { left: sx1 + 8, top: card_y, right: card_x + card_w - 16, bottom: card_y + card_h };
                                let mut ew = to_wide(&format!("{expr}  =  ?"));
                                DrawTextW(mem_dc, ew.as_mut_ptr(), -1, &mut er, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                DeleteObject(sig_font);
                                DeleteObject(bound_font);
                                DeleteObject(body_font);
                            }
                            MathVisual::Logarithm { base, arg } => {
                                let ui_face = to_wide("Segoe UI");
                                let log_font = CreateFontW(-26, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let sub_font = CreateFontW(-15, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());

                                SelectObject(mem_dc, log_font);
                                SetTextColor(mem_dc, rgb(125, 211, 252));
                                let mut lr = RECT { left: cx - 120, top: card_y, right: cx - 48, bottom: card_y + card_h };
                                let mut lw = to_wide("log");
                                DrawTextW(mem_dc, lw.as_mut_ptr(), -1, &mut lr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, sub_font);
                                SetTextColor(mem_dc, rgb(253, 224, 71));
                                let mut sr = RECT { left: cx - 46, top: eq_mid_y, right: cx - 22, bottom: eq_mid_y + 26 };
                                let mut sw_t = to_wide(base);
                                DrawTextW(mem_dc, sw_t.as_mut_ptr(), -1, &mut sr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, log_font);
                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let mut ar = RECT { left: cx - 24, top: card_y, right: card_x + card_w - 16, bottom: card_y + card_h };
                                let mut aw_t = to_wide(&format!("({arg})  =  ?"));
                                DrawTextW(mem_dc, aw_t.as_mut_ptr(), -1, &mut ar, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                DeleteObject(log_font);
                                DeleteObject(sub_font);
                            }
                            MathVisual::Combination { n, k } => {
                                let ui_face = to_wide("Segoe UI");
                                let comb_font = CreateFontW(-24, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let paren_font = CreateFontW(-56, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());

                                SelectObject(mem_dc, paren_font);
                                SetTextColor(mem_dc, rgb(255, 214, 102));
                                let mut lpr = RECT { left: cx - 68, top: card_y + 4, right: cx - 34, bottom: card_y + card_h - 4 };
                                let mut lpw = to_wide("(");
                                DrawTextW(mem_dc, lpw.as_mut_ptr(), -1, &mut lpr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                                let mut rpr = RECT { left: cx + 4, top: card_y + 4, right: cx + 38, bottom: card_y + card_h - 4 };
                                let mut rpw = to_wide(")");
                                DrawTextW(mem_dc, rpw.as_mut_ptr(), -1, &mut rpr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SelectObject(mem_dc, comb_font);
                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let mut nr = RECT { left: cx - 36, top: card_y + 12, right: cx + 6, bottom: eq_mid_y };
                                let mut nw = to_wide(n);
                                DrawTextW(mem_dc, nw.as_mut_ptr(), -1, &mut nr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                                let mut kr = RECT { left: cx - 36, top: eq_mid_y, right: cx + 6, bottom: card_y + card_h - 12 };
                                let mut kw = to_wide(k);
                                DrawTextW(mem_dc, kw.as_mut_ptr(), -1, &mut kr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SetTextColor(mem_dc, rgb(255, 232, 130));
                                let mut eqr = RECT { left: cx + 40, top: card_y, right: cx + 120, bottom: card_y + card_h };
                                let mut eqw = to_wide("=  ?");
                                DrawTextW(mem_dc, eqw.as_mut_ptr(), -1, &mut eqr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                DeleteObject(comb_font);
                                DeleteObject(paren_font);
                            }
                            MathVisual::NthRoot { root, radicand } => {
                                let ui_face = to_wide("Segoe UI");
                                let rad_font = CreateFontW(-26, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());
                                let root_font = CreateFontW(-15, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, ui_face.as_ptr());

                                let rx0 = cx - 70;
                                let rx_bar_start = cx - 36;
                                let rx_bar_end = cx + 44;
                                let top_y = card_y + 22;
                                let bot_y = card_y + card_h - 22;

                                SelectObject(mem_dc, root_font);
                                SetTextColor(mem_dc, rgb(253, 224, 71));
                                let mut rir = RECT { left: rx0 - 16, top: top_y - 2, right: rx0 + 16, bottom: top_y + 20 };
                                let mut riw = to_wide(root);
                                DrawTextW(mem_dc, riw.as_mut_ptr(), -1, &mut rir, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                let rpen = CreatePen(PS_SOLID as i32, 2, rgb(125, 211, 252));
                                let orp = SelectObject(mem_dc, rpen);
                                MoveToEx(mem_dc, rx0 + 8, eq_mid_y + 2, null_mut());
                                LineTo(mem_dc, rx0 + 18, eq_mid_y + 2);
                                LineTo(mem_dc, rx0 + 26, bot_y);
                                LineTo(mem_dc, rx_bar_start, top_y);
                                LineTo(mem_dc, rx_bar_end, top_y);
                                SelectObject(mem_dc, orp);
                                DeleteObject(rpen);

                                SelectObject(mem_dc, rad_font);
                                SetTextColor(mem_dc, rgb(255, 245, 190));
                                let mut rr = RECT { left: rx_bar_start + 4, top: top_y + 4, right: rx_bar_end - 2, bottom: bot_y + 4 };
                                let mut rw_t = to_wide(radicand);
                                DrawTextW(mem_dc, rw_t.as_mut_ptr(), -1, &mut rr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                SetTextColor(mem_dc, rgb(255, 232, 130));
                                let mut eqr = RECT { left: rx_bar_end + 14, top: card_y, right: rx_bar_end + 90, bottom: card_y + card_h };
                                let mut eqw = to_wide("=  ?");
                                DrawTextW(mem_dc, eqw.as_mut_ptr(), -1, &mut eqr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                                DeleteObject(rad_font);
                                DeleteObject(root_font);
                            }
                        }
                    }

                    // Answer input pill on the left; "Ganti Soal" button sits on the right (cx+60..cx+170)
                    let ans_w = 220;
                    let ans_h = 34;
                    let ans_x = cx - 170;
                    let ans_y = card_y + card_h + 8;
                    let ans_b = CreateSolidBrush(rgb(24, 20, 38));
                    let ans_p = CreatePen(PS_SOLID as i32, 1, rgb(140, 130, 175));
                    let oab = SelectObject(mem_dc, ans_b);
                    let oap = SelectObject(mem_dc, ans_p);
                    RoundRect(mem_dc, ans_x, ans_y, ans_x + ans_w, ans_y + ans_h, 12, 12);
                    SelectObject(mem_dc, oap);
                    SelectObject(mem_dc, oab);
                    DeleteObject(ans_p);
                    DeleteObject(ans_b);

                    SelectObject(mem_dc, hint_font);
                    SetTextColor(mem_dc, rgb(255, 232, 130));
                    let typed = if state.math_input.is_empty() {
                        crate::i18n::tr("ov.type_num")
                    } else {
                        state.math_input.as_str()
                    };
                    let mut ar = RECT { left: ans_x + 8, top: ans_y, right: ans_x + ans_w - 8, bottom: ans_y + ans_h };
                    let mut aw = to_wide(&format!("{} {typed}", crate::i18n::tr("ov.answer_prefix")));
                    DrawTextW(mem_dc, aw.as_mut_ptr(), -1, &mut ar, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                    SelectObject(mem_dc, hint_font);
                    for kr in &state.keypad_rects {
                        let (bg_c, fg_c, txt) = match kr.kind {
                            KeyKind::Digit(d) => (rgb(55, 48, 84), rgb(248, 250, 255), d.to_string()),
                            KeyKind::Backspace => (rgb(120, 58, 78), rgb(255, 235, 240), crate::i18n::tr("ov.del_key").to_string()),
                            KeyKind::Submit => (rgb(34, 168, 114), rgb(255, 255, 255), crate::i18n::tr("ov.ok_key").to_string()),
                            KeyKind::Shuffle => (rgb(52, 92, 146), rgb(235, 245, 255), crate::i18n::tr("ov.shuffle").to_string()),
                        };
                        let kb = CreateSolidBrush(bg_c);
                        let kp = CreatePen(PS_SOLID as i32, 1, rgb(130, 120, 165));
                        let okb = SelectObject(mem_dc, kb);
                        let okp = SelectObject(mem_dc, kp);
                        RoundRect(mem_dc, kr.rect.left, kr.rect.top, kr.rect.right, kr.rect.bottom, 10, 10);
                        SelectObject(mem_dc, okp);
                        SelectObject(mem_dc, okb);
                        DeleteObject(kp);
                        DeleteObject(kb);

                        SetTextColor(mem_dc, fg_c);
                        let mut r = kr.rect;
                        let mut wt = to_wide(&txt);
                        DrawTextW(
                            mem_dc,
                            wt.as_mut_ptr(),
                            -1,
                            &mut r,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );
                    }
                }
            }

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MathQuizTopic {
    Mixed,
    AddSub,
    Multiply,
    Division,
    PowerRoot,
    Integral,
    Matrix,
    CalculusMixed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverlayLockMode {
    Free,
    TimedSeconds(u32),
    MathQuiz(MathQuizTopic),
}

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub fn show(
    label: &str,
    theme: OverlayTheme,
    lock_mode: OverlayLockMode,
    auto_close_secs: Option<u32>,
    stop: Arc<AtomicBool>,
) {
    #[cfg(target_os = "windows")]
    {
        let wt = match theme {
            OverlayTheme::Alarm => win32::OverlayTheme::Alarm,
            OverlayTheme::PomodoroBreak => win32::OverlayTheme::PomodoroBreak,
            OverlayTheme::Prayer => win32::OverlayTheme::Prayer,
        };
        let wl = match lock_mode {
            OverlayLockMode::Free => win32::OverlayLock::Free,
            OverlayLockMode::TimedSeconds(s) => win32::OverlayLock::TimedSeconds(s),
            OverlayLockMode::MathQuiz(topic) => {
                let t = match topic {
                    MathQuizTopic::Mixed => win32::MathTopic::Mixed,
                    MathQuizTopic::AddSub => win32::MathTopic::AddSub,
                    MathQuizTopic::Multiply => win32::MathTopic::Multiply,
                    MathQuizTopic::Division => win32::MathTopic::Division,
                    MathQuizTopic::PowerRoot => win32::MathTopic::PowerRoot,
                    MathQuizTopic::Integral => win32::MathTopic::Integral,
                    MathQuizTopic::Matrix => win32::MathTopic::Matrix,
                    MathQuizTopic::CalculusMixed => win32::MathTopic::CalculusMixed,
                };
                win32::OverlayLock::MathQuiz(t)
            }
        };
        win32::show_alarm_overlay(label, wt, wl, auto_close_secs, stop);
    }

    #[cfg(not(target_os = "windows"))]
    let _ = (label, theme, lock_mode, auto_close_secs, stop);
}
