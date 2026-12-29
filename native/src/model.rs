use libloading::Library;
use std::{ffi::CStr, ptr::null_mut};
type Ptr = *mut u8;
// Layout matches the Windows x64 C ABI shipped in MediaPipe 1.5.0.
#[repr(C)]
struct Options {
    model: *const u8,
    len: u32,
    path: Ptr,
    fd: i32,
    delegate: i32,
    env: i32,
    os: i32,
    metadata: [Ptr; 5],
    threads: i32,
    xnn: bool,
    gpu_paths: [Ptr; 3],
    backend: i32,
    runtime: [Ptr; 3],
    mode: i32,
    hands: i32,
    thresholds: [f32; 3],
    callback: Ptr,
    user: Ptr,
}
#[repr(C)]
struct Point {
    x: f32,
    y: f32,
    z: f32,
    has_v: bool,
    v: f32,
    has_p: bool,
    p: f32,
    name: Ptr,
}
#[repr(C)]
struct List {
    data: *const Point,
    n: u32,
}
#[repr(C)]
struct Output {
    categories: Ptr,
    count: u32,
    hands: *const List,
    n: u32,
    world: Ptr,
    n_world: u32,
}
type Create = unsafe extern "C" fn(*const Options, *mut Ptr, *mut Ptr) -> i32;
type Image = unsafe extern "C" fn(i32, i32, i32, *const u8, i32, *mut Ptr, *mut Ptr) -> i32;
type Detect = unsafe extern "C" fn(Ptr, Ptr, Ptr, i64, *mut Output, *mut Ptr) -> i32;
type Free = unsafe extern "C" fn(Ptr);
type Close = unsafe extern "C" fn(Ptr, *mut Ptr) -> i32;
pub struct Model {
    handle: Ptr,
    image: Image,
    detect: Detect,
    free: Free,
    clear: Free,
    error: Free,
    close: Close,
    _lib: Library,
}
impl Model {
    pub fn new() -> Result<Self, String> {
        let path = std::env::current_exe()
            .unwrap()
            .with_file_name("libmediapipe.dll");
        unsafe {
            let lib = Library::new(path).map_err(|e| format!("MediaPipe DLL: {e}"))?;
            macro_rules! api {
                ($name:literal) => {
                    *lib.get($name).map_err(|e| e.to_string())?
                };
            }
            let create: Create = api!(b"MpHandLandmarkerCreate");
            let mut m = Self {
                handle: null_mut(),
                image: api!(b"MpImageCreateFromUint8Data"),
                detect: api!(b"MpHandLandmarkerDetectForVideo"),
                free: api!(b"MpImageFree"),
                clear: api!(b"MpHandLandmarkerCloseResult"),
                error: api!(b"MpErrorFree"),
                close: api!(b"MpHandLandmarkerClose"),
                _lib: lib,
            };
            let data = include_bytes!("../../models/hand_landmarker.task");
            let mut o: Options = std::mem::zeroed();
            o.model = data.as_ptr();
            o.len = data.len() as _;
            o.fd = -1;
            o.threads = 2;
            o.xnn = true;
            o.mode = 2;
            o.hands = 1;
            o.thresholds = [0.55, 0.55, 0.5];
            let mut err = null_mut();
            let status = create(&o, &mut m.handle, &mut err);
            m.check(status, err)?;
            Ok(m)
        }
    }
    unsafe fn check(&self, status: i32, err: Ptr) -> Result<(), String> {
        if status == 0 {
            return Ok(());
        }
        if err.is_null() {
            return Err(format!("MediaPipe {status}"));
        }
        let msg = CStr::from_ptr(err.cast()).to_string_lossy().into_owned();
        (self.error)(err);
        Err(msg)
    }
    pub fn run(
        &self,
        rgb: &[u8],
        w: i32,
        h: i32,
        time: i64,
    ) -> Result<Option<(f32, f32, bool)>, String> {
        assert_eq!(rgb.len(), w as usize * h as usize * 3);
        unsafe {
            let mut img = null_mut();
            let mut err = null_mut();
            self.check(
                (self.image)(1, w, h, rgb.as_ptr(), rgb.len() as _, &mut img, &mut err),
                err,
            )?;
            let mut out: Output = std::mem::zeroed();
            let status = (self.detect)(self.handle, img, null_mut(), time, &mut out, &mut err);
            (self.free)(img);
            self.check(status, err)?;
            let mut result = None;
            if out.n > 0 && (*out.hands).n >= 21 {
                let p = std::slice::from_raw_parts((*out.hands).data, 21);
                let dist = |a: usize, b: usize| {
                    ((p[a].x - p[b].x) * w as f32).hypot((p[a].y - p[b].y) * h as f32)
                };
                let fingers = [8, 12, 16, 20]
                    .into_iter()
                    .filter(|&i| {
                        dist(i, 0) > 1.13 * dist(i - 2, 0)
                            && dist(i, i - 3) > 1.45 * dist(i - 2, i - 3)
                    })
                    .count();
                let (mut x, mut y) = (0., 0.);
                for i in [0, 5, 9, 13, 17] {
                    x += p[i].x;
                    y += p[i].y;
                }
                result = Some((1. - x / 5., y / 5., fingers >= 3));
            }
            (self.clear)((&mut out as *mut Output).cast());
            Ok(result)
        }
    }
}
impl Drop for Model {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() {
                let mut err = null_mut();
                (self.close)(self.handle, &mut err);
                if !err.is_null() {
                    (self.error)(err)
                }
            }
        }
    }
}
