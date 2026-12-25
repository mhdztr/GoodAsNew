//! Lightweight native hardware backends for interactive & automated meetup tests:
//! - Linux native microphone capture (PipeWire/PulseAudio/ALSA) + Goertzel tone detector
//! - Linux native V4L2 webcam capture (MJPEG / YUYV->BMP) with zero external crates
//! - Bounded local 32 MiB storage sequential/random throughput & stall benchmark
//! - Live USB/display/AC/SD port hot-plug snapshot
//! - Offline Wi-Fi RSSI / nearby AP / Bluetooth controller live sanity check

use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
#[cfg(target_os = "linux")]
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
#[cfg(target_os = "linux")]
use std::time::Duration;
use std::time::Instant;

use goodasnew_core::{StorageBenchResult, WirelessCheckResult};
use serde::Serialize;

// ---------------------------------------------------------------------------
// 1. Minimal pure-Rust Base64 encoder (zero extra crate dependency)
// ---------------------------------------------------------------------------

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn encode_base64(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((n >> 18) & 63) as usize] as char);
        out.push(B64_CHARS[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64_CHARS[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64_CHARS[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

// ---------------------------------------------------------------------------
// 2. Native Microphone Meter + Goertzel Single-Frequency Tone Detector
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct AudioHardwareInfo {
    pub cards: Vec<String>,
    pub native_backend: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MicMeterStatus {
    pub running: bool,
    pub backend: String,
    pub level_pct: u8,
    pub peak_pct: u8,
    pub tone_ratio: f32,
    pub error: Option<String>,
}

pub struct MicMeterInner {
    pub running: bool,
    pub backend: String,
    pub level_pct: u8,
    pub peak_pct: u8,
    pub target_freq_hz: Option<f32>,
    pub tone_ratio: f32,
    pub error: Option<String>,
    pub cancel: Arc<AtomicBool>,
}

impl Default for MicMeterInner {
    fn default() -> Self {
        Self {
            running: false,
            backend: "none".to_string(),
            level_pct: 0,
            peak_pct: 0,
            target_freq_hz: None,
            tone_ratio: 0.0,
            error: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Pure-Rust Goertzel power ratio at `target_hz` over `samples` (normalized 0.0..1.0+).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn goertzel_tone_ratio(samples: &[f32], sample_rate: f32, target_hz: f32) -> f32 {
    if samples.len() < 32 || target_hz <= 0.0 || sample_rate <= 0.0 {
        return 0.0;
    }
    let n = samples.len() as f32;
    let k = (0.5 + (n * target_hz) / sample_rate).floor();
    let omega = (2.0 * std::f32::consts::PI * k) / n;
    let coeff = 2.0 * omega.cos();
    let mut q0;
    let mut q1 = 0.0f32;
    let mut q2 = 0.0f32;
    let mut total_energy = 0.0f32;

    for &x in samples {
        total_energy += x * x;
        q0 = coeff * q1 - q2 + x;
        q2 = q1;
        q1 = q0;
    }
    if total_energy < 1e-7 {
        return 0.0;
    }
    let power = q1 * q1 + q2 * q2 - q1 * q2 * coeff;
    let tone_rms = (power.max(0.0).sqrt()) / n;
    let total_rms = (total_energy / n).sqrt();
    if total_rms < 1e-5 {
        0.0
    } else {
        (tone_rms / total_rms).clamp(0.0, 4.0)
    }
}

#[cfg(target_os = "linux")]
fn sanitized_host_command(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    if std::env::var_os("APPIMAGE").is_some() {
        cmd.env_remove("LD_LIBRARY_PATH");
        cmd.env_remove("LD_PRELOAD");
    }
    cmd
}

#[cfg(target_os = "linux")]
fn linux_command_exists(program: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| dir.join(program).is_file())
}

pub fn probe_audio_hardware() -> AudioHardwareInfo {
    #[cfg(target_os = "linux")]
    {
        let mut cards = Vec::new();
        if let Ok(raw) = std::fs::read_to_string("/proc/asound/cards") {
            for line in raw.lines() {
                let trimmed = line.trim();
                if let Some(idx) = trimmed.find("]: ") {
                    let desc = trimmed[idx + 3..].trim();
                    if !desc.is_empty() {
                        cards.push(desc.to_string());
                    }
                }
            }
        }
        let native_backend = if linux_command_exists("pw-record") {
            Some("pipewire".to_string())
        } else if linux_command_exists("parec") {
            Some("pulseaudio".to_string())
        } else if linux_command_exists("arecord") {
            Some("alsa".to_string())
        } else {
            None
        };
        AudioHardwareInfo {
            cards,
            native_backend,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        AudioHardwareInfo {
            cards: Vec::new(),
            native_backend: None,
        }
    }
}

#[cfg(target_os = "linux")]
fn spawn_linux_audio_capture() -> Result<(&'static str, std::process::Child), String> {
    use std::process::Stdio;

    let candidates: &[(&str, &str, &[&str])] = &[
        (
            "pipewire",
            "pw-record",
            &[
                "--raw",
                "--latency",
                "32ms",
                "--format",
                "s16",
                "--rate",
                "16000",
                "--channels",
                "1",
                "-",
            ],
        ),
        (
            "pulseaudio",
            "parec",
            &["--format=s16le", "--rate=16000", "--channels=1"],
        ),
        (
            "alsa",
            "arecord",
            &[
                "-q", "-f", "S16_LE", "-r", "16000", "-c", "1", "-t", "raw", "-",
            ],
        ),
    ];

    let mut last_err = "no Linux audio capture tool found (pw-record, parec, arecord)".to_string();
    for &(label, prog, args) in candidates {
        if !linux_command_exists(prog) {
            continue;
        }
        match sanitized_host_command(prog)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => return Ok((label, child)),
            Err(err) => last_err = format!("{prog}: {err}"),
        }
    }
    Err(last_err)
}

pub fn start_native_mic_meter(
    mic_arc: Arc<Mutex<MicMeterInner>>,
    target_freq_hz: Option<f32>,
) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        let (backend, mut child) = spawn_linux_audio_capture()?;
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("audio capture stdout unavailable".to_string());
        };

        let cancel_token = Arc::new(AtomicBool::new(false));
        {
            let mut guard = mic_arc
                .lock()
                .map_err(|_| "mic state lock poisoned".to_string())?;
            guard.cancel.store(true, Ordering::SeqCst);
            guard.running = true;
            guard.backend = backend.to_string();
            guard.level_pct = 0;
            guard.peak_pct = 0;
            guard.target_freq_hz = target_freq_hz;
            guard.tone_ratio = 0.0;
            guard.error = None;
            guard.cancel = Arc::clone(&cancel_token);
        }

        let cancel = Arc::clone(&cancel_token);
        let state_bg = Arc::clone(&mic_arc);
        std::thread::spawn(move || {
            let started = Instant::now();
            // 1024 bytes = 512 s16le mono samples = 32 ms at 16 kHz.
            let mut raw = [0u8; 1024];
            let mut samples = [0.0f32; 512];
            // Skip initial 44-byte WAV header if pw-record outputs one on some versions.
            let mut first_chunk = true;

            while !cancel.load(Ordering::Relaxed) && started.elapsed() < Duration::from_secs(45) {
                match stdout.read_exact(&mut raw) {
                    Ok(()) => {
                        let start_off = if first_chunk && &raw[0..4] == b"RIFF" {
                            44
                        } else {
                            0
                        };
                        first_chunk = false;

                        let mut max_abs = 0.0f32;
                        let mut count = 0usize;
                        for pair in raw[start_off..].as_chunks::<2>().0 {
                            let s = i16::from_le_bytes(*pair) as f32 / 32768.0;
                            let a = s.abs();
                            if a > max_abs {
                                max_abs = a;
                            }
                            if count < samples.len() {
                                samples[count] = s;
                                count += 1;
                            }
                        }

                        let level = ((max_abs * 160.0).min(100.0)).round() as u8;
                        if let Ok(mut guard) = state_bg.lock() {
                            if !Arc::ptr_eq(&guard.cancel, &cancel) {
                                break;
                            }
                            guard.level_pct = level;
                            if level > guard.peak_pct {
                                guard.peak_pct = level;
                            }
                            guard.tone_ratio = match guard.target_freq_hz {
                                Some(freq) if count >= 64 => {
                                    goertzel_tone_ratio(&samples[..count], 16000.0, freq)
                                }
                                _ => 0.0,
                            };
                        }
                    }
                    Err(_) => break,
                }
            }

            let _ = child.kill();
            let _ = child.wait();
            if let Ok(mut guard) = state_bg.lock()
                && Arc::ptr_eq(&guard.cancel, &cancel)
            {
                guard.running = false;
                guard.level_pct = 0;
            }
        });

        Ok(backend.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (mic_arc, target_freq_hz);
        Err("Native mic fallback is only required on Linux AppImage".to_string())
    }
}

// ---------------------------------------------------------------------------
// 3. Native Linux V4L2 Webcam Capture (MJPEG / YUYV->BMP, zero crates)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct CameraDeviceInfo {
    pub path: String,
    pub name: String,
    pub driver: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CameraFrameResponse {
    pub running: bool,
    pub device_name: Option<String>,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub frame_seq: u64,
    pub data_url: Option<String>,
    pub error: Option<String>,
}

pub struct CameraInner {
    pub running: bool,
    pub device_name: Option<String>,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub frame_seq: u64,
    pub data_url: Option<String>,
    pub error: Option<String>,
    pub cancel: Arc<AtomicBool>,
}

impl Default for CameraInner {
    fn default() -> Self {
        Self {
            running: false,
            device_name: None,
            width: 0,
            height: 0,
            format: String::new(),
            frame_seq: 0,
            data_url: None,
            error: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Converts a raw YUYV (4:2:2) buffer into a valid 24-bit bottom-up BMP image in memory.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn yuyv_to_bmp(yuyv: &[u8], width: u32, height: u32) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let row_stride = (w * 3).div_ceil(4) * 4;
    let pixel_bytes = row_stride * h;
    let file_size = 54 + pixel_bytes;

    let mut bmp = vec![0u8; file_size];
    // BITMAPFILEHEADER (14 bytes)
    bmp[0] = b'B';
    bmp[1] = b'M';
    bmp[2..6].copy_from_slice(&(file_size as u32).to_le_bytes());
    bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes)
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&(width as i32).to_le_bytes());
    bmp[22..26].copy_from_slice(&(height as i32).to_le_bytes());
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
    bmp[34..38].copy_from_slice(&(pixel_bytes as u32).to_le_bytes());

    let yuv_to_bgr = |y: i32, u: i32, v: i32| -> (u8, u8, u8) {
        let c = y - 16;
        let d = u - 128;
        let e = v - 128;
        let r = ((298 * c + 409 * e + 128) >> 8).clamp(0, 255) as u8;
        let g = ((298 * c - 100 * d - 208 * e + 128) >> 8).clamp(0, 255) as u8;
        let b = ((298 * c + 516 * d + 128) >> 8).clamp(0, 255) as u8;
        (b, g, r)
    };

    for row in 0..h {
        let src_row = row * w * 2;
        let dst_row = 54 + (h - 1 - row) * row_stride;
        let mut x = 0usize;
        while x + 1 < w && src_row + x * 2 + 3 < yuyv.len() {
            let y0 = yuyv[src_row + x * 2] as i32;
            let u = yuyv[src_row + x * 2 + 1] as i32;
            let y1 = yuyv[src_row + x * 2 + 2] as i32;
            let v = yuyv[src_row + x * 2 + 3] as i32;
            let (b0, g0, r0) = yuv_to_bgr(y0, u, v);
            let (b1, g1, r1) = yuv_to_bgr(y1, u, v);
            let p0 = dst_row + x * 3;
            bmp[p0] = b0;
            bmp[p0 + 1] = g0;
            bmp[p0 + 2] = r0;
            let p1 = p0 + 3;
            bmp[p1] = b1;
            bmp[p1 + 1] = g1;
            bmp[p1 + 2] = r1;
            x += 2;
        }
    }
    bmp
}

#[cfg(target_os = "linux")]
mod v4l2 {
    use super::*;
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    const V4L2_BUF_TYPE_VIDEO_CAPTURE: u32 = 1;
    const V4L2_MEMORY_MMAP: u32 = 1;
    const V4L2_CAP_VIDEO_CAPTURE: u32 = 0x0000_0001;
    const V4L2_CAP_STREAMING: u32 = 0x0400_0000;
    const V4L2_CAP_DEVICE_CAPS: u32 = 0x8000_0000;

    const V4L2_PIX_FMT_MJPEG: u32 = u32::from_le_bytes(*b"MJPG");
    const V4L2_PIX_FMT_YUYV: u32 = u32::from_le_bytes(*b"YUYV");

    // Standard Linux x86_64/aarch64 V4L2 ioctl request codes
    const VIDIOC_QUERYCAP: libc::Ioctl = 0x8068_5600u32 as libc::Ioctl;
    const VIDIOC_S_FMT: libc::Ioctl = 0xC0D0_5605u32 as libc::Ioctl;
    const VIDIOC_REQBUFS: libc::Ioctl = 0xC014_5608u32 as libc::Ioctl;
    const VIDIOC_QUERYBUF: libc::Ioctl = 0xC058_5609u32 as libc::Ioctl;
    const VIDIOC_QBUF: libc::Ioctl = 0xC058_560Fu32 as libc::Ioctl;
    const VIDIOC_DQBUF: libc::Ioctl = 0xC058_5611u32 as libc::Ioctl;
    const VIDIOC_STREAMON: libc::Ioctl = 0x4004_5612u32 as libc::Ioctl;
    const VIDIOC_STREAMOFF: libc::Ioctl = 0x4004_5613u32 as libc::Ioctl;

    #[repr(C)]
    struct V4l2Capability {
        driver: [u8; 16],
        card: [u8; 32],
        bus_info: [u8; 32],
        version: u32,
        capabilities: u32,
        device_caps: u32,
        reserved: [u32; 3],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct V4l2PixFormat {
        width: u32,
        height: u32,
        pixelformat: u32,
        field: u32,
        bytesperline: u32,
        sizeimage: u32,
        colorspace: u32,
        priv_field: u32,
        flags: u32,
        encoding: u32,
        quantization: u32,
        xfer_func: u32,
    }

    #[repr(C)]
    struct V4l2Format {
        type_: u32,
        _pad: u32, // 8-byte alignment for union fmt on 64-bit Linux
        pix: V4l2PixFormat,
        _union_rest: [u8; 200 - std::mem::size_of::<V4l2PixFormat>()],
    }

    #[repr(C)]
    struct V4l2RequestBuffers {
        count: u32,
        type_: u32,
        memory: u32,
        capabilities: u32,
        flags: u8,
        reserved: [u8; 3],
    }

    #[repr(C)]
    struct V4l2Timecode {
        type_: u32,
        flags: u32,
        frames: u8,
        seconds: u8,
        minutes: u8,
        hours: u8,
        userbits: [u8; 4],
    }

    #[repr(C)]
    struct V4l2Buffer {
        index: u32,
        type_: u32,
        bytesused: u32,
        flags: u32,
        field: u32,
        _pad0: u32,
        timestamp_sec: i64,
        timestamp_usec: i64,
        timecode: V4l2Timecode,
        sequence: u32,
        memory: u32,
        m_offset: u64, // union m { offset: u32, userptr: ulong, ... } -> 8 bytes on 64-bit
        length: u32,
        reserved2: u32,
        request_fd: i32,
        _pad1: u32,
    }

    fn cstr_trim(bytes: &[u8]) -> String {
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).trim().to_string()
    }

    fn open_fd(path: &str) -> Option<libc::c_int> {
        let cpath = CString::new(PathBuf::from(path).as_os_str().as_bytes()).ok()?;
        let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDWR | libc::O_NONBLOCK) };
        if fd >= 0 { Some(fd) } else { None }
    }

    pub fn list_capture_devices() -> Vec<CameraDeviceInfo> {
        let mut out = Vec::new();
        for idx in 0..16 {
            let path = format!("/dev/video{idx}");
            let Some(fd) = open_fd(&path) else {
                continue;
            };
            let mut cap: V4l2Capability = unsafe { std::mem::zeroed() };
            let rc = unsafe { libc::ioctl(fd, VIDIOC_QUERYCAP, &mut cap) };
            unsafe { libc::close(fd) };
            if rc < 0 {
                continue;
            }
            let effective = if (cap.capabilities & V4L2_CAP_DEVICE_CAPS) != 0 {
                cap.device_caps
            } else {
                cap.capabilities
            };
            if (effective & V4L2_CAP_VIDEO_CAPTURE) != 0 && (effective & V4L2_CAP_STREAMING) != 0 {
                out.push(CameraDeviceInfo {
                    path,
                    name: cstr_trim(&cap.card),
                    driver: cstr_trim(&cap.driver),
                });
            }
        }
        out
    }

    struct MmapRegion {
        ptr: *mut libc::c_void,
        len: usize,
    }

    impl Drop for MmapRegion {
        fn drop(&mut self) {
            if !self.ptr.is_null() && self.ptr != libc::MAP_FAILED {
                unsafe {
                    libc::munmap(self.ptr, self.len);
                }
            }
        }
    }

    struct FdGuard(libc::c_int);
    impl Drop for FdGuard {
        fn drop(&mut self) {
            unsafe {
                libc::close(self.0);
            }
        }
    }

    pub fn run_capture_loop(
        device: CameraDeviceInfo,
        cam_arc: Arc<Mutex<CameraInner>>,
        cancel: Arc<AtomicBool>,
    ) -> Result<(), String> {
        // Verify struct sizes match 64-bit Linux V4L2 ABI before issuing ioctls.
        if std::mem::size_of::<V4l2Format>() != 208
            || std::mem::size_of::<V4l2Buffer>() != 88
            || std::mem::size_of::<V4l2Capability>() != 104
        {
            return Err("unsupported V4L2 ABI struct layout on this architecture".to_string());
        }

        let fd_raw = open_fd(&device.path)
            .ok_or_else(|| format!("cannot open camera device {}", device.path))?;
        let _fd_guard = FdGuard(fd_raw);

        // Prefer 640x480 MJPEG (tiny native JPEG), fall back to 320x240 YUYV (fast uncompressed BMP).
        let mut negotiated: Option<(u32, u32, u32)> = None;
        for &(w, h, pixfmt) in &[
            (640u32, 480u32, V4L2_PIX_FMT_MJPEG),
            (640u32, 480u32, V4L2_PIX_FMT_YUYV),
            (320u32, 240u32, V4L2_PIX_FMT_YUYV),
        ] {
            let mut fmt: V4l2Format = unsafe { std::mem::zeroed() };
            fmt.type_ = V4L2_BUF_TYPE_VIDEO_CAPTURE;
            fmt.pix.width = w;
            fmt.pix.height = h;
            fmt.pix.pixelformat = pixfmt;
            fmt.pix.field = 1; // V4L2_FIELD_NONE
            let rc = unsafe { libc::ioctl(fd_raw, VIDIOC_S_FMT, &mut fmt) };
            if rc == 0
                && (fmt.pix.pixelformat == V4L2_PIX_FMT_MJPEG
                    || fmt.pix.pixelformat == V4L2_PIX_FMT_YUYV)
            {
                negotiated = Some((fmt.pix.width, fmt.pix.height, fmt.pix.pixelformat));
                break;
            }
        }
        let (width, height, pixfmt) = negotiated
            .ok_or_else(|| format!("camera {} does not support MJPEG or YUYV", device.name))?;
        let fmt_label = if pixfmt == V4L2_PIX_FMT_MJPEG {
            "MJPEG"
        } else {
            "YUYV"
        };

        let mut req: V4l2RequestBuffers = unsafe { std::mem::zeroed() };
        req.count = 2;
        req.type_ = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        req.memory = V4L2_MEMORY_MMAP;
        if unsafe { libc::ioctl(fd_raw, VIDIOC_REQBUFS, &mut req) } < 0 || req.count == 0 {
            return Err("camera buffer allocation failed (device may be busy)".to_string());
        }

        let mut regions = Vec::new();
        for idx in 0..req.count {
            let mut buf: V4l2Buffer = unsafe { std::mem::zeroed() };
            buf.type_ = V4L2_BUF_TYPE_VIDEO_CAPTURE;
            buf.memory = V4L2_MEMORY_MMAP;
            buf.index = idx;
            if unsafe { libc::ioctl(fd_raw, VIDIOC_QUERYBUF, &mut buf) } < 0 {
                return Err("VIDIOC_QUERYBUF failed".to_string());
            }
            let offset = (buf.m_offset & 0xFFFF_FFFF) as libc::off_t;
            let len = buf.length as usize;
            let ptr = unsafe {
                libc::mmap(
                    std::ptr::null_mut(),
                    len,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_SHARED,
                    fd_raw,
                    offset,
                )
            };
            if ptr == libc::MAP_FAILED {
                return Err("camera mmap failed".to_string());
            }
            regions.push(MmapRegion { ptr, len });

            if unsafe { libc::ioctl(fd_raw, VIDIOC_QBUF, &mut buf) } < 0 {
                return Err("VIDIOC_QBUF failed".to_string());
            }
        }

        let mut stream_type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        if unsafe { libc::ioctl(fd_raw, VIDIOC_STREAMON, &mut stream_type) } < 0 {
            return Err("VIDIOC_STREAMON failed".to_string());
        }

        if let Ok(mut guard) = cam_arc.lock()
            && Arc::ptr_eq(&guard.cancel, &cancel)
        {
            guard.width = width;
            guard.height = height;
            guard.format = fmt_label.to_string();
        }

        let started = Instant::now();
        let mut last_publish = Instant::now() - Duration::from_secs(1);

        while !cancel.load(Ordering::Relaxed) && started.elapsed() < Duration::from_secs(60) {
            let mut pfd = libc::pollfd {
                fd: fd_raw,
                events: libc::POLLIN,
                revents: 0,
            };
            let prc = unsafe { libc::poll(&mut pfd, 1, 150) };
            if prc <= 0 {
                continue;
            }

            let mut buf: V4l2Buffer = unsafe { std::mem::zeroed() };
            buf.type_ = V4L2_BUF_TYPE_VIDEO_CAPTURE;
            buf.memory = V4L2_MEMORY_MMAP;
            if unsafe { libc::ioctl(fd_raw, VIDIOC_DQBUF, &mut buf) } < 0 {
                continue;
            }

            let idx = buf.index as usize;
            let used = (buf.bytesused as usize).min(regions.get(idx).map_or(0, |r| r.len));
            if used > 0 && last_publish.elapsed() >= Duration::from_millis(95) {
                last_publish = Instant::now();
                let bytes =
                    unsafe { std::slice::from_raw_parts(regions[idx].ptr as *const u8, used) };
                let data_url = if pixfmt == V4L2_PIX_FMT_MJPEG {
                    // Basic JPEG SOI check before encoding
                    if bytes.len() > 2 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
                        Some(format!("data:image/jpeg;base64,{}", encode_base64(bytes)))
                    } else {
                        None
                    }
                } else {
                    let bmp = yuyv_to_bmp(bytes, width, height);
                    Some(format!("data:image/bmp;base64,{}", encode_base64(&bmp)))
                };

                if let Some(url) = data_url
                    && let Ok(mut guard) = cam_arc.lock()
                {
                    if !Arc::ptr_eq(&guard.cancel, &cancel) {
                        let _ = unsafe { libc::ioctl(fd_raw, VIDIOC_QBUF, &mut buf) };
                        break;
                    }
                    guard.frame_seq = guard.frame_seq.wrapping_add(1);
                    guard.data_url = Some(url);
                }
            }

            let _ = unsafe { libc::ioctl(fd_raw, VIDIOC_QBUF, &mut buf) };
        }

        let _ = unsafe { libc::ioctl(fd_raw, VIDIOC_STREAMOFF, &mut stream_type) };
        Ok(())
    }
}

pub fn probe_cameras() -> Vec<CameraDeviceInfo> {
    #[cfg(target_os = "linux")]
    {
        v4l2::list_capture_devices()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

pub fn start_native_camera_stream(
    cam_arc: Arc<Mutex<CameraInner>>,
) -> Result<CameraDeviceInfo, String> {
    #[cfg(target_os = "linux")]
    {
        let devices = v4l2::list_capture_devices();
        let device = devices
            .into_iter()
            .next()
            .ok_or_else(|| "No V4L2 camera device found under /dev/video*".to_string())?;

        let cancel_token = Arc::new(AtomicBool::new(false));
        {
            let mut guard = cam_arc
                .lock()
                .map_err(|_| "camera state lock poisoned".to_string())?;
            guard.cancel.store(true, Ordering::SeqCst);
            guard.running = true;
            guard.device_name = Some(device.name.clone());
            guard.width = 0;
            guard.height = 0;
            guard.format.clear();
            guard.frame_seq = 0;
            guard.data_url = None;
            guard.error = None;
            guard.cancel = Arc::clone(&cancel_token);
        }

        let dev_clone = device.clone();
        let state_bg = Arc::clone(&cam_arc);
        let cancel = Arc::clone(&cancel_token);
        std::thread::spawn(move || {
            let res = v4l2::run_capture_loop(dev_clone, Arc::clone(&state_bg), Arc::clone(&cancel));
            if let Ok(mut guard) = state_bg.lock()
                && Arc::ptr_eq(&guard.cancel, &cancel)
            {
                guard.running = false;
                if let Err(err) = res {
                    guard.error = Some(err);
                }
            }
        });

        Ok(device)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cam_arc;
        Err("Native V4L2 camera fallback is only required on Linux AppImage".to_string())
    }
}

// ---------------------------------------------------------------------------
// 4. Bounded 32 MiB Storage Sequential & Random 4K Speed / Stall Benchmark
// ---------------------------------------------------------------------------

struct BenchFileGuard(PathBuf);
impl Drop for BenchFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub fn run_storage_benchmark(is_nvme_primary: bool) -> Result<StorageBenchResult, String> {
    use std::fs::OpenOptions;
    use std::io::{Seek, SeekFrom, Write};

    let bytes_total: usize = 32 * 1024 * 1024;
    let chunk_size: usize = 1024 * 1024;
    let chunks = bytes_total / chunk_size;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "goodasnew-storage-bench-{}-{stamp}.tmp",
        std::process::id()
    ));
    let _guard = BenchFileGuard(path.clone());

    // Build an incompressible 1 MiB SplitMix64 buffer so FS compression cannot skew write speeds.
    let mut pattern = vec![0u8; chunk_size];
    let mut state: u64 = 0xD1B5_4A32_D192_ED03 ^ (stamp as u64);
    for word in pattern.as_chunks_mut::<8>().0 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        word.copy_from_slice(&z.to_le_bytes());
    }

    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|e| format!("failed creating temp bench file: {e}"))?;

    let mut max_stall_ms: f32 = 0.0;

    // Sequential write + flush/sync
    let write_start = Instant::now();
    for i in 0..chunks {
        // Flip first 8 bytes per chunk so each chunk differs slightly.
        pattern[0..8].copy_from_slice(&(i as u64).to_le_bytes());
        let c_start = Instant::now();
        file.write_all(&pattern)
            .map_err(|e| format!("storage write error: {e}"))?;
        let ms = c_start.elapsed().as_secs_f32() * 1000.0;
        if ms > max_stall_ms {
            max_stall_ms = ms;
        }
    }
    let sync_start = Instant::now();
    let _ = file.sync_data();
    let write_secs = write_start.elapsed().as_secs_f32().max(0.001);
    let sync_ms = sync_start.elapsed().as_secs_f32() * 1000.0;
    let seq_write_mb_s = (bytes_total as f32 / (1024.0 * 1024.0)) / write_secs;

    // Sequential read
    file.seek(SeekFrom::Start(0))
        .map_err(|e| format!("storage seek error: {e}"))?;
    let mut read_buf = vec![0u8; chunk_size];
    let read_start = Instant::now();
    for _ in 0..chunks {
        let c_start = Instant::now();
        file.read_exact(&mut read_buf)
            .map_err(|e| format!("storage read error: {e}"))?;
        let ms = c_start.elapsed().as_secs_f32() * 1000.0;
        if ms > max_stall_ms {
            max_stall_ms = ms;
        }
    }
    let read_secs = read_start.elapsed().as_secs_f32().max(0.001);
    let seq_read_mb_s = (bytes_total as f32 / (1024.0 * 1024.0)) / read_secs;

    // 256 random 4 KiB reads
    let mut page = [0u8; 4096];
    let max_pages = (bytes_total / 4096) as u64;
    let mut rng: u64 = 0x517C_C1B7_2722_0A95;
    let mut rand_total_ms: f32 = 0.0;
    for _ in 0..256 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let offset = (rng % max_pages) * 4096;
        let r_start = Instant::now();
        file.seek(SeekFrom::Start(offset))
            .map_err(|e| format!("random seek error: {e}"))?;
        file.read_exact(&mut page)
            .map_err(|e| format!("random read error: {e}"))?;
        let ms = r_start.elapsed().as_secs_f32() * 1000.0;
        rand_total_ms += ms;
        if ms > max_stall_ms {
            max_stall_ms = ms;
        }
    }
    let random_4k_avg_ms = rand_total_ms / 256.0;

    // Note: sync_data latency is normal on some NVMe/SATA caches, so only flag severe stalls (> 300ms)
    // or severely degraded sequential speeds.
    let min_read = if is_nvme_primary { 220.0 } else { 90.0 };
    let min_write = if is_nvme_primary { 100.0 } else { 45.0 };
    let worst_stall = max_stall_ms.max(if sync_ms > 800.0 { sync_ms } else { 0.0 });
    let passed = seq_read_mb_s >= min_read && seq_write_mb_s >= min_write && worst_stall <= 300.0;

    Ok(StorageBenchResult {
        seq_read_mb_s: (seq_read_mb_s * 10.0).round() / 10.0,
        seq_write_mb_s: (seq_write_mb_s * 10.0).round() / 10.0,
        random_4k_avg_ms: (random_4k_avg_ms * 100.0).round() / 100.0,
        max_stall_ms: (worst_stall * 10.0).round() / 10.0,
        bytes_tested: bytes_total as u64,
        passed,
    })
}

// ---------------------------------------------------------------------------
// 5. Live Port & USB Speed Hot-Plug Snapshot
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct ConnectedUsbDevice {
    pub id: String,
    pub label: String,
    pub speed_mbps: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortsSnapshot {
    pub usb_devices: Vec<ConnectedUsbDevice>,
    pub external_displays: Vec<String>,
    pub ac_connected: Option<bool>,
    pub audio_cards: Vec<String>,
    pub sd_cards_present: usize,
}

pub fn probe_ports_snapshot(ac_fallback: Option<bool>) -> PortsSnapshot {
    #[cfg(target_os = "linux")]
    {
        let mut usb_devices = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/bus/usb/devices") {
            for entry in entries.filter_map(Result::ok) {
                let name = entry.file_name().to_string_lossy().to_string();
                // Skip USB interface sub-nodes (contain ':') and root hubs (start with 'usb').
                if name.contains(':') || name.starts_with("usb") {
                    continue;
                }
                let p = entry.path();
                // Skip internal hubs (device class 09) so user only sees real peripherals/sticks.
                if let Ok(cls) = std::fs::read_to_string(p.join("bDeviceClass"))
                    && cls.trim().eq_ignore_ascii_case("09")
                {
                    continue;
                }
                let product = std::fs::read_to_string(p.join("product"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let mfr = std::fs::read_to_string(p.join("manufacturer"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let speed_mbps = std::fs::read_to_string(p.join("speed"))
                    .ok()
                    .and_then(|s| s.trim().parse::<f32>().ok())
                    .map(|v| v.round() as u32);
                let label = match (mfr, product) {
                    (Some(m), Some(pr))
                        if !pr.to_ascii_lowercase().starts_with(&m.to_ascii_lowercase()) =>
                    {
                        format!("{m} {pr}")
                    }
                    (_, Some(pr)) => pr,
                    (Some(m), None) => m,
                    (None, None) => format!("USB device ({name})"),
                };
                usb_devices.push(ConnectedUsbDevice {
                    id: name,
                    label,
                    speed_mbps,
                });
            }
        }
        usb_devices.sort_by(|a, b| a.id.cmp(&b.id));

        let mut external_displays = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
            for entry in entries.filter_map(Result::ok) {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.contains('-') {
                    continue;
                }
                let upper = name.to_ascii_uppercase();
                if upper.contains("EDP") || upper.contains("LVDS") || upper.contains("DSI") {
                    continue;
                }
                if let Ok(st) = std::fs::read_to_string(entry.path().join("status"))
                    && st.trim().eq_ignore_ascii_case("connected")
                {
                    let port = name.split_once('-').map_or(name.as_str(), |(_, rest)| rest);
                    external_displays.push(port.to_string());
                }
            }
        }
        external_displays.sort();

        let mut ac_connected = None;
        if let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") {
            for entry in entries.filter_map(Result::ok) {
                let p = entry.path();
                let kind = std::fs::read_to_string(p.join("type"))
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase();
                if (kind == "mains" || kind.starts_with("usb"))
                    && let Ok(on) = std::fs::read_to_string(p.join("online"))
                {
                    if on.trim() == "1" {
                        ac_connected = Some(true);
                        break;
                    } else if ac_connected.is_none() {
                        ac_connected = Some(false);
                    }
                }
            }
        }

        let sd_cards_present = std::fs::read_dir("/sys/bus/mmc/devices")
            .map(|d| d.filter_map(Result::ok).count())
            .unwrap_or(0);

        let audio = probe_audio_hardware();
        PortsSnapshot {
            usb_devices,
            external_displays,
            ac_connected: ac_connected.or(ac_fallback),
            audio_cards: audio.cards,
            sd_cards_present,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        PortsSnapshot {
            usb_devices: Vec::new(),
            external_displays: Vec::new(),
            ac_connected: ac_fallback,
            audio_cards: Vec::new(),
            sd_cards_present: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// 6. Offline Wi-Fi Antenna & Bluetooth Live Check
// ---------------------------------------------------------------------------

pub fn probe_wireless_live(
    fallback_rssi: Option<i32>,
    fallback_speed: Option<u32>,
    fallback_bt: Option<bool>,
) -> WirelessCheckResult {
    #[cfg(target_os = "linux")]
    {
        let mut rssi_dbm: Option<i32> = None;
        if let Ok(raw) = std::fs::read_to_string("/proc/net/wireless") {
            for line in raw.lines().skip(2) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4
                    && let Ok(val) = cols[3].trim_end_matches('.').parse::<f32>()
                {
                    let dbm = val.round() as i32;
                    if (-110..=-10).contains(&dbm) {
                        rssi_dbm = Some(dbm);
                        break;
                    }
                }
            }
        }

        // Check cached nearby Wi-Fi APs offline via nmcli (no internet needed, --rescan no).
        let mut visible_networks: Option<u16> = None;
        if linux_command_exists("nmcli")
            && let Ok(out) = sanitized_host_command("nmcli")
                .args(["-t", "-f", "BSSID", "dev", "wifi", "list", "--rescan", "no"])
                .output()
            && out.status.success()
        {
            let count = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count();
            visible_networks = Some(count.min(u16::MAX as usize) as u16);
        }

        let mut bluetooth_healthy = fallback_bt;
        if let Ok(entries) = std::fs::read_dir("/sys/class/bluetooth") {
            let has_hci = entries
                .filter_map(Result::ok)
                .any(|e| e.file_name().to_string_lossy().starts_with("hci"));
            if has_hci {
                bluetooth_healthy = Some(true);
            }
        }

        let final_rssi = rssi_dbm.or(fallback_rssi);
        let weak_signal = final_rssi.is_some_and(|dbm| dbm <= -80);
        let bt_bad = bluetooth_healthy == Some(false);
        let has_signal_or_aps = final_rssi.is_some()
            || visible_networks.is_some_and(|n| n > 0)
            || bluetooth_healthy == Some(true);

        WirelessCheckResult {
            wifi_rssi_dbm: final_rssi,
            wifi_link_speed_mbps: fallback_speed,
            visible_networks,
            bluetooth_healthy,
            passed: has_signal_or_aps && !weak_signal && !bt_bad,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let weak_signal = fallback_rssi.is_some_and(|dbm| dbm <= -80);
        let bt_bad = fallback_bt == Some(false);
        WirelessCheckResult {
            wifi_rssi_dbm: fallback_rssi,
            wifi_link_speed_mbps: fallback_speed,
            visible_networks: None,
            bluetooth_healthy: fallback_bt,
            passed: !weak_signal && !bt_bad,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encodes_rfc4648_vectors() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn goertzel_detects_pure_sine_over_off_frequency() {
        let sr = 16000.0;
        let samples: Vec<f32> = (0..512)
            .map(|i| (2.0 * std::f32::consts::PI * 880.0 * (i as f32) / sr).sin() * 0.5)
            .collect();
        let on_target = goertzel_tone_ratio(&samples, sr, 880.0);
        let off_target = goertzel_tone_ratio(&samples, sr, 1320.0);
        assert!(
            on_target > 0.5,
            "expected strong 880Hz match, got {on_target}"
        );
        assert!(
            off_target < 0.15,
            "expected weak 1320Hz match, got {off_target}"
        );
    }

    #[test]
    fn yuyv_to_bmp_produces_valid_bmp_header_and_size() {
        let yuyv = vec![128u8; 4 * 2 * 2];
        let bmp = yuyv_to_bmp(&yuyv, 4, 2);
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(bmp.len(), 54 + 12 * 2);
    }

    #[test]
    fn storage_benchmark_runs_cleanly_and_cleans_up() {
        let res = run_storage_benchmark(false).expect("storage bench should succeed");
        assert!(res.seq_read_mb_s > 0.0);
        assert!(res.seq_write_mb_s > 0.0);
        assert_eq!(res.bytes_tested, 32 * 1024 * 1024);
    }

    #[test]
    fn native_audio_camera_ports_and_wireless_probes_run_safely() {
        let audio = probe_audio_hardware();
        let cams = probe_cameras();
        let ports = probe_ports_snapshot(None);
        let wireless = probe_wireless_live(None, None, None);
        // Smoke-check fields are well-formed regardless of host CI environment
        assert!(ports.audio_cards.len() == audio.cards.len());
        let _ = (cams, wireless);
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires physical Linux webcam and audio input hardware"]
    fn live_linux_mic_and_v4l2_camera_capture_smoke_test() {
        let audio = probe_audio_hardware();
        println!("Audio hardware: {audio:?}");
        let mic = Arc::new(Mutex::new(MicMeterInner::default()));
        let backend = start_native_mic_meter(Arc::clone(&mic), Some(880.0))
            .expect("native mic meter should start on Linux host");
        std::thread::sleep(Duration::from_millis(250));
        {
            let guard = mic.lock().unwrap();
            println!(
                "Native mic ({backend}): running={} level={} peak={} ratio={:.3}",
                guard.running, guard.level_pct, guard.peak_pct, guard.tone_ratio
            );
            assert!(guard.running, "mic should still be streaming after 250ms");
            guard.cancel.store(true, Ordering::SeqCst);
        }

        let cams = probe_cameras();
        println!("V4L2 capture cameras: {cams:?}");
        if !cams.is_empty() {
            let cam = Arc::new(Mutex::new(CameraInner::default()));
            let dev = start_native_camera_stream(Arc::clone(&cam))
                .expect("native V4L2 camera stream should start");
            let deadline = Instant::now() + Duration::from_secs(3);
            let mut got_frame = false;
            while Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(120));
                let guard = cam.lock().unwrap();
                if let Some(err) = &guard.error {
                    panic!("V4L2 camera stream error: {err}");
                }
                if guard.frame_seq >= 1 && guard.data_url.is_some() {
                    println!(
                        "Native V4L2 ({}): {}x{} {} seq={} data_len={}",
                        dev.path,
                        guard.width,
                        guard.height,
                        guard.format,
                        guard.frame_seq,
                        guard.data_url.as_ref().map_or(0, String::len)
                    );
                    got_frame = true;
                    break;
                }
            }
            cam.lock().unwrap().cancel.store(true, Ordering::SeqCst);
            assert!(got_frame, "expected at least 1 real V4L2 frame");
        }
    }
}
