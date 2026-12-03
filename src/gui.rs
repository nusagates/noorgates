#[cfg(target_os = "windows")]
mod win32_gui {
    use crate::imsakiyah::{CITIES, calculate_schedule, format_indonesian_date, next_prayer_info};
    use crate::pomodoro_pill::PomodoroShared;
    use crate::sound::{SoundPreset, SoundSelection};
    use chrono::{DateTime, Local, NaiveDate};
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::thread;
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
        CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
        LineTo, MoveToEx, PAINTSTRUCT, PS_SOLID, RoundRect, SelectObject, SetBkColor, SetBkMode,
        SetTextColor, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
        DT_VCENTER, FW_BOLD, FW_NORMAL, HBRUSH, SRCCOPY, TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    use windows_sys::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
        DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW,
        GetSystemMetrics, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, KillTimer,
        LoadCursorW, LoadIconW, MessageBoxW, MSG, PostMessageW, PostQuitMessage, RegisterClassW,
        SendMessageW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowTextW,
        ShowWindow, TrackPopupMenu, TranslateMessage, CS_HREDRAW, CS_VREDRAW, ES_AUTOHSCROLL,
        GWLP_USERDATA, IDC_ARROW, IDI_APPLICATION, MB_ICONERROR, MB_OK, MF_SEPARATOR, MF_STRING,
        SM_CXSCREEN, SM_CYSCREEN, SW_HIDE, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP,
        WM_CLOSE, WM_COMMAND, WM_CREATE, WM_CTLCOLORBTN, WM_CTLCOLORDLG, WM_CTLCOLORSTATIC,
        WM_DESTROY, WM_DRAWITEM, WM_ERASEBKGND, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_NCCREATE,
        WM_PAINT, WM_RBUTTONUP, WM_SETFONT, WM_TIMER, WNDCLASSW, WS_BORDER, WS_CAPTION, WS_CHILD,
        WS_CLIPCHILDREN, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
        WS_VSCROLL,
    };

    const WIN_W: i32 = 846;
    const WIN_H: i32 = 576;
    const LEFT_W: i32 = 410;
    const HEADER_H: i32 = 144;
    const DATE_BAR_Y: i32 = 152;
    const TABLE_TOP_Y: i32 = 194;
    const ROW_H: i32 = 39;

    const TIMER_ID: usize = 1;
    const WM_ALARM_DONE: u32 = WM_APP + 1;
    const WM_TRAY_ICON: u32 = WM_APP + 2;
    const TRAY_ICON_ID: u32 = 1;

    const BS_OWNERDRAW: u32 = 0x0000_000B;
    const SS_NOPREFIX: u32 = 0x0000_0080;
    const ODS_SELECTED: u32 = 0x0001;
    const ODS_DISABLED: u32 = 0x0004;

    const ID_TRAY_SHOW: i32 = 201;
    const ID_TRAY_WIDGET: i32 = 202;
    const ID_TRAY_PILL: i32 = 204;
    const ID_TRAY_QURAN: i32 = 205;
    const ID_TRAY_EXIT: i32 = 203;

    const CBS_DROPDOWNLIST: u32 = 0x0003;
    const CB_ADDSTRING: u32 = 0x0143;
    const CB_GETCURSEL: u32 = 0x0147;
    const CB_SETCURSEL: u32 = 0x014E;
    const CBN_SELCHANGE: u32 = 1;

    const LBS_NOTIFY: u32 = 0x0001;
    const LB_ADDSTRING: u32 = 0x0180;
    const LB_RESETCONTENT: u32 = 0x0184;
    const LB_GETCURSEL: u32 = 0x0188;
    const LB_SETCURSEL: u32 = 0x0186;

    const ID_COMBO_CITY: i32 = 101;
    const ID_BTN_WIDGET: i32 = 102;
    const ID_BTN_PREV_DAY: i32 = 103;
    const ID_BTN_NEXT_DAY: i32 = 104;
    const ID_COMBO_SOUND: i32 = 105;
    const ID_BTN_BROWSE: i32 = 106;
    const ID_BTN_TEST_SOUND: i32 = 107;
    const ID_INPUT_TIME: i32 = 108;
    const ID_INPUT_MSG: i32 = 109;
    const ID_BTN_ADD_ALARM: i32 = 110;
    const ID_BTN_DEL_ALARM: i32 = 111;
    const ID_STATUS_LABEL: i32 = 112;
    const ID_LIST_ALARMS: i32 = 113;
    const ID_BTN_CLEAR_ALARMS: i32 = 114;
    const ID_LIST_HEADER: i32 = 115;
    const ID_CUSTOM_FILE_LBL: i32 = 116;
    const ID_RIGHT_CLOCK: i32 = 117;
    const ID_CHIP_10S: i32 = 118;
    const ID_CHIP_1M: i32 = 119;
    const ID_CHIP_5M: i32 = 120;
    const ID_CHIP_15M: i32 = 121;
    const ID_BTN_POMODORO: i32 = 122;
    const ID_BTN_QURAN: i32 = 123;
    const ID_BTN_SETTINGS: i32 = 124;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum PomodoroPhase {
        Focus,
        ShortBreak,
        LongBreak,
    }

    struct PomodoroState {
        active: bool,
        phase: PomodoroPhase,
        completed_focus: u32,
        target: Option<DateTime<Local>>,
        pending_next: bool,
        sound: SoundSelection,
        focus_mins: u32,
        short_mins: u32,
        long_mins: u32,
    }

    #[repr(C)]
    struct DrawItemStruct {
        ctl_type: u32,
        ctl_id: u32,
        item_id: u32,
        item_action: u32,
        item_state: u32,
        hwnd_item: HWND,
        hdc: *mut core::ffi::c_void,
        rc_item: RECT,
        item_data: usize,
    }

    struct CustomAlarm {
        target: DateTime<Local>,
        label: String,
        sound: SoundSelection,
        reminds_left: Option<u32>,
    }

    struct GuiState {
        white_brush: HBRUSH,
        panel_brush: HBRUSH,
        font_normal: *mut core::ffi::c_void,
        font_bold: *mut core::ffi::c_void,
        font_small: *mut core::ffi::c_void,
        combo_city: HWND,
        right_clock_lbl: HWND,
        btn_quran: HWND,
        btn_widget: HWND,
        btn_prev_day: HWND,
        btn_next_day: HWND,
        combo_sound: HWND,
        btn_browse: HWND,
        btn_test_sound: HWND,
        custom_file_lbl: HWND,
        input_time: HWND,
        input_msg: HWND,
        btn_add_alarm: HWND,
        btn_pomodoro: HWND,
        btn_settings: HWND,
        btn_del_alarm: HWND,
        btn_clear_alarms: HWND,
        list_header_lbl: HWND,
        list_alarms: HWND,
        status_lbl: HWND,
        view_date: NaiveDate,
        city_idx: Arc<AtomicUsize>,
        widget_open: Arc<AtomicBool>,
        quran_open: Arc<AtomicBool>,
        enabled_prayers: [bool; 8],
        last_triggered: Option<(NaiveDate, usize)>,
        alarms: Vec<CustomAlarm>,
        pomodoro: PomodoroState,
        pomodoro_shared: Arc<PomodoroShared>,
        last_list_refresh_sec: i64,
        custom_file: Option<PathBuf>,
        preview_stop: Option<Arc<AtomicBool>>,
        ringing: bool,
        overlay_lock: crate::overlay::OverlayLockMode,
        overlay_auto_close_secs: Option<u32>,
        sound_repeats: u32,
        remind_repeats: u32,
        break_overlay_stop: Option<Arc<AtomicBool>>,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    unsafe fn get_text(hwnd: HWND) -> String {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            String::from_utf16_lossy(&buf[..copied.max(0) as usize])
        }
    }

    unsafe fn set_text(hwnd: HWND, text: &str) {
        unsafe {
            let wide = to_wide(text);
            SetWindowTextW(hwnd, wide.as_ptr());
        }
    }

    unsafe fn set_font(hwnd: HWND, font: *mut core::ffi::c_void) {
        unsafe {
            SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
        }
    }

    unsafe fn browse_audio_file(owner: HWND) -> Option<PathBuf> {
        unsafe {
            let mut file_buf = vec![0u16; 512];
            let filter: Vec<u16> = "Audio Files (*.mp3;*.wav;*.wma;*.m4a;*.aac)\0*.mp3;*.wav;*.wma;*.m4a;*.aac\0All Files (*.*)\0*.*\0\0"
                .encode_utf16()
                .collect();
            let title = to_wide("Pilih File Suara Alarm");

            let mut ofn: OPENFILENAMEW = std::mem::zeroed();
            ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            ofn.hwndOwner = owner;
            ofn.lpstrFilter = filter.as_ptr();
            ofn.lpstrFile = file_buf.as_mut_ptr();
            ofn.nMaxFile = file_buf.len() as u32;
            ofn.lpstrTitle = title.as_ptr();
            ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;

            if GetOpenFileNameW(&mut ofn) != 0 {
                let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
                let path_str = String::from_utf16_lossy(&file_buf[..len]);
                Some(PathBuf::from(path_str))
            } else {
                None
            }
        }
    }

    fn stop_preview(state: &mut GuiState) {
        if let Some(flag) = state.preview_stop.take() {
            flag.store(true, Ordering::SeqCst);
        }
    }

    fn current_sound_selection(state: &GuiState) -> Result<SoundSelection, String> {
        let idx = unsafe { SendMessageW(state.combo_sound, CB_GETCURSEL, 0, 0) }.max(0) as usize;
        if idx < SoundPreset::ALL.len() {
            Ok(SoundSelection::Preset(SoundPreset::from_index(idx)))
        } else if let Some(path) = &state.custom_file {
            Ok(SoundSelection::CustomFile(path.clone()))
        } else {
            Err("Silakan klik 'Pilih File...' untuk memilih file MP3/WAV terlebih dahulu.".to_string())
        }
    }

    unsafe fn refresh_alarm_listbox(state: &GuiState, now: DateTime<Local>) {
        unsafe {
            let prev_sel = SendMessageW(state.list_alarms, LB_GETCURSEL, 0, 0);
            SendMessageW(state.list_alarms, LB_RESETCONTENT, 0, 0);

            for alarm in &state.alarms {
                let rem = alarm.target.signed_duration_since(now).num_seconds().max(0);
                let item = format!(
                    "{}  |  {}  (sisa {})",
                    alarm.target.format("%H:%M:%S"),
                    alarm.label,
                    crate::format_remaining(rem)
                );
                let w_item = to_wide(&item);
                SendMessageW(state.list_alarms, LB_ADDSTRING, 0, w_item.as_ptr() as isize);
            }

            if prev_sel >= 0 && (prev_sel as usize) < state.alarms.len() {
                SendMessageW(state.list_alarms, LB_SETCURSEL, prev_sel as usize, 0);
            }

            set_text(
                state.list_header_lbl,
                &format!("Daftar Alarm Aktif ({})", state.alarms.len()),
            );
            let has_items = if state.alarms.is_empty() { 0 } else { 1 };
            EnableWindow(state.btn_del_alarm, has_items);
            EnableWindow(state.btn_clear_alarms, has_items);
        }
    }

    unsafe fn load_app_icon() -> *mut core::ffi::c_void {
        unsafe {
            let hinstance = GetModuleHandleW(null());
            let icon = LoadIconW(hinstance, 1 as *const u16);
            if icon.is_null() {
                LoadIconW(null_mut(), IDI_APPLICATION)
            } else {
                icon
            }
        }
    }

    unsafe fn add_tray_icon(hwnd: HWND) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_ICON_ID;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY_ICON;
            nid.hIcon = load_app_icon();
            let tip = to_wide("NoorGates — Jadwal Shalat & Alarm");
            let copy_len = tip.len().min(nid.szTip.len());
            nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
    }

    unsafe fn remove_tray_icon(hwnd: HWND) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_ICON_ID;
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    unsafe fn show_tray_menu(hwnd: HWND, widget_open: bool, pill_visible: bool) {
        unsafe {
            let menu = CreatePopupMenu();
            let w_show = to_wide("Buka NoorGates");
            let w_widget = to_wide(if widget_open { "Tutup Widget" } else { "Buka Widget" });
            let w_pill = to_wide(if pill_visible { "Sembunyikan Pill Pomodoro" } else { "Tampilkan Pill Pomodoro" });
            let w_exit = to_wide("Keluar Aplikasi");

            AppendMenuW(menu, MF_STRING, ID_TRAY_SHOW as usize, w_show.as_ptr());
            AppendMenuW(menu, MF_STRING, ID_TRAY_WIDGET as usize, w_widget.as_ptr());
            let w_quran = to_wide("Buka Al-Qur'an (Utsmani)");
            AppendMenuW(menu, MF_STRING, ID_TRAY_QURAN as usize, w_quran.as_ptr());
            AppendMenuW(menu, MF_STRING, ID_TRAY_PILL as usize, w_pill.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT as usize, w_exit.as_ptr());

            let mut pt: POINT = std::mem::zeroed();
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                null(),
            );
            DestroyMenu(menu);
        }
    }

    struct AppSettings {
        focus_mins: u32,
        short_mins: u32,
        long_mins: u32,
        overlay_lock: crate::overlay::OverlayLockMode,
        overlay_auto_close_secs: Option<u32>,
        sound_repeats: u32,
        remind_repeats: u32,
    }

    unsafe fn open_settings_dialog(
        owner: HWND,
        cur: &AppSettings,
    ) -> Option<AppSettings> {
        use crate::overlay::{MathQuizTopic, OverlayLockMode};

        struct DlgData {
            ed_focus: HWND,
            ed_short: HWND,
            ed_long: HWND,
            combo_mode: HWND,
            lbl_secs: HWND,
            ed_secs: HWND,
            lbl_math: HWND,
            combo_math: HWND,
            combo_autoclose: HWND,
            lbl_autoclose_secs: HWND,
            ed_autoclose_secs: HWND,
            ed_sound_repeats: HWND,
            ed_remind_repeats: HWND,
            result: Option<AppSettings>,
            done: bool,
            font: *mut core::ffi::c_void,
            font_bold: *mut core::ffi::c_void,
            bg_brush: HBRUSH,
        }

        unsafe extern "system" fn dlg_proc(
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
                    WM_CTLCOLORDLG | WM_CTLCOLORSTATIC => {
                        let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DlgData;
                        if !p.is_null() {
                            let hdc = wparam as *mut core::ffi::c_void;
                            SetTextColor(hdc, rgb(28, 46, 40));
                            SetBkColor(hdc, rgb(248, 250, 249));
                            return (*p).bg_brush as isize;
                        }
                        0
                    }
                    WM_COMMAND => {
                        let id = (wparam & 0xFFFF) as i32;
                        let code = ((wparam >> 16) & 0xFFFF) as u32;
                        let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DlgData;
                        if p.is_null() {
                            return 0;
                        }
                        let d = &mut *p;
                        if id == 16 && code == CBN_SELCHANGE {
                            let sel = SendMessageW(d.combo_mode, CB_GETCURSEL, 0, 0) as i32;
                            let show_secs = if sel == 1 { SW_SHOW } else { SW_HIDE };
                            let show_math = if sel == 2 { SW_SHOW } else { SW_HIDE };
                            ShowWindow(d.lbl_secs, show_secs);
                            ShowWindow(d.ed_secs, show_secs);
                            EnableWindow(d.ed_secs, if sel == 1 { 1 } else { 0 });
                            ShowWindow(d.lbl_math, show_math);
                            ShowWindow(d.combo_math, show_math);
                        } else if id == 22 && code == CBN_SELCHANGE {
                            let sel = SendMessageW(d.combo_autoclose, CB_GETCURSEL, 0, 0) as i32;
                            let show_ac = if sel == 1 { SW_SHOW } else { SW_HIDE };
                            ShowWindow(d.lbl_autoclose_secs, show_ac);
                            ShowWindow(d.ed_autoclose_secs, show_ac);
                            EnableWindow(d.ed_autoclose_secs, if sel == 1 { 1 } else { 0 });
                        } else if id == 1 {
                            let f = get_text(d.ed_focus).trim().parse::<u32>().unwrap_or(0);
                            let s = get_text(d.ed_short).trim().parse::<u32>().unwrap_or(0);
                            let l = get_text(d.ed_long).trim().parse::<u32>().unwrap_or(0);
                            if !((1..=180).contains(&f) && (1..=120).contains(&s) && (1..=120).contains(&l)) {
                                let w_err = to_wide("Masukkan angka menit Pomodoro yang valid (Fokus 1-180, Istirahat 1-120).");
                                let w_t = to_wide("Input Tidak Valid");
                                MessageBoxW(hwnd, w_err.as_ptr(), w_t.as_ptr(), MB_OK | MB_ICONERROR);
                                return 0;
                            }

                            let sel = SendMessageW(d.combo_mode, CB_GETCURSEL, 0, 0) as i32;
                            let lock_mode = match sel {
                                0 => OverlayLockMode::Free,
                                1 => {
                                    let raw = get_text(d.ed_secs);
                                    let trimmed = raw.trim();
                                    let secs = if let Ok(n) = trimmed.parse::<u32>() {
                                        Some(n)
                                    } else if let Ok(dur) = crate::parse_duration(trimmed) {
                                        Some(dur.num_seconds().max(0) as u32)
                                    } else {
                                        None
                                    };
                                    if let Some(sec) = secs
                                        && (1..=3600).contains(&sec)
                                    {
                                        OverlayLockMode::TimedSeconds(sec)
                                    } else {
                                        let w_err = to_wide("Masukkan durasi kunci 1-3600 detik (contoh: 30 atau 1m).");
                                        let w_t = to_wide("Input Tidak Valid");
                                        MessageBoxW(hwnd, w_err.as_ptr(), w_t.as_ptr(), MB_OK | MB_ICONERROR);
                                        return 0;
                                    }
                                }
                                _ => {
                                    let topic = match SendMessageW(d.combo_math, CB_GETCURSEL, 0, 0) as i32 {
                                        1 => MathQuizTopic::AddSub,
                                        2 => MathQuizTopic::Multiply,
                                        3 => MathQuizTopic::Division,
                                        4 => MathQuizTopic::PowerRoot,
                                        5 => MathQuizTopic::Integral,
                                        6 => MathQuizTopic::Matrix,
                                        7 => MathQuizTopic::CalculusMixed,
                                        _ => MathQuizTopic::Mixed,
                                    };
                                    OverlayLockMode::MathQuiz(topic)
                                }
                            };

                            let ac_sel = SendMessageW(d.combo_autoclose, CB_GETCURSEL, 0, 0) as i32;
                            let auto_close_secs = if ac_sel == 1 {
                                let raw = get_text(d.ed_autoclose_secs);
                                let trimmed = raw.trim();
                                let secs = if let Ok(n) = trimmed.parse::<u32>() {
                                    Some(n)
                                } else if let Ok(dur) = crate::parse_duration(trimmed) {
                                    Some(dur.num_seconds().max(0) as u32)
                                } else {
                                    None
                                };
                                if let Some(sec) = secs
                                    && (3..=3600).contains(&sec)
                                {
                                    Some(sec)
                                } else {
                                    let w_err = to_wide("Masukkan durasi auto-close 3-3600 detik.");
                                    let w_t = to_wide("Input Tidak Valid");
                                    MessageBoxW(hwnd, w_err.as_ptr(), w_t.as_ptr(), MB_OK | MB_ICONERROR);
                                    return 0;
                                }
                            } else {
                                None
                            };

                            let sound_repeats = match get_text(d.ed_sound_repeats).trim().parse::<u32>() {
                                Ok(n) if n <= 50 => n,
                                _ => {
                                    let w_err = to_wide("Ulang suara harus antara 0 (terus-menerus) sampai 50.");
                                    let w_t = to_wide("Input Tidak Valid");
                                    MessageBoxW(hwnd, w_err.as_ptr(), w_t.as_ptr(), MB_OK | MB_ICONERROR);
                                    return 0;
                                }
                            };

                            let remind_repeats = match get_text(d.ed_remind_repeats).trim().parse::<u32>() {
                                Ok(n) if n <= 10 => n,
                                _ => {
                                    let w_err = to_wide("Ingatkan ulang harus antara 0 sampai 10 kali.");
                                    let w_t = to_wide("Input Tidak Valid");
                                    MessageBoxW(hwnd, w_err.as_ptr(), w_t.as_ptr(), MB_OK | MB_ICONERROR);
                                    return 0;
                                }
                            };

                            d.result = Some(AppSettings {
                                focus_mins: f,
                                short_mins: s,
                                long_mins: l,
                                overlay_lock: lock_mode,
                                overlay_auto_close_secs: auto_close_secs,
                                sound_repeats,
                                remind_repeats,
                            });
                            d.done = true;
                            DestroyWindow(hwnd);
                        } else if id == 2 {
                            d.done = true;
                            DestroyWindow(hwnd);
                        }
                        0
                    }
                    WM_CLOSE => {
                        let p = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DlgData;
                        if !p.is_null() {
                            (*p).done = true;
                        }
                        DestroyWindow(hwnd);
                        0
                    }
                    _ => DefWindowProcW(hwnd, msg, wparam, lparam),
                }
            }
        }

        unsafe {
            let hinst = GetModuleHandleW(null());
            let cls = to_wide("NoorGatesSettingsDlg");
            let bg_brush = CreateSolidBrush(rgb(248, 250, 249));
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(dlg_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: load_app_icon(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: bg_brush,
                lpszMenuName: null(),
                lpszClassName: cls.as_ptr(),
            };
            RegisterClassW(&wc);

            let face = to_wide("Segoe UI");
            let font = CreateFontW(15, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_bold = CreateFontW(15, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());

            let mut data = DlgData {
                ed_focus: null_mut(),
                ed_short: null_mut(),
                ed_long: null_mut(),
                combo_mode: null_mut(),
                lbl_secs: null_mut(),
                ed_secs: null_mut(),
                lbl_math: null_mut(),
                combo_math: null_mut(),
                combo_autoclose: null_mut(),
                lbl_autoclose_secs: null_mut(),
                ed_autoclose_secs: null_mut(),
                ed_sound_repeats: null_mut(),
                ed_remind_repeats: null_mut(),
                result: None,
                done: false,
                font,
                font_bold,
                bg_brush,
            };

            let dw = 408;
            let dh = 490;
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let title = to_wide("Pengaturan NoorGates");
            let dlg = CreateWindowExW(
                0,
                cls.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
                ((sw - dw) / 2).max(0),
                ((sh - dh) / 2).max(0),
                dw,
                dh,
                owner,
                null_mut(),
                hinst,
                (&mut data as *mut DlgData) as *const _,
            );

            if !dlg.is_null() {
                let sec1 = create_child(dlg, "STATIC", "Timer Pomodoro", SS_NOPREFIX, 18, 14, 200, 20, 100);
                set_font(sec1, data.font_bold);
                let l1 = create_child(dlg, "STATIC", "Fokus (menit):", SS_NOPREFIX, 18, 42, 180, 22, 10);
                let l2 = create_child(dlg, "STATIC", "Istirahat Pendek (menit):", SS_NOPREFIX, 18, 74, 180, 22, 11);
                let l3 = create_child(dlg, "STATIC", "Istirahat Panjang (menit):", SS_NOPREFIX, 18, 106, 180, 22, 12);
                data.ed_focus = create_child(dlg, "EDIT", &cur.focus_mins.to_string(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 214, 40, 164, 24, 13);
                data.ed_short = create_child(dlg, "EDIT", &cur.short_mins.to_string(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 214, 72, 164, 24, 14);
                data.ed_long = create_child(dlg, "EDIT", &cur.long_mins.to_string(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 214, 104, 164, 24, 15);

                let sec2 = create_child(dlg, "STATIC", "Layar Penuh & Pengingat Alarm", SS_NOPREFIX, 18, 144, 280, 20, 101);
                set_font(sec2, data.font_bold);
                let l4 = create_child(dlg, "STATIC", "Mode tutup blok:", SS_NOPREFIX, 18, 174, 140, 22, 17);
                data.combo_mode = create_child(
                    dlg,
                    "COMBOBOX",
                    "",
                    CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                    162,
                    171,
                    216,
                    140,
                    16,
                );
                for opt in [
                    "Bebas ditutup (ESC / Klik)",
                    "Terkunci selama N detik",
                    "Soal Matematika",
                ] {
                    let w = to_wide(opt);
                    SendMessageW(data.combo_mode, CB_ADDSTRING, 0, w.as_ptr() as isize);
                }

                let (init_sel, init_secs, init_topic) = match cur.overlay_lock {
                    OverlayLockMode::Free => (0isize, 30u32, MathQuizTopic::Mixed),
                    OverlayLockMode::TimedSeconds(s) => (1isize, s, MathQuizTopic::Mixed),
                    OverlayLockMode::MathQuiz(t) => (2isize, 30u32, t),
                };
                SendMessageW(data.combo_mode, CB_SETCURSEL, init_sel as usize, 0);

                data.lbl_secs = create_child(dlg, "STATIC", "Durasi kunci (detik):", SS_NOPREFIX, 18, 210, 180, 22, 18);
                data.ed_secs = create_child(
                    dlg,
                    "EDIT",
                    &init_secs.to_string(),
                    WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
                    214,
                    208,
                    164,
                    24,
                    19,
                );
                let init_show_secs = if init_sel == 1 { SW_SHOW } else { SW_HIDE };
                ShowWindow(data.lbl_secs, init_show_secs);
                ShowWindow(data.ed_secs, init_show_secs);
                EnableWindow(data.ed_secs, if init_sel == 1 { 1 } else { 0 });

                data.lbl_math = create_child(dlg, "STATIC", "Jenis soal:", SS_NOPREFIX, 18, 210, 140, 22, 20);
                data.combo_math = create_child(
                    dlg,
                    "COMBOBOX",
                    "",
                    CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                    162,
                    207,
                    216,
                    180,
                    21,
                );
                for topic_lbl in [
                    "Campuran (+, -, ×, ÷)",
                    "Penjumlahan & Pengurangan",
                    "Perkalian",
                    "Pembagian",
                    "Pangkat, Akar & Log",
                    "Integral Tentu",
                    "Matriks 2×2 (Det & Trace)",
                    "Equation Lengkap (∫, ∑, lim, C, Matriks)",
                ] {
                    let w = to_wide(topic_lbl);
                    SendMessageW(data.combo_math, CB_ADDSTRING, 0, w.as_ptr() as isize);
                }
                let topic_idx = match init_topic {
                    MathQuizTopic::Mixed => 0usize,
                    MathQuizTopic::AddSub => 1usize,
                    MathQuizTopic::Multiply => 2usize,
                    MathQuizTopic::Division => 3usize,
                    MathQuizTopic::PowerRoot => 4usize,
                    MathQuizTopic::Integral => 5usize,
                    MathQuizTopic::Matrix => 6usize,
                    MathQuizTopic::CalculusMixed => 7usize,
                };
                SendMessageW(data.combo_math, CB_SETCURSEL, topic_idx, 0);
                let init_show_math = if init_sel == 2 { SW_SHOW } else { SW_HIDE };
                ShowWindow(data.lbl_math, init_show_math);
                ShowWindow(data.combo_math, init_show_math);

                let l6 = create_child(dlg, "STATIC", "Tampil layar penuh:", SS_NOPREFIX, 18, 248, 140, 22, 23);
                data.combo_autoclose = create_child(
                    dlg,
                    "COMBOBOX",
                    "",
                    CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                    162,
                    245,
                    216,
                    120,
                    22,
                );
                for ac_opt in [
                    "Permanen (sampai ditutup/event)",
                    "Auto-close setelah N detik",
                ] {
                    let w = to_wide(ac_opt);
                    SendMessageW(data.combo_autoclose, CB_ADDSTRING, 0, w.as_ptr() as isize);
                }
                let (ac_sel, ac_secs) = match cur.overlay_auto_close_secs {
                    None => (0usize, 30u32),
                    Some(s) => (1usize, s),
                };
                SendMessageW(data.combo_autoclose, CB_SETCURSEL, ac_sel, 0);

                data.lbl_autoclose_secs = create_child(dlg, "STATIC", "Auto-close (detik):", SS_NOPREFIX, 18, 284, 180, 22, 24);
                data.ed_autoclose_secs = create_child(
                    dlg,
                    "EDIT",
                    &ac_secs.to_string(),
                    WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
                    214,
                    282,
                    164,
                    24,
                    25,
                );
                let show_ac = if ac_sel == 1 { SW_SHOW } else { SW_HIDE };
                ShowWindow(data.lbl_autoclose_secs, show_ac);
                ShowWindow(data.ed_autoclose_secs, show_ac);
                EnableWindow(data.ed_autoclose_secs, if ac_sel == 1 { 1 } else { 0 });

                let l7 = create_child(dlg, "STATIC", "Ulang suara (0 = terus):", SS_NOPREFIX, 18, 322, 180, 22, 26);
                data.ed_sound_repeats = create_child(dlg, "EDIT", &cur.sound_repeats.to_string(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 214, 320, 164, 24, 27);

                let l8 = create_child(dlg, "STATIC", "Ingatkan ulang (kali / 1m):", SS_NOPREFIX, 18, 356, 180, 22, 28);
                data.ed_remind_repeats = create_child(dlg, "EDIT", &cur.remind_repeats.to_string(), WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, 214, 354, 164, 24, 29);

                let btn_ok = create_child(dlg, "BUTTON", "Simpan", windows_sys::Win32::UI::WindowsAndMessaging::BS_DEFPUSHBUTTON as u32 | WS_TABSTOP, 98, 404, 98, 30, 1);
                let btn_cancel = create_child(dlg, "BUTTON", "Batal", windows_sys::Win32::UI::WindowsAndMessaging::BS_PUSHBUTTON as u32 | WS_TABSTOP, 210, 404, 98, 30, 2);

                for h in [
                    l1, l2, l3, l4, data.lbl_secs, data.lbl_math, l6,
                    data.lbl_autoclose_secs, l7, l8,
                    data.ed_focus, data.ed_short, data.ed_long,
                    data.combo_mode, data.ed_secs, data.combo_math,
                    data.combo_autoclose, data.ed_autoclose_secs,
                    data.ed_sound_repeats, data.ed_remind_repeats,
                    btn_ok, btn_cancel,
                ] {
                    set_font(h, data.font);
                }

                EnableWindow(owner, 0);
                let mut msg: MSG = std::mem::zeroed();
                while !data.done && GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                EnableWindow(owner, 1);
                SetForegroundWindow(owner);
            }

            DeleteObject(font);
            DeleteObject(font_bold);
            DeleteObject(bg_brush);
            data.result
        }
    }

    pub fn run() {
        unsafe {
            let hinstance = GetModuleHandleW(null());
            let class_name = to_wide("NoorGatesModernGui");
            let white_brush = CreateSolidBrush(rgb(255, 255, 255));
            let panel_brush = CreateSolidBrush(rgb(244, 247, 245));

            let app_icon = load_app_icon();
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: app_icon,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: white_brush,
                lpszMenuName: null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let x = ((screen_w - WIN_W) / 2).max(0);
            let y = ((screen_h - WIN_H) / 2).max(0);

            let face = to_wide("Segoe UI");
            let font_bold = CreateFontW(16, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_normal = CreateFontW(15, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_small = CreateFontW(13, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());

            let state = Box::new(GuiState {
                white_brush,
                panel_brush,
                font_normal,
                font_bold,
                font_small,
                combo_city: null_mut(),
                right_clock_lbl: null_mut(),
                btn_quran: null_mut(),
                btn_widget: null_mut(),
                btn_prev_day: null_mut(),
                btn_next_day: null_mut(),
                combo_sound: null_mut(),
                btn_browse: null_mut(),
                btn_test_sound: null_mut(),
                custom_file_lbl: null_mut(),
                input_time: null_mut(),
                input_msg: null_mut(),
                btn_add_alarm: null_mut(),
                btn_pomodoro: null_mut(),
                btn_settings: null_mut(),
                btn_del_alarm: null_mut(),
                btn_clear_alarms: null_mut(),
                list_header_lbl: null_mut(),
                list_alarms: null_mut(),
                status_lbl: null_mut(),
                view_date: Local::now().date_naive(),
                city_idx: Arc::new(AtomicUsize::new(0)),
                widget_open: Arc::new(AtomicBool::new(false)),
                quran_open: Arc::new(AtomicBool::new(false)),
                enabled_prayers: [false, true, false, false, true, true, true, true],
                last_triggered: None,
                alarms: Vec::new(),
                pomodoro: PomodoroState {
                    active: false,
                    phase: PomodoroPhase::Focus,
                    completed_focus: 0,
                    target: None,
                    pending_next: false,
                    sound: SoundSelection::Preset(SoundPreset::MelodiLucu),
                    focus_mins: 25,
                    short_mins: 5,
                    long_mins: 15,
                },
                pomodoro_shared: PomodoroShared::new(),
                last_list_refresh_sec: -1,
                custom_file: None,
                preview_stop: None,
                ringing: false,
                overlay_lock: crate::overlay::OverlayLockMode::Free,
                overlay_auto_close_secs: None,
                sound_repeats: 0,
                remind_repeats: 0,
                break_overlay_stop: None,
            });
            let state_ptr = Box::into_raw(state);

            let title = to_wide("NoorGates — Jadwal Shalat & Alarm");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE | WS_CLIPCHILDREN,
                x,
                y,
                WIN_W,
                WIN_H,
                null_mut(),
                null_mut(),
                hinstance,
                state_ptr as *const _,
            );

            if hwnd.is_null() {
                drop(Box::from_raw(state_ptr));
                DeleteObject(white_brush);
                DeleteObject(panel_brush);
                return;
            }

            ShowWindow(hwnd, SW_SHOW);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            DeleteObject(font_bold);
            DeleteObject(font_normal);
            DeleteObject(font_small);
            DeleteObject(white_brush);
            DeleteObject(panel_brush);
        }
    }

    unsafe fn create_child(
        parent: HWND,
        class: &str,
        text: &str,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        id: i32,
    ) -> HWND {
        unsafe {
            let cls = to_wide(class);
            let txt = to_wide(text);
            CreateWindowExW(
                0,
                cls.as_ptr(),
                txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                x,
                y,
                w,
                h,
                parent,
                id as isize as _,
                GetModuleHandleW(null()),
                null(),
            )
        }
    }

    unsafe fn draw_modern_button(dis: &DrawItemStruct, state: &GuiState) {
        unsafe {
            let dc = dis.hdc;
            let r = dis.rc_item;
            let w = r.right - r.left;
            let h = r.bottom - r.top;

            let pressed = (dis.item_state & ODS_SELECTED) != 0;
            let disabled = (dis.item_state & ODS_DISABLED) != 0;
            let id = dis.ctl_id as i32;

            let (parent_bg, mut bg, mut border, mut fg, radius) = match id {
                ID_BTN_ADD_ALARM => (
                    rgb(255, 255, 255),
                    rgb(20, 138, 101),
                    rgb(20, 138, 101),
                    rgb(255, 255, 255),
                    10,
                ),
                ID_BTN_WIDGET => (
                    rgb(244, 247, 245),
                    rgb(20, 138, 101),
                    rgb(20, 138, 101),
                    rgb(255, 255, 255),
                    14,
                ),
                ID_BTN_QURAN => (
                    rgb(244, 247, 245),
                    rgb(232, 245, 239),
                    rgb(180, 220, 202),
                    rgb(16, 102, 74),
                    14,
                ),
                ID_BTN_DEL_ALARM => (
                    rgb(255, 255, 255),
                    rgb(253, 236, 236),
                    rgb(245, 198, 198),
                    rgb(185, 45, 45),
                    8,
                ),
                ID_BTN_PREV_DAY | ID_BTN_NEXT_DAY => (
                    rgb(255, 255, 255),
                    rgb(238, 246, 242),
                    rgb(210, 230, 220),
                    rgb(20, 110, 80),
                    10,
                ),
                ID_CHIP_10S | ID_CHIP_1M | ID_CHIP_5M | ID_CHIP_15M => (
                    rgb(255, 255, 255),
                    rgb(232, 245, 239),
                    rgb(198, 228, 214),
                    rgb(18, 105, 76),
                    12,
                ),
                ID_BTN_SETTINGS => (
                    rgb(255, 255, 255),
                    rgb(235, 241, 245),
                    rgb(200, 214, 224),
                    rgb(44, 62, 80),
                    12,
                ),
                ID_BTN_POMODORO => {
                    if state.pomodoro.active {
                        (
                            rgb(255, 255, 255),
                            rgb(253, 236, 236),
                            rgb(245, 198, 198),
                            rgb(185, 45, 45),
                            12,
                        )
                    } else {
                        (
                            rgb(255, 255, 255),
                            rgb(255, 243, 224),
                            rgb(245, 212, 160),
                            rgb(166, 92, 10),
                            12,
                        )
                    }
                }
                _ => (
                    rgb(255, 255, 255),
                    rgb(241, 245, 243),
                    rgb(214, 224, 219),
                    rgb(42, 56, 51),
                    8,
                ),
            };

            if disabled {
                bg = rgb(243, 245, 244);
                border = rgb(228, 232, 230);
                fg = rgb(165, 174, 170);
            } else if pressed {
                bg = match id {
                    ID_BTN_ADD_ALARM | ID_BTN_WIDGET => rgb(14, 110, 79),
                    ID_BTN_DEL_ALARM => rgb(247, 214, 214),
                    _ => rgb(224, 235, 230),
                };
            }

            let p_brush = CreateSolidBrush(parent_bg);
            FillRect(dc, &r, p_brush);
            DeleteObject(p_brush);

            let brush = CreateSolidBrush(bg);
            let pen = CreatePen(PS_SOLID as i32, 1, border);
            let old_b = SelectObject(dc, brush);
            let old_p = SelectObject(dc, pen);
            RoundRect(dc, r.left, r.top, r.right, r.bottom, radius, radius);
            SelectObject(dc, old_p);
            SelectObject(dc, old_b);
            DeleteObject(pen);
            DeleteObject(brush);

            let text = get_text(dis.hwnd_item);
            let mut w_text = to_wide(&text);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, fg);
            let prev_f = SelectObject(dc, if id == ID_BTN_ADD_ALARM || id == ID_BTN_WIDGET { state.font_bold } else { state.font_normal });
            let mut tr = RECT {
                left: r.left + 4,
                top: r.top + (if pressed { 1 } else { 0 }),
                right: r.left + w - 4,
                bottom: r.top + h,
            };
            DrawTextW(dc, w_text.as_mut_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(dc, prev_f);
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
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;

                        // Left column: City selector + < > Date buttons
                        s.combo_city = create_child(
                            hwnd,
                            "COMBOBOX",
                            "",
                            CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                            20,
                            14,
                            240,
                            240,
                            ID_COMBO_CITY,
                        );
                        set_font(s.combo_city, s.font_normal);
                        for city in CITIES {
                            let w_city = to_wide(city.name);
                            SendMessageW(s.combo_city, CB_ADDSTRING, 0, w_city.as_ptr() as isize);
                        }
                        SendMessageW(s.combo_city, CB_SETCURSEL, 0, 0);

                        s.btn_prev_day = create_child(hwnd, "BUTTON", "<", BS_OWNERDRAW | WS_TABSTOP, 20, DATE_BAR_Y + 4, 34, 28, ID_BTN_PREV_DAY);
                        s.btn_next_day = create_child(hwnd, "BUTTON", ">", BS_OWNERDRAW | WS_TABSTOP, LEFT_W - 54, DATE_BAR_Y + 4, 34, 28, ID_BTN_NEXT_DAY);

                        // Right column (x = LEFT_W + 18 .. WIN_W - 24)
                        let rx = LEFT_W + 20;
                        let rw = WIN_W - rx - 34;

                        s.right_clock_lbl = create_child(
                            hwnd,
                            "STATIC",
                            &format!("Sekarang: {}", Local::now().format("%H:%M:%S")),
                            SS_NOPREFIX,
                            rx,
                            18,
                            136,
                            22,
                            ID_RIGHT_CLOCK,
                        );
                        set_font(s.right_clock_lbl, s.font_bold);

                        s.btn_settings = create_child(
                            hwnd,
                            "BUTTON",
                            "Pengaturan",
                            BS_OWNERDRAW | WS_TABSTOP,
                            rx + rw - 242,
                            14,
                            80,
                            28,
                            ID_BTN_SETTINGS,
                        );

                        s.btn_quran = create_child(
                            hwnd,
                            "BUTTON",
                            "Al-Qur'an",
                            BS_OWNERDRAW | WS_TABSTOP,
                            rx + rw - 156,
                            14,
                            74,
                            28,
                            ID_BTN_QURAN,
                        );

                        s.btn_widget = create_child(
                            hwnd,
                            "BUTTON",
                            "Widget",
                            BS_OWNERDRAW | WS_TABSTOP,
                            rx + rw - 76,
                            14,
                            76,
                            28,
                            ID_BTN_WIDGET,
                        );

                        // Card 1: Suara Alarm (y=56..158)
                        let lbl_sound = create_child(hwnd, "STATIC", "Suara Alarm", SS_NOPREFIX, rx + 14, 66, 150, 20, 301);
                        set_font(lbl_sound, s.font_bold);

                        s.combo_sound = create_child(
                            hwnd,
                            "COMBOBOX",
                            "",
                            CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                            rx + 14,
                            92,
                            198,
                            220,
                            ID_COMBO_SOUND,
                        );
                        set_font(s.combo_sound, s.font_normal);
                        for preset in SoundPreset::ALL {
                            let w_lbl = to_wide(preset.label());
                            SendMessageW(s.combo_sound, CB_ADDSTRING, 0, w_lbl.as_ptr() as isize);
                        }
                        let w_custom = to_wide("Custom File (MP3/WAV/...)");
                        SendMessageW(s.combo_sound, CB_ADDSTRING, 0, w_custom.as_ptr() as isize);
                        SendMessageW(s.combo_sound, CB_SETCURSEL, 0, 0);

                        s.btn_browse = create_child(hwnd, "BUTTON", "Pilih File", BS_OWNERDRAW | WS_TABSTOP, rx + 218, 91, 78, 26, ID_BTN_BROWSE);
                        s.btn_test_sound = create_child(hwnd, "BUTTON", "Tes Suara", BS_OWNERDRAW | WS_TABSTOP, rx + 302, 91, 76, 26, ID_BTN_TEST_SOUND);

                        s.custom_file_lbl = create_child(
                            hwnd,
                            "STATIC",
                            "File custom: (belum dipilih)",
                            SS_NOPREFIX,
                            rx + 14,
                            126,
                            rw - 28,
                            18,
                            ID_CUSTOM_FILE_LBL,
                        );
                        set_font(s.custom_file_lbl, s.font_small);

                        // Card 2: Tambah Alarm & Timer (y=170..324)
                        let lbl_add = create_child(hwnd, "STATIC", "Tambah Alarm & Timer", SS_NOPREFIX, rx + 14, 180, 220, 20, 302);
                        set_font(lbl_add, s.font_bold);

                        create_child(hwnd, "BUTTON", "10d", BS_OWNERDRAW | WS_TABSTOP, rx + 14, 206, 44, 24, ID_CHIP_10S);
                        create_child(hwnd, "BUTTON", "1m", BS_OWNERDRAW | WS_TABSTOP, rx + 62, 206, 44, 24, ID_CHIP_1M);
                        create_child(hwnd, "BUTTON", "5m", BS_OWNERDRAW | WS_TABSTOP, rx + 110, 206, 44, 24, ID_CHIP_5M);
                        create_child(hwnd, "BUTTON", "15m", BS_OWNERDRAW | WS_TABSTOP, rx + 158, 206, 48, 24, ID_CHIP_15M);
                        s.btn_pomodoro = create_child(
                            hwnd,
                            "BUTTON",
                            "Pomodoro 25/5",
                            BS_OWNERDRAW | WS_TABSTOP,
                            rx + 212,
                            206,
                            rw - 226,
                            24,
                            ID_BTN_POMODORO,
                        );

                        s.input_time = create_child(hwnd, "EDIT", "5m", WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, rx + 14, 238, 86, 26, ID_INPUT_TIME);
                        s.input_msg = create_child(hwnd, "EDIT", "Waktunya istirahat!", WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, rx + 108, 238, rw - 122, 26, ID_INPUT_MSG);
                        set_font(s.input_time, s.font_normal);
                        set_font(s.input_msg, s.font_normal);

                        s.btn_add_alarm = create_child(
                            hwnd,
                            "BUTTON",
                            "+ Tambah ke Daftar",
                            BS_OWNERDRAW | WS_TABSTOP,
                            rx + 14,
                            274,
                            rw - 28,
                            34,
                            ID_BTN_ADD_ALARM,
                        );

                        // Card 3: Daftar Alarm Aktif (y=336..498)
                        s.list_header_lbl = create_child(hwnd, "STATIC", "Daftar Alarm Aktif (0)", SS_NOPREFIX, rx + 14, 346, 200, 22, ID_LIST_HEADER);
                        set_font(s.list_header_lbl, s.font_bold);

                        s.btn_del_alarm = create_child(hwnd, "BUTTON", "Hapus", BS_OWNERDRAW | WS_TABSTOP, rx + rw - 154, 343, 64, 24, ID_BTN_DEL_ALARM);
                        s.btn_clear_alarms = create_child(hwnd, "BUTTON", "Kosongkan", BS_OWNERDRAW | WS_TABSTOP, rx + rw - 84, 343, 70, 24, ID_BTN_CLEAR_ALARMS);
                        EnableWindow(s.btn_del_alarm, 0);
                        EnableWindow(s.btn_clear_alarms, 0);

                        s.list_alarms = create_child(
                            hwnd,
                            "LISTBOX",
                            "",
                            LBS_NOTIFY | WS_BORDER | WS_VSCROLL | WS_TABSTOP,
                            rx + 14,
                            374,
                            rw - 28,
                            112,
                            ID_LIST_ALARMS,
                        );
                        set_font(s.list_alarms, s.font_normal);

                        s.status_lbl = create_child(
                            hwnd,
                            "STATIC",
                            "Klik baris jadwal sholat untuk ON/OFF atau + Tambah alarm.",
                            SS_NOPREFIX,
                            rx,
                            508,
                            rw,
                            20,
                            ID_STATUS_LABEL,
                        );
                        set_font(s.status_lbl, s.font_small);

                        SetTimer(hwnd, TIMER_ID, 250, None);
                        add_tray_icon(hwnd);
                        crate::pomodoro_pill::spawn(Arc::clone(&s.pomodoro_shared));
                    }
                    0
                }
                WM_ERASEBKGND => 1,
                WM_DRAWITEM => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() && lparam != 0 {
                        let dis = &*(lparam as *const DrawItemStruct);
                        draw_modern_button(dis, &*state_ptr);
                        return 1;
                    }
                    0
                }
                WM_CTLCOLORDLG => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        return (*state_ptr).white_brush as isize;
                    }
                    0
                }
                WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        let s = &*state_ptr;
                        let hdc = wparam as *mut core::ffi::c_void;
                        let child = lparam as HWND;
                        if child == s.right_clock_lbl || child == s.status_lbl {
                            SetTextColor(hdc, rgb(65, 82, 76));
                            SetBkColor(hdc, rgb(244, 247, 245));
                            return s.panel_brush as isize;
                        }
                        if child == s.custom_file_lbl {
                            SetTextColor(hdc, rgb(95, 112, 106));
                        } else {
                            SetTextColor(hdc, rgb(28, 46, 40));
                        }
                        SetBkColor(hdc, rgb(255, 255, 255));
                        return s.white_brush as isize;
                    }
                    0
                }
                WM_CLOSE => {
                    ShowWindow(hwnd, SW_HIDE);
                    0
                }
                WM_TRAY_ICON => {
                    let event = (lparam & 0xFFFF) as u32;
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    match event {
                        WM_LBUTTONDBLCLK => {
                            ShowWindow(hwnd, SW_SHOW);
                            SetForegroundWindow(hwnd);
                        }
                        WM_RBUTTONUP => {
                            let (w_open, p_vis) = if !state_ptr.is_null() {
                                let s = &*state_ptr;
                                (
                                    s.widget_open.load(Ordering::SeqCst),
                                    s.pomodoro_shared.visible.load(Ordering::SeqCst),
                                )
                            } else {
                                (false, true)
                            };
                            show_tray_menu(hwnd, w_open, p_vis);
                        }
                        _ => {}
                    }
                    0
                }
                WM_LBUTTONDOWN => {
                    let x = (lparam & 0xFFFF) as i16 as i32;
                    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() && y >= TABLE_TOP_Y && y < TABLE_TOP_Y + 8 * ROW_H && x >= 14 && x <= LEFT_W - 14 {
                        let row = ((y - TABLE_TOP_Y) / ROW_H) as usize;
                        if row < 8 {
                            let s = &mut *state_ptr;
                            s.enabled_prayers[row] = !s.enabled_prayers[row];
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    0
                }
                WM_COMMAND => {
                    let ctrl_id = (wparam & 0xFFFF) as i32;
                    let notif = ((wparam >> 16) & 0xFFFF) as u32;
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if state_ptr.is_null() {
                        return 0;
                    }
                    let s = &mut *state_ptr;

                    match ctrl_id {
                        ID_COMBO_CITY if notif == CBN_SELCHANGE => {
                            let idx = SendMessageW(s.combo_city, CB_GETCURSEL, 0, 0).max(0) as usize;
                            s.city_idx.store(idx, Ordering::SeqCst);
                            InvalidateRect(hwnd, null(), 0);
                        }
                        ID_BTN_QURAN | ID_TRAY_QURAN => {
                            if !s.quran_open.load(Ordering::SeqCst) {
                                let q_open = Arc::clone(&s.quran_open);
                                thread::spawn(move || {
                                    crate::quran::open(q_open);
                                });
                            }
                        }
                        ID_BTN_WIDGET => {
                            if !s.widget_open.load(Ordering::SeqCst) {
                                let c_idx = Arc::clone(&s.city_idx);
                                let w_open = Arc::clone(&s.widget_open);
                                thread::spawn(move || {
                                    crate::widget::open(c_idx, w_open);
                                });
                            }
                        }
                        ID_TRAY_SHOW => {
                            ShowWindow(hwnd, SW_SHOW);
                            SetForegroundWindow(hwnd);
                        }
                        ID_TRAY_WIDGET => {
                            if s.widget_open.load(Ordering::SeqCst) {
                                s.widget_open.store(false, Ordering::SeqCst);
                            } else {
                                let c_idx = Arc::clone(&s.city_idx);
                                let w_open = Arc::clone(&s.widget_open);
                                thread::spawn(move || {
                                    crate::widget::open(c_idx, w_open);
                                });
                            }
                        }
                        ID_TRAY_PILL => {
                            let cur = s.pomodoro_shared.visible.load(Ordering::SeqCst);
                            s.pomodoro_shared.visible.store(!cur, Ordering::SeqCst);
                        }
                        ID_TRAY_EXIT => {
                            DestroyWindow(hwnd);
                        }
                        ID_BTN_PREV_DAY => {
                            if let Some(prev) = s.view_date.pred_opt() {
                                s.view_date = prev;
                                InvalidateRect(hwnd, null(), 0);
                            }
                        }
                        ID_BTN_NEXT_DAY => {
                            if let Some(next) = s.view_date.succ_opt() {
                                s.view_date = next;
                                InvalidateRect(hwnd, null(), 0);
                            }
                        }
                        ID_CHIP_10S => set_text(s.input_time, "10s"),
                        ID_CHIP_1M => set_text(s.input_time, "1m"),
                        ID_CHIP_5M => set_text(s.input_time, "5m"),
                        ID_CHIP_15M => set_text(s.input_time, "15m"),
                        ID_BTN_POMODORO => {
                            stop_preview(s);
                            if s.pomodoro.active {
                                s.pomodoro.active = false;
                                s.pomodoro.target = None;
                                s.pomodoro.pending_next = false;
                                if let Some(stop) = s.break_overlay_stop.take() {
                                    stop.store(true, Ordering::SeqCst);
                                }
                                s.pomodoro_shared.active.store(false, Ordering::SeqCst);
                                set_text(
                                    s.btn_pomodoro,
                                    &format!("Pomodoro {}/{}", s.pomodoro.focus_mins, s.pomodoro.short_mins),
                                );
                                InvalidateRect(s.btn_pomodoro, null(), 0);
                                set_text(s.status_lbl, "Pomodoro dihentikan.");
                            } else {
                                let sound = match current_sound_selection(s) {
                                    Ok(sel) => sel,
                                    Err(err) => {
                                        let w_err = to_wide(&err);
                                        let w_title = to_wide("Suara Belum Dipilih");
                                        MessageBoxW(hwnd, w_err.as_ptr(), w_title.as_ptr(), MB_OK | MB_ICONERROR);
                                        return 0;
                                    }
                                };
                                let f_mins = s.pomodoro.focus_mins;
                                let target = Local::now() + chrono::Duration::minutes(f_mins as i64);
                                s.pomodoro.active = true;
                                s.pomodoro.phase = PomodoroPhase::Focus;
                                s.pomodoro.completed_focus = 0;
                                s.pomodoro.pending_next = false;
                                s.pomodoro.sound = sound;
                                s.pomodoro.target = Some(target);
                                s.pomodoro_shared.phase.store(0, Ordering::SeqCst);
                                s.pomodoro_shared.paused.store(false, Ordering::SeqCst);
                                s.pomodoro_shared.stop_requested.store(false, Ordering::SeqCst);
                                s.pomodoro_shared.resume_requested.store(false, Ordering::SeqCst);
                                s.pomodoro_shared.target_epoch.store(target.timestamp(), Ordering::SeqCst);
                                s.pomodoro_shared.visible.store(true, Ordering::SeqCst);
                                s.pomodoro_shared.active.store(true, Ordering::SeqCst);
                                set_text(s.btn_pomodoro, "Stop Pomodoro");
                                InvalidateRect(s.btn_pomodoro, null(), 0);
                                set_text(s.status_lbl, &format!("Pomodoro #1 [Fokus {f_mins}m] dimulai!"));
                            }
                        }
                        ID_BTN_SETTINGS => {
                            let cur = AppSettings {
                                focus_mins: s.pomodoro.focus_mins,
                                short_mins: s.pomodoro.short_mins,
                                long_mins: s.pomodoro.long_mins,
                                overlay_lock: s.overlay_lock,
                                overlay_auto_close_secs: s.overlay_auto_close_secs,
                                sound_repeats: s.sound_repeats,
                                remind_repeats: s.remind_repeats,
                            };
                            if let Some(next) = open_settings_dialog(hwnd, &cur) {
                                s.pomodoro.focus_mins = next.focus_mins;
                                s.pomodoro.short_mins = next.short_mins;
                                s.pomodoro.long_mins = next.long_mins;
                                s.overlay_lock = next.overlay_lock;
                                s.overlay_auto_close_secs = next.overlay_auto_close_secs;
                                s.sound_repeats = next.sound_repeats;
                                s.remind_repeats = next.remind_repeats;
                                if !s.pomodoro.active {
                                    set_text(
                                        s.btn_pomodoro,
                                        &format!("Pomodoro {}/{}", next.focus_mins, next.short_mins),
                                    );
                                    InvalidateRect(s.btn_pomodoro, null(), 0);
                                }
                                let ac_desc = match next.overlay_auto_close_secs {
                                    None => "Permanen".to_string(),
                                    Some(sec) => format!("Auto-close {sec}d"),
                                };
                                set_text(
                                    s.status_lbl,
                                    &format!(
                                        "Pengaturan disimpan ({}/{}/{}m | {ac_desc} | Ulang suara: {}x | Ingatkan: {}x).",
                                        next.focus_mins, next.short_mins, next.long_mins, next.sound_repeats, next.remind_repeats
                                    ),
                                );
                            }
                        }
                        ID_BTN_BROWSE => {
                            if let Some(path) = browse_audio_file(hwnd) {
                                let name = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.to_string_lossy().to_string());
                                s.custom_file = Some(path);
                                SendMessageW(s.combo_sound, CB_SETCURSEL, SoundPreset::ALL.len(), 0);
                                set_text(s.custom_file_lbl, &format!("File custom: {name}"));
                                set_text(s.status_lbl, &format!("File custom dipilih: {name}"));
                            }
                        }
                        ID_BTN_TEST_SOUND => {
                            stop_preview(s);
                            match current_sound_selection(s) {
                                Ok(selection) => {
                                    let stop_flag = Arc::new(AtomicBool::new(false));
                                    s.preview_stop = Some(Arc::clone(&stop_flag));
                                    thread::spawn(move || {
                                        crate::sound::play_preview(&selection, &stop_flag);
                                    });
                                }
                                Err(err) => {
                                    let w_err = to_wide(&err);
                                    let w_title = to_wide("File Belum Dipilih");
                                    MessageBoxW(hwnd, w_err.as_ptr(), w_title.as_ptr(), MB_OK | MB_ICONERROR);
                                }
                            }
                        }
                        ID_BTN_ADD_ALARM => {
                            stop_preview(s);
                            let sound = match current_sound_selection(s) {
                                Ok(sel) => sel,
                                Err(err) => {
                                    let w_err = to_wide(&err);
                                    let w_title = to_wide("Suara Belum Dipilih");
                                    MessageBoxW(hwnd, w_err.as_ptr(), w_title.as_ptr(), MB_OK | MB_ICONERROR);
                                    return 0;
                                }
                            };
                            let time_input = get_text(s.input_time);
                            let msg_input = get_text(s.input_msg);
                            let label = if msg_input.trim().is_empty() {
                                "Alarm berbunyi!".to_string()
                            } else {
                                msg_input.trim().to_string()
                            };

                            let res = if time_input.contains(':') {
                                crate::parse_target_time(&time_input)
                                    .and_then(|t| crate::next_alarm_datetime(Local::now(), t))
                            } else {
                                crate::parse_duration(&time_input).map(|d| Local::now() + d)
                            };

                            match res {
                                Ok(target) => {
                                    s.alarms.push(CustomAlarm {
                                        target,
                                        label: label.clone(),
                                        sound,
                                        reminds_left: None,
                                    });
                                    s.alarms.sort_by_key(|a| a.target);
                                    refresh_alarm_listbox(s, Local::now());
                                    set_text(
                                        s.status_lbl,
                                        &format!("Alarm '{}' ditambahkan untuk {}.", label, target.format("%H:%M:%S")),
                                    );
                                }
                                Err(err) => {
                                    let w_err = to_wide(&err);
                                    let w_title = to_wide("Input Tidak Valid");
                                    MessageBoxW(hwnd, w_err.as_ptr(), w_title.as_ptr(), MB_OK | MB_ICONERROR);
                                }
                            }
                        }
                        ID_BTN_DEL_ALARM => {
                            let sel = SendMessageW(s.list_alarms, LB_GETCURSEL, 0, 0);
                            if sel >= 0 && (sel as usize) < s.alarms.len() {
                                s.alarms.remove(sel as usize);
                                refresh_alarm_listbox(s, Local::now());
                                set_text(s.status_lbl, "Alarm dipilih dihapus.");
                            }
                        }
                        ID_BTN_CLEAR_ALARMS => {
                            s.alarms.clear();
                            refresh_alarm_listbox(s, Local::now());
                            set_text(s.status_lbl, "Semua alarm tambahan dikosongkan.");
                        }
                        _ => {}
                    }
                    0
                }
                WM_TIMER => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        let now = Local::now();
                        let today = now.date_naive();

                        set_text(s.right_clock_lbl, &format!("Sekarang: {}", now.format("%H:%M:%S")));

                        // 1. Check Pomodoro cycle & pill commands (Stop / Pause / Resume)
                        if s.pomodoro.active && s.pomodoro_shared.stop_requested.swap(false, Ordering::SeqCst) {
                            s.pomodoro.active = false;
                            s.pomodoro.target = None;
                            s.pomodoro.pending_next = false;
                            s.pomodoro_shared.active.store(false, Ordering::SeqCst);
                            s.pomodoro_shared.paused.store(false, Ordering::SeqCst);
                            set_text(
                                s.btn_pomodoro,
                                &format!("Pomodoro {}/{}", s.pomodoro.focus_mins, s.pomodoro.short_mins),
                            );
                            InvalidateRect(s.btn_pomodoro, null(), 0);
                            set_text(s.status_lbl, "Pomodoro dihentikan dari pill.");
                        }

                        if s.pomodoro.active && s.pomodoro_shared.resume_requested.swap(false, Ordering::SeqCst) {
                            let new_epoch = s.pomodoro_shared.target_epoch.load(Ordering::SeqCst);
                            let rem_s = (new_epoch - now.timestamp()).max(1);
                            s.pomodoro.target = Some(now + chrono::Duration::seconds(rem_s));
                        }

                        if s.pomodoro.active && !s.ringing
                            && let Some(p_target) = s.pomodoro.target
                        {
                            if s.pomodoro_shared.paused.load(Ordering::SeqCst) {
                                let rem = s.pomodoro_shared.remaining_secs.load(Ordering::SeqCst).max(0);
                                let phase_name = match s.pomodoro.phase {
                                    PomodoroPhase::Focus => "Fokus",
                                    PomodoroPhase::ShortBreak => "Istirahat",
                                    PomodoroPhase::LongBreak => "Istirahat Panjang",
                                };
                                set_text(
                                    s.status_lbl,
                                    &format!(
                                        "Pomodoro #{} [{} - Dijeda] | Sisa {}",
                                        s.pomodoro.completed_focus + 1,
                                        phase_name,
                                        crate::format_remaining(rem)
                                    ),
                                );
                            } else {
                                let rem = p_target.signed_duration_since(now).num_seconds();
                                if rem <= 0 {
                                    s.pomodoro.pending_next = false;
                                    match s.pomodoro.phase {
                                        PomodoroPhase::Focus => {
                                            s.pomodoro.completed_focus += 1;
                                            let (next_phase, mins) = if s.pomodoro.completed_focus % 4 == 0 {
                                                (PomodoroPhase::LongBreak, s.pomodoro.long_mins)
                                            } else {
                                                (PomodoroPhase::ShortBreak, s.pomodoro.short_mins)
                                            };
                                            let label = if next_phase == PomodoroPhase::LongBreak {
                                                format!("Fokus #{} selesai! Istirahat panjang {} menit.", s.pomodoro.completed_focus, mins)
                                            } else {
                                                format!("Fokus #{} selesai! Istirahat {} menit.", s.pomodoro.completed_focus, mins)
                                            };
                                            let next_target = Local::now() + chrono::Duration::minutes(mins as i64);
                                            s.pomodoro.phase = next_phase;
                                            s.pomodoro.target = Some(next_target);
                                            let phase_u8 = if next_phase == PomodoroPhase::LongBreak { 2 } else { 1 };
                                            s.pomodoro_shared.phase.store(phase_u8, Ordering::SeqCst);
                                            s.pomodoro_shared.paused.store(false, Ordering::SeqCst);
                                            s.pomodoro_shared.target_epoch.store(next_target.timestamp(), Ordering::SeqCst);

                                            if let Some(prev_stop) = s.break_overlay_stop.take() {
                                                prev_stop.store(true, Ordering::SeqCst);
                                            }
                                            let break_stop = Arc::new(AtomicBool::new(false));
                                            s.break_overlay_stop = Some(Arc::clone(&break_stop));
                                            let sound = s.pomodoro.sound.clone();
                                            let lock_mode = s.overlay_lock;
                                            let ac_secs = s.overlay_auto_close_secs;
                                            let snd_rep = s.sound_repeats;
                                            set_text(s.status_lbl, &label);
                                            thread::spawn(move || {
                                                crate::trigger_alarm_themed_with_options(
                                                    &label,
                                                    sound,
                                                    crate::overlay::OverlayTheme::PomodoroBreak,
                                                    lock_mode,
                                                    ac_secs,
                                                    snd_rep,
                                                    Some(break_stop),
                                                );
                                            });
                                        }
                                        PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => {
                                            if let Some(stop) = s.break_overlay_stop.take() {
                                                stop.store(true, Ordering::SeqCst);
                                            }
                                            let next_target = Local::now() + chrono::Duration::minutes(s.pomodoro.focus_mins as i64);
                                            s.pomodoro.phase = PomodoroPhase::Focus;
                                            s.pomodoro.target = Some(next_target);
                                            s.pomodoro_shared.phase.store(0, Ordering::SeqCst);
                                            s.pomodoro_shared.paused.store(false, Ordering::SeqCst);
                                            s.pomodoro_shared.target_epoch.store(next_target.timestamp(), Ordering::SeqCst);

                                            let label = format!("Istirahat selesai! Saatnya Fokus #{} kembali.", s.pomodoro.completed_focus + 1);
                                            set_text(s.status_lbl, &label);
                                            thread::spawn(move || {
                                                crate::sound::play_break_done_tts();
                                            });
                                        }
                                    }
                                } else {
                                    let phase_name = match s.pomodoro.phase {
                                        PomodoroPhase::Focus => "Fokus",
                                        PomodoroPhase::ShortBreak => "Istirahat",
                                        PomodoroPhase::LongBreak => "Istirahat Panjang",
                                    };
                                    set_text(
                                        s.status_lbl,
                                        &format!(
                                            "Pomodoro #{} [{}] | Sisa {}",
                                            s.pomodoro.completed_focus + 1,
                                            phase_name,
                                            crate::format_remaining(rem)
                                        ),
                                    );
                                }
                            }
                        }

                        // 2. Check all custom alarms in list
                        if !s.ringing
                            && let Some(idx) = s.alarms.iter().position(|a| a.target <= now)
                        {
                            let alarm = s.alarms.remove(idx);
                            let rem_left = alarm.reminds_left.unwrap_or(s.remind_repeats);
                            if rem_left > 0 {
                                let base_lbl = alarm.label.split(" (Pengingat #").next().unwrap_or(&alarm.label).to_string();
                                let next_num = s.remind_repeats.saturating_sub(rem_left) + 1;
                                s.alarms.push(CustomAlarm {
                                    target: now + chrono::Duration::minutes(1),
                                    label: format!("{base_lbl} (Pengingat #{next_num})"),
                                    sound: alarm.sound.clone(),
                                    reminds_left: Some(rem_left - 1),
                                });
                                s.alarms.sort_by_key(|a| a.target);
                            }
                            refresh_alarm_listbox(s, now);
                            s.ringing = true;
                            let label = alarm.label;
                            let sound = alarm.sound;
                            let lock_mode = s.overlay_lock;
                            let ac_secs = s.overlay_auto_close_secs;
                            let snd_rep = s.sound_repeats;
                            let hwnd_val = hwnd as isize;
                            set_text(s.status_lbl, &format!("Alarm '{label}' berbunyi!"));
                            thread::spawn(move || {
                                crate::trigger_alarm_themed_with_options(
                                    &label,
                                    sound,
                                    crate::overlay::OverlayTheme::Alarm,
                                    lock_mode,
                                    ac_secs,
                                    snd_rep,
                                    None,
                                );
                                PostMessageW(hwnd_val as HWND, WM_ALARM_DONE, 0, 0);
                            });
                        } else if now.timestamp() != s.last_list_refresh_sec && !s.alarms.is_empty() {
                            s.last_list_refresh_sec = now.timestamp();
                            refresh_alarm_listbox(s, now);
                        }

                        // 2. Check enabled prayer times for today
                        if !s.ringing {
                            let idx = s.city_idx.load(Ordering::SeqCst);
                            let city = CITIES.get(idx).unwrap_or(&CITIES[0]);
                            let sched = calculate_schedule(today, city);
                            let now_hm = now.format("%H:%M").to_string();
                            for (row_idx, (name, time)) in sched.rows().iter().enumerate() {
                                if s.enabled_prayers[row_idx]
                                    && time.format("%H:%M").to_string() == now_hm
                                    && s.last_triggered != Some((today, row_idx))
                                {
                                    s.last_triggered = Some((today, row_idx));
                                    s.ringing = true;
                                    let sound = current_sound_selection(s).unwrap_or(SoundSelection::Preset(SoundPreset::MelodiLucu));
                                    let lock_mode = s.overlay_lock;
                                    let ac_secs = s.overlay_auto_close_secs;
                                    let snd_rep = s.sound_repeats;
                                    let label = format!("Waktu {name} ({}) telah tiba!", city.name);
                                    if s.remind_repeats > 0 {
                                        s.alarms.push(CustomAlarm {
                                            target: now + chrono::Duration::minutes(1),
                                            label: format!("{label} (Pengingat #1)"),
                                            sound: sound.clone(),
                                            reminds_left: Some(s.remind_repeats - 1),
                                        });
                                        s.alarms.sort_by_key(|a| a.target);
                                        refresh_alarm_listbox(s, now);
                                    }
                                    let hwnd_val = hwnd as isize;
                                    set_text(s.status_lbl, &format!("Alarm {name} berbunyi!"));
                                    thread::spawn(move || {
                                        crate::trigger_alarm_themed_with_options(
                                            &label,
                                            sound,
                                            crate::overlay::OverlayTheme::Prayer,
                                            lock_mode,
                                            ac_secs,
                                            snd_rep,
                                            None,
                                        );
                                        PostMessageW(hwnd_val as HWND, WM_ALARM_DONE, 0, 0);
                                    });
                                    break;
                                }
                            }
                        }

                        InvalidateRect(hwnd, null(), 0);
                    }
                    0
                }
                WM_ALARM_DONE => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        s.ringing = false;
                        if s.pomodoro.active && s.pomodoro.pending_next {
                            s.pomodoro.pending_next = false;
                            let (next_phase, mins) = match s.pomodoro.phase {
                                PomodoroPhase::Focus => {
                                    if s.pomodoro.completed_focus % 4 == 0 {
                                        (PomodoroPhase::LongBreak, s.pomodoro.long_mins)
                                    } else {
                                        (PomodoroPhase::ShortBreak, s.pomodoro.short_mins)
                                    }
                                }
                                PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => {
                                    (PomodoroPhase::Focus, s.pomodoro.focus_mins)
                                }
                            };
                            let next_target = Local::now() + chrono::Duration::minutes(mins as i64);
                            s.pomodoro.phase = next_phase;
                            s.pomodoro.target = Some(next_target);
                            let phase_u8 = match next_phase {
                                PomodoroPhase::Focus => 0,
                                PomodoroPhase::ShortBreak => 1,
                                PomodoroPhase::LongBreak => 2,
                            };
                            s.pomodoro_shared.phase.store(phase_u8, Ordering::SeqCst);
                            s.pomodoro_shared.paused.store(false, Ordering::SeqCst);
                            s.pomodoro_shared.target_epoch.store(next_target.timestamp(), Ordering::SeqCst);
                        } else {
                            set_text(s.status_lbl, "Alarm selesai. Siap untuk jadwal berikutnya.");
                        }
                    }
                    0
                }
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        paint_main_ui(hdc, hwnd, &*state_ptr);
                    }
                    EndPaint(hwnd, &ps);
                    0
                }
                WM_DESTROY => {
                    KillTimer(hwnd, TIMER_ID);
                    remove_tray_icon(hwnd);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        stop_preview(s);
                        s.widget_open.store(false, Ordering::SeqCst);
                        s.pomodoro_shared.active.store(false, Ordering::SeqCst);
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

    unsafe fn paint_card(
        dc: *mut core::ffi::c_void,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) {
        unsafe {
            let brush = CreateSolidBrush(rgb(255, 255, 255));
            let pen = CreatePen(PS_SOLID as i32, 1, rgb(225, 232, 228));
            let ob = SelectObject(dc, brush);
            let op = SelectObject(dc, pen);
            RoundRect(dc, x, y, x + w, y + h, 14, 14);
            SelectObject(dc, op);
            SelectObject(dc, ob);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    unsafe fn paint_main_ui(hdc: *mut core::ffi::c_void, hwnd: HWND, state: &GuiState) {
        unsafe {
            let mut client: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client);
            let w = client.right - client.left;
            let h = client.bottom - client.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            // Left column white background
            let left_rect = RECT {
                left: 0,
                top: 0,
                right: LEFT_W,
                bottom: h,
            };
            let white_brush = CreateSolidBrush(rgb(255, 255, 255));
            FillRect(mem_dc, &left_rect, white_brush);
            DeleteObject(white_brush);

            // Right column soft mint-gray surface
            let right_rect = RECT {
                left: LEFT_W,
                top: 0,
                right: w,
                bottom: h,
            };
            let panel_brush = CreateSolidBrush(rgb(244, 247, 245));
            FillRect(mem_dc, &right_rect, panel_brush);
            DeleteObject(panel_brush);

            // Subtle vertical divider between columns
            let div_pen = CreatePen(PS_SOLID as i32, 1, rgb(226, 234, 230));
            let old_dpen = SelectObject(mem_dc, div_pen);
            MoveToEx(mem_dc, LEFT_W, 0, null_mut());
            LineTo(mem_dc, LEFT_W, h);
            SelectObject(mem_dc, old_dpen);
            DeleteObject(div_pen);

            // Right column cards
            let rx = LEFT_W + 20;
            let rw = w - rx - 18;
            paint_card(mem_dc, rx, 56, rw, 102);  // Card 1: Suara Alarm
            paint_card(mem_dc, rx, 170, rw, 154); // Card 2: Tambah Alarm
            paint_card(mem_dc, rx, 336, rw, 162); // Card 3: Daftar Alarm

            // Left column emerald header
            let header_rect = RECT {
                left: 0,
                top: 0,
                right: LEFT_W,
                bottom: HEADER_H,
            };
            let emerald_brush = CreateSolidBrush(rgb(20, 138, 101));
            FillRect(mem_dc, &header_rect, emerald_brush);
            DeleteObject(emerald_brush);

            let idx = state.city_idx.load(Ordering::SeqCst);
            let city = CITIES.get(idx).unwrap_or(&CITIES[0]);
            let now = Local::now();
            let sched = calculate_schedule(state.view_date, city);

            SetBkMode(mem_dc, TRANSPARENT as i32);
            let face = to_wide("Segoe UI");
            let font_big = CreateFontW(30, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_cd = CreateFontW(18, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_date = CreateFontW(17, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_row = CreateFontW(16, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_row_bold = CreateFontW(16, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_pill = CreateFontW(13, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());

            let prev_font = SelectObject(mem_dc, font_big);

            let mut active_row_idx = None;
            if let Ok((next_name, next_dt, r_idx)) = next_prayer_info(now, city) {
                if state.view_date == now.date_naive() {
                    active_row_idx = Some(r_idx);
                }
                SetTextColor(mem_dc, rgb(255, 255, 255));
                let mut prayer_rect = RECT {
                    left: 16,
                    top: 50,
                    right: LEFT_W - 16,
                    bottom: 90,
                };
                let mut prayer_w = to_wide(&format!("{next_name} {}", next_dt.format("%H:%M")));
                DrawTextW(mem_dc, prayer_w.as_mut_ptr(), -1, &mut prayer_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                let rem = next_dt.signed_duration_since(now).num_seconds().max(0);
                let rh = rem / 3600;
                let rm = (rem % 3600) / 60;
                let rs = rem % 60;
                SelectObject(mem_dc, font_cd);
                SetTextColor(mem_dc, rgb(214, 246, 233));
                let mut cd_rect = RECT {
                    left: 16,
                    top: 92,
                    right: LEFT_W - 16,
                    bottom: 122,
                };
                let mut cd_w = to_wide(&format!("- {rh:02} : {rm:02} : {rs:02}"));
                DrawTextW(mem_dc, cd_w.as_mut_ptr(), -1, &mut cd_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }

            // Date label between < and >
            SelectObject(mem_dc, font_date);
            SetTextColor(mem_dc, rgb(28, 44, 38));
            let mut date_rect = RECT {
                left: 60,
                top: DATE_BAR_Y,
                right: LEFT_W - 60,
                bottom: DATE_BAR_Y + 36,
            };
            let mut date_w = to_wide(&format_indonesian_date(state.view_date));
            DrawTextW(mem_dc, date_w.as_mut_ptr(), -1, &mut date_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

            // 8-row Prayer Table
            let line_pen = CreatePen(PS_SOLID as i32, 1, rgb(232, 238, 235));
            let rows = sched.rows();
            for (i, (name, time)) in rows.iter().enumerate() {
                let ry = TABLE_TOP_Y + (i as i32) * ROW_H;
                let is_active = active_row_idx == Some(i);

                if is_active {
                    let mint_brush = CreateSolidBrush(rgb(226, 246, 236));
                    let mint_pen = CreatePen(PS_SOLID as i32, 1, rgb(202, 235, 218));
                    let ob = SelectObject(mem_dc, mint_brush);
                    let op = SelectObject(mem_dc, mint_pen);
                    RoundRect(mem_dc, 14, ry + 2, LEFT_W - 14, ry + ROW_H - 2, 10, 10);
                    SelectObject(mem_dc, op);
                    SelectObject(mem_dc, ob);
                    DeleteObject(mint_pen);
                    DeleteObject(mint_brush);
                } else {
                    let old_pen = SelectObject(mem_dc, line_pen);
                    MoveToEx(mem_dc, 20, ry + ROW_H - 1, null_mut());
                    LineTo(mem_dc, LEFT_W - 20, ry + ROW_H - 1);
                    SelectObject(mem_dc, old_pen);
                }

                SelectObject(mem_dc, if is_active { font_row_bold } else { font_row });
                SetTextColor(mem_dc, if is_active { rgb(14, 102, 74) } else { rgb(45, 55, 52) });

                let mut name_rect = RECT {
                    left: 28,
                    top: ry,
                    right: 200,
                    bottom: ry + ROW_H,
                };
                let mut name_w = to_wide(name);
                DrawTextW(mem_dc, name_w.as_mut_ptr(), -1, &mut name_rect, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                let mut time_rect = RECT {
                    left: 210,
                    top: ry,
                    right: LEFT_W - 92,
                    bottom: ry + ROW_H,
                };
                let mut time_w = to_wide(&time.format("%H:%M").to_string());
                DrawTextW(mem_dc, time_w.as_mut_ptr(), -1, &mut time_rect, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);

                let enabled = state.enabled_prayers[i];
                let pill_color = if enabled { rgb(20, 138, 101) } else { rgb(216, 222, 220) };
                let pill_brush = CreateSolidBrush(pill_color);
                let pill_pen = CreatePen(PS_SOLID as i32, 1, pill_color);
                let op = SelectObject(mem_dc, pill_pen);
                let ob = SelectObject(mem_dc, pill_brush);
                let px1 = LEFT_W - 76;
                let py1 = ry + 8;
                let px2 = LEFT_W - 24;
                let py2 = ry + ROW_H - 8;
                RoundRect(mem_dc, px1, py1, px2, py2, 14, 14);
                SelectObject(mem_dc, ob);
                SelectObject(mem_dc, op);
                DeleteObject(pill_pen);
                DeleteObject(pill_brush);

                SelectObject(mem_dc, font_pill);
                SetTextColor(mem_dc, if enabled { rgb(255, 255, 255) } else { rgb(82, 92, 88) });
                let mut pill_rect = RECT {
                    left: px1,
                    top: py1,
                    right: px2,
                    bottom: py2,
                };
                let mut pill_w = to_wide(if enabled { "ON" } else { "OFF" });
                DrawTextW(mem_dc, pill_w.as_mut_ptr(), -1, &mut pill_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            }
            DeleteObject(line_pen);

            let _ = DT_END_ELLIPSIS;

            SelectObject(mem_dc, prev_font);
            DeleteObject(font_big);
            DeleteObject(font_cd);
            DeleteObject(font_date);
            DeleteObject(font_row);
            DeleteObject(font_row_bold);
            DeleteObject(font_pill);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
        }
    }
}

pub fn run() {
    #[cfg(target_os = "windows")]
    win32_gui::run();

    #[cfg(not(target_os = "windows"))]
    crate::run_interactive();
}
