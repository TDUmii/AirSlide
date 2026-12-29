# AirSlide Rust for Windows x64

[Hướng dẫn tiếng Việt](README.vi.md) · [Portable preview](https://github.com/TDUmii/AirSlide/releases/tag/rust-v0.2.1)

![AirSlide idle window](preview.png)

This is a parallel controller with a Win32 interface. Media Foundation captures RGB32 video on a worker thread. The Rust code extracts mirrored palm coordinates from a single MediaPipe hand, checks extension and motion, and sends one arrow key per accepted gesture. F8 arms only the foreground window. Focus is checked again before SendInput. Switching tabs inside the same window does not change its window handle.

The model is embedded at build time. The C structs in src/model.rs target the exact Windows x64 wheel pinned by package.ps1. Review them before changing MediaPipe. The DLL runs on CPU. Preview redraws are rate limited and skipped while minimized. No frame queue or recording is used by AirSlide.

## Build and checks

Use a Windows x64 Rust toolchain and PowerShell 7 from this folder. Run `./package.ps1` to build and extract the DLL and notices from the hash-verified PyPI wheel. For the GNU toolchain tested here, set `$env:RUSTFLAGS='-C link-self-contained=yes'` before building. The portable folder and ZIP appear under target.

Run `cargo test --release` for deterministic tests. Optional interactive tests use an actual Windows input round trip and render the idle UI. The motion fixture uses [right_hands.jpg](https://storage.googleapis.com/mediapipe-assets/right_hands.jpg) from MediaPipe. Download it separately and run `python make_fixture.py path/to/right_hands.jpg` with Pillow. Copy the packaged DLL beside the test executable identified by cargo test --release --no-run. Then run `cargo test --release -- --ignored --test-threads=1` with an interactive desktop. The key test briefly focuses its own test window.

Running the packaged executable with `--probe` reads 100 camera frames through the model and writes timing or an error to probe.txt beside the executable. It does not send keys or save frames.

## Scope of testing

One USB camera at 640×480, an open-hand image translated in both directions, and a separate Windows key receiver were tested. The image sequence is synthetic and cannot measure real-world recognition accuracy. An uninterrupted live presentation with a human presenter remains unverified.

## 0.2.1 response checks

At an assumed 33 ms camera cadence with an already tracked palm, 0.2.0 sampled every other frame. 0.2.1 can sample every frame in normal mode. After a 792 ms hold, a horizontal move at 0.65 frame widths/s over 23% of the frame triggered at 264 ms vs 165 ms. A shorter 11% move and a 14% move with a missing observation at 132 ms triggered only on 0.2.1. Neither version triggered on a slow drift at 0.2 widths/s. These are simulated decision times, excluding camera, inference and slide rendering. Tracking at higher cadence may increase CPU usage while a hand is visible.
