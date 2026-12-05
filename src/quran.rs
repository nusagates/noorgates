use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub const SURAH_NAMES: &[(&str, u16)] = &[
    ("Al-Fatihah", 7), ("Al-Baqarah", 286), ("Ali 'Imran", 200), ("An-Nisa'", 176),
    ("Al-Ma'idah", 120), ("Al-An'am", 165), ("Al-A'raf", 206), ("Al-Anfal", 75),
    ("At-Taubah", 129), ("Yunus", 109), ("Hud", 123), ("Yusuf", 111),
    ("Ar-Ra'd", 43), ("Ibrahim", 52), ("Al-Hijr", 99), ("An-Nahl", 128),
    ("Al-Isra'", 111), ("Al-Kahf", 110), ("Maryam", 98), ("Taha", 135),
    ("Al-Anbiya'", 112), ("Al-Hajj", 78), ("Al-Mu'minun", 118), ("An-Nur", 64),
    ("Al-Furqan", 77), ("Asy-Syu'ara'", 227), ("An-Naml", 93), ("Al-Qasas", 88),
    ("Al-'Ankabut", 69), ("Ar-Rum", 60), ("Luqman", 34), ("As-Sajdah", 30),
    ("Al-Ahzab", 73), ("Saba'", 54), ("Fatir", 45), ("Yasin", 83),
    ("As-Saffat", 182), ("Sad", 88), ("Az-Zumar", 75), ("Gafir", 85),
    ("Fussilat", 54), ("Asy-Syura", 53), ("Az-Zukhruf", 89), ("Ad-Dukhan", 59),
    ("Al-Jasiyah", 37), ("Al-Ahqaf", 35), ("Muhammad", 38), ("Al-Fath", 29),
    ("Al-Hujurat", 18), ("Qaf", 45), ("Az-Zariyat", 60), ("At-Tur", 49),
    ("An-Najm", 62), ("Al-Qamar", 55), ("Ar-Rahman", 78), ("Al-Waqi'ah", 96),
    ("Al-Hadid", 29), ("Al-Mujadilah", 22), ("Al-Hasyr", 24), ("Al-Mumtahanah", 13),
    ("As-Saff", 14), ("Al-Jumu'ah", 11), ("Al-Munafiqun", 11), ("At-Tagabun", 18),
    ("At-Talaq", 12), ("At-Tahrim", 12), ("Al-Mulk", 30), ("Al-Qalam", 52),
    ("Al-Haqqah", 52), ("Al-Ma'arij", 44), ("Nuh", 28), ("Al-Jinn", 28),
    ("Al-Muzzammil", 20), ("Al-Muddassir", 56), ("Al-Qiyamah", 40), ("Al-Insan", 31),
    ("Al-Mursalat", 50), ("An-Naba'", 40), ("An-Nazi'at", 46), ("'Abasa", 42),
    ("At-Takwir", 29), ("Al-Infitar", 19), ("Al-Mutaffifin", 36), ("Al-Insyiqaq", 25),
    ("Al-Buruj", 22), ("At-Tariq", 17), ("Al-A'la", 19), ("Al-Gasyiyah", 26),
    ("Al-Fajr", 30), ("Al-Balad", 20), ("Asy-Syams", 15), ("Al-Lail", 21),
    ("Ad-Duha", 11), ("Asy-Syarh", 8), ("At-Tin", 8), ("Al-'Alaq", 19),
    ("Al-Qadr", 5), ("Al-Bayyinah", 8), ("Az-Zalzalah", 8), ("Al-'Adiyat", 11),
    ("Al-Qari'ah", 11), ("At-Takasur", 8), ("Al-'Asr", 3), ("Al-Humazah", 9),
    ("Al-Fil", 5), ("Quraisy", 4), ("Al-Ma'un", 7), ("Al-Kausar", 3),
    ("Al-Kafirun", 6), ("An-Nasr", 3), ("Al-Lahab", 5), ("Al-Ikhlas", 4),
    ("Al-Falaq", 5), ("An-Nas", 6),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ayah {
    pub number_in_surah: u16,
    #[serde(default)]
    pub page: u16,
    #[serde(default)]
    pub juz: u16,
    pub arabic_uthmani: String,
    pub translation_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurahData {
    pub number: u16,
    pub name: String,
    pub ayahs: Vec<Ayah>,
}

pub fn to_arabic_numerals(n: u16) -> String {
    n.to_string()
        .chars()
        .map(|c| match c {
            '0' => '٠',
            '1' => '١',
            '2' => '٢',
            '3' => '٣',
            '4' => '٤',
            '5' => '٥',
            '6' => '٦',
            '7' => '٧',
            '8' => '٨',
            '9' => '٩',
            _ => c,
        })
        .collect()
}

pub fn paginate_by_mushaf_page(ayahs: &[Ayah]) -> Vec<(u16, usize, usize)> {
    if ayahs.is_empty() {
        return Vec::new();
    }
    let mut pages = Vec::new();
    let mut start = 0;
    let mut cur_page = ayahs[0].page.max(1);

    for (i, ayah) in ayahs.iter().enumerate() {
        let p = ayah.page.max(1);
        if p != cur_page {
            pages.push((cur_page, start, i));
            cur_page = p;
            start = i;
        }
    }
    pages.push((cur_page, start, ayahs.len()));
    pages
}

fn build_page_flip_wav() -> Vec<u8> {
    let sample_rate: u32 = 22_050;
    let num_samples: usize = 3_900; // ~177ms soft paper swoosh
    let data_bytes = (num_samples * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);

    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // Mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    let mut seed: u32 = 0x1357_9BDF;
    let mut prev1 = 0.0f32;
    let mut prev2 = 0.0f32;
    for i in 0..num_samples {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = ((seed >> 16) as f32 / 32768.0) - 1.0;
        // Soft bandpass-like smoothing for paper rustle texture
        let smooth = 0.55 * white + 0.30 * prev1 - 0.15 * prev2;
        prev2 = prev1;
        prev1 = smooth;

        let t = i as f32 / num_samples as f32;
        let env = (t * std::f32::consts::PI).sin().powf(1.4);
        let sample = (smooth * env * 9_500.0).clamp(-32767.0, 32767.0) as i16;
        buf.extend_from_slice(&sample.to_le_bytes());
    }
    buf
}

fn cache_path(surah_num: u16) -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(base)
            .join("NoorGates")
            .join("quran_cache")
            .join(format!("surah_v2_{surah_num}.json")),
    )
}

fn fallback_al_fatihah() -> SurahData {
    SurahData {
        number: 1,
        name: "Al-Fatihah".to_string(),
        ayahs: vec![
            Ayah {
                number_in_surah: 1,
                page: 1,
                juz: 1,
                arabic_uthmani: "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".to_string(),
                translation_id: "Dengan nama Allah Yang Maha Pengasih, Maha Penyayang.".to_string(),
            },
            Ayah {
                number_in_surah: 2,
                page: 1,
                juz: 1,
                arabic_uthmani: "ٱلْحَمْدُ لِلَّهِ رَبِّ ٱلْعَٰلَمِينَ".to_string(),
                translation_id: "Segala puji bagi Allah, Tuhan seluruh alam,".to_string(),
            },
            Ayah {
                number_in_surah: 3,
                page: 1,
                juz: 1,
                arabic_uthmani: "ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".to_string(),
                translation_id: "Yang Maha Pengasih, Maha Penyayang,".to_string(),
            },
            Ayah {
                number_in_surah: 4,
                page: 1,
                juz: 1,
                arabic_uthmani: "مَٰلِكِ يَوْمِ ٱلدِّينِ".to_string(),
                translation_id: "Pemilik hari pembalasan.".to_string(),
            },
            Ayah {
                number_in_surah: 5,
                page: 1,
                juz: 1,
                arabic_uthmani: "إِيَّاكَ نَعْبُدُ وَإِيَّاكَ نَسْتَعِينُ".to_string(),
                translation_id: "Hanya kepada Engkaulah kami menyembah dan hanya kepada Engkaulah kami mohon pertolongan.".to_string(),
            },
            Ayah {
                number_in_surah: 6,
                page: 1,
                juz: 1,
                arabic_uthmani: "ٱهْدِنَا ٱلصِّرَٰطَ ٱلْمُسْتَقِيمَ".to_string(),
                translation_id: "Tunjukilah kami jalan yang lurus,".to_string(),
            },
            Ayah {
                number_in_surah: 7,
                page: 1,
                juz: 1,
                arabic_uthmani: "صِرَٰطَ ٱلَّذِينَ أَنْعَمْتَ عَلَيْهِمْ غَيْرِ ٱلْمَغْضُوبِ عَلَيْهِمْ وَلَا ٱلضَّآلِّينَ".to_string(),
                translation_id: "(yaitu) jalan orang-orang yang telah Engkau beri nikmat kepadanya; bukan (jalan) mereka yang dimurkai, dan bukan (pula jalan) mereka yang sesat.".to_string(),
            },
        ],
    }
}

#[derive(Deserialize)]
struct ApiResponse {
    data: Vec<ApiEdition>,
}

#[derive(Deserialize)]
struct ApiEdition {
    ayahs: Vec<ApiAyah>,
}

#[derive(Deserialize)]
struct ApiAyah {
    #[serde(rename = "numberInSurah")]
    number_in_surah: u16,
    #[serde(default)]
    page: u16,
    #[serde(default)]
    juz: u16,
    text: String,
}

pub fn load_surah(surah_num: u16) -> Result<SurahData, String> {
    if let Some(path) = cache_path(surah_num)
        && let Ok(raw) = fs::read_to_string(&path)
        && let Ok(cached) = serde_json::from_str::<SurahData>(&raw)
    {
        return Ok(cached);
    }

    match fetch_surah_from_api(surah_num) {
        Ok(data) => {
            if let Some(path) = cache_path(surah_num) {
                if let Some(parent) = path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if let Ok(json) = serde_json::to_string(&data) {
                    let _ = fs::write(path, json);
                }
            }
            Ok(data)
        }
        Err(err) => {
            if surah_num == 1 {
                Ok(fallback_al_fatihah())
            } else {
                Err(err)
            }
        }
    }
}

fn fetch_surah_from_api(surah_num: u16) -> Result<SurahData, String> {
    #[cfg(target_os = "windows")]
    {
        let body = winhttp_get("api.alquran.cloud", &format!("/v1/surah/{surah_num}/editions/quran-uthmani,id.indonesian"))?;
        let parsed: ApiResponse = serde_json::from_str(&body)
            .map_err(|e| format!("Gagal memproses data Al-Qur'an: {e}"))?;
        if parsed.data.len() < 2 {
            return Err("Data Al-Qur'an tidak lengkap.".to_string());
        }
        let uthmani = &parsed.data[0].ayahs;
        let indo = &parsed.data[1].ayahs;
        let mut ayahs = Vec::with_capacity(uthmani.len());
        for (i, u_ayah) in uthmani.iter().enumerate() {
            let trans = indo.get(i).map(|a| a.text.clone()).unwrap_or_default();
            let mut ar_text = u_ayah.text.clone();
            if i == 0 && surah_num != 1 && surah_num != 9 {
                const BISM: &str = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";
                if let Some(stripped) = ar_text.strip_prefix(BISM) {
                    ar_text = stripped.trim_start().to_string();
                }
            }
            ayahs.push(Ayah {
                number_in_surah: u_ayah.number_in_surah,
                page: u_ayah.page,
                juz: u_ayah.juz,
                arabic_uthmani: ar_text,
                translation_id: trans,
            });
        }
        let name = SURAH_NAMES
            .get((surah_num as usize).saturating_sub(1))
            .map(|(n, _)| (*n).to_string())
            .unwrap_or_else(|| format!("Surah {surah_num}"));
        Ok(SurahData {
            number: surah_num,
            name,
            ayahs,
        })
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = surah_num;
        Err("Hanya didukung di Windows.".to_string())
    }
}

#[cfg(target_os = "windows")]
fn winhttp_get(host: &str, path: &str) -> Result<String, String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WinHttpCloseHandle, WinHttpConnect,
        WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest,
    };

    let to_wide = |s: &str| -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() };

    unsafe {
        let agent = to_wide("NoorGates/1.0");
        let h_session = WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0);
        if h_session.is_null() {
            return Err("Gagal menginisialisasi koneksi internet.".to_string());
        }

        let w_host = to_wide(host);
        let h_connect = WinHttpConnect(h_session, w_host.as_ptr(), 443, 0);
        if h_connect.is_null() {
            WinHttpCloseHandle(h_session);
            return Err("Gagal terhubung ke server Al-Qur'an.".to_string());
        }

        let w_get = to_wide("GET");
        let w_path = to_wide(path);
        let h_req = WinHttpOpenRequest(
            h_connect,
            w_get.as_ptr(),
            w_path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_req.is_null() {
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Gagal membuat permintaan HTTP.".to_string());
        }

        let ok_send = WinHttpSendRequest(h_req, null(), 0, null(), 0, 0, 0);
        let ok_recv = if ok_send != 0 {
            WinHttpReceiveResponse(h_req, null_mut())
        } else {
            0
        };

        if ok_recv == 0 {
            WinHttpCloseHandle(h_req);
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Tidak ada koneksi internet untuk mengunduh surah ini.".to_string());
        }

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(h_req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read: u32 = 0;
            if WinHttpReadData(h_req, chunk.as_mut_ptr() as *mut _, avail, &mut read) == 0 || read == 0 {
                break;
            }
            body.extend_from_slice(&chunk[..read as usize]);
        }

        WinHttpCloseHandle(h_req);
        WinHttpCloseHandle(h_connect);
        WinHttpCloseHandle(h_session);

        String::from_utf8(body).map_err(|_| "Respons server bukan UTF-8 valid.".to_string())
    }
}

#[cfg(target_os = "windows")]
mod win32_quran {
    use super::{Ayah, SURAH_NAMES, SurahData, build_page_flip_wav, load_surah, paginate_by_mushaf_page, to_arabic_numerals};
    use serde::{Deserialize, Serialize};
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::fs;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        ALTERNATE, BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
        CreatePen, CreatePolygonRgn, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW,
        EndPaint, ExtTextOutW, FillRect, GetTextExtentPoint32W, InvalidateRect, LineTo, MoveToEx,
        PAINTSTRUCT, PS_SOLID, PlgBlt, Polygon, RoundRect, SelectClipRgn, SelectObject, SetBkMode,
        SetTextAlign, SetTextColor, SetTextJustification, DT_CALCRECT, DT_CENTER, DT_LEFT,
        DT_NOPREFIX, DT_RIGHT, DT_RTLREADING, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
        ETO_RTLREADING, FW_BOLD, FW_NORMAL, HBRUSH, SRCCOPY, TA_RIGHT, TA_TOP, TRANSPARENT,
    };
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Controls::SetScrollInfo;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, ReleaseCapture, SetCapture};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
        DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW, GetScrollInfo,
        GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, LoadIconW, MSG,
        PostMessageW, PostQuitMessage, RegisterClassW, SCROLLINFO, SendMessageW, SetTimer,
        SetWindowLongPtrW, SetWindowTextW, ShowWindow, TrackPopupMenu, TranslateMessage,
        BS_PUSHBUTTON, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, IDC_ARROW, IDI_APPLICATION,
        MF_STRING, SB_LINEDOWN, SB_LINEUP, SB_PAGEDOWN, SB_PAGEUP, SB_THUMBTRACK, SB_VERT,
        SIF_ALL, SIF_PAGE, SIF_POS, SIF_RANGE, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE, SW_SHOW,
        TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN, WM_APP, WM_COMMAND, WM_CREATE,
        WM_CTLCOLORDLG, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
        WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCREATE, WM_PAINT, WM_RBUTTONUP, WM_SETFONT, WM_SIZE,
        WM_TIMER, WM_VSCROLL, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
        WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
    };

    const WIN_W: i32 = 1040;
    const WIN_H: i32 = 740;
    const TOP_BAR_H: i32 = 58;
    const WM_SURAH_LOADED: u32 = WM_APP + 10;
    const WM_NEXT_SURAH_LOADED: u32 = WM_APP + 11;
    const ANIM_TIMER_ID: usize = 2;

    const VK_LEFT: u16 = 0x25;
    const VK_RIGHT: u16 = 0x27;

    const CBS_DROPDOWNLIST: u32 = 0x0003;
    const CB_ADDSTRING: u32 = 0x0143;
    const CB_GETCURSEL: u32 = 0x0147;
    const CB_SETCURSEL: u32 = 0x014E;
    const CBN_SELCHANGE: u32 = 1;

    const ID_COMBO_SURAH: i32 = 401;
    const ID_BTN_PREV_SURAH: i32 = 402;
    const ID_BTN_NEXT_SURAH: i32 = 403;
    const ID_BTN_MODE: i32 = 404;
    const ID_BTN_SOUND: i32 = 405;
    const ID_BTN_TAJWID: i32 = 407;
    const ID_BTN_TAJWID_INFO: i32 = 408;
    const ID_BTN_TOGGLE_TRANS: i32 = 406;
    const ID_BTN_STYLE: i32 = 409;
    const ID_BTN_BOOKMARK: i32 = 410;

    #[derive(Debug, Clone, Serialize, Deserialize, Default)]
    struct QuranBookmark {
        surah: u16,
        page: usize,
        kudus_style: bool,
        mushaf_mode: bool,
        #[serde(default)]
        pinned_surah: Option<u16>,
        #[serde(default)]
        pinned_page: Option<usize>,
        #[serde(default)]
        pinned_ayah: Option<u16>,
    }

    fn bookmark_file_path() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("NoorGates")
            .join("quran_bookmark.json")
    }

    fn load_bookmark() -> Option<QuranBookmark> {
        let p = bookmark_file_path();
        let raw = fs::read_to_string(p).ok()?;
        let bm: QuranBookmark = serde_json::from_str(&raw).ok()?;
        if (1..=114).contains(&bm.surah) {
            Some(bm)
        } else {
            None
        }
    }

    fn save_bookmark(state: &QuranWinState) {
        let p = bookmark_file_path();
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let bm = QuranBookmark {
            surah: state.current_surah,
            page: state.current_page,
            kudus_style: state.kudus_style,
            mushaf_mode: state.mushaf_mode,
            pinned_surah: state.pinned_bookmark.map(|x| x.0),
            pinned_page: state.pinned_bookmark.map(|x| x.1),
            pinned_ayah: state.pinned_bookmark.and_then(|x| x.2),
        };
        if let Ok(json) = serde_json::to_string_pretty(&bm) {
            let _ = fs::write(p, json);
        }
    }

    struct QuranWinState {
        is_open: Arc<AtomicBool>,
        bg_brush: HBRUSH,
        font_ui: *mut core::ffi::c_void,
        font_bold: *mut core::ffi::c_void,
        combo_surah: HWND,
        btn_prev: HWND,
        btn_next: HWND,
        btn_mode: HWND,
        btn_sound: HWND,
        btn_tajwid: HWND,
        btn_tajwid_info: HWND,
        btn_trans: HWND,
        btn_style: HWND,
        btn_bookmark: HWND,
        current_surah: u16,
        mushaf_mode: bool,
        kudus_style: bool,
        resume_page: Option<usize>,
        pinned_bookmark: Option<(u16, usize, Option<u16>)>,
        rendered_token_hits: RefCell<Vec<(RECT, usize, u16)>>,
        sound_on: bool,
        tajwid_on: bool,
        show_translation: bool,
        loading: bool,
        error_msg: Option<String>,
        surah_data: Option<SurahData>,
        pages: Vec<(u16, usize, usize)>,
        next_surah_cache: Option<(u16, SurahData, Vec<(u16, usize, usize)>)>,
        prev_surah_snapshot: Option<(SurahData, Vec<(u16, usize, usize)>, usize)>,
        current_page: usize,
        open_at_last_page: bool,
        scroll_y: i32,
        total_content_h: i32,
        flip_wav: Vec<u8>,
        anim_started: Option<Instant>,
        anim_start_t: f32,
        anim_dir: i32, // 1 = next, -1 = prev
        prev_page_before_flip: usize,
        pending_flip_dir: i32,
        hover_corner: i32, // 0=none, 1=bot-left, 2=top-left, -1=bot-right, -2=top-right
        active_corner: i32,
        dragging_dir: i32, // 0 = none, 1 = next, -1 = prev
        drag_progress: f32,
        drag_start_x: i32,
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    pub fn show(is_open: Arc<AtomicBool>) {
        if is_open.swap(true, Ordering::SeqCst) {
            return;
        }

        unsafe {
            let hinstance = GetModuleHandleW(null());
            let class_name = to_wide("NoorGatesQuranReader");
            let bg_brush = CreateSolidBrush(rgb(253, 249, 238));
            let icon = LoadIconW(hinstance, 1 as *const u16);
            let app_icon = if icon.is_null() {
                LoadIconW(null_mut(), IDI_APPLICATION)
            } else {
                icon
            };

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: app_icon,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: bg_brush,
                lpszMenuName: null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let x = ((sw - WIN_W) / 2).max(0);
            let y = ((sh - WIN_H) / 2).max(0);

            let face = to_wide("Segoe UI");
            let font_ui = CreateFontW(15, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());
            let font_bold = CreateFontW(16, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face.as_ptr());

            let state = Box::new(QuranWinState {
                is_open: Arc::clone(&is_open),
                bg_brush,
                font_ui,
                font_bold,
                combo_surah: null_mut(),
                btn_prev: null_mut(),
                btn_next: null_mut(),
                btn_mode: null_mut(),
                btn_sound: null_mut(),
                btn_tajwid: null_mut(),
                btn_tajwid_info: null_mut(),
                btn_trans: null_mut(),
                btn_style: null_mut(),
                btn_bookmark: null_mut(),
                current_surah: 1,
                mushaf_mode: true,
                kudus_style: false, // Default: Mushaf Mode
                resume_page: None,
                pinned_bookmark: None,
                rendered_token_hits: RefCell::new(Vec::new()),
                sound_on: true,
                tajwid_on: true,
                show_translation: true,
                loading: true,
                error_msg: None,
                surah_data: None,
                pages: Vec::new(),
                next_surah_cache: None,
                prev_surah_snapshot: None,
                current_page: 0,
                open_at_last_page: false,
                scroll_y: 0,
                total_content_h: 600,
                flip_wav: build_page_flip_wav(),
                anim_started: None,
                anim_start_t: 0.0,
                anim_dir: 1,
                prev_page_before_flip: 0,
                pending_flip_dir: 0,
                hover_corner: 0,
                active_corner: 0,
                dragging_dir: 0,
                drag_progress: 0.0,
                drag_start_x: 0,
            });
            let state_ptr = Box::into_raw(state);

            let title = to_wide(crate::i18n::tr("qr.title"));
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VSCROLL | WS_VISIBLE | WS_CLIPCHILDREN,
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
                DeleteObject(font_ui);
                DeleteObject(font_bold);
                DeleteObject(bg_brush);
                is_open.store(false, Ordering::SeqCst);
                return;
            }

            ShowWindow(hwnd, SW_SHOW);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            DeleteObject(font_ui);
            DeleteObject(font_bold);
            DeleteObject(bg_brush);
        }
    }

    unsafe fn update_bookmark_btn_label(s: &QuranWinState) {
        unsafe {
            let is_en = crate::i18n::current_lang() == crate::i18n::Lang::En;
            let lbl = match s.pinned_bookmark {
                Some((ps, _pp, Some(pa))) => {
                    if is_en {
                        format!("★ Surah {ps}:{pa}")
                    } else {
                        format!("★ QS {ps}:{pa}")
                    }
                }
                Some((ps, _pp, None)) => {
                    if is_en {
                        format!("★ Surah {ps}")
                    } else {
                        format!("★ QS {ps}")
                    }
                }
                None => crate::i18n::tr("qr.bookmark").to_string(),
            };
            let w_lbl = to_wide(&lbl);
            SetWindowTextW(s.btn_bookmark, w_lbl.as_ptr());
        }
    }

    fn is_two_page_spread(w: i32, h: i32) -> bool {
        let avail_h = (h - TOP_BAR_H - 70).max(300);
        let single_w = ((avail_h as f32) * 0.70).round() as i32;
        w >= single_w * 2 + 90
    }

    fn go_next_page(hwnd: HWND, state: &mut QuranWinState, step: usize) {
        if state.current_page + step < state.pages.len() {
            state.prev_surah_snapshot = None;
            let np = state.current_page + step;
            trigger_page_flip(hwnd, state, np, 1);
        } else if state.current_surah < 114 {
            if state.sound_on {
                unsafe {
                    PlaySoundW(
                        state.flip_wav.as_ptr() as *const u16,
                        null_mut(),
                        SND_MEMORY | SND_ASYNC,
                    );
                }
            }
            let next_s = state.current_surah + 1;
            if let Some((ns, nd, np)) = state.next_surah_cache.take()
                && ns == next_s
            {
                // Preloaded next surah is ready: switch seamlessly with zero loading flash!
                if let Some(cur_d) = state.surah_data.take() {
                    let cur_p = std::mem::take(&mut state.pages);
                    state.prev_surah_snapshot = Some((cur_d, cur_p, state.current_page));
                }
                state.current_surah = next_s;
                state.surah_data = Some(nd);
                state.pages = np;
                state.current_page = 0;
                state.prev_page_before_flip = 0;
                state.scroll_y = 0;
                state.anim_dir = 1;
                state.anim_started = Some(Instant::now());
                unsafe {
                    SendMessageW(state.combo_surah, CB_SETCURSEL, (next_s - 1) as usize, 0);
                    SetTimer(hwnd, ANIM_TIMER_ID, 16, None);
                    InvalidateRect(hwnd, null(), 0);
                }
                if next_s < 114 {
                    let preload_num = next_s + 1;
                    let hwnd_val = hwnd as isize;
                    thread::spawn(move || {
                        if let Ok(ndata) = load_surah(preload_num) {
                            let ptr = Box::into_raw(Box::new((preload_num, ndata)));
                            unsafe {
                                PostMessageW(hwnd_val as HWND, WM_NEXT_SURAH_LOADED, 0, ptr as isize);
                            }
                        }
                    });
                }
                return;
            }
            state.open_at_last_page = false;
            state.pending_flip_dir = 1;
            unsafe {
                SendMessageW(state.combo_surah, CB_SETCURSEL, (next_s - 1) as usize, 0);
            }
            start_load_surah(hwnd, state, next_s);
        }
    }

    fn go_prev_page(hwnd: HWND, state: &mut QuranWinState, step: usize) {
        if state.current_page > 0 {
            let pp = state.current_page.saturating_sub(step);
            trigger_page_flip(hwnd, state, pp, -1);
        } else if state.current_surah > 1 {
            if state.sound_on {
                unsafe {
                    PlaySoundW(
                        state.flip_wav.as_ptr() as *const u16,
                        null_mut(),
                        SND_MEMORY | SND_ASYNC,
                    );
                }
            }
            let prev_s = state.current_surah - 1;
            state.open_at_last_page = true;
            state.pending_flip_dir = -1;
            unsafe {
                SendMessageW(state.combo_surah, CB_SETCURSEL, (prev_s - 1) as usize, 0);
            }
            start_load_surah(hwnd, state, prev_s);
        }
    }

    fn page_bounds(w: i32, h: i32) -> (i32, i32, i32, i32, i32, i32, bool) {
        let fy1 = TOP_BAR_H + 16;
        let fy2 = h - 54;
        let avail_h = (fy2 - fy1).max(300);
        let page_w = ((avail_h as f32) * 0.70).round() as i32;
        let two_page = is_two_page_spread(w, h);
        if two_page {
            let gap = 12;
            let total_w = page_w * 2 + gap;
            let start_x = ((w - total_w) / 2).max(20);
            let lx1 = start_x;
            let rx2 = start_x + total_w;
            (lx1, fy1, rx2, fy2, page_w, gap, true)
        } else {
            let clamped_w = page_w.min(w - 48);
            let fx1 = (w - clamped_w) / 2;
            let fx2 = fx1 + clamped_w;
            (fx1, fy1, fx2, fy2, clamped_w, 0, false)
        }
    }

    fn hit_test_corner(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        state: &QuranWinState,
    ) -> i32 {
        let (bx1, fy1, bx2, fy2, page_w, gap, two_page) = page_bounds(w, h);
        let step = if two_page { 2 } else { 1 };
        let has_next = state.current_page + step < state.pages.len() || state.current_surah < 114;
        let has_prev = state.current_page > 0 || state.current_surah > 1;

        // If 2-page mode is active and only 1 page exists on this surah:
        // Surah 1 (Al-Fatihah) sits on the left sheet (bx1..bx1+page_w); other trailing single pages sit on the right sheet.
        let left_edge = if two_page && state.current_page + 1 >= state.pages.len() && state.current_surah != 1 {
            bx1 + page_w + gap
        } else {
            bx1
        };
        let right_edge = bx2;
        let hit = 74;

        if has_next && x >= left_edge && x <= left_edge + hit {
            if y >= fy2 - hit && y <= fy2 {
                return 1; // Bottom-left
            }
            if y >= fy1 && y <= fy1 + hit {
                return 2; // Top-left
            }
        }
        if has_prev && x >= right_edge - hit && x <= right_edge {
            if y >= fy2 - hit && y <= fy2 {
                return -1; // Bottom-right
            }
            if y >= fy1 && y <= fy1 + hit {
                return -2; // Top-right
            }
        }
        0
    }

    fn trigger_page_flip(hwnd: HWND, state: &mut QuranWinState, new_page: usize, dir: i32) {
        if new_page >= state.pages.len() || new_page == state.current_page {
            return;
        }
        state.prev_page_before_flip = state.current_page;
        state.current_page = new_page;
        state.anim_dir = dir;
        state.anim_started = Some(Instant::now());
        if state.sound_on {
            unsafe {
                PlaySoundW(
                    state.flip_wav.as_ptr() as *const u16,
                    null_mut(),
                    SND_MEMORY | SND_ASYNC,
                );
            }
        }
        unsafe {
            SetTimer(hwnd, ANIM_TIMER_ID, 16, None);
            InvalidateRect(hwnd, null(), 0);
        }
    }

    fn start_load_surah(hwnd: HWND, state: &mut QuranWinState, surah_num: u16) {
        state.current_surah = surah_num;
        state.loading = true;
        state.error_msg = None;
        state.surah_data = None;
        state.pages.clear();
        state.current_page = 0;
        state.scroll_y = 0;
        state.anim_started = None;
        unsafe {
            InvalidateRect(hwnd, null(), 0);
        }

        let hwnd_val = hwnd as isize;
        thread::spawn(move || {
            let res = Box::new((surah_num, load_surah(surah_num)));
            let ptr = Box::into_raw(res);
            unsafe {
                PostMessageW(hwnd_val as HWND, WM_SURAH_LOADED, 0, ptr as isize);
            }
        });
    }

    unsafe fn update_scrollbar(hwnd: HWND, state: &mut QuranWinState) {
        unsafe {
            if state.mushaf_mode {
                let si = SCROLLINFO {
                    cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                    fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
                    nMin: 0,
                    nMax: 0,
                    nPage: 0,
                    nPos: 0,
                    nTrackPos: 0,
                };
                SetScrollInfo(hwnd, SB_VERT, &si, 1);
                return;
            }
            let mut client: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client);
            let view_h = (client.bottom - client.top - TOP_BAR_H).max(100);
            let max_scroll = (state.total_content_h - view_h).max(0);
            state.scroll_y = state.scroll_y.clamp(0, max_scroll);

            let si = SCROLLINFO {
                cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
                nMin: 0,
                nMax: state.total_content_h.max(view_h),
                nPage: view_h as u32,
                nPos: state.scroll_y,
                nTrackPos: 0,
            };
            SetScrollInfo(hwnd, SB_VERT, &si, 1);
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
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        s.btn_prev = create_child(hwnd, "BUTTON", "<", BS_PUSHBUTTON as u32 | WS_TABSTOP, 14, 14, 32, 30, ID_BTN_PREV_SURAH);
                        SendMessageW(s.btn_prev, WM_SETFONT, s.font_bold as usize, 1);

                        s.combo_surah = create_child(
                            hwnd,
                            "COMBOBOX",
                            "",
                            CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                            50,
                            15,
                            236,
                            360,
                            ID_COMBO_SURAH,
                        );
                        SendMessageW(s.combo_surah, WM_SETFONT, s.font_ui as usize, 1);
                        for (i, (name, count)) in SURAH_NAMES.iter().enumerate() {
                            let w_item = to_wide(&format!("{}. {name} ({count})", i + 1));
                            SendMessageW(s.combo_surah, CB_ADDSTRING, 0, w_item.as_ptr() as isize);
                        }
                        SendMessageW(s.combo_surah, CB_SETCURSEL, 0, 0);

                        s.btn_next = create_child(hwnd, "BUTTON", ">", BS_PUSHBUTTON as u32 | WS_TABSTOP, 290, 14, 32, 30, ID_BTN_NEXT_SURAH);
                        SendMessageW(s.btn_next, WM_SETFONT, s.font_bold as usize, 1);

                        s.btn_mode = create_child(
                            hwnd,
                            "BUTTON",
                            crate::i18n::tr("qr.mode_mushaf"),
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            330,
                            14,
                            112,
                            30,
                            ID_BTN_MODE,
                        );
                        SendMessageW(s.btn_mode, WM_SETFONT, s.font_ui as usize, 1);

                        s.btn_sound = create_child(
                            hwnd,
                            "BUTTON",
                            crate::i18n::tr("qr.sound_on"),
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            448,
                            14,
                            84,
                            30,
                            ID_BTN_SOUND,
                        );
                        SendMessageW(s.btn_sound, WM_SETFONT, s.font_ui as usize, 1);

                        s.btn_tajwid = create_child(
                            hwnd,
                            "BUTTON",
                            crate::i18n::tr("qr.tajwid_on"),
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            538,
                            14,
                            92,
                            30,
                            ID_BTN_TAJWID,
                        );
                        SendMessageW(s.btn_tajwid, WM_SETFONT, s.font_ui as usize, 1);

                        s.btn_tajwid_info = create_child(
                            hwnd,
                            "BUTTON",
                            "?",
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            634,
                            14,
                            28,
                            30,
                            ID_BTN_TAJWID_INFO,
                        );
                        SendMessageW(s.btn_tajwid_info, WM_SETFONT, s.font_bold as usize, 1);

                        s.btn_trans = create_child(
                            hwnd,
                            "BUTTON",
                            crate::i18n::tr("qr.trans_on"),
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            668,
                            14,
                            116,
                            30,
                            ID_BTN_TOGGLE_TRANS,
                        );
                        SendMessageW(s.btn_trans, WM_SETFONT, s.font_ui as usize, 1);

                        s.btn_style = create_child(
                            hwnd,
                            "BUTTON",
                            crate::i18n::tr("qr.style_madinah"),
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            668,
                            14,
                            104,
                            30,
                            ID_BTN_STYLE,
                        );
                        SendMessageW(s.btn_style, WM_SETFONT, s.font_ui as usize, 1);

                        s.btn_bookmark = create_child(
                            hwnd,
                            "BUTTON",
                            crate::i18n::tr("qr.bookmark"),
                            BS_PUSHBUTTON as u32 | WS_TABSTOP,
                            778,
                            14,
                            116,
                            30,
                            ID_BTN_BOOKMARK,
                        );
                        SendMessageW(s.btn_bookmark, WM_SETFONT, s.font_ui as usize, 1);

                        if let Some(bm) = load_bookmark() {
                            s.kudus_style = bm.kudus_style;
                            s.mushaf_mode = bm.mushaf_mode;
                            s.resume_page = Some(bm.page);
                            if let (Some(ps), Some(pp)) = (bm.pinned_surah, bm.pinned_page) {
                                s.pinned_bookmark = Some((ps, pp, bm.pinned_ayah));
                            }
                            update_bookmark_btn_label(s);
                            let w_style = to_wide(if s.kudus_style {
                                crate::i18n::tr("qr.style_kudus")
                            } else {
                                crate::i18n::tr("qr.style_madinah")
                            });
                            SetWindowTextW(s.btn_style, w_style.as_ptr());
                            let w_mode = to_wide(if s.mushaf_mode {
                                crate::i18n::tr("qr.mode_mushaf")
                            } else {
                                crate::i18n::tr("qr.mode_lines")
                            });
                            SetWindowTextW(s.btn_mode, w_mode.as_ptr());
                            SendMessageW(s.combo_surah, CB_SETCURSEL, (bm.surah - 1) as usize, 0);
                            ShowWindow(s.btn_trans, if s.mushaf_mode { SW_HIDE } else { SW_SHOW });
                            ShowWindow(s.btn_style, if s.mushaf_mode { SW_SHOW } else { SW_HIDE });
                            ShowWindow(s.btn_bookmark, if s.mushaf_mode { SW_SHOW } else { SW_HIDE });
                            start_load_surah(hwnd, s, bm.surah);
                        } else {
                            ShowWindow(s.btn_trans, SW_HIDE);
                            start_load_surah(hwnd, s, 1);
                        }
                    }
                    0
                }
                WM_ERASEBKGND => 1,
                WM_CTLCOLORDLG => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        return (*state_ptr).bg_brush as isize;
                    }
                    0
                }
                WM_SIZE => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        update_scrollbar(hwnd, &mut *state_ptr);
                        InvalidateRect(hwnd, null(), 0);
                    }
                    0
                }
                WM_TIMER => {
                    if wparam == ANIM_TIMER_ID {
                        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                        if !state_ptr.is_null() {
                            let s = &mut *state_ptr;
                            if let Some(started) = s.anim_started {
                                if started.elapsed().as_secs_f32() >= 0.75 {
                                    s.anim_started = None;
                                    s.anim_start_t = 0.0;
                                    s.active_corner = 0;
                                    s.prev_surah_snapshot = None;
                                    KillTimer(hwnd, ANIM_TIMER_ID);
                                }
                                InvalidateRect(hwnd, null(), 0);
                            } else {
                                KillTimer(hwnd, ANIM_TIMER_ID);
                            }
                        }
                    }
                    0
                }
                WM_RBUTTONUP => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        if s.mushaf_mode && !s.pages.is_empty() {
                            let px = (lparam & 0xFFFF) as i16 as i32;
                            let py = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                            let hit = s
                                .rendered_token_hits
                                .borrow()
                                .iter()
                                .find(|(r, _, _)| px >= r.left && px <= r.right && py >= r.top && py <= r.bottom)
                                .map(|&(_, pi, ay)| (pi, ay));

                            let menu = CreatePopupMenu();
                            if let Some((pi, ay)) = hit {
                                let w_ay = to_wide(&format!("{} (QS {}:{ay})", crate::i18n::tr("qr.ctx_mark_ayah"), s.current_surah));
                                AppendMenuW(menu, MF_STRING, 1, w_ay.as_ptr());
                                let mp = s.pages.get(pi).map(|p| p.0).unwrap_or(1);
                                let w_pg = to_wide(&format!("{} (Hal. {mp})", crate::i18n::tr("qr.ctx_mark_page")));
                                AppendMenuW(menu, MF_STRING, 2, w_pg.as_ptr());
                            } else {
                                let mp = s.pages.get(s.current_page).map(|p| p.0).unwrap_or(1);
                                let w_pg = to_wide(&format!("{} (Hal. {mp})", crate::i18n::tr("qr.ctx_mark_page")));
                                AppendMenuW(menu, MF_STRING, 2, w_pg.as_ptr());
                            }
                            if s.pinned_bookmark.is_some() {
                                let w_clr = to_wide(crate::i18n::tr("qr.ctx_clear"));
                                AppendMenuW(menu, MF_STRING, 3, w_clr.as_ptr());
                            }

                            let mut pt = POINT { x: 0, y: 0 };
                            GetCursorPos(&mut pt);
                            let cmd = TrackPopupMenu(
                                menu,
                                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                                pt.x,
                                pt.y,
                                0,
                                hwnd,
                                null(),
                            );
                            DestroyMenu(menu);

                            match cmd {
                                1 => {
                                    if let Some((pi, ay)) = hit {
                                        s.pinned_bookmark = Some((s.current_surah, pi, Some(ay)));
                                        save_bookmark(s);
                                        update_bookmark_btn_label(s);
                                        InvalidateRect(hwnd, null(), 0);
                                    }
                                }
                                2 => {
                                    let pi = hit.map(|h| h.0).unwrap_or(s.current_page);
                                    s.pinned_bookmark = Some((s.current_surah, pi, None));
                                    save_bookmark(s);
                                    update_bookmark_btn_label(s);
                                    InvalidateRect(hwnd, null(), 0);
                                }
                                3 => {
                                    s.pinned_bookmark = None;
                                    save_bookmark(s);
                                    update_bookmark_btn_label(s);
                                    InvalidateRect(hwnd, null(), 0);
                                }
                                _ => {}
                            }
                        }
                    }
                    0
                }
                WM_LBUTTONDOWN => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        if s.mushaf_mode && !s.pages.is_empty() {
                            let mut client: RECT = std::mem::zeroed();
                            GetClientRect(hwnd, &mut client);
                            let w = client.right - client.left;
                            let h = client.bottom - client.top;
                            let (_, _, _, _, _, _, two_page) = page_bounds(w, h);
                            let step = if two_page { 2 } else { 1 };
                            let x = (lparam & 0xFFFF) as i16 as i32;
                            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;

                            let corner = hit_test_corner(x, y, w, h, s);
                            if corner != 0 {
                                s.hover_corner = 0;
                                s.active_corner = corner;
                                s.dragging_dir = if corner > 0 { 1 } else { -1 };
                                s.drag_progress = 0.06;
                                s.drag_start_x = x;
                                SetCapture(hwnd);
                                InvalidateRect(hwnd, null(), 0);
                            } else if y >= h - 46 && y <= h - 12 {
                                if x >= 28 && x <= 195 {
                                    go_next_page(hwnd, s, step);
                                } else if x >= w - 195 && x <= w - 28 {
                                    go_prev_page(hwnd, s, step);
                                }
                            }
                        }
                    }
                    0
                }
                WM_MOUSEMOVE => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        if s.mushaf_mode && !s.pages.is_empty() {
                            let mut client: RECT = std::mem::zeroed();
                            GetClientRect(hwnd, &mut client);
                            let w = client.right - client.left;
                            let h = client.bottom - client.top;
                            let (_, _, _, _, page_w, _, _) = page_bounds(w, h);
                            let x = (lparam & 0xFFFF) as i16 as i32;
                            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;

                            if s.dragging_dir != 0 {
                                let span = (page_w as f32).max(150.0);
                                let raw = if s.dragging_dir > 0 {
                                    (x - s.drag_start_x) as f32 / span
                                } else {
                                    (s.drag_start_x - x) as f32 / span
                                };
                                if raw >= 0.92 {
                                    ReleaseCapture();
                                    let dir = s.dragging_dir;
                                    s.dragging_dir = 0;
                                    s.drag_progress = 0.0;
                                    s.hover_corner = 0;
                                    s.anim_start_t = 0.78;
                                    let step = if is_two_page_spread(w, h) { 2 } else { 1 };
                                    if dir > 0 {
                                        go_next_page(hwnd, s, step);
                                    } else {
                                        go_prev_page(hwnd, s, step);
                                    }
                                } else {
                                    s.drag_progress = raw.clamp(0.05, 0.91);
                                }
                                InvalidateRect(hwnd, null(), 0);
                            } else {
                                let new_hover = hit_test_corner(x, y, w, h, s);
                                if new_hover != s.hover_corner {
                                    s.hover_corner = new_hover;
                                    InvalidateRect(hwnd, null(), 0);
                                }
                            }
                        }
                    }
                    0
                }
                WM_LBUTTONUP => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        if s.dragging_dir != 0 {
                            ReleaseCapture();
                            let release_x = (lparam & 0xFFFF) as i16 as i32;
                            let is_click = (release_x - s.drag_start_x).abs() <= 6;
                            let dir = s.dragging_dir;
                            let prog = s.drag_progress;
                            s.dragging_dir = 0;
                            s.drag_progress = 0.0;
                            s.hover_corner = 0;
                            if is_click || prog >= 0.25 {
                                let mut client: RECT = std::mem::zeroed();
                                GetClientRect(hwnd, &mut client);
                                let step = if is_two_page_spread(client.right - client.left, client.bottom - client.top) { 2 } else { 1 };
                                s.anim_start_t = if is_click { 0.0 } else { prog };
                                if dir > 0 {
                                    go_next_page(hwnd, s, step);
                                } else {
                                    go_prev_page(hwnd, s, step);
                                }
                            } else {
                                s.active_corner = 0;
                                s.anim_start_t = 0.0;
                                InvalidateRect(hwnd, null(), 0);
                            }
                        }
                    }
                    0
                }
                WM_KEYDOWN => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        if s.mushaf_mode && !s.pages.is_empty() {
                            let mut client: RECT = std::mem::zeroed();
                            GetClientRect(hwnd, &mut client);
                            let step = if is_two_page_spread(client.right - client.left, client.bottom - client.top) { 2 } else { 1 };
                            let key = wparam as u16;
                            if key == VK_LEFT {
                                go_next_page(hwnd, s, step);
                            } else if key == VK_RIGHT {
                                go_prev_page(hwnd, s, step);
                            }
                        }
                    }
                    0
                }
                WM_VSCROLL => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        if s.mushaf_mode {
                            return 0;
                        }
                        let code = (wparam & 0xFFFF) as u32;
                        let mut si: SCROLLINFO = std::mem::zeroed();
                        si.cbSize = std::mem::size_of::<SCROLLINFO>() as u32;
                        si.fMask = SIF_ALL;
                        GetScrollInfo(hwnd, SB_VERT, &mut si);

                        match code {
                            x if x == SB_LINEUP as u32 => s.scroll_y -= 40,
                            x if x == SB_LINEDOWN as u32 => s.scroll_y += 40,
                            x if x == SB_PAGEUP as u32 => s.scroll_y -= si.nPage as i32,
                            x if x == SB_PAGEDOWN as u32 => s.scroll_y += si.nPage as i32,
                            x if x == SB_THUMBTRACK as u32 => s.scroll_y = si.nTrackPos,
                            _ => {}
                        }
                        update_scrollbar(hwnd, s);
                        InvalidateRect(hwnd, null(), 0);
                    }
                    0
                }
                WM_MOUSEWHEEL => {
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        let s = &mut *state_ptr;
                        let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
                        if s.mushaf_mode && !s.pages.is_empty() {
                            let mut client: RECT = std::mem::zeroed();
                            GetClientRect(hwnd, &mut client);
                            let step = if is_two_page_spread(client.right - client.left, client.bottom - client.top) { 2 } else { 1 };
                            if delta < 0 {
                                go_next_page(hwnd, s, step);
                            } else if delta > 0 {
                                go_prev_page(hwnd, s, step);
                            }
                        } else {
                            s.scroll_y -= (delta / 120) * 60;
                            update_scrollbar(hwnd, s);
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    0
                }
                WM_NEXT_SURAH_LOADED => {
                    let ptr = lparam as *mut (u16, SurahData);
                    if !ptr.is_null() {
                        let (ns, ndata) = *Box::from_raw(ptr);
                        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                        if !state_ptr.is_null() {
                            let s = &mut *state_ptr;
                            if ns == s.current_surah + 1 {
                                let npages = paginate_by_mushaf_page(&ndata.ayahs);
                                s.next_surah_cache = Some((ns, ndata, npages));
                                if s.mushaf_mode {
                                    InvalidateRect(hwnd, null(), 0);
                                }
                            }
                        }
                    }
                    0
                }
                WM_COMMAND => {
                    let ctrl_id = (wparam & 0xFFFF) as i32;
                    let notif = ((wparam >> 16) & 0xFFFF) as u32;
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if state_ptr.is_null() {
                        return 0;
                    }
                    let s = &mut *state_ptr;

                    match ctrl_id {
                        ID_COMBO_SURAH if notif == CBN_SELCHANGE => {
                            let idx = SendMessageW(s.combo_surah, CB_GETCURSEL, 0, 0).max(0) as u16;
                            s.pending_flip_dir = 1;
                            if s.sound_on {
                                PlaySoundW(s.flip_wav.as_ptr() as *const u16, null_mut(), SND_MEMORY | SND_ASYNC);
                            }
                            start_load_surah(hwnd, s, idx + 1);
                        }
                        ID_BTN_PREV_SURAH => {
                            if s.current_surah > 1 {
                                let prev = s.current_surah - 1;
                                s.pending_flip_dir = -1;
                                if s.sound_on {
                                    PlaySoundW(s.flip_wav.as_ptr() as *const u16, null_mut(), SND_MEMORY | SND_ASYNC);
                                }
                                SendMessageW(s.combo_surah, CB_SETCURSEL, (prev - 1) as usize, 0);
                                start_load_surah(hwnd, s, prev);
                            }
                        }
                        ID_BTN_NEXT_SURAH => {
                            if s.current_surah < 114 {
                                let next = s.current_surah + 1;
                                s.pending_flip_dir = 1;
                                if s.sound_on {
                                    PlaySoundW(s.flip_wav.as_ptr() as *const u16, null_mut(), SND_MEMORY | SND_ASYNC);
                                }
                                SendMessageW(s.combo_surah, CB_SETCURSEL, (next - 1) as usize, 0);
                                start_load_surah(hwnd, s, next);
                            }
                        }
                        ID_BTN_MODE => {
                            s.mushaf_mode = !s.mushaf_mode;
                            s.anim_started = None;
                            let txt = to_wide(if s.mushaf_mode {
                                crate::i18n::tr("qr.mode_mushaf")
                            } else {
                                crate::i18n::tr("qr.mode_lines")
                            });
                            SetWindowTextW(s.btn_mode, txt.as_ptr());
                            EnableWindow(s.btn_trans, if s.mushaf_mode { 0 } else { 1 });
                            ShowWindow(s.btn_trans, if s.mushaf_mode { SW_HIDE } else { SW_SHOW });
                            ShowWindow(s.btn_style, if s.mushaf_mode { SW_SHOW } else { SW_HIDE });
                            ShowWindow(s.btn_bookmark, if s.mushaf_mode { SW_SHOW } else { SW_HIDE });
                            update_scrollbar(hwnd, s);
                            save_bookmark(s);
                            InvalidateRect(hwnd, null(), 0);
                        }
                        ID_BTN_SOUND => {
                            s.sound_on = !s.sound_on;
                            let txt = to_wide(if s.sound_on {
                                crate::i18n::tr("qr.sound_on")
                            } else {
                                crate::i18n::tr("qr.sound_off")
                            });
                            SetWindowTextW(s.btn_sound, txt.as_ptr());
                        }
                        ID_BTN_TAJWID => {
                            s.tajwid_on = !s.tajwid_on;
                            let txt = to_wide(if s.tajwid_on {
                                crate::i18n::tr("qr.tajwid_on")
                            } else {
                                crate::i18n::tr("qr.tajwid_off")
                            });
                            SetWindowTextW(s.btn_tajwid, txt.as_ptr());
                            InvalidateRect(hwnd, null(), 0);
                        }
                        ID_BTN_TAJWID_INFO => {
                            let is_en = crate::i18n::current_lang() == crate::i18n::Lang::En;
                            let info = to_wide(if is_en {
                                "Tajwid Color Guide (NoorGates):\n\n\
                                 • Red      : Madd (Wajib / Jaiz / Lazim)\n\
                                 • Green    : Ghunnah (نّ / مّ) & Idgham Bighunnah\n\
                                 • Orange   : Ikhfa (Nun Sukun / Tanwin + Ikhfa letter)\n\
                                 • Blue     : Qalqalah (قْ طْ بْ جْ دْ)\n\
                                 • Teal     : Iqlab (Nun Sukun / Tanwin + ب)"
                            } else {
                                "Panduan Warna Tajwid (NoorGates):\n\n\
                                 • Merah      : Mad (Mad Wajib / Jaiz / Lazim)\n\
                                 • Hijau       : Ghunnah (نّ / مّ) & Idgham Bighunnah\n\
                                 • Oranye    : Ikhfa (Nun Sukun / Tanwin + huruf Ikhfa)\n\
                                 • Biru         : Qalqalah (قْ طْ بْ جْ دْ)\n\
                                 • Biru Teal  : Iqlab (Nun Sukun / Tanwin + ب)"
                            });
                            let title = to_wide(if is_en {
                                "Tajwid Color Guide"
                            } else {
                                "Informasi Warna Tajwid"
                            });
                            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                                hwnd,
                                info.as_ptr(),
                                title.as_ptr(),
                                windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                                    | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION,
                            );
                        }
                        ID_BTN_TOGGLE_TRANS => {
                            s.show_translation = !s.show_translation;
                            let txt = to_wide(if s.show_translation {
                                crate::i18n::tr("qr.trans_on")
                            } else {
                                crate::i18n::tr("qr.trans_off")
                            });
                            SetWindowTextW(s.btn_trans, txt.as_ptr());
                            InvalidateRect(hwnd, null(), 0);
                        }
                        ID_BTN_STYLE => {
                            s.kudus_style = !s.kudus_style;
                            let txt = to_wide(if s.kudus_style {
                                crate::i18n::tr("qr.style_kudus")
                            } else {
                                crate::i18n::tr("qr.style_madinah")
                            });
                            SetWindowTextW(s.btn_style, txt.as_ptr());
                            save_bookmark(s);
                            InvalidateRect(hwnd, null(), 0);
                        }
                        ID_BTN_BOOKMARK => {
                            if let Some((ps, pp, _)) = s.pinned_bookmark {
                                if ps == s.current_surah {
                                    s.current_page = pp.min(s.pages.len().saturating_sub(1));
                                    InvalidateRect(hwnd, null(), 0);
                                } else {
                                    s.resume_page = Some(pp);
                                    s.open_at_last_page = false;
                                    SendMessageW(s.combo_surah, CB_SETCURSEL, (ps - 1) as usize, 0);
                                    start_load_surah(hwnd, s, ps);
                                }
                            } else {
                                s.pinned_bookmark = Some((s.current_surah, s.current_page, None));
                                save_bookmark(s);
                                update_bookmark_btn_label(s);
                                InvalidateRect(hwnd, null(), 0);
                            }
                        }
                        _ => {}
                    }
                    0
                }
                WM_SURAH_LOADED => {
                    let ptr = lparam as *mut (u16, Result<SurahData, String>);
                    if !ptr.is_null() {
                        let (surah_num, res) = *Box::from_raw(ptr);
                        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                        if !state_ptr.is_null() {
                            let s = &mut *state_ptr;
                            if surah_num == s.current_surah {
                                s.loading = false;
                                match res {
                                    Ok(data) => {
                                        s.pages = paginate_by_mushaf_page(&data.ayahs);
                                        if let Some(rp) = s.resume_page.take() {
                                            s.current_page = rp.min(s.pages.len().saturating_sub(1));
                                        } else if s.open_at_last_page && !s.pages.is_empty() {
                                            let mut client: RECT = std::mem::zeroed();
                                            GetClientRect(hwnd, &mut client);
                                            let two = is_two_page_spread(client.right - client.left, client.bottom - client.top);
                                            let last = s.pages.len() - 1;
                                            s.current_page = if two { last & !1 } else { last };
                                        } else {
                                            s.current_page = 0;
                                        }
                                        s.open_at_last_page = false;
                                        s.surah_data = Some(data);
                                        s.error_msg = None;
                                        if surah_num < 114
                                            && s.next_surah_cache.as_ref().map(|c| c.0) != Some(surah_num + 1)
                                        {
                                            let next_num = surah_num + 1;
                                            let hwnd_val = hwnd as isize;
                                            thread::spawn(move || {
                                                if let Ok(ndata) = load_surah(next_num) {
                                                    let ptr = Box::into_raw(Box::new((next_num, ndata)));
                                                    PostMessageW(hwnd_val as HWND, WM_NEXT_SURAH_LOADED, 0, ptr as isize);
                                                }
                                            });
                                        }
                                        if s.pending_flip_dir != 0 && s.mushaf_mode {
                                            s.anim_dir = s.pending_flip_dir;
                                            s.pending_flip_dir = 0;
                                            s.anim_started = Some(Instant::now());
                                            SetTimer(hwnd, ANIM_TIMER_ID, 16, None);
                                        }
                                    }
                                    Err(e) => {
                                        s.surah_data = None;
                                        s.pages.clear();
                                        s.error_msg = Some(e);
                                    }
                                }
                                update_scrollbar(hwnd, s);
                                InvalidateRect(hwnd, null(), 0);
                            }
                        }
                    }
                    0
                }
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        paint_quran(hdc, hwnd, &mut *state_ptr);
                    }
                    EndPaint(hwnd, &ps);
                    0
                }
                WM_DESTROY => {
                    KillTimer(hwnd, ANIM_TIMER_ID);
                    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuranWinState;
                    if !state_ptr.is_null() {
                        save_bookmark(&*state_ptr);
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

    unsafe fn paint_quran(hdc: *mut core::ffi::c_void, hwnd: HWND, state: &mut QuranWinState) {
        unsafe {
            let mut client: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client);
            let w = (client.right - client.left).max(1);
            let h = (client.bottom - client.top).max(1);

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let bg_brush = CreateSolidBrush(rgb(253, 249, 238));
            FillRect(mem_dc, &client, bg_brush);
            DeleteObject(bg_brush);

            // Emerald header bar
            let header_rect = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: TOP_BAR_H,
            };
            let hdr_brush = CreateSolidBrush(rgb(20, 138, 101));
            FillRect(mem_dc, &header_rect, hdr_brush);
            DeleteObject(hdr_brush);

            SetBkMode(mem_dc, TRANSPARENT as i32);

            let face_ar = to_wide("Traditional Arabic");
            let face_ui = to_wide("Segoe UI");
            let font_ar = CreateFontW(38, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ar.as_ptr());
            let font_bism = CreateFontW(36, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ar.as_ptr());
            let font_trans = CreateFontW(15, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ui.as_ptr());
            let font_title = CreateFontW(19, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ui.as_ptr());
            let font_small = CreateFontW(14, 0, 0, 0, FW_BOLD as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ui.as_ptr());

            let prev_f = SelectObject(mem_dc, font_small);
            SetTextColor(mem_dc, rgb(214, 246, 233));
            let mut badge_r = RECT {
                left: 790,
                top: 0,
                right: w - 14,
                bottom: TOP_BAR_H,
            };
            let is_en = crate::i18n::current_lang() == crate::i18n::Lang::En;
            let mut badge_w = to_wide(if is_en { "Rasm Uthmani" } else { "Rasm Utsmani" });
            DrawTextW(mem_dc, badge_w.as_mut_ptr(), -1, &mut badge_r, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);

            if state.loading {
                SelectObject(mem_dc, font_title);
                SetTextColor(mem_dc, rgb(45, 70, 62));
                let mut lr = RECT {
                    left: 20,
                    top: TOP_BAR_H + 60,
                    right: w - 20,
                    bottom: TOP_BAR_H + 120,
                };
                let mut lw = to_wide(if is_en { "Loading Surah..." } else { "Memuat Surah Rasm Utsmani..." });
                DrawTextW(mem_dc, lw.as_mut_ptr(), -1, &mut lr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                state.total_content_h = 200;
            } else if let Some(err) = &state.error_msg {
                SelectObject(mem_dc, font_title);
                SetTextColor(mem_dc, rgb(185, 45, 45));
                let mut er = RECT {
                    left: 32,
                    top: TOP_BAR_H + 60,
                    right: w - 32,
                    bottom: TOP_BAR_H + 140,
                };
                let mut ew = to_wide(err);
                DrawTextW(mem_dc, ew.as_mut_ptr(), -1, &mut er, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX);
                state.total_content_h = 200;
            } else if let Some(data) = &state.surah_data {
                if state.mushaf_mode {
                    paint_mushaf_page(
                        mem_dc,
                        w,
                        h,
                        data,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );
                } else {
                    let new_h = paint_line_by_line(
                        mem_dc,
                        w,
                        h,
                        data,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_trans,
                    );
                    state.total_content_h = new_h;
                }
            }

            SelectObject(mem_dc, prev_f);
            DeleteObject(font_ar);
            DeleteObject(font_bism);
            DeleteObject(font_trans);
            DeleteObject(font_title);
            DeleteObject(font_small);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);

            update_scrollbar(hwnd, state);
        }
    }

    unsafe fn draw_ornate_medallion(
        dc: *mut core::ffi::c_void,
        cx: i32,
        cy: i32,
        r: i32,
        fill: COLORREF,
        stroke: COLORREF,
    ) {
        unsafe {
            let brush = CreateSolidBrush(fill);
            let pen = CreatePen(PS_SOLID as i32, 1, stroke);
            let ob = SelectObject(dc, brush);
            let op = SelectObject(dc, pen);
            windows_sys::Win32::Graphics::Gdi::Ellipse(dc, cx - r, cy - r, cx + r, cy + r);
            let ir = (r / 2).max(2);
            let inner_brush = CreateSolidBrush(stroke);
            SelectObject(dc, inner_brush);
            windows_sys::Win32::Graphics::Gdi::Ellipse(dc, cx - ir, cy - ir, cx + ir, cy + ir);
            SelectObject(dc, op);
            SelectObject(dc, ob);
            DeleteObject(inner_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    unsafe fn draw_diamond_tile(
        dc: *mut core::ffi::c_void,
        cx: i32,
        cy: i32,
        rx: i32,
        ry: i32,
        fill: COLORREF,
        stroke: COLORREF,
    ) {
        unsafe {
            let pts = [
                windows_sys::Win32::Foundation::POINT { x: cx, y: cy - ry },
                windows_sys::Win32::Foundation::POINT { x: cx + rx, y: cy },
                windows_sys::Win32::Foundation::POINT { x: cx, y: cy + ry },
                windows_sys::Win32::Foundation::POINT { x: cx - rx, y: cy },
            ];
            let brush = CreateSolidBrush(fill);
            let pen = CreatePen(PS_SOLID as i32, 1, stroke);
            let ob = SelectObject(dc, brush);
            let op = SelectObject(dc, pen);
            windows_sys::Win32::Graphics::Gdi::Polygon(dc, pts.as_ptr(), 4);
            SelectObject(dc, op);
            SelectObject(dc, ob);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    unsafe fn paint_ornate_inner_frame(
        dc: *mut core::ffi::c_void,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    ) {
        unsafe {
            let w = x2 - x1;
            let h = y2 - y1;
            let cx = (x1 + x2) / 2;
            let cy = (y1 + y2) / 2;

            let deep_teal = rgb(16, 86, 76);
            let royal_blue = rgb(24, 74, 128);
            let emerald = rgb(26, 148, 102);
            let gold = rgb(218, 178, 76);
            let warm_orange = rgb(214, 108, 44);
            let cream = rgb(255, 251, 240);

            // 1. Outer gold & cream geometric mosaic border
            let outer_r = RECT { left: x1, top: y1, right: x2, bottom: y2 };
            let ob_gold = CreateSolidBrush(gold);
            FillRect(dc, &outer_r, ob_gold);
            DeleteObject(ob_gold);

            let inset1 = RECT { left: x1 + 6, top: y1 + 6, right: x2 - 6, bottom: y2 - 6 };
            let ob_blue = CreateSolidBrush(royal_blue);
            FillRect(dc, &inset1, ob_blue);
            DeleteObject(ob_blue);

            // Braided diamond border tiles around perimeter
            let step = 14;
            let mut tx = x1 + 10;
            while tx <= x2 - 10 {
                draw_diamond_tile(dc, tx, y1 + 3, 5, 3, cream, emerald);
                draw_diamond_tile(dc, tx, y2 - 3, 5, 3, cream, emerald);
                tx += step;
            }
            let mut ty = y1 + 10;
            while ty <= y2 - 10 {
                draw_diamond_tile(dc, x1 + 3, ty, 3, 5, cream, emerald);
                draw_diamond_tile(dc, x2 - 3, ty, 3, 5, cream, emerald);
                ty += step;
            }

            // 2. Inner Tazhib carpet (deep teal with emerald & gold arabesque accents)
            let carpet = RECT { left: x1 + 12, top: y1 + 12, right: x2 - 12, bottom: y2 - 12 };
            let ob_teal = CreateSolidBrush(deep_teal);
            FillRect(dc, &carpet, ob_teal);
            DeleteObject(ob_teal);

            let gold_pen = CreatePen(PS_SOLID as i32, 2, gold);
            let null_brush = windows_sys::Win32::Graphics::Gdi::GetStockObject(
                windows_sys::Win32::Graphics::Gdi::NULL_BRUSH as i32,
            );
            let op = SelectObject(dc, gold_pen);
            let ob = SelectObject(dc, null_brush);
            windows_sys::Win32::Graphics::Gdi::Rectangle(dc, x1 + 12, y1 + 12, x2 - 12, y2 - 12);
            SelectObject(dc, ob);
            SelectObject(dc, op);
            DeleteObject(gold_pen);

            // Corner floral/geometric arabesque medallions
            let corners = [
                (x1 + 36, y1 + 36),
                (x2 - 36, y1 + 36),
                (x1 + 36, y2 - 36),
                (x2 - 36, y2 - 36),
            ];
            for &(kx, ky) in &corners {
                draw_ornate_medallion(dc, kx, ky, 22, royal_blue, gold);
                draw_ornate_medallion(dc, kx, ky, 14, emerald, cream);
                draw_diamond_tile(dc, kx, ky, 7, 7, warm_orange, gold);
            }

            // Bottom floral crest below the center medallion
            let crest_y = y2 - 34;
            draw_ornate_medallion(dc, cx - 28, crest_y + 4, 12, warm_orange, gold);
            draw_ornate_medallion(dc, cx + 28, crest_y + 4, 12, warm_orange, gold);
            draw_ornate_medallion(dc, cx, crest_y, 16, emerald, gold);
            draw_diamond_tile(dc, cx, crest_y, 8, 8, cream, warm_orange);

            // 3. Scalloped Cloud-Edge Oval Medallion in center (like classic Mushaf)
            let oval_rx = ((w - 64) / 2).max(90) as f32;
            let oval_ry = ((h - 96) / 2).max(110) as f32;
            let oval_cy = cy + 4;

            // Outer gold scalloped ring
            let num_petals = 34;
            let petal_r = 16;
            let gold_b = CreateSolidBrush(gold);
            let em_p = CreatePen(PS_SOLID as i32, 1, emerald);
            let ob_g = SelectObject(dc, gold_b);
            let op_e = SelectObject(dc, em_p);
            for i in 0..num_petals {
                let a = (i as f32) * std::f32::consts::TAU / (num_petals as f32);
                let px = cx + (a.cos() * oval_rx).round() as i32;
                let py = oval_cy + (a.sin() * oval_ry).round() as i32;
                windows_sys::Win32::Graphics::Gdi::Ellipse(
                    dc,
                    px - petal_r,
                    py - petal_r,
                    px + petal_r,
                    py + petal_r,
                );
            }
            SelectObject(dc, op_e);
            SelectObject(dc, ob_g);
            DeleteObject(em_p);
            DeleteObject(gold_b);

            // Inner cream scalloped petals + cream oval center
            let cream_b = CreateSolidBrush(cream);
            let gold_p2 = CreatePen(PS_SOLID as i32, 1, gold);
            let ob_c = SelectObject(dc, cream_b);
            let op_g2 = SelectObject(dc, gold_p2);
            let inner_pr = 13;
            for i in 0..num_petals {
                let a = (i as f32) * std::f32::consts::TAU / (num_petals as f32);
                let px = cx + (a.cos() * (oval_rx - 3.0)).round() as i32;
                let py = oval_cy + (a.sin() * (oval_ry - 3.0)).round() as i32;
                windows_sys::Win32::Graphics::Gdi::Ellipse(
                    dc,
                    px - inner_pr,
                    py - inner_pr,
                    px + inner_pr,
                    py + inner_pr,
                );
            }
            let c_pen = CreatePen(PS_SOLID as i32, 1, cream);
            SelectObject(dc, c_pen);
            windows_sys::Win32::Graphics::Gdi::Ellipse(
                dc,
                cx - oval_rx.round() as i32,
                oval_cy - oval_ry.round() as i32,
                cx + oval_rx.round() as i32,
                oval_cy + oval_ry.round() as i32,
            );
            SelectObject(dc, op_g2);
            SelectObject(dc, ob_c);
            DeleteObject(c_pen);
            DeleteObject(gold_p2);
            DeleteObject(cream_b);

            // 4. Top Surah Cartouche overlapping top of medallion
            let cart_w = ((w as f32) * 0.48).round() as i32;
            let cart_h = 30;
            let cart_x1 = cx - cart_w / 2;
            let cart_y1 = y1 + 18;
            let cart_b = CreateSolidBrush(cream);
            let cart_p = CreatePen(PS_SOLID as i32, 2, gold);
            let ob_ct = SelectObject(dc, cart_b);
            let op_ct = SelectObject(dc, cart_p);
            RoundRect(dc, cart_x1, cart_y1, cart_x1 + cart_w, cart_y1 + cart_h, 22, 22);
            SelectObject(dc, op_ct);
            SelectObject(dc, ob_ct);
            DeleteObject(cart_p);
            DeleteObject(cart_b);
        }
    }

    fn first_base_arabic_letter(s: &str) -> Option<char> {
        s.chars().find(|&c| matches!(c as u32, 0x0621..=0x064A | 0x0671))
    }

    fn tajwid_color_for_token(tok: &str, next_tok: Option<&str>) -> COLORREF {
        let default_ink = rgb(26, 32, 30);
        // 1. Maddah above (U+0653) -> Madd Wajib / Jaiz / Lazim (Red)
        if tok.contains('\u{0653}') {
            return rgb(198, 40, 40);
        }

        let chars: Vec<char> = tok.chars().collect();
        // 2. Ghunnah: Nun or Mim with Shaddah (U+0651)
        for w in chars.windows(2) {
            if (w[0] == 'ن' || w[0] == 'م') && w[1] == '\u{0651}' {
                return rgb(22, 145, 72);
            }
        }

        // 3. Nun Sukun / Tanwin interacting with next word
        let has_tanwin = chars.iter().any(|&c| matches!(c, '\u{064B}' | '\u{064C}' | '\u{064D}'));
        let ends_nun_sukun = {
            let bases: Vec<char> = chars
                .iter()
                .copied()
                .filter(|&c| matches!(c as u32, 0x0621..=0x064A | 0x0671))
                .collect();
            bases.last() == Some(&'ن')
                && !chars.last().is_some_and(|c| matches!(c, '\u{064E}' | '\u{064F}' | '\u{0650}'))
        };

        if (has_tanwin || ends_nun_sukun)
            && let Some(nt) = next_tok
            && let Some(first) = first_base_arabic_letter(nt)
        {
            return match first {
                'ب' => rgb(13, 138, 168), // Iqlab (Teal)
                'ي' | 'ن' | 'م' | 'و' => rgb(22, 145, 72), // Idgham Bighunnah (Green)
                'ت' | 'ث' | 'ج' | 'د' | 'ذ' | 'ز' | 'س' | 'ش' | 'ص' | 'ض' | 'ط' | 'ظ' | 'ف' | 'ق' | 'ك' => {
                    rgb(214, 102, 14) // Ikhfa (Orange)
                }
                _ => default_ink,
            };
        }

        // 4. Qalqalah: ق ط ب ج د with Sukun (U+0652 or U+06E1)
        for w in chars.windows(2) {
            if matches!(w[0], 'ق' | 'ط' | 'ب' | 'ج' | 'د') && matches!(w[1], '\u{0652}' | '\u{06E1}') {
                return rgb(29, 98, 212);
            }
        }

        default_ink
    }

    unsafe fn measure_width(dc: *mut core::ffi::c_void, s: &str) -> i32 {
        unsafe {
            let w = to_wide(s);
            let mut sz = windows_sys::Win32::Foundation::SIZE { cx: 0, cy: 0 };
            let len = (w.len() as i32 - 1).max(0);
            GetTextExtentPoint32W(dc, w.as_ptr(), len, &mut sz);
            sz.cx
        }
    }

    unsafe fn measure_height(dc: *mut core::ffi::c_void) -> i32 {
        unsafe {
            let w = to_wide("بِسْمِ");
            let mut sz = windows_sys::Win32::Foundation::SIZE { cx: 0, cy: 0 };
            let len = (w.len() as i32 - 1).max(0);
            GetTextExtentPoint32W(dc, w.as_ptr(), len, &mut sz);
            sz.cy.max(20)
        }
    }

    fn is_combining_waqf(s: &str) -> bool {
        let mut chars = s.chars();
        if let Some(first) = chars.next() {
            let code = first as u32;
            // Quranic combining waqf/annotation marks (excluding ۞ U+06DE which is standalone)
            matches!(code, 0x06D6..=0x06DC | 0x06DF..=0x06E4 | 0x06E7..=0x06E8 | 0x06EA..=0x06ED)
        } else {
            false
        }
    }

    fn build_mushaf_tokens_with_ayahs(ayahs: &[Ayah]) -> (Vec<String>, Vec<u16>) {
        let mut tokens: Vec<String> = Vec::new();
        let mut token_ayahs: Vec<u16> = Vec::new();
        for ayah in ayahs {
            let raw_words: Vec<&str> = ayah.arabic_uthmani.split_whitespace().collect();
            let mut merged: Vec<String> = Vec::new();
            for w in raw_words {
                if is_combining_waqf(w)
                    && let Some(prev) = merged.last_mut()
                {
                    // Attach waqf mark directly to previous word so Windows never renders a dotted circle
                    prev.push_str(w);
                } else {
                    merged.push(w.to_string());
                }
            }

            let marker = format!("\u{FD3F}{}\u{FD3E}", to_arabic_numerals(ayah.number_in_surah));
            if let Some((last, rest)) = merged.split_last() {
                for w in rest {
                    tokens.push(w.clone());
                    token_ayahs.push(ayah.number_in_surah);
                }
                tokens.push(format!("{last}\u{00A0}{marker}"));
                token_ayahs.push(ayah.number_in_surah);
            } else {
                tokens.push(marker);
                token_ayahs.push(ayah.number_in_surah);
            }
        }
        (tokens, token_ayahs)
    }

    unsafe fn wrap_tokens_balanced(
        dc: *mut core::ffi::c_void,
        tokens: &[String],
        avail_w: i32,
    ) -> Vec<(Vec<String>, Vec<i32>, i32)> {
        unsafe {
            let n = tokens.len();
            if n == 0 {
                return Vec::new();
            }
            let widths: Vec<i32> = tokens.iter().map(|t| measure_width(dc, t)).collect();
            let space_w = measure_width(dc, " ").max(4);

            // Knuth-Plass optimal line breaking: minimizes sum of squared slack across all lines
            // so every line (including the last line) has uniform, natural word spacing.
            let mut prefix_sum = vec![0i32; n + 1];
            for i in 0..n {
                prefix_sum[i + 1] = prefix_sum[i] + widths[i];
            }

            const INF: i64 = i64::MAX / 4;
            let mut dp_cost = vec![INF; n + 1];
            let mut dp_lines = vec![usize::MAX; n + 1];
            let mut dp_prev = vec![0usize; n + 1];
            dp_cost[0] = 0;
            dp_lines[0] = 0;

            for i in 1..=n {
                for j in (0..i).rev() {
                    let word_count = (i - j) as i32;
                    let sum_w = prefix_sum[i] - prefix_sum[j];
                    let min_total_w = sum_w + (word_count - 1) * space_w;
                    if min_total_w > avail_w && word_count > 1 {
                        break;
                    }
                    let slack = (avail_w - min_total_w).max(0) as i64;
                    let line_cost = slack * slack;
                    let cand_lines = dp_lines[j] + 1;
                    let cand_cost = dp_cost[j].saturating_add(line_cost);

                    if cand_lines < dp_lines[i]
                        || (cand_lines == dp_lines[i] && cand_cost < dp_cost[i])
                    {
                        dp_lines[i] = cand_lines;
                        dp_cost[i] = cand_cost;
                        dp_prev[i] = j;
                    }
                }
            }

            let mut ranges = Vec::new();
            let mut cur = n;
            while cur > 0 {
                let prev = dp_prev[cur];
                ranges.push((prev, cur));
                cur = prev;
            }
            ranges.reverse();

            ranges
                .into_iter()
                .map(|(s, e)| {
                    let toks = tokens[s..e].to_vec();
                    let ws = widths[s..e].to_vec();
                    let sum_w = prefix_sum[e] - prefix_sum[s];
                    (toks, ws, sum_w)
                })
                .collect()
        }
    }

    fn kudus_gharib_notes(surah_num: u16, ayahs_slice: &[Ayah]) -> Vec<&'static str> {
        let mut notes = Vec::new();
        for a in ayahs_slice {
            let note = match (surah_num, a.number_in_surah) {
                (18, 1) | (18, 2) => Some("Saktah (عِوَجَا ۜ قَيِّمًا): berhenti sejenak tanpa bernapas."),
                (36, 52) => Some("Saktah (مَرْقَدِنَا ۜ هَٰذَا): berhenti sejenak tanpa bernapas."),
                (75, 27) => Some("Saktah (مَنْ ۜ رَاقٍ): berhenti sejenak tanpa bernapas."),
                (83, 14) => Some("Saktah (بَلْ ۜ رَانَ): berhenti sejenak tanpa bernapas."),
                (11, 41) => Some("Imalah (مَجْرٖىهَا): dibaca miring 'majreha'."),
                (12, 11) => Some("Isymam (لَا تَأْمَ۬نَّا): bibir dimonyongkan sejenak tanpa suara."),
                (41, 44) => Some("Tashil (ءَا۬عْجَمِيٌّ): hamzah kedua dibaca ringan."),
                (49, 11) => Some("Naql (بِئْسَ الِاسْمُ): dibaca 'bi'salismu'."),
                (2, 245) => Some("Shad dibaca Sin (وَيَبْصُۜطُ): dibaca 'wayabsuthu'."),
                (7, 69) => Some("Shad dibaca Sin (بَصْۜطَةً): dibaca 'basthatan'."),
                (52, 37) => Some("Boleh Shad atau Sin (ٱلْمُصَيْطِرُونَ)."),
                (88, 22) => Some("Tetap dibaca Shad (بِمُصَيْطِرٍ)."),
                (11, 68) | (25, 38) | (29, 38) | (53, 51) => Some("Shifr Mustadir (ثَمُودَا۠): alif tidak dibaca panjang."),
                (18, 38) => Some("Shifr Mustadir (لَٰكِنَّا۠): washal dibaca pendek ('lakinnahuw')."),
                (76, 4) => Some("Shifr (سَلَاسِلَا۠): washal dibaca pendek, waqaf boleh panjang/pendek."),
                (76, 15) | (76, 16) => Some("Shifr (قَوَارِيرَا۠): akhir ayat 15 panjang saat waqaf; ayat 16 pendek."),
                _ => None,
            };
            if let Some(n) = note
                && !notes.contains(&n)
            {
                notes.push(n);
            }
        }
        notes
    }

    fn has_waqaf_mark(tok: &str) -> bool {
        tok.chars().any(|c| matches!(c, '\u{06D6}'..='\u{06DC}' | '\u{06DE}'))
    }

    fn kudus_next_catchword(
        page_idx: usize,
        pages: &[(u16, usize, usize)],
        data: &SurahData,
        state: &QuranWinState,
    ) -> Option<String> {
        let first_word = |text: &str| -> Option<String> {
            text.split_whitespace()
                .find(|w| !w.chars().all(|c| matches!(c, '\u{06DE}' | '\u{06E9}')))
                .map(|s| s.to_string())
        };
        if let Some(&(_, next_start, _)) = pages.get(page_idx + 1)
            && let Some(a) = data.ayahs.get(next_start)
        {
            return first_word(&a.arabic_uthmani);
        }
        if let Some((ns, nd, np)) = &state.next_surah_cache
            && *ns == data.number + 1
            && let Some(&(_, next_start, _)) = np.first()
            && let Some(a) = nd.ayahs.get(next_start)
        {
            return first_word(&a.arabic_uthmani);
        }
        None
    }

    unsafe fn paint_single_mushaf_sheet(
        dc: *mut core::ffi::c_void,
        fx1: i32,
        fy1: i32,
        fx2: i32,
        fy2: i32,
        page_idx: usize,
        pages: &[(u16, usize, usize)],
        data: &SurahData,
        state: &QuranWinState,
        font_title: *mut core::ffi::c_void,
        font_bism: *mut core::ffi::c_void,
        font_ar: *mut core::ffi::c_void,
        font_small: *mut core::ffi::c_void,
    ) {
        unsafe {
            let (paper_col, outer_col, inner_col, banner_bg, banner_bd, title_col) = if state.kudus_style {
                (
                    rgb(252, 245, 224),
                    rgb(92, 64, 34),
                    rgb(184, 142, 62),
                    rgb(244, 230, 196),
                    rgb(196, 162, 92),
                    rgb(92, 56, 22),
                )
            } else {
                (
                    rgb(255, 252, 244),
                    rgb(20, 138, 101),
                    rgb(212, 175, 85),
                    rgb(232, 245, 239),
                    rgb(180, 220, 202),
                    rgb(16, 102, 74),
                )
            };
            let paper_brush = CreateSolidBrush(paper_col);
            let em_pen = CreatePen(PS_SOLID as i32, 3, outer_col);
            let ob = SelectObject(dc, paper_brush);
            let op = SelectObject(dc, em_pen);
            RoundRect(dc, fx1, fy1, fx2, fy2, 14, 14);
            SelectObject(dc, op);
            SelectObject(dc, ob);
            DeleteObject(em_pen);
            DeleteObject(paper_brush);

            let gold_pen = CreatePen(PS_SOLID as i32, 1, inner_col);
            let null_brush = windows_sys::Win32::Graphics::Gdi::GetStockObject(
                windows_sys::Win32::Graphics::Gdi::NULL_BRUSH as i32,
            );
            let op2 = SelectObject(dc, gold_pen);
            let ob2 = SelectObject(dc, null_brush);
            RoundRect(dc, fx1 + 6, fy1 + 6, fx2 - 6, fy2 - 6, 10, 10);
            SelectObject(dc, ob2);
            SelectObject(dc, op2);
            DeleteObject(gold_pen);

            let mut cur_y = fy1 + 16;

            if page_idx == 0 {
                let banner_brush = CreateSolidBrush(banner_bg);
                let banner_pen = CreatePen(PS_SOLID as i32, 1, banner_bd);
                let ob3 = SelectObject(dc, banner_brush);
                let op3 = SelectObject(dc, banner_pen);
                RoundRect(dc, fx1 + 16, cur_y, fx2 - 16, cur_y + 32, 10, 10);
                SelectObject(dc, op3);
                SelectObject(dc, ob3);
                DeleteObject(banner_pen);
                DeleteObject(banner_brush);

                SelectObject(dc, font_title);
                SetTextColor(dc, title_col);
                let mut sr = RECT {
                    left: fx1 + 18,
                    top: cur_y,
                    right: fx2 - 18,
                    bottom: cur_y + 32,
                };
                let mut sw = to_wide(&format!("Surah {} — {} Ayat", data.name, data.ayahs.len()));
                DrawTextW(dc, sw.as_mut_ptr(), -1, &mut sr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                cur_y += 38;

                if data.number != 1 && data.number != 9 {
                    SelectObject(dc, font_bism);
                    SetTextColor(dc, rgb(28, 38, 34));
                    let mut br = RECT {
                        left: fx1 + 18,
                        top: cur_y,
                        right: fx2 - 18,
                        bottom: cur_y + 42,
                    };
                    let mut bw = to_wide("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ");
                    DrawTextW(dc, bw.as_mut_ptr(), -1, &mut br, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_RTLREADING);
                    cur_y += 46;
                }
            }

            if let Some(&(mushaf_page, start, end)) = pages.get(page_idx) {
                let is_ornate_page = mushaf_page == 1 || mushaf_page == 2;
                let ayahs_slice = &data.ayahs[start..end];
                let gharib_notes = if state.kudus_style {
                    kudus_gharib_notes(data.number, ayahs_slice)
                } else {
                    Vec::new()
                };

                if is_ornate_page {
                    let mut flowing = String::new();
                    for ayah in ayahs_slice {
                        if !flowing.is_empty() {
                            flowing.push(' ');
                        }
                        let marker = to_arabic_numerals(ayah.number_in_surah);
                        flowing.push_str(&ayah.arabic_uthmani);
                        flowing.push_str("\u{00A0}\u{FD3F}");
                        flowing.push_str(&marker);
                        flowing.push_str("\u{FD3E}");
                    }

                    let ox1 = fx1 + 14;
                    let oy1 = fy1 + 14;
                    let ox2 = fx2 - 14;
                    let oy2 = fy2 - 30;
                    paint_ornate_inner_frame(dc, ox1, oy1, ox2, oy2);

                    // Surah name inside top cartouche
                    SelectObject(dc, font_title);
                    SetTextColor(dc, rgb(16, 102, 74));
                    let mut cart_r = RECT {
                        left: ox1 + 30,
                        top: oy1 + 18,
                        right: ox2 - 30,
                        bottom: oy1 + 48,
                    };
                    let mut cart_w = to_wide(&format!("Surah {}", data.name));
                    DrawTextW(dc, cart_w.as_mut_ptr(), -1, &mut cart_r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

                    // Verses centered inside the scalloped oval medallion
                    let bx1 = ox1 + 52;
                    let by1 = oy1 + 64;
                    let bx2 = ox2 - 52;
                    let by2 = oy2 - 58;
                    let base_w = (bx2 - bx1).max(80);
                    let avail_h = (by2 - by1).max(60);
                    let mut w_flow = to_wide(&flowing);
                    let face_ar = to_wide("Traditional Arabic");

                    let mut chosen_font = null_mut();
                    let mut chosen_h = 0i32;
                    for sz in (18..=36).rev() {
                        let f = CreateFontW(sz, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ar.as_ptr());
                        let prev = SelectObject(dc, f);
                        let mut calc_r = RECT {
                            left: 0,
                            top: 0,
                            right: base_w,
                            bottom: 4000,
                        };
                        DrawTextW(dc, w_flow.as_mut_ptr(), -1, &mut calc_r, DT_CALCRECT | DT_CENTER | DT_WORDBREAK | DT_RTLREADING | DT_NOPREFIX);
                        let th = calc_r.bottom - calc_r.top;
                        SelectObject(dc, prev);
                        if th <= avail_h || sz == 18 {
                            chosen_font = f;
                            chosen_h = th;
                            break;
                        }
                        DeleteObject(f);
                    }

                    let use_font = if chosen_font.is_null() { font_ar } else { chosen_font };
                    let prev_ar = SelectObject(dc, use_font);
                    SetTextColor(dc, rgb(26, 32, 30));
                    let v_offset = ((avail_h - chosen_h) / 2).max(0);
                    let mut flow_rect = RECT {
                        left: bx1,
                        top: by1 + v_offset,
                        right: bx2,
                        bottom: by2,
                    };
                    DrawTextW(dc, w_flow.as_mut_ptr(), -1, &mut flow_rect, DT_CENTER | DT_WORDBREAK | DT_RTLREADING | DT_NOPREFIX);
                    SelectObject(dc, prev_ar);
                    if !chosen_font.is_null() {
                        DeleteObject(chosen_font);
                    }
                } else {
                    let (tokens, token_ayahs) = build_mushaf_tokens_with_ayahs(ayahs_slice);
                    let bx1 = fx1 + 24;
                    let by1 = cur_y + 4;
                    let bx2 = fx2 - 24;
                    let by2 = if state.kudus_style && !gharib_notes.is_empty() {
                        fy2 - 58
                    } else if state.kudus_style {
                        fy2 - 34
                    } else {
                        fy2 - 30
                    };
                    let avail_w = (bx2 - bx1).max(100);
                    let avail_h = (by2 - by1).max(80);
                    let face_ar = to_wide("Traditional Arabic");

                    let mut chosen_font = null_mut();
                    let mut chosen_lines = Vec::new();
                    let mut chosen_line_h = 30i32;

                    for sz in (20..=44).rev() {
                        let f = CreateFontW(sz, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 0, 0, 0, 0, 0, face_ar.as_ptr());
                        let prev = SelectObject(dc, f);
                        let lines = wrap_tokens_balanced(dc, &tokens, avail_w);
                        let lh = measure_height(dc);
                        let total_h = (lines.len() as i32) * lh;
                        SelectObject(dc, prev);
                        if total_h <= avail_h || sz == 20 {
                            chosen_font = f;
                            chosen_lines = lines;
                            chosen_line_h = lh;
                            break;
                        }
                        DeleteObject(f);
                    }

                    let use_font = if chosen_font.is_null() { font_ar } else { chosen_font };
                    let prev_ar = SelectObject(dc, use_font);
                    SetTextColor(dc, rgb(26, 32, 30));
                    let prev_align = SetTextAlign(dc, TA_RIGHT | TA_TOP);

                    let n_lines = chosen_lines.len() as i32;
                    let step_y = if n_lines > 1 {
                        ((avail_h - chosen_line_h) / (n_lines - 1)).max(chosen_line_h)
                    } else {
                        chosen_line_h
                    };
                    let used_h = if n_lines > 0 {
                        (n_lines - 1) * step_y + chosen_line_h
                    } else {
                        0
                    };
                    let start_y = by1 + ((avail_h - used_h) / 2).max(0);
                    let space_w = measure_width(dc, " ").max(4);

                    let all_tokens_flat: Vec<String> = chosen_lines
                        .iter()
                        .flat_map(|(lt, _, _)| lt.iter().cloned())
                        .collect();
                    let mut flat_idx = 0usize;
                    let bookmarked_ayah = state.pinned_bookmark.and_then(|(ps, pp, pa)| {
                        if ps == data.number && pp == page_idx {
                            pa
                        } else {
                            None
                        }
                    });
                    let hl_brush = CreateSolidBrush(rgb(255, 228, 170));
                    let is_primary_sheet = data.number == state.current_surah
                        && (page_idx == state.current_page || page_idx == state.current_page + 1);

                    for (li, (line_tokens, widths, sum_w)) in chosen_lines.iter().enumerate() {
                        let y = start_y + (li as i32) * step_y;
                        let is_last = li + 1 == chosen_lines.len();
                        let should_justify = line_tokens.len() > 1
                            && avail_w > *sum_w
                            && (!is_last || (line_tokens.len() >= 3 && (*sum_w) * 100 >= avail_w * 45));

                        // Precompute x positions for this line so we can draw one continuous highlight block per ayah
                        let mut line_x = Vec::with_capacity(line_tokens.len());
                        if should_justify {
                            let gap = (avail_w - *sum_w) as f32 / (line_tokens.len() - 1) as f32;
                            let mut cur_x = bx2 as f32;
                            for (ti, _) in line_tokens.iter().enumerate() {
                                let x_pos = if ti + 1 == line_tokens.len() {
                                    bx1 + widths[ti]
                                } else {
                                    cur_x.round() as i32
                                };
                                line_x.push(x_pos);
                                cur_x -= (widths[ti] as f32) + gap;
                            }
                        } else {
                            let mut cur_x = bx2;
                            for (ti, _) in line_tokens.iter().enumerate() {
                                line_x.push(cur_x);
                                cur_x -= widths[ti] + space_w;
                            }
                        }

                        if bookmarked_ayah.is_some() {
                            let mut bm_min_x = i32::MAX;
                            let mut bm_max_x = i32::MIN;
                            for (ti, &x_pos) in line_x.iter().enumerate() {
                                let tok_ayah = token_ayahs.get(flat_idx + ti).copied().unwrap_or(1);
                                if bookmarked_ayah == Some(tok_ayah) {
                                    bm_min_x = bm_min_x.min(x_pos - widths[ti]);
                                    bm_max_x = bm_max_x.max(x_pos);
                                }
                            }
                            if bm_min_x < bm_max_x {
                                let hlr = RECT {
                                    left: bm_min_x - 3,
                                    top: y + 2,
                                    right: bm_max_x + 3,
                                    bottom: y + chosen_line_h - 2,
                                };
                                FillRect(dc, &hlr, hl_brush);
                            }
                        }

                        for (ti, tok) in line_tokens.iter().enumerate() {
                            let x_pos = line_x[ti];
                            let tok_ayah = token_ayahs.get(flat_idx).copied().unwrap_or(1);
                            if is_primary_sheet {
                                state.rendered_token_hits.borrow_mut().push((
                                    RECT {
                                        left: x_pos - widths[ti] - 4,
                                        top: y,
                                        right: x_pos + 4,
                                        bottom: y + chosen_line_h,
                                    },
                                    page_idx,
                                    tok_ayah,
                                ));
                            }
                            let is_bm_tok = bookmarked_ayah == Some(tok_ayah);
                            let next_tok = all_tokens_flat.get(flat_idx + 1).map(|s| s.as_str());
                            let color = if is_bm_tok && tok.ends_with('\u{FD3E}') {
                                rgb(185, 36, 48)
                            } else if state.kudus_style && has_waqaf_mark(tok) {
                                rgb(168, 36, 46)
                            } else if state.tajwid_on {
                                tajwid_color_for_token(tok, next_tok)
                            } else {
                                rgb(26, 32, 30)
                            };
                            SetTextColor(dc, color);
                            let w_tok = to_wide(tok);
                            let len = w_tok.len().saturating_sub(1) as u32;
                            ExtTextOutW(dc, x_pos, y, ETO_RTLREADING, null(), w_tok.as_ptr(), len, null());
                            flat_idx += 1;
                        }
                    }
                    DeleteObject(hl_brush);

                    let _ = SetTextJustification;
                    SetTextAlign(dc, prev_align);
                    SelectObject(dc, prev_ar);
                    if !chosen_font.is_null() {
                        DeleteObject(chosen_font);
                    }
                }

                // Kudus Gharib reading note box above footer
                if state.kudus_style && !gharib_notes.is_empty() {
                    let note_text = gharib_notes.join(" | ");
                    let gb = CreateSolidBrush(rgb(244, 232, 200));
                    let gp = CreatePen(PS_SOLID as i32, 1, rgb(184, 142, 62));
                    let ogb = SelectObject(dc, gb);
                    let ogp = SelectObject(dc, gp);
                    RoundRect(dc, fx1 + 16, fy2 - 54, fx2 - 16, fy2 - 30, 8, 8);
                    SelectObject(dc, ogp);
                    SelectObject(dc, ogb);
                    DeleteObject(gp);
                    DeleteObject(gb);

                    SelectObject(dc, font_small);
                    SetTextColor(dc, rgb(92, 52, 18));
                    let mut nr = RECT {
                        left: fx1 + 22,
                        top: fy2 - 54,
                        right: fx2 - 22,
                        bottom: fy2 - 30,
                    };
                    let mut nw = to_wide(&note_text);
                    DrawTextW(dc, nw.as_mut_ptr(), -1, &mut nr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                }

                // Official Mushaf page number footer inside sheet
                SelectObject(dc, font_small);
                SetTextColor(dc, if state.kudus_style { rgb(110, 76, 38) } else { rgb(120, 134, 128) });
                let mut pnum_r = RECT {
                    left: fx1 + 12,
                    top: fy2 - 26,
                    right: fx2 - 12,
                    bottom: fy2 - 8,
                };
                let mut pnum_w = to_wide(&to_arabic_numerals(mushaf_page));
                DrawTextW(dc, pnum_w.as_mut_ptr(), -1, &mut pnum_r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

                // Kudus catchword (kata pengait) at bottom-left
                if state.kudus_style
                    && let Some(catch) = kudus_next_catchword(page_idx, pages, data, state)
                {
                    SetTextColor(dc, rgb(120, 74, 30));
                    let mut cr = RECT {
                        left: fx1 + 16,
                        top: fy2 - 26,
                        right: fx1 + 140,
                        bottom: fy2 - 8,
                    };
                    let mut cw = to_wide(&format!("← {catch}"));
                    DrawTextW(dc, cw.as_mut_ptr(), -1, &mut cr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                }

                // Pinned reading bookmark ribbon at top-right of the bookmarked page
                if let Some((ps, pp, pa)) = state.pinned_bookmark
                    && ps == data.number
                    && pp == page_idx
                {
                    let rx = fx2 - 34;
                    let ry = fy1 + 2;
                    let rib_pts = [
                        POINT { x: rx, y: ry },
                        POINT { x: rx + 18, y: ry },
                        POINT { x: rx + 18, y: ry + 34 },
                        POINT { x: rx + 9, y: ry + 24 },
                        POINT { x: rx, y: ry + 34 },
                    ];
                    let rb = CreateSolidBrush(rgb(185, 36, 48));
                    let rp = CreatePen(PS_SOLID as i32, 1, rgb(212, 175, 85));
                    let orb = SelectObject(dc, rb);
                    let orp = SelectObject(dc, rp);
                    Polygon(dc, rib_pts.as_ptr(), 5);
                    SelectObject(dc, orp);
                    SelectObject(dc, orb);
                    DeleteObject(rp);
                    DeleteObject(rb);

                    if let Some(ay) = pa {
                        SelectObject(dc, font_small);
                        SetTextColor(dc, rgb(185, 36, 48));
                        let mut br = RECT {
                            left: fx2 - 96,
                            top: fy1 + 8,
                            right: fx2 - 38,
                            bottom: fy1 + 26,
                        };
                        let mut bw = to_wide(&format!("Ay.{ay}"));
                        DrawTextW(dc, bw.as_mut_ptr(), -1, &mut br, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    }
                }
            }
        }
    }

    fn clip_rect_halfplane(
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        mx: f32,
        my: f32,
        nx: f32,
        ny: f32,
    ) -> Vec<(f32, f32)> {
        let poly = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let dist = |px: f32, py: f32| (px - mx) * nx + (py - my) * ny;
        let mut out = Vec::with_capacity(6);
        for i in 0..poly.len() {
            let a = poly[i];
            let b = poly[(i + 1) % poly.len()];
            let da = dist(a.0, a.1);
            let db = dist(b.0, b.1);
            let a_in = da <= 0.0;
            let b_in = db <= 0.0;
            if a_in && b_in {
                out.push(b);
            } else if a_in && !b_in {
                let t = da / (da - db);
                out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
            } else if !a_in && b_in {
                let t = da / (da - db);
                out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
                out.push(b);
            }
        }
        out
    }

    fn reflect_pt(px: f32, py: f32, mx: f32, my: f32, nx: f32, ny: f32) -> (f32, f32) {
        let d = (px - mx) * nx + (py - my) * ny;
        (px - 2.0 * d * nx, py - 2.0 * d * ny)
    }

    type SheetRef<'a> = (&'a SurahData, &'a [(u16, usize, usize)], usize);

    fn resolve_forward_sheet<'a>(
        state: &'a QuranWinState,
        cur_data: &'a SurahData,
        offset: usize,
    ) -> Option<SheetRef<'a>> {
        let idx = state.current_page + offset;
        if idx < state.pages.len() {
            return Some((cur_data, &state.pages, idx));
        }
        if let Some((ns, nd, np)) = &state.next_surah_cache
            && *ns == state.current_surah + 1
        {
            let n_idx = idx - state.pages.len();
            if n_idx < np.len() {
                return Some((nd, np, n_idx));
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn paint_page_peel(
        dc: *mut core::ffi::c_void,
        px1: i32,
        fy1: i32,
        px2: i32,
        fy2: i32,
        corner: i32,
        t: f32,
        under_sheet: Option<SheetRef<'_>>,
        back_sheet: Option<SheetRef<'_>>,
        state: &QuranWinState,
        font_title: *mut core::ffi::c_void,
        font_bism: *mut core::ffi::c_void,
        font_ar: *mut core::ffi::c_void,
        font_small: *mut core::ffi::c_void,
    ) {
        unsafe {
            let page_w = (px2 - px1).max(60);
            let page_h = (fy2 - fy1).max(100);
            let (cx, cy) = match corner {
                1 => (px1 as f32, fy2 as f32),
                2 => (px1 as f32, fy1 as f32),
                -1 => (px2 as f32, fy2 as f32),
                _ => (px2 as f32, fy1 as f32),
            };
            let dir_x = if corner > 0 { 1.0f32 } else { -1.0f32 };
            let dir_y = if corner.abs() == 1 { -1.0f32 } else { 1.0f32 };

            let pull_x = cx + dir_x * (t.clamp(0.02, 1.0) * 2.02 * page_w as f32);
            let pull_y = cy + dir_y * ((t * std::f32::consts::PI).sin() * 0.42 * page_h as f32);
            let mx = (cx + pull_x) * 0.5;
            let my = (cy + pull_y) * 0.5;
            let dx = pull_x - cx;
            let dy = pull_y - cy;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let nx = dx / len;
            let ny = dy / len;

            let peeled = clip_rect_halfplane(
                px1 as f32,
                fy1 as f32,
                px2 as f32,
                fy2 as f32,
                mx,
                my,
                nx,
                ny,
            );
            if peeled.len() < 3 {
                return;
            }

            // 1. Reveal underneath page crisp 1:1 in the peeled-away region
            let under_dc = CreateCompatibleDC(dc);
            let under_bmp = CreateCompatibleBitmap(dc, page_w, page_h);
            let old_ubmp = SelectObject(under_dc, under_bmp);
            let ub = CreateSolidBrush(rgb(253, 249, 238));
            let ur = RECT { left: 0, top: 0, right: page_w, bottom: page_h };
            FillRect(under_dc, &ur, ub);
            DeleteObject(ub);
            if let Some((u_data, u_pages, u_idx)) = under_sheet {
                paint_single_mushaf_sheet(
                    under_dc,
                    0,
                    0,
                    page_w,
                    page_h,
                    u_idx,
                    u_pages,
                    u_data,
                    state,
                    font_title,
                    font_bism,
                    font_ar,
                    font_small,
                );
            }

            let peeled_pts: Vec<POINT> = peeled
                .iter()
                .map(|&(x, y)| POINT {
                    x: x.round() as i32,
                    y: y.round() as i32,
                })
                .collect();
            let rgn_under = CreatePolygonRgn(
                peeled_pts.as_ptr(),
                peeled_pts.len() as i32,
                ALTERNATE as i32,
            );
            SelectClipRgn(dc, rgn_under);
            BitBlt(dc, px1, fy1, page_w, page_h, under_dc, 0, 0, SRCCOPY);
            SelectClipRgn(dc, null_mut());
            DeleteObject(rgn_under);
            SelectObject(under_dc, old_ubmp);
            DeleteObject(under_bmp);
            DeleteDC(under_dc);

            // 2. Draw reflected backside flap using crisp PlgBlt
            let flap_pts: Vec<POINT> = peeled
                .iter()
                .map(|&(x, y)| {
                    let (rx, ry) = reflect_pt(x, y, mx, my, nx, ny);
                    POINT {
                        x: rx.round() as i32,
                        y: ry.round() as i32,
                    }
                })
                .collect();

            let back_dc = CreateCompatibleDC(dc);
            let back_bmp = CreateCompatibleBitmap(dc, page_w, page_h);
            let old_bbmp = SelectObject(back_dc, back_bmp);
            let bb = CreateSolidBrush(rgb(245, 239, 222));
            FillRect(back_dc, &ur, bb);
            DeleteObject(bb);
            if let Some((b_data, b_pages, b_idx)) = back_sheet {
                paint_single_mushaf_sheet(
                    back_dc,
                    0,
                    0,
                    page_w,
                    page_h,
                    b_idx,
                    b_pages,
                    b_data,
                    state,
                    font_title,
                    font_bism,
                    font_ar,
                    font_small,
                );
            }

            // Reflect (TR, TL, BR) so the folded backside page is un-mirrored and readable
            let r_tr = reflect_pt(px2 as f32, fy1 as f32, mx, my, nx, ny);
            let r_tl = reflect_pt(px1 as f32, fy1 as f32, mx, my, nx, ny);
            let r_br = reflect_pt(px2 as f32, fy2 as f32, mx, my, nx, ny);
            let plg_pts = [
                POINT { x: r_tr.0.round() as i32, y: r_tr.1.round() as i32 },
                POINT { x: r_tl.0.round() as i32, y: r_tl.1.round() as i32 },
                POINT { x: r_br.0.round() as i32, y: r_br.1.round() as i32 },
            ];

            let rgn_flap = CreatePolygonRgn(
                flap_pts.as_ptr(),
                flap_pts.len() as i32,
                ALTERNATE as i32,
            );
            SelectClipRgn(dc, rgn_flap);
            PlgBlt(
                dc,
                plg_pts.as_ptr(),
                back_dc,
                0,
                0,
                page_w,
                page_h,
                null_mut(),
                0,
                0,
            );
            SelectClipRgn(dc, null_mut());
            DeleteObject(rgn_flap);

            // Crisp fold border around the turned flap
            let f_pen = CreatePen(PS_SOLID as i32, 1, rgb(172, 160, 134));
            let null_b = windows_sys::Win32::Graphics::Gdi::GetStockObject(
                windows_sys::Win32::Graphics::Gdi::NULL_BRUSH as i32,
            );
            let op = SelectObject(dc, f_pen);
            let ob = SelectObject(dc, null_b);
            Polygon(dc, flap_pts.as_ptr(), flap_pts.len() as i32);
            SelectObject(dc, ob);
            SelectObject(dc, op);
            DeleteObject(f_pen);

            SelectObject(back_dc, old_bbmp);
            DeleteObject(back_bmp);
            DeleteDC(back_dc);
        }
    }

    unsafe fn paint_mushaf_page(
        dc: *mut core::ffi::c_void,
        w: i32,
        h: i32,
        data: &SurahData,
        state: &QuranWinState,
        font_title: *mut core::ffi::c_void,
        font_bism: *mut core::ffi::c_void,
        font_ar: *mut core::ffi::c_void,
        font_small: *mut core::ffi::c_void,
    ) {
        unsafe {
            state.rendered_token_hits.borrow_mut().clear();
            let (anim_t, flip_dir) = if state.dragging_dir != 0 {
                (state.drag_progress, state.dragging_dir)
            } else if let Some(started) = state.anim_started {
                let linear = (started.elapsed().as_secs_f32() / 0.75).clamp(0.0, 1.0);
                let eased = linear * linear * (3.0 - 2.0 * linear);
                let t = state.anim_start_t + (1.0 - state.anim_start_t) * eased;
                (t.clamp(0.0, 1.0), state.anim_dir)
            } else {
                (1.0f32, state.anim_dir)
            };

            let (bx1, fy1, bx2, fy2, page_w, gap, two_page) = page_bounds(w, h);

            if two_page {
                let spine_x = bx1 + page_w + gap / 2;
                let rx1 = bx1 + page_w + gap;
                let rx2 = bx2;
                let lx1 = bx1;
                let lx2 = lx1 + page_w;

                let (base_data, base_pages, base_idx, base_is_fatihah) =
                    if state.dragging_dir == 0 && anim_t < 0.99 {
                        if let Some((ref pd, ref pp, pidx)) = state.prev_surah_snapshot {
                            let is_fat = state.current_surah == 2 && pp.len() == 1 && pidx == 0;
                            (pd, pp.as_slice(), pidx, is_fat)
                        } else {
                            let pidx = state.prev_page_before_flip.min(state.pages.len().saturating_sub(1));
                            let is_fat = state.current_surah == 1 && state.pages.len() == 1 && pidx == 0;
                            (data, state.pages.as_slice(), pidx, is_fat)
                        }
                    } else {
                        let is_fat = state.current_surah == 1 && state.pages.len() == 1 && state.current_page == 0;
                        (data, state.pages.as_slice(), state.current_page, is_fat)
                    };

                if base_is_fatihah {
                    // Surah 1 (Al-Fatihah) starts on the left page like a physical Mushaf
                    paint_single_mushaf_sheet(
                        dc,
                        lx1,
                        fy1,
                        lx2,
                        fy2,
                        base_idx,
                        base_pages,
                        base_data,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );
                } else {
                    // Right page = base_idx
                    paint_single_mushaf_sheet(
                        dc,
                        rx1,
                        fy1,
                        rx2,
                        fy2,
                        base_idx,
                        base_pages,
                        base_data,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );

                    // Left page = base_idx + 1
                    if base_idx + 1 < base_pages.len() {
                        paint_single_mushaf_sheet(
                            dc,
                            lx1,
                            fy1,
                            lx2,
                            fy2,
                            base_idx + 1,
                            base_pages,
                            base_data,
                            state,
                            font_title,
                            font_bism,
                            font_ar,
                            font_small,
                        );
                    }
                }

                // Book spine crease
                let spine_rect = RECT {
                    left: lx2 + 2,
                    top: fy1 + 8,
                    right: rx1 - 2,
                    bottom: fy2 - 8,
                };
                let sp_brush = CreateSolidBrush(rgb(214, 206, 186));
                FillRect(dc, &spine_rect, sp_brush);
                DeleteObject(sp_brush);

                // Hover corner curl or active diagonal page peel (crisp 1:1 PlgBlt, zero pixelation)
                if anim_t >= 0.99 && state.dragging_dir == 0 && state.hover_corner != 0 {
                    let hc = state.hover_corner;
                    let (px1, px2) = if hc > 0 {
                        if base_idx + 1 >= base_pages.len() && !base_is_fatihah { (rx1, rx2) } else { (lx1, lx2) }
                    } else {
                        (rx1, rx2)
                    };
                    let (u_sheet, b_sheet) = if hc > 0 {
                        let back_off = if base_is_fatihah { 1 } else { 2 };
                        let under_off = if base_is_fatihah { 2 } else { 3 };
                        (
                            resolve_forward_sheet(state, data, under_off),
                            resolve_forward_sheet(state, data, back_off),
                        )
                    } else {
                        (
                            Some((data, state.pages.as_slice(), state.current_page.saturating_sub(2))),
                            Some((data, state.pages.as_slice(), state.current_page.saturating_sub(1))),
                        )
                    };
                    paint_page_peel(
                        dc,
                        px1,
                        fy1,
                        px2,
                        fy2,
                        hc,
                        0.15,
                        u_sheet,
                        b_sheet,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );
                } else if anim_t < 0.99 {
                    let c = if state.active_corner != 0 {
                        state.active_corner
                    } else if flip_dir > 0 {
                        1
                    } else {
                        -1
                    };
                    let (px1, px2) = if flip_dir > 0 {
                        if base_idx + 1 >= base_pages.len() && !base_is_fatihah { (rx1, rx2) } else { (lx1, lx2) }
                    } else {
                        (rx1, rx2)
                    };
                    let (u_sheet, b_sheet) = if state.dragging_dir != 0 {
                        if flip_dir > 0 {
                            let back_off = if base_is_fatihah { 1 } else { 2 };
                            let under_off = if base_is_fatihah { 2 } else { 3 };
                            (
                                resolve_forward_sheet(state, data, under_off),
                                resolve_forward_sheet(state, data, back_off),
                            )
                        } else {
                            (
                                Some((data, state.pages.as_slice(), state.current_page.saturating_sub(2))),
                                Some((data, state.pages.as_slice(), state.current_page.saturating_sub(1))),
                            )
                        }
                    } else if flip_dir > 0 {
                        let new_right = Some((data, state.pages.as_slice(), state.current_page));
                        let new_left = if state.current_page + 1 < state.pages.len() {
                            Some((data, state.pages.as_slice(), state.current_page + 1))
                        } else {
                            new_right
                        };
                        (new_left, new_right)
                    } else {
                        let new_right = Some((data, state.pages.as_slice(), state.current_page));
                        let new_left = if state.current_page + 1 < state.pages.len() {
                            Some((data, state.pages.as_slice(), state.current_page + 1))
                        } else {
                            new_right
                        };
                        (new_right, new_left)
                    };
                    paint_page_peel(
                        dc,
                        px1,
                        fy1,
                        px2,
                        fy2,
                        c,
                        anim_t,
                        u_sheet,
                        b_sheet,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );
                }
                let _ = spine_x;
            } else {
                let (s_data, s_pages, s_idx) = if state.dragging_dir == 0 && anim_t < 0.99 {
                    if let Some((ref pd, ref pp, pidx)) = state.prev_surah_snapshot {
                        (pd, pp.as_slice(), pidx)
                    } else {
                        (data, state.pages.as_slice(), state.prev_page_before_flip.min(state.pages.len().saturating_sub(1)))
                    }
                } else {
                    (data, state.pages.as_slice(), state.current_page)
                };
                paint_single_mushaf_sheet(
                    dc,
                    bx1,
                    fy1,
                    bx2,
                    fy2,
                    s_idx,
                    s_pages,
                    s_data,
                    state,
                    font_title,
                    font_bism,
                    font_ar,
                    font_small,
                );

                if anim_t >= 0.99 && state.dragging_dir == 0 && state.hover_corner != 0 {
                    let hc = state.hover_corner;
                    let u_sheet = if hc > 0 {
                        resolve_forward_sheet(state, data, 1)
                    } else {
                        Some((data, state.pages.as_slice(), state.current_page.saturating_sub(1)))
                    };
                    let b_sheet = if hc > 0 {
                        resolve_forward_sheet(state, data, 1)
                    } else {
                        Some((data, state.pages.as_slice(), state.current_page.saturating_sub(1)))
                    };
                    paint_page_peel(
                        dc,
                        bx1,
                        fy1,
                        bx2,
                        fy2,
                        hc,
                        0.15,
                        u_sheet,
                        b_sheet,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );
                } else if anim_t < 0.99 {
                    let c = if state.active_corner != 0 {
                        state.active_corner
                    } else if flip_dir > 0 {
                        1
                    } else {
                        -1
                    };
                    let (u_sheet, b_sheet) = if state.dragging_dir != 0 {
                        if flip_dir > 0 {
                            (
                                resolve_forward_sheet(state, data, 1),
                                resolve_forward_sheet(state, data, 1),
                            )
                        } else {
                            (
                                Some((data, state.pages.as_slice(), state.current_page.saturating_sub(1))),
                                Some((data, state.pages.as_slice(), state.current_page.saturating_sub(1))),
                            )
                        }
                    } else {
                        (
                            Some((data, state.pages.as_slice(), state.current_page)),
                            Some((data, state.pages.as_slice(), state.prev_page_before_flip.min(state.pages.len().saturating_sub(1)))),
                        )
                    };
                    paint_page_peel(
                        dc,
                        bx1,
                        fy1,
                        bx2,
                        fy2,
                        c,
                        anim_t,
                        u_sheet,
                        b_sheet,
                        state,
                        font_title,
                        font_bism,
                        font_ar,
                        font_small,
                    );
                }
            }

            // Bottom page navigation bar
            let total_pages = state.pages.len().max(1);
            let step = if two_page { 2 } else { 1 };
            SelectObject(dc, font_small);

            let has_next = state.current_page + step < total_pages || state.current_surah < 114;
            SetTextColor(dc, if has_next { rgb(20, 138, 101) } else { rgb(175, 180, 176) });
            let mut next_r = RECT {
                left: 34,
                top: h - 46,
                right: w / 2 - 90,
                bottom: h - 12,
            };
            let mut next_w = to_wide(crate::i18n::tr("qr.next_page"));
            DrawTextW(dc, next_w.as_mut_ptr(), -1, &mut next_r, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

            SetTextColor(dc, rgb(55, 72, 66));
            let is_en = crate::i18n::current_lang() == crate::i18n::Lang::En;
            let page_label = if let Some(&(mp1, s_idx, _)) = state.pages.get(state.current_page) {
                let juz = data.ayahs.get(s_idx).map(|a| a.juz).unwrap_or(1).max(1);
                let page_word = if is_en { "Page" } else { "Mushaf Hal." };
                if two_page {
                    if let Some(&(mp2, _, _)) = state.pages.get(state.current_page + 1) {
                        format!("Juz {juz}  |  {page_word} {mp1}-{mp2} / 604")
                    } else {
                        format!("Juz {juz}  |  {page_word} {mp1} / 604")
                    }
                } else {
                    format!("Juz {juz}  |  {page_word} {mp1} / 604")
                }
            } else if is_en {
                format!("Page {} / {total_pages}", state.current_page + 1)
            } else {
                format!("Halaman {} / {total_pages}", state.current_page + 1)
            };
            let mut page_r = RECT {
                left: 200,
                top: h - 46,
                right: w - 200,
                bottom: h - 12,
            };
            let mut page_w_txt = to_wide(&page_label);
            DrawTextW(dc, page_w_txt.as_mut_ptr(), -1, &mut page_r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

            let has_prev = state.current_page > 0 || state.current_surah > 1;
            SetTextColor(dc, if has_prev { rgb(20, 138, 101) } else { rgb(175, 180, 176) });
            let mut prev_r = RECT {
                left: w / 2 + 90,
                top: h - 46,
                right: w - 34,
                bottom: h - 12,
            };
            let mut prev_w = to_wide(crate::i18n::tr("qr.prev_page"));
            DrawTextW(dc, prev_w.as_mut_ptr(), -1, &mut prev_r, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
        }
    }

    unsafe fn paint_line_by_line(
        dc: *mut core::ffi::c_void,
        w: i32,
        h: i32,
        data: &SurahData,
        state: &QuranWinState,
        font_title: *mut core::ffi::c_void,
        font_bism: *mut core::ffi::c_void,
        font_ar: *mut core::ffi::c_void,
        font_trans: *mut core::ffi::c_void,
    ) -> i32 {
        unsafe {
            let mut cur_y = TOP_BAR_H + 20 - state.scroll_y;
            let content_start = cur_y;

            SelectObject(dc, font_title);
            SetTextColor(dc, rgb(20, 110, 80));
            let mut sr = RECT {
                left: 28,
                top: cur_y,
                right: w - 28,
                bottom: cur_y + 34,
            };
            let mut sw = to_wide(&format!("Surah {} ({})", data.name, data.ayahs.len()));
            DrawTextW(dc, sw.as_mut_ptr(), -1, &mut sr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            cur_y += 42;

            if data.number != 1 && data.number != 9 {
                SelectObject(dc, font_bism);
                SetTextColor(dc, rgb(28, 38, 34));
                let mut br = RECT {
                    left: 28,
                    top: cur_y,
                    right: w - 28,
                    bottom: cur_y + 46,
                };
                let mut bw = to_wide("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ");
                DrawTextW(dc, bw.as_mut_ptr(), -1, &mut br, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_RTLREADING);
                cur_y += 54;
            }

            let sep_pen = CreatePen(PS_SOLID as i32, 1, rgb(228, 222, 204));
            let pad_x = 34;

            for ayah in &data.ayahs {
                let marker = to_arabic_numerals(ayah.number_in_surah);
                let ar_line = format!("{}  \u{FD3F}{marker}\u{FD3E}", ayah.arabic_uthmani);
                let mut w_ar = to_wide(&ar_line);

                SelectObject(dc, font_ar);
                let mut calc_ar = RECT {
                    left: pad_x,
                    top: cur_y,
                    right: w - pad_x,
                    bottom: cur_y + 1000,
                };
                DrawTextW(dc, w_ar.as_mut_ptr(), -1, &mut calc_ar, DT_CALCRECT | DT_RIGHT | DT_WORDBREAK | DT_RTLREADING | DT_NOPREFIX);
                let ar_h = (calc_ar.bottom - calc_ar.top).max(36);

                if cur_y + ar_h >= TOP_BAR_H && cur_y <= h {
                    SetTextColor(dc, rgb(26, 32, 30));
                    let mut draw_ar = RECT {
                        left: pad_x,
                        top: cur_y,
                        right: w - pad_x,
                        bottom: cur_y + ar_h,
                    };
                    DrawTextW(dc, w_ar.as_mut_ptr(), -1, &mut draw_ar, DT_RIGHT | DT_WORDBREAK | DT_RTLREADING | DT_NOPREFIX);
                }
                cur_y += ar_h + 6;

                if state.show_translation {
                    let trans_line = format!("{}. {}", ayah.number_in_surah, ayah.translation_id);
                    let mut w_tr = to_wide(&trans_line);
                    SelectObject(dc, font_trans);
                    let mut calc_tr = RECT {
                        left: pad_x,
                        top: cur_y,
                        right: w - pad_x,
                        bottom: cur_y + 1000,
                    };
                    DrawTextW(dc, w_tr.as_mut_ptr(), -1, &mut calc_tr, DT_CALCRECT | DT_LEFT | DT_WORDBREAK | DT_NOPREFIX);
                    let tr_h = (calc_tr.bottom - calc_tr.top).max(20);

                    if cur_y + tr_h >= TOP_BAR_H && cur_y <= h {
                        SetTextColor(dc, rgb(76, 94, 86));
                        let mut draw_tr = RECT {
                            left: pad_x,
                            top: cur_y,
                            right: w - pad_x,
                            bottom: cur_y + tr_h,
                        };
                        DrawTextW(dc, w_tr.as_mut_ptr(), -1, &mut draw_tr, DT_LEFT | DT_WORDBREAK | DT_NOPREFIX);
                    }
                    cur_y += tr_h + 12;
                } else {
                    cur_y += 6;
                }

                if cur_y >= TOP_BAR_H && cur_y <= h {
                    let op = SelectObject(dc, sep_pen);
                    MoveToEx(dc, pad_x, cur_y, null_mut());
                    LineTo(dc, w - pad_x, cur_y);
                    SelectObject(dc, op);
                }
                cur_y += 14;
            }
            DeleteObject(sep_pen);

            (cur_y - content_start + 40).max(200)
        }
    }
}

pub fn open(is_open: Arc<AtomicBool>) {
    #[cfg(target_os = "windows")]
    win32_quran::show(is_open);

    #[cfg(not(target_os = "windows"))]
    let _ = is_open;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arabic_numerals() {
        assert_eq!(to_arabic_numerals(1), "١");
        assert_eq!(to_arabic_numerals(286), "٢٨٦");
    }

    #[test]
    fn test_surah_count() {
        assert_eq!(SURAH_NAMES.len(), 114);
        assert_eq!(SURAH_NAMES[0].0, "Al-Fatihah");
        assert_eq!(SURAH_NAMES[113].0, "An-Nas");
    }

    #[test]
    fn test_paginate_by_mushaf_page() {
        let fb = fallback_al_fatihah();
        let pages = paginate_by_mushaf_page(&fb.ayahs);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0], (1, 0, 7));
    }
}
