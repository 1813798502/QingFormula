use anyhow::{ensure, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{io::Write, path::PathBuf, thread, time::Duration};
use windows::{
    core::{w, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        System::{
            DataExchange::*,
            Memory::*,
            Ole::{CF_DIB, CF_UNICODETEXT},
        },
        UI::Controls::Dialogs::*,
    },
};

pub fn save(hwnd: HWND, ext: &str, bytes: &[u8]) -> Result<()> {
    let mut buf = vec![0u16; 32768];
    let name: Vec<u16> = format!("公式.{ext}").encode_utf16().collect();
    buf[..name.len()].copy_from_slice(&name);
    let filter: Vec<u16> = format!("{} 文件\0*.{ext}\0\0", ext.to_uppercase())
        .encode_utf16()
        .collect();
    let default: Vec<u16> = ext.encode_utf16().chain([0]).collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrDefExt: PCWSTR(default.as_ptr()),
        Flags: OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_EXPLORER,
        ..Default::default()
    };
    ensure!(
        unsafe { GetSaveFileNameW(&mut ofn) }.as_bool(),
        "已取消保存"
    );
    let path = PathBuf::from(String::from_utf16(
        &buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())],
    )?);
    ensure!(
        path.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case(ext)),
        "请使用 .{ext} 扩展名"
    );
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}

struct Clipboard;
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}
impl Clipboard {
    fn open(hwnd: HWND) -> Result<Self> {
        for attempt in 0..6 {
            if unsafe { OpenClipboard(Some(hwnd)) }.is_ok() {
                let guard = Self;
                unsafe {
                    EmptyClipboard()?;
                }
                return Ok(guard);
            }
            if attempt < 5 {
                thread::sleep(Duration::from_millis(40))
            }
        }
        anyhow::bail!("剪贴板忙，请重试。")
    }
    fn put(&self, format: u32, data: &[u8]) -> Result<()> {
        ensure!(format != 0 && !data.is_empty(), "剪贴板格式无效");
        unsafe {
            let mem = GlobalAlloc(GMEM_MOVEABLE, data.len())?;
            let p = GlobalLock(mem);
            if p.is_null() {
                let _ = GlobalFree(Some(mem));
                anyhow::bail!("无法分配剪贴板内存")
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p.cast(), data.len());
            let _ = GlobalUnlock(mem);
            // A successful transfer gives Windows ownership of the allocation.
            if let Err(e) = SetClipboardData(format, Some(HANDLE(mem.0))) {
                let _ = GlobalFree(Some(mem));
                return Err(e.into());
            }
        }
        Ok(())
    }
}
pub fn copy_text(hwnd: HWND, s: &str) -> Result<()> {
    let data: Vec<_> = s
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    Clipboard::open(hwnd)?.put(CF_UNICODETEXT.0 as u32, &data)
}
pub fn image(encoded: &str) -> Result<Vec<u8>> {
    ensure!(encoded.len() < 32_000_000, "图片太大，请减小字号");
    let data = STANDARD.decode(encoded)?;
    let mut decoder = png::Decoder::new(data.as_slice());
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = decoder.read_info()?;
    let (w, h) = r.info().size();
    ensure!(w as u64 * h as u64 <= 13_000_000, "图片尺寸超限");
    let mut raw = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut raw)?;
    ensure!(
        matches!(info.color_type, png::ColorType::Rgba | png::ColorType::Rgb),
        "无法转换图片颜色"
    );
    let mut out = vec![];
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(info.color_type);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_pixel_dims(Some(png::PixelDimensions {
            xppu: 15118,
            yppu: 15118,
            unit: png::Unit::Meter,
        }));
        encoder
            .write_header()?
            .write_image_data(&raw[..info.buffer_size()])?;
    }
    Ok(out)
}
pub fn dib(data: &[u8]) -> Result<Vec<u8>> {
    let mut r = png::Decoder::new(data).read_info()?;
    let mut raw = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut raw)?;
    let (width, height) = (info.width, info.height);
    let n = info.color_type.samples();
    ensure!((3..=4).contains(&n), "图片通道无效");
    let mut buf = Vec::with_capacity((width * height * 4 + 40) as usize);
    for x in [
        40,
        width,
        height,
        0x00200001,
        0,
        width * height * 4,
        15118,
        15118,
        0,
        0,
    ] {
        buf.extend(x.to_le_bytes())
    }
    for row in raw.chunks_exact(width as usize * n).rev() {
        for p in row.chunks_exact(n) {
            let a = p.get(3).copied().unwrap_or(255) as u32;
            for &v in p[..3].iter().rev() {
                buf.push(((v as u32 * a + 255 * (255 - a) + 127) / 255) as u8);
            }
            buf.push(0);
        }
    }
    Ok(buf)
}
pub fn copy_png(hwnd: HWND, data: &[u8]) -> Result<()> {
    let bitmap = dib(data)?;
    let clip = Clipboard::open(hwnd)?;
    clip.put(unsafe { RegisterClipboardFormatW(w!("PNG")) }, data)?;
    clip.put(CF_DIB.0 as u32, &bitmap)
}
