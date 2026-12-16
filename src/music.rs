// Фоновая музыка: список мелодий и воспроизведение WAV через ALSA.
// ALSA подключается динамически (dlopen), чтобы не тянуть сборочные
// зависимости; если звукового устройства нет, приложение просто молчит.

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

/// Пункты меню музыки. Индекс пункта — это выбор в `MusicPlayer`.
pub const MELODY_NAMES: &[&str] = &["Without Music", "SongOfWaves"];
/// По умолчанию включена SongOfWaves.
pub const DEFAULT_MELODY: usize = 1;

const SONG_OF_WAVES: &[u8] = include_bytes!("../assets/song_of_waves.wav");

/// WAV-данные мелодии; `None` — тишина («Without Music»).
pub fn melody_wav(index: usize) -> Option<&'static [u8]> {
    match index {
        1 => Some(SONG_OF_WAVES),
        _ => None,
    }
}

pub struct MusicPlayer {
    selected: usize,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl MusicPlayer {
    pub fn new(selected: usize) -> Self {
        Self {
            selected,
            stop: Arc::new(AtomicBool::new(false)),
            thread: None,
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn select(&mut self, index: usize) {
        if index >= MELODY_NAMES.len() {
            return;
        }
        if self.selected != index {
            self.stop_current();
            self.selected = index;
        }
        self.sync();
    }

    /// Запускает выбранную мелодию, если она ещё не играет.
    /// Вызывается каждый кадр, поэтому первый запуск произойдёт
    /// только при первом реальном показе приложения (не в тестах).
    pub fn sync(&mut self) {
        if self.thread.is_some() {
            return;
        }
        let Some(wav) = melody_wav(self.selected) else {
            return;
        };
        let stop = self.stop.clone();
        if let Ok(handle) = thread::Builder::new()
            .name("music".into())
            .spawn(move || run_player(wav, stop))
        {
            self.thread = Some(handle);
        }
    }

    fn stop_current(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
        self.stop = Arc::new(AtomicBool::new(false));
    }
}

impl Drop for MusicPlayer {
    fn drop(&mut self) {
        self.stop_current();
    }
}

/// Разобранный PCM-поток из WAV-файла (16 бит).
struct WavPcm {
    data: &'static [u8],
    channels: u16,
    sample_rate: u32,
    bits: u16,
}

fn parse_wav(bytes: &'static [u8]) -> Option<WavPcm> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12;
    let mut format = None;
    let mut data = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        let body_start = pos + 8;
        let body_end = body_start.saturating_add(size).min(bytes.len());
        if id == b"fmt " && size >= 16 && body_start + 16 <= bytes.len() {
            let audio_format = u16::from_le_bytes([bytes[body_start], bytes[body_start + 1]]);
            let channels = u16::from_le_bytes([bytes[body_start + 2], bytes[body_start + 3]]);
            let sample_rate = u32::from_le_bytes(
                bytes[body_start + 4..body_start + 8]
                    .try_into()
                    .ok()?,
            );
            let bits = u16::from_le_bytes([bytes[body_start + 14], bytes[body_start + 15]]);
            format = Some((audio_format, channels, sample_rate, bits));
        } else if id == b"data" {
            data = Some(&bytes[body_start..body_end]);
        }
        if data.is_some() && format.is_some() {
            break;
        }
        // Чанки выровнены по чётному байту.
        pos = body_start.saturating_add(size).saturating_add(size & 1);
    }
    let (audio_format, channels, sample_rate, bits) = format?;
    let data = data?;
    if audio_format != 1 || bits != 16 || channels == 0 || sample_rate == 0 || data.is_empty() {
        return None;
    }
    Some(WavPcm {
        data,
        channels,
        sample_rate,
        bits,
    })
}

type SndPcmOpen =
    unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
type SndPcmSetParams = unsafe extern "C" fn(
    *mut c_void,
    c_int,
    c_int,
    c_uint,
    c_uint,
    c_int,
    c_uint,
) -> c_int;
type SndPcmWritei = unsafe extern "C" fn(*mut c_void, *const c_void, c_ulong) -> c_long;
type SndPcmRecover = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
type SndPcmAction = unsafe extern "C" fn(*mut c_void) -> c_int;

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

struct Alsa {
    handle: *mut c_void,
    open: SndPcmOpen,
    set_params: SndPcmSetParams,
    writei: SndPcmWritei,
    recover: SndPcmRecover,
    drain: SndPcmAction,
    drop: SndPcmAction,
    close: SndPcmAction,
}

impl Alsa {
    fn load() -> Option<Self> {
        const RTLD_LAZY: c_int = 1;
        for lib in ["libasound.so.2", "libasound.so"] {
            let Ok(name) = CString::new(lib) else {
                continue;
            };
            let handle = unsafe { dlopen(name.as_ptr(), RTLD_LAZY) };
            if handle.is_null() {
                continue;
            }
            let loaded = unsafe {
                (|| {
                    Some(Self {
                        handle,
                        open: load_symbol(handle, c"snd_pcm_open")?,
                        set_params: load_symbol(handle, c"snd_pcm_set_params")?,
                        writei: load_symbol(handle, c"snd_pcm_writei")?,
                        recover: load_symbol(handle, c"snd_pcm_recover")?,
                        drain: load_symbol(handle, c"snd_pcm_drain")?,
                        drop: load_symbol(handle, c"snd_pcm_drop")?,
                        close: load_symbol(handle, c"snd_pcm_close")?,
                    })
                })()
            };
            if let Some(alsa) = loaded {
                return Some(alsa);
            }
            unsafe {
                dlclose(handle);
            }
        }
        None
    }
}

impl Drop for Alsa {
    fn drop(&mut self) {
        unsafe {
            dlclose(self.handle);
        }
    }
}

unsafe fn load_symbol<T: Copy>(handle: *mut c_void, name: &CStr) -> Option<T> {
    let ptr = unsafe { dlsym(handle, name.as_ptr()) };
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { std::mem::transmute_copy(&ptr) })
}

/// Проигрывает мелодию по кругу, пока не выставлен флаг остановки.
fn run_player(wav: &'static [u8], stop: Arc<AtomicBool>) {
    let Some(alsa) = Alsa::load() else {
        return;
    };
    let Some(pcm) = parse_wav(wav) else {
        return;
    };
    const SND_PCM_FORMAT_S16_LE: c_int = 2;
    const SND_PCM_ACCESS_RW_INTERLEAVED: c_int = 3;
    const PLAYBACK: c_int = 0;
    const CHUNK_FRAMES: usize = 2048;
    const LATENCY_US: c_uint = 100_000;

    let device = CString::new("default").expect("static string has no NUL");
    let mut handle: *mut c_void = ptr::null_mut();
    unsafe {
        if (alsa.open)(&mut handle, device.as_ptr(), PLAYBACK, 0) != 0 || handle.is_null() {
            return;
        }
        let params_ok = (alsa.set_params)(
            handle,
            SND_PCM_FORMAT_S16_LE,
            SND_PCM_ACCESS_RW_INTERLEAVED,
            pcm.channels as c_uint,
            pcm.sample_rate,
            1,
            LATENCY_US,
        ) == 0;
        if !params_ok {
            (alsa.close)(handle);
            return;
        }

        let frame_bytes = pcm.channels as usize * pcm.bits as usize / 8;
        let total_frames = pcm.data.len() / frame_bytes;
        'playback: while !stop.load(Ordering::Relaxed) {
            let mut offset = 0;
            while offset < total_frames {
                if stop.load(Ordering::Relaxed) {
                    break 'playback;
                }
                let frames = (total_frames - offset).min(CHUNK_FRAMES);
                let ptr = pcm.data.as_ptr().add(offset * frame_bytes) as *const c_void;
                let written = (alsa.writei)(handle, ptr, frames as c_ulong);
                if written < 0 {
                    if (alsa.recover)(handle, written as c_int, 1) < 0 {
                        break 'playback;
                    }
                } else if written == 0 {
                    break 'playback;
                } else {
                    offset += written as usize;
                }
            }
        }

        if stop.load(Ordering::Relaxed) {
            (alsa.drop)(handle);
        } else {
            (alsa.drain)(handle);
        }
        (alsa.close)(handle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_of_waves_is_valid_16_bit_mono_wav() {
        let wav = parse_wav(melody_wav(DEFAULT_MELODY).expect("default melody must exist"))
            .expect("embedded wav must be valid");
        assert_eq!(wav.channels, 1);
        assert_eq!(wav.bits, 16);
        assert_eq!(wav.sample_rate, 16000);
        assert!(!wav.data.is_empty());
    }

    #[test]
    fn without_music_has_no_wav() {
        assert!(melody_wav(0).is_none());
        assert!(melody_wav(DEFAULT_MELODY).is_some());
    }
}
