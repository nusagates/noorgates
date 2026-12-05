use chrono::{DateTime, Local, NaiveDate, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy)]
pub struct City {
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub tz: f64,
}

pub const CITIES: &[City] = &[
    City { name: "DKI Jakarta (WIB)", lat: -6.2088, lon: 106.8456, tz: 7.0 },
    City { name: "Bandung (WIB)", lat: -6.9175, lon: 107.6191, tz: 7.0 },
    City { name: "Bogor (WIB)", lat: -6.5971, lon: 106.8060, tz: 7.0 },
    City { name: "Bekasi (WIB)", lat: -6.2383, lon: 106.9756, tz: 7.0 },
    City { name: "Tangerang (WIB)", lat: -6.1783, lon: 106.6319, tz: 7.0 },
    City { name: "Semarang (WIB)", lat: -6.9667, lon: 110.4167, tz: 7.0 },
    City { name: "Yogyakarta (WIB)", lat: -7.7956, lon: 110.3695, tz: 7.0 },
    City { name: "Surakarta / Solo (WIB)", lat: -7.5755, lon: 110.8243, tz: 7.0 },
    City { name: "Surabaya (WIB)", lat: -7.2575, lon: 112.7521, tz: 7.0 },
    City { name: "Malang (WIB)", lat: -7.9666, lon: 112.6326, tz: 7.0 },
    City { name: "Banda Aceh (WIB)", lat: 5.5483, lon: 95.3238, tz: 7.0 },
    City { name: "Medan (WIB)", lat: 3.5952, lon: 98.6722, tz: 7.0 },
    City { name: "Padang (WIB)", lat: -0.9471, lon: 100.4172, tz: 7.0 },
    City { name: "Pekanbaru (WIB)", lat: 0.5071, lon: 101.4478, tz: 7.0 },
    City { name: "Palembang (WIB)", lat: -2.9761, lon: 104.7754, tz: 7.0 },
    City { name: "Bandar Lampung (WIB)", lat: -5.4292, lon: 105.2610, tz: 7.0 },
    City { name: "Pontianak (WIB)", lat: -0.0263, lon: 109.3425, tz: 7.0 },
    City { name: "Denpasar (WITA)", lat: -8.6705, lon: 115.2126, tz: 8.0 },
    City { name: "Mataram (WITA)", lat: -8.5833, lon: 116.1167, tz: 8.0 },
    City { name: "Banjarmasin (WITA)", lat: -3.3186, lon: 114.5944, tz: 8.0 },
    City { name: "Balikpapan (WITA)", lat: -1.2379, lon: 116.8529, tz: 8.0 },
    City { name: "Makassar (WITA)", lat: -5.1477, lon: 119.4327, tz: 8.0 },
    City { name: "Manado (WITA)", lat: 1.4748, lon: 124.8421, tz: 8.0 },
    City { name: "Ambon (WIT)", lat: -3.6954, lon: 128.1814, tz: 9.0 },
    City { name: "Jayapura (WIT)", lat: -2.5916, lon: 140.6690, tz: 9.0 },
    // International Cities
    City { name: "Makkah, Saudi Arabia", lat: 21.4225, lon: 39.8262, tz: 3.0 },
    City { name: "Madinah, Saudi Arabia", lat: 24.4672, lon: 39.6111, tz: 3.0 },
    City { name: "Riyadh, Saudi Arabia", lat: 24.7136, lon: 46.6753, tz: 3.0 },
    City { name: "Jeddah, Saudi Arabia", lat: 21.4858, lon: 39.1925, tz: 3.0 },
    City { name: "Dubai, UAE", lat: 25.2048, lon: 55.2708, tz: 4.0 },
    City { name: "Abu Dhabi, UAE", lat: 24.4539, lon: 54.3773, tz: 4.0 },
    City { name: "Doha, Qatar", lat: 25.2854, lon: 51.5310, tz: 3.0 },
    City { name: "Kuwait City, Kuwait", lat: 29.3759, lon: 47.9774, tz: 3.0 },
    City { name: "Muscat, Oman", lat: 23.5880, lon: 58.3829, tz: 4.0 },
    City { name: "Amman, Jordan", lat: 31.9454, lon: 35.9284, tz: 3.0 },
    City { name: "Cairo, Egypt", lat: 30.0444, lon: 31.2357, tz: 2.0 },
    City { name: "Casablanca, Morocco", lat: 33.5731, lon: -7.5898, tz: 1.0 },
    City { name: "Istanbul, Turkey", lat: 41.0082, lon: 28.9784, tz: 3.0 },
    City { name: "Ankara, Turkey", lat: 39.9334, lon: 32.8597, tz: 3.0 },
    City { name: "Kuala Lumpur, Malaysia", lat: 3.1390, lon: 101.6869, tz: 8.0 },
    City { name: "Singapore", lat: 1.3521, lon: 103.8198, tz: 8.0 },
    City { name: "Bandar Seri Begawan, Brunei", lat: 4.9031, lon: 114.9398, tz: 8.0 },
    City { name: "Bangkok, Thailand", lat: 13.7563, lon: 100.5018, tz: 7.0 },
    City { name: "Manila, Philippines", lat: 14.5995, lon: 120.9842, tz: 8.0 },
    City { name: "Tokyo, Japan", lat: 35.6762, lon: 139.6503, tz: 9.0 },
    City { name: "Osaka, Japan", lat: 34.6937, lon: 135.5023, tz: 9.0 },
    City { name: "Seoul, South Korea", lat: 37.5665, lon: 126.9780, tz: 9.0 },
    City { name: "Beijing, China", lat: 39.9042, lon: 116.4074, tz: 8.0 },
    City { name: "Taipei, Taiwan", lat: 25.0330, lon: 121.5654, tz: 8.0 },
    City { name: "Hong Kong", lat: 22.3193, lon: 114.1694, tz: 8.0 },
    City { name: "New Delhi, India", lat: 28.6139, lon: 77.2090, tz: 5.5 },
    City { name: "Mumbai, India", lat: 19.0760, lon: 72.8777, tz: 5.5 },
    City { name: "Dhaka, Bangladesh", lat: 23.8103, lon: 90.4125, tz: 6.0 },
    City { name: "Karachi, Pakistan", lat: 24.8607, lon: 67.0011, tz: 5.0 },
    City { name: "Islamabad, Pakistan", lat: 33.6844, lon: 73.0479, tz: 5.0 },
    City { name: "Tashkent, Uzbekistan", lat: 41.2995, lon: 69.2401, tz: 5.0 },
    City { name: "London, UK", lat: 51.5074, lon: -0.1278, tz: 0.0 },
    City { name: "Manchester, UK", lat: 53.4808, lon: -2.2426, tz: 0.0 },
    City { name: "Paris, France", lat: 48.8566, lon: 2.3522, tz: 1.0 },
    City { name: "Berlin, Germany", lat: 52.5200, lon: 13.4050, tz: 1.0 },
    City { name: "Frankfurt, Germany", lat: 50.1109, lon: 8.6821, tz: 1.0 },
    City { name: "Amsterdam, Netherlands", lat: 52.3676, lon: 4.9041, tz: 1.0 },
    City { name: "Brussels, Belgium", lat: 50.8503, lon: 4.3517, tz: 1.0 },
    City { name: "Madrid, Spain", lat: 40.4168, lon: -3.7038, tz: 1.0 },
    City { name: "Rome, Italy", lat: 41.9028, lon: 12.4964, tz: 1.0 },
    City { name: "Vienna, Austria", lat: 48.2082, lon: 16.3738, tz: 1.0 },
    City { name: "Zurich, Switzerland", lat: 47.3769, lon: 8.5417, tz: 1.0 },
    City { name: "Stockholm, Sweden", lat: 59.3293, lon: 18.0686, tz: 1.0 },
    City { name: "Oslo, Norway", lat: 59.9139, lon: 10.7522, tz: 1.0 },
    City { name: "Moscow, Russia", lat: 55.7558, lon: 37.6173, tz: 3.0 },
    City { name: "New York, USA", lat: 40.7128, lon: -74.0060, tz: -5.0 },
    City { name: "Los Angeles, USA", lat: 34.0522, lon: -118.2437, tz: -8.0 },
    City { name: "Chicago, USA", lat: 41.8781, lon: -87.6298, tz: -6.0 },
    City { name: "Houston, USA", lat: 29.7604, lon: -95.3698, tz: -6.0 },
    City { name: "Toronto, Canada", lat: 43.6532, lon: -79.3832, tz: -5.0 },
    City { name: "Vancouver, Canada", lat: 49.2827, lon: -123.1207, tz: -8.0 },
    City { name: "Sydney, Australia", lat: -33.8688, lon: 151.2093, tz: 10.0 },
    City { name: "Melbourne, Australia", lat: -37.8136, lon: 144.9631, tz: 10.0 },
    City { name: "Auckland, New Zealand", lat: -36.8485, lon: 174.7633, tz: 12.0 },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocationMode {
    City = 0,
    AutoDetect = 1,
    Manual = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalcMethod {
    Kemenag = 0,
    MWL = 1,
    ISNA = 2,
    UmmAlQura = 3,
    Egyptian = 4,
    Karachi = 5,
    Diyanet = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AsrMadhhab {
    Shafii = 0,
    Hanafi = 1,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrayerConfig {
    pub mode: LocationMode,
    pub city_idx: usize,
    pub custom_name: String,
    pub lat: f64,
    pub lon: f64,
    pub tz_hours: f64,
    pub method: CalcMethod,
    pub madhhab: AsrMadhhab,
}

impl Default for PrayerConfig {
    fn default() -> Self {
        let c = CITIES[0];
        Self {
            mode: LocationMode::City,
            city_idx: 0,
            custom_name: c.name.to_string(),
            lat: c.lat,
            lon: c.lon,
            tz_hours: c.tz,
            method: CalcMethod::Kemenag,
            madhhab: AsrMadhhab::Shafii,
        }
    }
}

impl PrayerConfig {
    pub fn resolved(&self) -> (String, f64, f64, f64) {
        match self.mode {
            LocationMode::City => {
                let c = CITIES.get(self.city_idx).copied().unwrap_or(CITIES[0]);
                (c.name.to_string(), c.lat, c.lon, c.tz)
            }
            LocationMode::AutoDetect | LocationMode::Manual => {
                let name = if self.custom_name.trim().is_empty() {
                    format!("{:.2}, {:.2}", self.lat, self.lon)
                } else {
                    self.custom_name.clone()
                };
                (name, self.lat, self.lon, self.tz_hours)
            }
        }
    }
}

static PRAYER_CONFIG: OnceLock<Mutex<PrayerConfig>> = OnceLock::new();

fn config_lock() -> &'static Mutex<PrayerConfig> {
    PRAYER_CONFIG.get_or_init(|| Mutex::new(PrayerConfig::default()))
}

fn prayer_config_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("NoorGates")
        .join("prayer_config.json")
}

pub fn init_config_from_disk() {
    if let Ok(raw) = std::fs::read_to_string(prayer_config_path())
        && let Ok(cfg) = serde_json::from_str::<PrayerConfig>(&raw)
        && let Ok(mut guard) = config_lock().lock()
    {
        *guard = cfg;
    }
}

pub fn get_config() -> PrayerConfig {
    config_lock()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn set_config(cfg: PrayerConfig) {
    if let Ok(mut guard) = config_lock().lock() {
        *guard = cfg.clone();
    }
    let path = prayer_config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&cfg) {
        let _ = std::fs::write(path, json);
    }
}

pub fn active_location_name() -> String {
    get_config().resolved().0
}

pub fn local_os_tz_hours() -> f64 {
    Local::now().offset().local_minus_utc() as f64 / 3600.0
}

pub fn detect_current_location() -> Result<(String, f64, f64, f64), String> {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::Networking::WinHttp::{
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WinHttpCloseHandle,
            WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
            WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        };

        let to_wide = |s: &str| -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() };
        unsafe {
            let agent = to_wide("NoorGates/1.0");
            let h_session = WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0);
            if h_session.is_null() {
                return Err("Failed to initialize network.".to_string());
            }
            let h_connect = WinHttpConnect(h_session, to_wide("ipwho.is").as_ptr(), 443, 0);
            if h_connect.is_null() {
                WinHttpCloseHandle(h_session);
                return Err("Failed to connect to location service.".to_string());
            }
            let h_req = WinHttpOpenRequest(
                h_connect,
                to_wide("GET").as_ptr(),
                to_wide("/").as_ptr(),
                null(),
                null(),
                null(),
                WINHTTP_FLAG_SECURE,
            );
            if h_req.is_null() {
                WinHttpCloseHandle(h_connect);
                WinHttpCloseHandle(h_session);
                return Err("Failed to create location request.".to_string());
            }
            let ok = WinHttpSendRequest(h_req, null(), 0, null(), 0, 0, 0) != 0
                && WinHttpReceiveResponse(h_req, null_mut()) != 0;
            if !ok {
                WinHttpCloseHandle(h_req);
                WinHttpCloseHandle(h_connect);
                WinHttpCloseHandle(h_session);
                return Err("No internet connection for location detection.".to_string());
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

            let v: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|_| "Invalid location response.".to_string())?;
            if !v.get("success").and_then(|s| s.as_bool()).unwrap_or(false) {
                return Err("Location service returned an error.".to_string());
            }
            let lat = v.get("latitude").and_then(|x| x.as_f64()).ok_or("Missing latitude")?;
            let lon = v.get("longitude").and_then(|x| x.as_f64()).ok_or("Missing longitude")?;
            let tz_sec = v
                .get("timezone")
                .and_then(|t| t.get("offset"))
                .and_then(|o| o.as_f64())
                .unwrap_or_else(|| local_os_tz_hours() * 3600.0);
            let city = v.get("city").and_then(|x| x.as_str()).unwrap_or("");
            let country = v.get("country").and_then(|x| x.as_str()).unwrap_or("");
            let name = match (city.is_empty(), country.is_empty()) {
                (false, false) => format!("{city}, {country}"),
                (false, true) => city.to_string(),
                _ => format!("{lat:.2}, {lon:.2}"),
            };
            Ok((name, lat, lon, tz_sec / 3600.0))
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("Auto-detect is only supported on Windows.".to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImsakiyahSchedule {
    pub imsak: NaiveTime,
    pub subuh: NaiveTime,
    pub terbit: NaiveTime,
    pub dhuha: NaiveTime,
    pub dzuhur: NaiveTime,
    pub ashar: NaiveTime,
    pub maghrib: NaiveTime,
    pub isya: NaiveTime,
}

impl ImsakiyahSchedule {
    pub fn rows(&self) -> [(&'static str, NaiveTime); 8] {
        [
            ("Imsak", self.imsak),
            ("Subuh", self.subuh),
            ("Terbit", self.terbit),
            ("Dhuha", self.dhuha),
            ("Zuhur", self.dzuhur),
            ("Ashar", self.ashar),
            ("Maghrib", self.maghrib),
            ("Isya'", self.isya),
        ]
    }
}

fn julian_day(date: NaiveDate) -> f64 {
    use chrono::Datelike;
    let mut y = date.year() as f64;
    let mut m = date.month() as f64;
    let d = date.day() as f64;
    if m <= 2.0 {
        y -= 1.0;
        m += 12.0;
    }
    let a = (y / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + d + b - 1524.5
}

fn hours_to_naive_time(hours: f64) -> NaiveTime {
    let wrapped = hours.rem_euclid(24.0);
    let total_mins = (wrapped * 60.0).round() as u32 % (24 * 60);
    let h = total_mins / 60;
    let m = total_mins % 60;
    NaiveTime::from_hms_opt(h, m, 0).unwrap_or_else(|| NaiveTime::from_hms_opt(0, 0, 0).unwrap())
}

/// Menghitung jadwal Imsakiyah & Waktu Sholat standar Kemenag RI / NU Online:
/// - Subuh: -20°, Isya: -18°, Ashar: Syafi'i (1x bayangan)
/// - Ihtiyat: +2 menit (Terbit: -2 menit), Imsak: 10 menit sebelum Subuh
#[allow(dead_code)]
pub fn calculate_schedule(date: NaiveDate, city: &City) -> ImsakiyahSchedule {
    calculate_schedule_with_params(date, city.lat, city.lon, city.tz, CalcMethod::Kemenag, AsrMadhhab::Shafii)
}

pub fn calculate_schedule_for_active(date: NaiveDate) -> ImsakiyahSchedule {
    let cfg = get_config();
    let (_, lat, lon, tz) = cfg.resolved();
    calculate_schedule_with_params(date, lat, lon, tz, cfg.method, cfg.madhhab)
}

pub fn calculate_schedule_with_params(
    date: NaiveDate,
    lat: f64,
    lon: f64,
    tz: f64,
    method: CalcMethod,
    madhhab: AsrMadhhab,
) -> ImsakiyahSchedule {
    let jd_noon = julian_day(date) + 0.5 - tz / 24.0;
    let d = jd_noon - 2451545.0;

    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0).to_radians();
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let l = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin())
        .rem_euclid(360.0)
        .to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();

    let ra_hours = (e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0;
    let ra_wrapped = ra_hours.rem_euclid(24.0);
    let mut eqt = q / 15.0 - ra_wrapped;
    if eqt > 12.0 {
        eqt -= 24.0;
    } else if eqt < -12.0 {
        eqt += 24.0;
    }

    let decl = (e.sin() * l.sin()).asin();
    let lat_rad = lat.to_radians();
    let transit = 12.0 + tz - lon / 15.0 - eqt;

    let hour_angle_opt = |alt_deg: f64| -> Option<f64> {
        let alt_rad = alt_deg.to_radians();
        let cos_ha = (alt_rad.sin() - lat_rad.sin() * decl.sin()) / (lat_rad.cos() * decl.cos());
        if cos_ha.abs() >= 1.0 {
            None
        } else {
            Some(cos_ha.acos().to_degrees() / 15.0)
        }
    };
    let hour_angle = |alt_deg: f64| -> f64 {
        let alt_rad = alt_deg.to_radians();
        let cos_ha = (alt_rad.sin() - lat_rad.sin() * decl.sin()) / (lat_rad.cos() * decl.cos());
        cos_ha.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
    };

    let (fajr_deg, isha_deg, isha_offset_mins, ihtiyat_mins) = match method {
        CalcMethod::Kemenag => (-20.0, -18.0, None, 2.0),
        CalcMethod::MWL => (-18.0, -17.0, None, 0.0),
        CalcMethod::ISNA => (-15.0, -15.0, None, 0.0),
        CalcMethod::UmmAlQura => (-18.5, -18.0, Some(90.0), 0.0),
        CalcMethod::Egyptian => (-19.5, -17.5, None, 0.0),
        CalcMethod::Karachi => (-18.0, -18.0, None, 0.0),
        CalcMethod::Diyanet => (-18.0, -17.0, None, 0.0),
    };
    let ihtiyat = ihtiyat_mins / 60.0;

    let sunrise_ha = hour_angle(-0.8333);
    let terbit_h = transit - sunrise_ha - ihtiyat;
    let maghrib_h = transit + sunrise_ha + ihtiyat;
    let night_len = (24.0 - (maghrib_h - terbit_h)).max(1.0);

    let subuh_h = match hour_angle_opt(fajr_deg) {
        Some(ha) => transit - ha + ihtiyat,
        None => terbit_h - night_len / 7.0, // High-latitude 1/7th night rule
    };
    let imsak_h = subuh_h - 10.0 / 60.0;
    let dhuha_h = transit - hour_angle(4.5) + ihtiyat;
    let dzuhur_h = transit + ihtiyat;

    let asr_factor = match madhhab {
        AsrMadhhab::Shafii => 1.0,
        AsrMadhhab::Hanafi => 2.0,
    };
    let asr_alt_deg = (1.0 / (asr_factor + (lat_rad - decl).abs().tan()))
        .atan()
        .to_degrees();
    let ashar_h = transit + hour_angle(asr_alt_deg) + ihtiyat;
    let isya_h = if let Some(mins) = isha_offset_mins {
        maghrib_h + mins / 60.0
    } else {
        match hour_angle_opt(isha_deg) {
            Some(ha) => transit + ha + ihtiyat,
            None => maghrib_h + night_len / 7.0,
        }
    };

    ImsakiyahSchedule {
        imsak: hours_to_naive_time(imsak_h),
        subuh: hours_to_naive_time(subuh_h),
        terbit: hours_to_naive_time(terbit_h),
        dhuha: hours_to_naive_time(dhuha_h),
        dzuhur: hours_to_naive_time(dzuhur_h),
        ashar: hours_to_naive_time(ashar_h),
        maghrib: hours_to_naive_time(maghrib_h),
        isya: hours_to_naive_time(isya_h),
    }
}

pub fn next_prayer_info_for_active(
    now: DateTime<Local>,
) -> Result<(&'static str, DateTime<Local>, usize), String> {
    let cfg = get_config();
    let (_, lat, lon, tz) = cfg.resolved();
    let city = City {
        name: "",
        lat,
        lon,
        tz,
    };
    let today = now.date_naive();
    let sched = calculate_schedule_with_params(today, city.lat, city.lon, city.tz, cfg.method, cfg.madhhab);
    for (idx, (name, t)) in sched.rows().iter().enumerate() {
        let naive = today.and_time(*t);
        if naive > now.naive_local() {
            let dt = Local
                .from_local_datetime(&naive)
                .earliest()
                .ok_or_else(|| "Gagal mengonversi waktu lokal.".to_string())?;
            return Ok((name, dt, idx));
        }
    }
    let tomorrow = today
        .succ_opt()
        .ok_or_else(|| "Gagal menghitung tanggal berikutnya.".to_string())?;
    let tom_sched = calculate_schedule_with_params(tomorrow, city.lat, city.lon, city.tz, cfg.method, cfg.madhhab);
    let naive = tomorrow.and_time(tom_sched.imsak);
    let dt = Local
        .from_local_datetime(&naive)
        .earliest()
        .ok_or_else(|| "Gagal mengonversi waktu lokal.".to_string())?;
    Ok(("Imsak", dt, 0))
}

#[allow(dead_code)]
pub fn next_prayer_info(
    now: DateTime<Local>,
    city: &City,
) -> Result<(&'static str, DateTime<Local>, usize), String> {
    let today = now.date_naive();
    let sched = calculate_schedule(today, city);
    for (idx, (name, t)) in sched.rows().iter().enumerate() {
        let naive = today.and_time(*t);
        if naive > now.naive_local() {
            let dt = Local
                .from_local_datetime(&naive)
                .earliest()
                .ok_or_else(|| "Gagal mengonversi waktu lokal.".to_string())?;
            return Ok((name, dt, idx));
        }
    }
    let tomorrow = today
        .succ_opt()
        .ok_or_else(|| "Gagal menghitung tanggal berikutnya.".to_string())?;
    let tom_sched = calculate_schedule(tomorrow, city);
    let naive = tomorrow.and_time(tom_sched.imsak);
    let dt = Local
        .from_local_datetime(&naive)
        .earliest()
        .ok_or_else(|| "Gagal mengonversi waktu lokal.".to_string())?;
    Ok(("Imsak", dt, 0))
}

pub fn prayer_label(name: &str) -> &'static str {
    match name {
        "Imsak" => crate::i18n::tr("prayer.imsak"),
        "Subuh" => crate::i18n::tr("prayer.subuh"),
        "Terbit" => crate::i18n::tr("prayer.terbit"),
        "Dhuha" => crate::i18n::tr("prayer.dhuha"),
        "Zuhur" => crate::i18n::tr("prayer.zuhur"),
        "Ashar" => crate::i18n::tr("prayer.ashar"),
        "Maghrib" => crate::i18n::tr("prayer.maghrib"),
        "Isya'" => crate::i18n::tr("prayer.isya"),
        _ => "Prayer",
    }
}

pub fn format_indonesian_date(date: NaiveDate) -> String {
    use chrono::Datelike;
    let is_en = crate::i18n::current_lang() == crate::i18n::Lang::En;
    let month = if is_en {
        match date.month() {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            _ => "December",
        }
    } else {
        match date.month() {
            1 => "Januari",
            2 => "Februari",
            3 => "Maret",
            4 => "April",
            5 => "Mei",
            6 => "Juni",
            7 => "Juli",
            8 => "Agustus",
            9 => "September",
            10 => "Oktober",
            11 => "November",
            _ => "Desember",
        }
    };
    format!("{} {} {}", date.day(), month, date.year())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn test_jakarta_schedule_reasonable() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let sched = calculate_schedule(date, &CITIES[0]); // Jakarta
        assert_eq!(sched.subuh.hour(), 4);
        assert!(sched.imsak < sched.subuh);
        assert!(sched.subuh < sched.terbit);
        assert!(sched.terbit < sched.dhuha);
        assert!(sched.dhuha < sched.dzuhur);
        assert!(sched.dzuhur < sched.ashar);
        assert!(sched.ashar < sched.maghrib);
        assert!(sched.maghrib < sched.isya);
    }

    #[test]
    fn test_next_prayer_info() {
        let base = Local.with_ymd_and_hms(2026, 12, 3, 11, 20, 0).unwrap();
        let (name, dt, idx) = next_prayer_info(base, &CITIES[0]).unwrap();
        assert_eq!(name, "Zuhur");
        assert_eq!(idx, 4);
        assert!(dt > base);
    }
}
