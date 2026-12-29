use std::ptr::null_mut;
use windows::{
    core::Result,
    Win32::{Media::MediaFoundation::*, System::Com::*},
};
const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
unsafe fn attributes() -> Result<IMFAttributes> {
    let mut a = None;
    MFCreateAttributes(&mut a, 2)?;
    Ok(a.unwrap())
}
struct Source(IMFMediaSource);
impl Drop for Source {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.Shutdown();
        }
    }
}
pub fn capture(index: usize, mut consume: impl FnMut(&[u8], usize, usize) -> bool) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        MFStartup(MF_VERSION, 0)?;
        let result = read(index, &mut consume);
        let _ = MFShutdown();
        CoUninitialize();
        result
    }
}
unsafe fn read(index: usize, consume: &mut dyn FnMut(&[u8], usize, usize) -> bool) -> Result<()> {
    let a = attributes()?;
    a.SetGUID(
        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    )?;
    let mut devices = null_mut();
    let mut count = 0;
    MFEnumDeviceSources(&a, &mut devices, &mut count)?;
    let mut chosen = None;
    for i in 0..count as usize {
        let dev = devices.add(i).read();
        if i == index {
            chosen = dev
        }
    }
    CoTaskMemFree(Some(devices.cast()));
    let device = chosen.ok_or_else(|| {
        windows::core::Error::new(windows::core::HRESULT(-1), "Không tìm thấy camera")
    })?;
    let source = Source(device.ActivateObject()?);
    let options = attributes()?;
    options.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
    let reader = MFCreateSourceReaderFromMediaSource(&source.0, &options)?;
    for i in 0..128 {
        let Ok(t) = reader.GetNativeMediaType(VIDEO, i) else {
            break;
        };
        if t.GetUINT64(&MF_MT_FRAME_SIZE)? == (640 << 32 | 480)
            && reader.SetCurrentMediaType(VIDEO, None, &t).is_ok()
        {
            break;
        }
    }
    let ty = MFCreateMediaType()?;
    ty.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    ty.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
    reader.SetCurrentMediaType(VIDEO, None, &ty)?;
    let current = reader.GetCurrentMediaType(VIDEO)?;
    let size = current.GetUINT64(&MF_MT_FRAME_SIZE)?;
    let (w, h) = ((size >> 32) as usize, size as u32 as usize);
    let stride = current
        .GetUINT32(&MF_MT_DEFAULT_STRIDE)
        .unwrap_or((w * 4) as _) as i32;
    let pitch = stride.unsigned_abs() as usize;
    if w == 0 || h == 0 || w > 8192 || h > 8192 || pitch < w * 4 {
        return Err(windows::core::Error::from(windows::core::HRESULT(-1)));
    }
    let mut pixels = vec![0u8; w * h * 3];
    loop {
        let mut sample = None;
        let mut flags = 0;
        reader.ReadSample(VIDEO, 0, None, Some(&mut flags), None, Some(&mut sample))?;
        if flags & 0x33 != 0 {
            return Err(windows::core::Error::new(
                windows::core::HRESULT(-1),
                "Camera đã ngắt hoặc đổi định dạng",
            ));
        }
        let Some(sample) = sample else { continue };
        let buffer = sample.ConvertToContiguousBuffer()?;
        let mut ptr = null_mut();
        let mut len = 0;
        buffer.Lock(&mut ptr, None, Some(&mut len))?;
        if (len as usize) < pitch * h {
            buffer.Unlock()?;
            return Err(windows::core::Error::from(windows::core::HRESULT(-1)));
        }
        let raw = std::slice::from_raw_parts(ptr, pitch * h);
        for y in 0..h {
            let row = if stride < 0 { h - 1 - y } else { y };
            for (dst, src) in pixels[y * w * 3..(y + 1) * w * 3]
                .chunks_exact_mut(3)
                .zip(raw[row * pitch..].chunks_exact(4))
            {
                dst.copy_from_slice(&[src[2], src[1], src[0]]);
            }
        }
        buffer.Unlock()?;
        if !consume(&pixels, w, h) {
            break;
        }
    }
    Ok(())
}
