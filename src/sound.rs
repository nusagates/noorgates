use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundPreset {
    MelodiLucu,
    Klasik,
    Lembut,
    Cepat,
    Retro8Bit,
    Hening,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundSelection {
    Preset(SoundPreset),
    CustomFile(PathBuf),
}

impl SoundPreset {
    pub const ALL: [SoundPreset; 6] = [
        SoundPreset::MelodiLucu,
        SoundPreset::Klasik,
        SoundPreset::Lembut,
        SoundPreset::Cepat,
        SoundPreset::Retro8Bit,
        SoundPreset::Hening,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SoundPreset::MelodiLucu => "Melodi Lucu (Chime)",
            SoundPreset::Klasik => "Klasik (Beep-Beep)",
            SoundPreset::Lembut => "Lembut (Soft Bell)",
            SoundPreset::Cepat => "Cepat (Urgent)",
            SoundPreset::Retro8Bit => "8-Bit Retro",
            SoundPreset::Hening => "Tanpa Suara (Hening)",
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(SoundPreset::MelodiLucu)
    }

    #[cfg(test)]
    pub fn from_name(name: &str) -> Result<Self, String> {
        match name.trim().to_lowercase().as_str() {
            "melodi" | "lucu" | "chime" => Ok(SoundPreset::MelodiLucu),
            "klasik" | "classic" | "beep" => Ok(SoundPreset::Klasik),
            "lembut" | "soft" | "bell" => Ok(SoundPreset::Lembut),
            "cepat" | "urgent" | "fast" => Ok(SoundPreset::Cepat),
            "retro" | "8bit" | "8-bit" => Ok(SoundPreset::Retro8Bit),
            "hening" | "silent" | "mute" | "none" => Ok(SoundPreset::Hening),
            other => Err(format!(
                "Suara '{other}' tidak dikenal. Pilihan: melodi, klasik, lembut, cepat, retro, hening."
            )),
        }
    }
}

fn notes_for_preset(preset: SoundPreset) -> &'static [(u32, u32, u64)] {
    match preset {
        SoundPreset::MelodiLucu => &[
            (523, 120, 30),  // C5
            (659, 120, 30),  // E5
            (784, 120, 30),  // G5
            (1046, 220, 80), // C6
        ],
        SoundPreset::Klasik => &[
            (880, 180, 90),
            (880, 180, 120),
        ],
        SoundPreset::Lembut => &[
            (523, 240, 100),
            (659, 280, 160),
        ],
        SoundPreset::Cepat => &[
            (1046, 90, 40),
            (880, 90, 40),
            (1046, 90, 40),
            (880, 90, 40),
        ],
        SoundPreset::Retro8Bit => &[
            (659, 90, 25),
            (784, 90, 25),
            (1318, 100, 25),
            (1046, 90, 25),
            (1175, 90, 25),
            (1568, 160, 80),
        ],
        SoundPreset::Hening => &[],
    }
}

pub fn play_loop_with_repeat(
    selection: &SoundSelection,
    stop: &Arc<AtomicBool>,
    max_repeats: u32,
) {
    match selection {
        SoundSelection::Preset(preset) => {
            let mut played = 0u32;
            while !stop.load(Ordering::SeqCst) {
                if max_repeats > 0 && played >= max_repeats {
                    break;
                }
                play_preset_once(*preset, Some(stop));
                played += 1;
                if max_repeats > 0 && played >= max_repeats {
                    break;
                }
                for _ in 0..4 {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
        }
        SoundSelection::CustomFile(path) => {
            if !play_custom_file_loop_with_repeat(path, stop, max_repeats) {
                // Fallback to chime if the audio file cannot be opened
                let fallback = SoundSelection::Preset(SoundPreset::MelodiLucu);
                play_loop_with_repeat(&fallback, stop, max_repeats);
            }
        }
    }
}

pub fn play_preview(selection: &SoundSelection, stop: &Arc<AtomicBool>) {
    match selection {
        SoundSelection::Preset(preset) => play_preset_once(*preset, Some(stop)),
        SoundSelection::CustomFile(path) => {
            play_custom_file_preview(path, stop, Duration::from_secs(5));
        }
    }
}

pub fn play_preset_once(preset: SoundPreset, stop: Option<&Arc<AtomicBool>>) {
    let notes = notes_for_preset(preset);
    if notes.is_empty() {
        return;
    }

    for &(freq, dur, pause) in notes {
        if let Some(flag) = stop
            && flag.load(Ordering::SeqCst)
        {
            break;
        }
        beep_tone(freq, dur);
        if pause > 0 {
            thread::sleep(Duration::from_millis(pause));
        }
    }
}

fn beep_tone(freq: u32, dur_ms: u32) {
    #[cfg(target_os = "windows")]
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::Beep(freq, dur_ms);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (freq, dur_ms);
        print!("\x07");
    }
}

#[cfg(target_os = "windows")]
mod mci {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::null_mut;
    use windows_sys::Win32::Media::Multimedia::mciSendStringW;

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    pub fn send(cmd: &str) -> Result<String, u32> {
        unsafe {
            let wide_cmd = to_wide(cmd);
            let mut buf = [0u16; 256];
            let err = mciSendStringW(wide_cmd.as_ptr(), buf.as_mut_ptr(), buf.len() as u32, null_mut());
            if err == 0 {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                Ok(String::from_utf16_lossy(&buf[..len]))
            } else {
                Err(err)
            }
        }
    }

    pub fn open_audio(path: &Path, alias: &str) -> bool {
        let _ = send(&format!("close {alias}"));
        let p = path.to_string_lossy();
        let cmd_mpeg = format!("open \"{p}\" type mpegvideo alias {alias}");
        if send(&cmd_mpeg).is_ok() {
            return true;
        }
        let cmd_auto = format!("open \"{p}\" alias {alias}");
        send(&cmd_auto).is_ok()
    }

    pub fn close_audio(alias: &str) {
        let _ = send(&format!("stop {alias}"));
        let _ = send(&format!("close {alias}"));
    }
}

fn play_custom_file_loop_with_repeat(
    path: &Path,
    stop: &Arc<AtomicBool>,
    max_repeats: u32,
) -> bool {
    #[cfg(target_os = "windows")]
    {
        let alias = "alarm_main_audio";
        if !mci::open_audio(path, alias) {
            return false;
        }
        if mci::send(&format!("play {alias} from 0")).is_err() {
            mci::close_audio(alias);
            return false;
        }

        let mut played = 0u32;
        while !stop.load(Ordering::SeqCst) {
            if let Ok(mode) = mci::send(&format!("status {alias} mode"))
                && mode.trim().eq_ignore_ascii_case("stopped")
            {
                played += 1;
                if max_repeats > 0 && played >= max_repeats {
                    break;
                }
                let _ = mci::send(&format!("play {alias} from 0"));
            }
            thread::sleep(Duration::from_millis(150));
        }

        mci::close_audio(alias);
        true
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, stop, max_repeats);
        false
    }
}

fn play_custom_file_preview(path: &Path, stop: &Arc<AtomicBool>, max_dur: Duration) {
    #[cfg(target_os = "windows")]
    {
        let alias = "alarm_preview_audio";
        if !mci::open_audio(path, alias) {
            return;
        }
        if mci::send(&format!("play {alias} from 0")).is_err() {
            mci::close_audio(alias);
            return;
        }

        let started = Instant::now();
        while !stop.load(Ordering::SeqCst) && started.elapsed() < max_dur {
            if let Ok(mode) = mci::send(&format!("status {alias} mode"))
                && mode.trim().eq_ignore_ascii_case("stopped")
            {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }

        mci::close_audio(alias);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, stop, max_dur);
    }
}

const BREAK_DONE_TTS_MP3: &[u8] = include_bytes!("../assets/break_done_tts.mp3");

pub fn play_break_done_tts() {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("NoorGates");
    let _ = std::fs::create_dir_all(&dir);
    let audio_path = dir.join("break_done_tts.mp3");

    let needs_write = match std::fs::metadata(&audio_path) {
        Ok(meta) => meta.len() != BREAK_DONE_TTS_MP3.len() as u64,
        Err(_) => true,
    };
    if needs_write {
        let _ = std::fs::write(&audio_path, BREAK_DONE_TTS_MP3);
    }

    let stop = Arc::new(AtomicBool::new(false));
    play_custom_file_preview(&audio_path, &stop, Duration::from_secs(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sound_preset_from_name() {
        assert_eq!(SoundPreset::from_name("melodi").unwrap(), SoundPreset::MelodiLucu);
        assert_eq!(SoundPreset::from_name("klasik").unwrap(), SoundPreset::Klasik);
        assert_eq!(SoundPreset::from_name("lembut").unwrap(), SoundPreset::Lembut);
        assert_eq!(SoundPreset::from_name("cepat").unwrap(), SoundPreset::Cepat);
        assert_eq!(SoundPreset::from_name("retro").unwrap(), SoundPreset::Retro8Bit);
        assert_eq!(SoundPreset::from_name("hening").unwrap(), SoundPreset::Hening);
        assert!(SoundPreset::from_name("invalid").is_err());
    }
}
