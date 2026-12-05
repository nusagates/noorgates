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
            SoundPreset::MelodiLucu => crate::i18n::tr("snd.chime"),
            SoundPreset::Klasik => crate::i18n::tr("snd.classic"),
            SoundPreset::Lembut => crate::i18n::tr("snd.soft"),
            SoundPreset::Cepat => crate::i18n::tr("snd.ding"),
            SoundPreset::Retro8Bit => crate::i18n::tr("snd.mech"),
            SoundPreset::Hening => crate::i18n::tr("snd.silent"),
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

const SOUND_CHIME_MELODY: &[u8] = include_bytes!("../assets/sounds/chime_melody.mp3");
const SOUND_CLASSIC_ALARM: &[u8] = include_bytes!("../assets/sounds/classic_alarm.mp3");
const SOUND_SOFT_BELL: &[u8] = include_bytes!("../assets/sounds/soft_bell.mp3");
const SOUND_GENTLE_DING: &[u8] = include_bytes!("../assets/sounds/gentle_ding.mp3");
const SOUND_MECHANICAL_BELL: &[u8] = include_bytes!("../assets/sounds/mechanical_bell.mp3");

fn preset_asset(preset: SoundPreset) -> Option<(&'static str, &'static [u8])> {
    match preset {
        SoundPreset::MelodiLucu => Some(("chime_melody.mp3", SOUND_CHIME_MELODY)),
        SoundPreset::Klasik => Some(("classic_alarm.mp3", SOUND_CLASSIC_ALARM)),
        SoundPreset::Lembut => Some(("soft_bell.mp3", SOUND_SOFT_BELL)),
        SoundPreset::Cepat => Some(("gentle_ding.mp3", SOUND_GENTLE_DING)),
        SoundPreset::Retro8Bit => Some(("mechanical_bell.mp3", SOUND_MECHANICAL_BELL)),
        SoundPreset::Hening => None,
    }
}

fn ensure_preset_file(preset: SoundPreset) -> Option<PathBuf> {
    let (filename, bytes) = preset_asset(preset)?;
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("NoorGates")
        .join("sounds");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(filename);
    let needs_write = match std::fs::metadata(&path) {
        Ok(meta) => meta.len() != bytes.len() as u64,
        Err(_) => true,
    };
    if needs_write && std::fs::write(&path, bytes).is_err() {
        return None;
    }
    Some(path)
}

pub fn play_loop_with_repeat(
    selection: &SoundSelection,
    stop: &Arc<AtomicBool>,
    max_repeats: u32,
) {
    match selection {
        SoundSelection::Preset(preset) => {
            if *preset == SoundPreset::Hening {
                return;
            }
            if let Some(path) = ensure_preset_file(*preset) {
                let _ = play_custom_file_loop_with_repeat(&path, stop, max_repeats);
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
            play_custom_file_preview(path, stop, Duration::from_secs(6));
        }
    }
}

pub fn play_preset_once(preset: SoundPreset, stop: Option<&Arc<AtomicBool>>) {
    if preset == SoundPreset::Hening {
        return;
    }
    if let Some(path) = ensure_preset_file(preset) {
        let local_stop = Arc::new(AtomicBool::new(false));
        let flag = stop.unwrap_or(&local_stop);
        play_custom_file_preview(&path, flag, Duration::from_secs(6));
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
