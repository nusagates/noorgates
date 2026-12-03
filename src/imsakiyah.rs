use chrono::{DateTime, Local, NaiveDate, NaiveTime, TimeZone};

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
];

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
pub fn calculate_schedule(date: NaiveDate, city: &City) -> ImsakiyahSchedule {
    let jd_noon = julian_day(date) + 0.5 - city.tz / 24.0;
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
    let lat_rad = city.lat.to_radians();
    let transit = 12.0 + city.tz - city.lon / 15.0 - eqt;

    let hour_angle = |alt_deg: f64| -> f64 {
        let alt_rad = alt_deg.to_radians();
        let cos_ha = (alt_rad.sin() - lat_rad.sin() * decl.sin()) / (lat_rad.cos() * decl.cos());
        cos_ha.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
    };

    let ihtiyat = 2.0 / 60.0;
    let subuh_h = transit - hour_angle(-20.0) + ihtiyat;
    let imsak_h = subuh_h - 10.0 / 60.0;
    let terbit_h = transit - hour_angle(-0.8333) - ihtiyat;
    let dhuha_h = transit - hour_angle(4.5) + ihtiyat;
    let dzuhur_h = transit + ihtiyat;

    let asr_alt_deg = (1.0 / (1.0 + (lat_rad - decl).abs().tan()))
        .atan()
        .to_degrees();
    let ashar_h = transit + hour_angle(asr_alt_deg) + ihtiyat;
    let maghrib_h = transit + hour_angle(-0.8333) + ihtiyat;
    let isya_h = transit + hour_angle(-18.0) + ihtiyat;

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

pub fn format_indonesian_date(date: NaiveDate) -> String {
    use chrono::Datelike;
    let month = match date.month() {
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
