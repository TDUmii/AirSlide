#![windows_subsystem = "windows"]
mod camera;
mod model;
mod swipe;
mod ui;
use std::{
    sync::{LazyLock, Mutex},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
#[derive(Default)]
struct State {
    running: bool,
    busy: bool,
    ready: bool,
    target: usize,
    camera: usize,
    sense: usize,
    reverse: bool,
    eco: bool,
    frame: Vec<u8>,
    width: usize,
    height: usize,
    point: Option<(f32, f32, bool)>,
    event: String,
    at: Option<Instant>,
    fps: u32,
    hotkey: bool,
    epoch: u64,
}
static APP: LazyLock<Mutex<State>> = LazyLock::new(Default::default);
fn send(target: usize, action: i32) -> bool {
    unsafe {
        if target == 0 || GetForegroundWindow() as usize != target || IsWindow(target as HWND) == 0
        {
            return false;
        }
        if [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
            .iter()
            .any(|k| GetAsyncKeyState(*k as i32) < 0)
        {
            return false;
        }
        let mut keys: [INPUT; 2] = std::mem::zeroed();
        for (i, k) in keys.iter_mut().enumerate() {
            k.r#type = INPUT_KEYBOARD;
            k.Anonymous.ki.wVk = if action > 0 { VK_RIGHT } else { VK_LEFT };
            k.Anonymous.ki.dwFlags =
                KEYEVENTF_EXTENDEDKEY | if i == 1 { KEYEVENTF_KEYUP } else { 0 };
        }
        SendInput(2, keys.as_ptr(), std::mem::size_of::<INPUT>() as _) == 2
    }
}
fn worker(window: usize, index: usize, probe: bool) -> Result<(), String> {
    let m = model::Model::new()?;
    let start = Instant::now();
    let mut next = 0;
    let mut track_until = 0;
    let mut preview_at = 0;
    let mut epoch = 0;
    let mut swipe = swipe::Swipe::default();
    let mut error = Ok(());
    let mut frames = 0;
    let mut interval = Instant::now();
    let mut total = 0;
    let mut micros = 0;
    camera::capture(index, |rgb, w, h| {
        let t = start.elapsed().as_millis() as i64;
        let (eco, generation) = {
            let s = APP.lock().unwrap();
            if !s.running {
                return false;
            }
            (s.eco, s.epoch)
        };
        if t < next {
            return true;
        }

        let begin = Instant::now();
        let point = match m.run(rgb, w as _, h as _, t) {
            Ok(v) => v,
            Err(e) => {
                error = Err(e);
                return false;
            }
        };
        if point.is_some() {
            track_until = t + 320;
        }
        next = t + match (eco, t < track_until) {
            (false, true) => 28,
            (false, false) => 60,
            (true, true) => 58,
            (true, false) => 95,
        };
        micros += begin.elapsed().as_micros();
        total += 1;
        if probe && total >= 100 {
            let _ = std::fs::write(
                std::env::current_exe().unwrap().with_file_name("probe.txt"),
                format!(
                    "{w}x{h} frames={total} mean_us={} elapsed_ms={t}",
                    micros / total
                ),
            );
            return false;
        }
        let mut s = APP.lock().unwrap();
        if !s.running {
            return false;
        }
        if generation != s.epoch {
            return true;
        }
        if s.target != 0 && unsafe { GetForegroundWindow() } as usize != s.target {
            s.target = 0;
            unsafe {
                PostMessageW(window as HWND, WM_APP, 0, 0);
            }
            s.epoch += 1;
            s.event = "Đã dừng • Đổi cửa sổ".into();
            s.at = Some(Instant::now())
        }
        if epoch != s.epoch {
            swipe = Default::default();
            epoch = s.epoch
        }
        let action =
            swipe.feed(t, point, swipe::SENSITIVITY[s.sense]) * if s.reverse { -1 } else { 1 };
        if action != 0 {
            let label = if action > 0 { "Tiến →" } else { "← Lùi" };
            s.event = if s.target == 0 {
                format!("Thử  •  {label}")
            } else if send(s.target, action) {
                label.into()
            } else {
                s.target = 0;
                unsafe {
                    PostMessageW(window as HWND, WM_APP, 0, 0);
                }
                "Đã dừng • Kiểm tra quyền".into()
            };
            s.at = Some(Instant::now());
        }
        s.ready = true;
        s.point = point;
        frames += 1;
        if interval.elapsed().as_secs_f32() >= 1. {
            s.fps = frames;
            frames = 0;
            interval = Instant::now()
        }
        if !probe && t >= preview_at && unsafe { IsIconic(window as HWND) } == 0 {
            preview_at = t + 85;
            s.width = w;
            s.height = h;
            s.frame.resize(w * h * 4, 0);
            for (out, row) in s.frame.chunks_exact_mut(w * 4).zip(rgb.chunks_exact(w * 3)) {
                for (dst, src) in out.chunks_exact_mut(4).zip(row.rchunks_exact(3)) {
                    dst.copy_from_slice(&[src[2], src[1], src[0], 0]);
                }
            }
            unsafe {
                windows_sys::Win32::Graphics::Gdi::InvalidateRect(
                    window as HWND,
                    std::ptr::null(),
                    0,
                );
            }
        }
        true
    })
    .map_err(|e| format!("Camera {} • {e}", index + 1))?;
    error
}
fn main() {
    if std::env::args().any(|a| a == "--probe") {
        APP.lock().unwrap().running = true;
        if let Err(e) = worker(0, 0, true) {
            let _ = std::fs::write(
                std::env::current_exe().unwrap().with_file_name("probe.txt"),
                e,
            );
        }
        return;
    }
    unsafe { ui::open() }
}

#[cfg(test)]
mod integration {
    use super::*;
    #[test]
    #[ignore = "Requires 30 RGB24 frames and MediaPipe DLL beside test binary"]
    fn hands() {
        let m = model::Model::new().unwrap();
        let mut s = swipe::Swipe::default();
        let mut actions = vec![];
        let frames = std::fs::read("target/hands.rgb").unwrap();
        for (i, b) in frames.chunks_exact(640 * 480 * 3).enumerate() {
            let t = i as i64 * 90;
            let p = m.run(b, 640, 480, t).unwrap();
            let a = s.feed(t, p, swipe::SENSITIVITY[0]);
            if a != 0 {
                actions.push(a)
            }
        }
        assert_eq!(actions, [1, -1]);
    }
    #[test]
    fn no_destination() {
        assert!(!send(0, 1))
    }
}
