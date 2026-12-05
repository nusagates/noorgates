#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod gui;
mod i18n;
mod imsakiyah;
mod overlay;
mod pomodoro_pill;
mod quran;
mod sound;
mod widget;

use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone};
use sound::{SoundPreset, SoundSelection};
use std::env;
use std::io::{self, BufRead, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration as StdDuration;

#[derive(Debug, PartialEq, Eq)]
enum Mode {
    Help,
    Interactive,
    Widget,
    At { time: String, label: String },
    In { duration: String, label: String },
}

fn main() {
    i18n::init_from_disk();
    imsakiyah::init_config_from_disk();
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Mode::Help) => print_help(),
        Ok(Mode::Interactive) => gui::run(),
        Ok(Mode::Widget) => {
            use std::sync::Arc;
            use std::sync::atomic::{AtomicBool, AtomicUsize};
            widget::open(Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        }
        Ok(Mode::At { time, label }) => {
            if let Err(err) = run_alarm_at(&time, &label) {
                eprintln!("Error: {err}");
                std::process::exit(1);
            }
        }
        Ok(Mode::In { duration, label }) => {
            if let Err(err) = run_timer_in(&duration, &label) {
                eprintln!("Error: {err}");
                std::process::exit(1);
            }
        }
        Err(err) => {
            eprintln!("Error: {err}\n");
            print_help();
            std::process::exit(1);
        }
    }
}

fn parse_args(args: &[String]) -> Result<Mode, String> {
    if args.is_empty() {
        return Ok(Mode::Interactive);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => Ok(Mode::Help),
        "--widget" | "widget" => Ok(Mode::Widget),
        "at" => {
            if args.len() < 2 {
                return Err("Waktu alarm harus diisi, contoh: alarm at 07:30 \"Bangun!\"".to_string());
            }
            let time = args[1].clone();
            let label = if args.len() > 2 {
                args[2..].join(" ")
            } else {
                "Alarm berbunyi!".to_string()
            };
            Ok(Mode::At { time, label })
        }
        "in" => {
            if args.len() < 2 {
                return Err("Durasi timer harus diisi, contoh: alarm in 5m \"Istirahat\"".to_string());
            }
            let duration = args[1].clone();
            let label = if args.len() > 2 {
                args[2..].join(" ")
            } else {
                "Waktu habis!".to_string()
            };
            Ok(Mode::In { duration, label })
        }
        other => Err(format!("Perintah tidak dikenal: '{other}'")),
    }
}

fn print_help() {
    println!(
        "NoorGates — Alarm & Jadwal Shalat (Rust)\n\
         \n\
         PENGGUNAAN:\n\
         \x20 alarm                        Mode interaktif\n\
         \x20 alarm at <HH:MM[:SS]> [msg]  Setel alarm pada jam tertentu\n\
         \x20 alarm in <durasi> [msg]      Setel timer hitung mundur (contoh: 10s, 5m, 1h30m)\n\
         \x20 alarm --help                 Tampilkan bantuan ini"
    );
}

#[cfg(not(target_os = "windows"))]
fn run_interactive() {
    println!("=== Alarm & Timer CLI ===");
    println!("Waktu sekarang: {}", Local::now().format("%Y-%m-%d %H:%M:%S"));
    println!("1. Setel Alarm (berdasarkan jam, misal 07:30)");
    println!("2. Setel Timer (hitung mundur, misal 5m atau 10s)");
    println!("3. Keluar");

    let choice = prompt("Pilih menu (1-3): ");
    match choice.trim() {
        "1" => {
            let time = prompt("Masukkan jam alarm (HH:MM atau HH:MM:SS): ");
            let label_input = prompt("Pesan alarm (kosongkan untuk default): ");
            let label = if label_input.trim().is_empty() {
                "Alarm berbunyi!".to_string()
            } else {
                label_input.trim().to_string()
            };
            if let Err(err) = run_alarm_at(time.trim(), &label) {
                eprintln!("Error: {err}");
            }
        }
        "2" => {
            let dur = prompt("Masukkan durasi (contoh: 10s, 5m, 1h30m): ");
            let label_input = prompt("Pesan timer (kosongkan untuk default): ");
            let label = if label_input.trim().is_empty() {
                "Waktu habis!".to_string()
            } else {
                label_input.trim().to_string()
            };
            if let Err(err) = run_timer_in(dur.trim(), &label) {
                eprintln!("Error: {err}");
            }
        }
        "3" => println!("Keluar."),
        _ => eprintln!("Pilihan tidak valid."),
    }
}

#[cfg(not(target_os = "windows"))]
fn prompt(message: &str) -> String {
    print!("{message}");
    let _ = io::stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input
}

pub(crate) fn parse_target_time(input: &str) -> Result<NaiveTime, String> {
    let trimmed = input.trim();
    let upper = trimmed.to_ascii_uppercase();
    NaiveTime::parse_from_str(trimmed, "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(trimmed, "%H:%M"))
        .or_else(|_| NaiveTime::parse_from_str(&upper, "%I:%M:%S %p"))
        .or_else(|_| NaiveTime::parse_from_str(&upper, "%I:%M %p"))
        .map_err(|_| format!("Invalid time format: '{trimmed}'. Use HH:MM or HH:MM AM/PM."))
}

pub(crate) fn next_alarm_datetime(now: DateTime<Local>, target_time: NaiveTime) -> Result<DateTime<Local>, String> {
    let today = now.date_naive();
    let mut target_naive = today.and_time(target_time);
    if target_naive <= now.naive_local() {
        let tomorrow = today
            .succ_opt()
            .ok_or_else(|| "Gagal menghitung tanggal berikutnya.".to_string())?;
        target_naive = tomorrow.and_time(target_time);
    }

    Local
        .from_local_datetime(&target_naive)
        .earliest()
        .ok_or_else(|| "Gagal mengonversi waktu lokal.".to_string())
}

pub(crate) fn parse_duration(input: &str) -> Result<Duration, String> {
    let trimmed = input.trim().to_lowercase();
    if trimmed.is_empty() {
        return Err("Durasi tidak boleh kosong.".to_string());
    }

    let mut total_secs: i64 = 0;
    let mut num_buf = String::new();

    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            num_buf.push(ch);
            continue;
        }
        if num_buf.is_empty() {
            return Err(format!("Format durasi tidak valid: '{input}'"));
        }
        let val: i64 = num_buf
            .parse()
            .map_err(|_| format!("Angka durasi terlalu besar: '{num_buf}'"))?;
        num_buf.clear();

        let multiplier = match ch {
            'h' => 3600,
            'm' => 60,
            's' => 1,
            _ => return Err(format!("Satuan durasi tidak dikenal '{ch}'. Gunakan h, m, atau s.")),
        };
        total_secs = total_secs
            .checked_add(val * multiplier)
            .ok_or_else(|| "Durasi terlalu panjang.".to_string())?;
    }

    if !num_buf.is_empty() {
        let val: i64 = num_buf
            .parse()
            .map_err(|_| format!("Angka durasi tidak valid: '{num_buf}'"))?;
        total_secs = total_secs
            .checked_add(val)
            .ok_or_else(|| "Durasi terlalu panjang.".to_string())?;
    }

    if total_secs <= 0 {
        return Err("Durasi harus lebih dari 0 detik.".to_string());
    }

    Ok(Duration::seconds(total_secs))
}

fn run_alarm_at(time_str: &str, label: &str) -> Result<(), String> {
    let target_time = parse_target_time(time_str)?;
    let now = Local::now();
    let target_dt = next_alarm_datetime(now, target_time)?;
    wait_until(target_dt, label)
}

fn run_timer_in(dur_str: &str, label: &str) -> Result<(), String> {
    let dur = parse_duration(dur_str)?;
    let target_dt = Local::now() + dur;
    wait_until(target_dt, label)
}

pub(crate) fn format_remaining(seconds: i64) -> String {
    let secs = seconds.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

fn wait_until(target_dt: DateTime<Local>, label: &str) -> Result<(), String> {
    println!("Alarm disetel untuk: {}", target_dt.format("%Y-%m-%d %H:%M:%S"));
    println!("Pesan: {label}");
    println!("Tekan Ctrl+C untuk membatalkan.\n");

    loop {
        let now = Local::now();
        let remaining = target_dt.signed_duration_since(now).num_seconds();
        if remaining <= 0 {
            break;
        }
        print!(
            "\rSekarang: {} | Sisa waktu: {}   ",
            now.format("%H:%M:%S"),
            format_remaining(remaining)
        );
        let _ = io::stdout().flush();
        thread::sleep(StdDuration::from_millis(500));
    }

    println!("\n");
    trigger_alarm(label, SoundSelection::Preset(SoundPreset::MelodiLucu));
    Ok(())
}

pub(crate) fn trigger_alarm(label: &str, sound: SoundSelection) {
    trigger_alarm_themed(
        label,
        sound,
        overlay::OverlayTheme::Alarm,
        overlay::OverlayLockMode::Free,
    );
}

pub(crate) fn trigger_alarm_themed(
    label: &str,
    sound: SoundSelection,
    theme: overlay::OverlayTheme,
    lock_mode: overlay::OverlayLockMode,
) {
    trigger_alarm_themed_with_options(label, sound, theme, lock_mode, None, 0, None);
}

pub(crate) fn trigger_alarm_themed_with_options(
    label: &str,
    sound: SoundSelection,
    theme: overlay::OverlayTheme,
    lock_mode: overlay::OverlayLockMode,
    auto_close_secs: Option<u32>,
    sound_repeats: u32,
    external_stop: Option<Arc<AtomicBool>>,
) {
    println!("========================================");
    println!("  ALARM!  {label}");
    println!("  Waktu:  {}", Local::now().format("%Y-%m-%d %H:%M:%S"));
    println!("========================================");
    println!("Klik layar atau tekan ENTER di terminal untuk mematikan...");

    let stop = external_stop.unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
    let stop_reader = Arc::clone(&stop);
    let stop_overlay = Arc::clone(&stop);
    let stop_sound = Arc::new(AtomicBool::new(false));
    let stop_sound_watcher = Arc::clone(&stop_sound);
    let stop_for_sound_watcher = Arc::clone(&stop);
    let overlay_label = label.to_string();

    let overlay_handle = thread::spawn(move || {
        overlay::show(
            &overlay_label,
            theme,
            lock_mode,
            auto_close_secs,
            stop_overlay,
        );
    });

    // Auto-mute audio after 90s to save battery if left unattended, while keeping overlay open.
    thread::spawn(move || {
        let started = std::time::Instant::now();
        while !stop_for_sound_watcher.load(Ordering::SeqCst) {
            if started.elapsed() >= StdDuration::from_secs(90) {
                break;
            }
            thread::sleep(StdDuration::from_millis(250));
        }
        stop_sound_watcher.store(true, Ordering::SeqCst);
    });

    thread::spawn(move || {
        let stdin = io::stdin();
        let mut line = String::new();
        if let Ok(n) = stdin.lock().read_line(&mut line)
            && n > 0
        {
            stop_reader.store(true, Ordering::SeqCst);
        }
    });

    sound::play_loop_with_repeat(&sound, &stop_sound, sound_repeats);

    let _ = overlay_handle.join();
    stop.store(true, Ordering::SeqCst);
    stop_sound.store(true, Ordering::SeqCst);
    println!("Alarm dimatikan.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_duration() {
        assert_eq!(parse_duration("10s").unwrap(), Duration::seconds(10));
        assert_eq!(parse_duration("5m").unwrap(), Duration::minutes(5));
        assert_eq!(parse_duration("1h30m15s").unwrap(), Duration::seconds(5415));
        assert_eq!(parse_duration("45").unwrap(), Duration::seconds(45));
        assert!(parse_duration("0s").is_err());
        assert!(parse_duration("abc").is_err());
        assert!(parse_duration("").is_err());
    }

    #[test]
    fn test_parse_target_time() {
        assert_eq!(
            parse_target_time("07:30").unwrap(),
            NaiveTime::from_hms_opt(7, 30, 0).unwrap()
        );
        assert_eq!(
            parse_target_time("23:59:59").unwrap(),
            NaiveTime::from_hms_opt(23, 59, 59).unwrap()
        );
        assert!(parse_target_time("25:00").is_err());
    }

    #[test]
    fn test_next_alarm_datetime_rollover() {
        let base = Local.with_ymd_and_hms(2026, 12, 3, 10, 0, 0).unwrap();
        let later = NaiveTime::from_hms_opt(11, 0, 0).unwrap();
        let earlier = NaiveTime::from_hms_opt(9, 0, 0).unwrap();

        assert_eq!(
            next_alarm_datetime(base, later).unwrap(),
            Local.with_ymd_and_hms(2026, 12, 3, 11, 0, 0).unwrap()
        );
        assert_eq!(
            next_alarm_datetime(base, earlier).unwrap(),
            Local.with_ymd_and_hms(2026, 12, 4, 9, 0, 0).unwrap()
        );
    }

    #[test]
    fn test_parse_args() {
        assert_eq!(parse_args(&[]).unwrap(), Mode::Interactive);
        assert_eq!(
            parse_args(&["at".into(), "07:30".into(), "Bangun".into()]).unwrap(),
            Mode::At {
                time: "07:30".into(),
                label: "Bangun".into(),
            }
        );
        assert_eq!(
            parse_args(&["in".into(), "5m".into()]).unwrap(),
            Mode::In {
                duration: "5m".into(),
                label: "Waktu habis!".into(),
            }
        );
        assert!(parse_args(&["unknown".into()]).is_err());
    }
}
