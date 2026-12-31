//! WinMM keeps both pointers until reset. Both allocations remain stable while
//! recording, and teardown runs for cancellation, errors and the normal stop.
use std::time::Instant;
use windows_sys::Win32::Media::Audio::*;
const SIZE: u32 = std::mem::size_of::<WAVEHDR>() as u32;
pub struct Mic {
    device: HWAVEIN,
    header: Box<WAVEHDR>,
    pcm: Vec<u8>,
    since: Instant,
}
pub fn start_mic() -> anyhow::Result<Mic> {
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: 16000,
        nAvgBytesPerSec: 32000,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut mic = Mic {
        device: std::ptr::null_mut(),
        header: Box::default(),
        pcm: vec![0; 960000],
        since: Instant::now(),
    };
    mic.header.lpData = mic.pcm.as_mut_ptr();
    mic.header.dwBufferLength = mic.pcm.len() as u32;
    // SAFETY: no callbacks, a single pinned heap buffer and PCM format as above.
    unsafe {
        anyhow::ensure!(
            waveInOpen(&mut mic.device, WAVE_MAPPER, &format, 0, 0, 0) == 0,
            "Check microphone access. A mono 16 kHz input is required."
        );
        anyhow::ensure!(
            waveInPrepareHeader(mic.device, &mut *mic.header, SIZE) == 0
                && waveInAddBuffer(mic.device, &mut *mic.header, SIZE) == 0
                && waveInStart(mic.device) == 0,
            "Windows could not start recording"
        );
    }
    Ok(mic)
}
impl Mic {
    pub fn finished(&mut self) -> bool {
        self.since.elapsed().as_secs() >= 30
    }
    fn release(&mut self) {
        if !self.device.is_null() {
            // SAFETY: waveInReset returns queued buffers before unprepare.
            unsafe {
                waveInReset(self.device);
                waveInUnprepareHeader(self.device, &mut *self.header, SIZE);
                waveInClose(self.device);
            }
            self.device = std::ptr::null_mut();
        }
    }
    pub fn finish(mut self) -> anyhow::Result<Vec<u8>> {
        self.release();
        self.pcm.truncate(self.header.dwBytesRecorded as usize);
        Ok(std::mem::take(&mut self.pcm))
    }
}
impl Drop for Mic {
    fn drop(&mut self) {
        self.release()
    }
}
