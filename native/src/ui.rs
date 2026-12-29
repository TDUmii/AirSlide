use super::*;
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
};
fn wide(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
const BG: u32 = 0x211811;
const PANEL: u32 = 0x34271d;
const MINT: u32 = 0xb7ed68;
const INK: u32 = 0xfff6ee;
const DIM: u32 = 0xcebaaa;
unsafe fn rect(dc: HDC, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let b = CreateSolidBrush(c);
    FillRect(
        dc,
        &RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        },
        b,
    );
    DeleteObject(b);
}
unsafe fn label(dc: HDC, x: i32, y: i32, size: i32, c: u32, t: &str) {
    let f = CreateFontW(
        -size,
        0,
        0,
        0,
        if size >= 18 { 650 } else { 450 },
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    let old = SelectObject(dc, f);
    SetTextColor(dc, c);
    let text = wide(t);
    TextOutW(dc, x, y, text.as_ptr(), (text.len() - 1) as _);
    SelectObject(dc, old);
    DeleteObject(f);
}
unsafe fn paint(dst: HDC) {
    let dc = CreateCompatibleDC(dst);
    let bmp = CreateCompatibleBitmap(dst, 740, 492);
    let old = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as _);
    rect(dc, 0, 0, 740, 492, BG);
    let s = APP.lock().unwrap();
    label(dc, 22, 14, 29, INK, "AirSlide");
    label(dc, 148, 24, 14, MINT, "RUST   /   0.2.1");
    label(
        dc,
        488,
        21,
        17,
        MINT,
        if s.target != 0 {
            "●   ĐANG ĐIỀU KHIỂN"
        } else if s.ready {
            "●   THỬ  •  Không gửi phím"
        } else {
            "○   Camera tắt / chờ"
        },
    );
    rect(dc, 22, 65, 440, 330, PANEL);
    if !s.frame.is_empty() {
        let mut info: BITMAPINFO = zeroed();
        let b = &mut info.bmiHeader;
        b.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as _;
        b.biWidth = s.width as _;
        b.biHeight = -(s.height as i32);
        b.biPlanes = 1;
        b.biBitCount = 32;
        let scale = (440. / s.width as f32).min(330. / s.height as f32);
        let (w, h) = (
            (s.width as f32 * scale) as i32,
            (s.height as f32 * scale) as i32,
        );
        let (x, y) = (22 + (440 - w) / 2, 65 + (330 - h) / 2);
        StretchDIBits(
            dc,
            x,
            y,
            w,
            h,
            0,
            0,
            s.width as _,
            s.height as _,
            s.frame.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        if let Some((a, b, open)) = s.point {
            let x = x + (a * w as f32) as i32;
            let y = y + (b * h as f32) as i32;
            rect(dc, x - 6, y - 6, 12, 12, BG);
            rect(dc, x - 4, y - 4, 8, 8, if open { MINT } else { INK })
        }
    } else {
        label(
            dc,
            54,
            178,
            24,
            INK,
            if s.busy {
                "Đang kết nối…"
            } else {
                "Thử một cú vuốt"
            },
        );
        label(
            dc,
            54,
            223,
            16,
            DIM,
            "Mở camera, giơ bàn tay và vuốt ngang.",
        );
        label(
            dc,
            54,
            250,
            16,
            DIM,
            "Kiểm tra kết quả trước khi trình chiếu.",
        );
    }
    label(
        dc,
        486,
        66,
        14,
        DIM,
        &format!("NHẬN DIỆN     /     {} FPS", s.fps),
    );
    let status = match s.point {
        Some((_, _, true)) => "Đã mở bàn tay",
        Some(_) => "Hãy xòe bàn tay",
        None if s.ready => "Đưa tay vào hình",
        _ => "Chưa nhận diện",
    };
    label(dc, 486, 90, 21, INK, status);
    let recent = s.at.is_some_and(|t| t.elapsed().as_millis() < 1200);
    label(
        dc,
        486,
        123,
        17,
        MINT,
        if recent {
            &s.event
        } else if s.reverse {
            "Trái → Lùi    /    Phải → Tiến"
        } else {
            "Trái → Tiến    /    Phải → Lùi"
        },
    );
    label(dc, 486, 167, 14, DIM, "TRÌNH CHIẾU");
    label(dc, 486, 190, 16, INK, "1. Chuyển sang cửa sổ slide");
    label(
        dc,
        486,
        216,
        16,
        INK,
        if s.hotkey {
            "2. Nhấn F8 để bật / dừng"
        } else {
            "F8 bị chiếm • Mở lại ứng dụng"
        },
    );
    label(dc, 486, 242, 15, DIM, "Đổi cửa sổ sẽ dừng gửi phím.");
    for (i, t) in [
        format!("Camera {}   ›", s.camera + 1),
        format!("Độ nhạy   •   {}", ["Vừa", "Cao", "Thấp"][s.sense]),
        format!("Đảo hướng   •   {}", if s.reverse { "Bật" } else { "Tắt" }),
        format!("Tiết kiệm CPU   •   {}", if s.eco { "Bật" } else { "Tắt" }),
    ]
    .iter()
    .enumerate()
    {
        let y = 276 + i as i32 * 39;
        rect(dc, 486, y, 230, 34, PANEL);
        label(
            dc,
            500,
            y + 6,
            16,
            if i == 0 && s.busy { DIM } else { INK },
            t,
        );
    }
    rect(dc, 22, 409, 440, 46, MINT);
    label(
        dc,
        162,
        419,
        19,
        BG,
        if s.running {
            "Tắt camera"
        } else if s.busy {
            "Đang dừng…"
        } else {
            "Mở camera"
        },
    );
    label(
        dc,
        22,
        464,
        14,
        DIM,
        "Hình ảnh xử lý tại máy. MediaPipe có thể gửi số liệu hiệu năng cho Google. Xem NOTICE.",
    );
    drop(s);
    BitBlt(dst, 0, 0, 740, 492, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            paint(BeginPaint(h, &mut ps));
            EndPaint(h, &ps);
        }
        WM_PRINTCLIENT => paint(w as HDC),
        WM_APP => {
            if APP.lock().unwrap().target == 0 {
                SetWindowTextW(h, wide("AirSlide • Xem thử").as_ptr());
            }
        }

        WM_DESTROY => {
            UnregisterHotKey(h, 1);
            PostQuitMessage(0)
        }
        WM_HOTKEY => {
            let mut s = APP.lock().unwrap();
            let target = GetForegroundWindow();
            if s.ready && s.running && s.target == 0 && target != h && !target.is_null() {
                s.target = target as usize
            } else {
                s.target = 0
            }
            s.epoch += 1;
            let active = s.target != 0;
            drop(s);
            SetWindowTextW(
                h,
                wide(if active {
                    "AirSlide • ON • F8 để dừng"
                } else {
                    "AirSlide • Xem thử"
                })
                .as_ptr(),
            );
            InvalidateRect(h, null(), 0);
        }
        WM_LBUTTONUP => {
            let (x, y) = (l & 65535, l >> 16);
            let mut s = APP.lock().unwrap();
            if (22..462).contains(&x) && (409..455).contains(&y) {
                s.epoch += 1;
                s.target = 0;
                s.ready = false;
                s.frame.clear();
                s.point = None;
                s.fps = 0;
                s.at = None;
                if s.running {
                    s.running = false
                } else if !s.busy {
                    s.busy = true;
                    s.running = true;
                    let index = s.camera;
                    let window = h as usize;
                    std::thread::spawn(move || {
                        let result = worker(window, index, false);
                        let mut s = APP.lock().unwrap();
                        s.running = false;
                        s.ready = false;
                        s.busy = false;
                        s.target = 0;
                        s.frame.clear();
                        s.point = None;
                        s.fps = 0;
                        drop(s);
                        let h = window as HWND;
                        PostMessageW(h, WM_APP, 0, 0);
                        InvalidateRect(h, null(), 0);
                        if let Err(e) = result {
                            MessageBoxW(h,wide(&format!("{e}\nKiểm tra quyền camera, đóng app đang dùng camera hoặc chọn camera khác.")).as_ptr(),wide("AirSlide").as_ptr(),MB_ICONERROR);
                        }
                    });
                }
            } else if (486..716).contains(&x) && (276..432).contains(&y) {
                match (y - 276) / 39 {
                    0 if !s.busy => s.camera = (s.camera + 1) % 4,
                    1 => s.sense = (s.sense + 1) % 3,
                    2 => s.reverse = !s.reverse,
                    3 => s.eco = !s.eco,
                    _ => {}
                }
                s.epoch += 1;
            }
            drop(s);
            InvalidateRect(h, null(), 0);
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}
pub unsafe fn open() {
    let name = wide("AirSlideRust");
    let instance = GetModuleHandleW(null());
    let class = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: name.as_ptr(),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        ..zeroed()
    };
    RegisterClassW(&class);
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 740,
        bottom: 492,
    };
    AdjustWindowRect(&mut r, style, 0);
    let h = CreateWindowExW(
        0,
        name.as_ptr(),
        wide("AirSlide • Xem thử").as_ptr(),
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        r.right - r.left,
        r.bottom - r.top,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if h.is_null() {
        return;
    }
    APP.lock().unwrap().hotkey = RegisterHotKey(h, 1, MOD_NOREPEAT, VK_F8 as u32) != 0;
    ShowWindow(h, SW_SHOW);
    let mut msg = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Writes a local preview of the idle window"]
    fn preview() {
        unsafe {
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            let mut info: BITMAPINFO = zeroed();
            let b = &mut info.bmiHeader;
            b.biSize = 40;
            b.biWidth = 740;
            b.biHeight = -492;
            b.biPlanes = 1;
            b.biBitCount = 32;
            let mut ptr = null_mut();
            let bmp = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
            assert!(!ptr.is_null());
            let old = SelectObject(dc, bmp);
            APP.lock().unwrap().hotkey = true;
            paint(dc);
            GdiFlush();
            let mut bytes = vec![0u8; 54];
            bytes[0..2].copy_from_slice(b"BM");
            for (i, n) in [
                (2, 54 + 740 * 492 * 4i32),
                (10, 54),
                (14, 40),
                (18, 740),
                (22, -492),
                (26, 1 + 32 * 65536),
            ] {
                bytes[i..i + 4].copy_from_slice(&n.to_le_bytes())
            }
            bytes.extend_from_slice(std::slice::from_raw_parts(ptr.cast::<u8>(), 740 * 492 * 4));
            std::fs::write("target/preview.bmp", bytes).unwrap();
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
            ReleaseDC(null_mut(), screen);
        }
    }
    #[test]
    #[ignore = "Requires an interactive Windows desktop and a temporary focused test window"]
    fn key_roundtrip() {
        unsafe {
            let h = CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                wide("AirSlide QA").as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(!h.is_null());
            let previous = GetForegroundWindow();
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
            SetFocus(h);
            let mut got = vec![];
            for action in [1, -1] {
                if !send(h as usize, action) {
                    break;
                }
                let start = Instant::now();
                while start.elapsed().as_millis() < 200 {
                    let mut msg = zeroed();
                    if PeekMessageW(&mut msg, h, WM_KEYDOWN, WM_KEYUP, PM_REMOVE) != 0 {
                        if msg.message == WM_KEYDOWN {
                            got.push(msg.wParam as u16)
                        } else {
                            break;
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
            if GetForegroundWindow() == h {
                SetForegroundWindow(previous);
            }
            DestroyWindow(h);
            assert_eq!(got, [VK_RIGHT, VK_LEFT]);
        }
    }
}
