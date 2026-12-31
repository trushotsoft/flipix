//! 图片解码：把 WebView2 不认识的格式转成它认识的 JPEG 预览。
//!
//! WebView2（Chromium）只认 JPG/PNG/WebP/GIF/BMP/AVIF/SVG，其余一律空白。
//! 所以走两级：
//!
//! 1. **WIC**（Windows 自带）—— HEIC/HEIF 靠系统的 HEIF 扩展，TIFF/AVIF/JXL 由
//!    系统编解码器处理。装了扩展就能解，没装会明确报错。
//! 2. **内嵌 JPEG**（rawpreview）—— 相机 RAW 全是容器套 JPEG，直接抽出来最快。
//!
//! 解出的图存成 JPEG 缓存，键是「路径 + 大小 + 修改时间 + 目标边长」，
//! 第二次进入同一个文件是零成本。

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use image::ImageEncoder;

use windows::core::HSTRING;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;

fn cache_dir() -> PathBuf {
    let dir = crate::config::dir().join("preview");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn cache_key(path: &str) -> String {
    let meta = std::fs::metadata(path).ok();
    let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    size.hash(&mut h);
    mtime.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn valid(p: &Path) -> bool {
    std::fs::metadata(p).map(|m| m.len() > 1024).unwrap_or(false)
}

/// 后缀骗人时（HEIC 存成 .png）WIC 会按后缀挑解码器，先备份成带正确后缀的副本再解。
/// 内容本来就对得上、或者嗅探不出来，就原样返回原路径。
fn straightened_copy(path: &str) -> String {
    let p = Path::new(path);
    let Some(real) = crate::sniff_ext(p) else {
        return path.to_string();
    };
    let cur = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if cur == real || (real == "jpg" && cur == "jpeg") {
        return path.to_string();
    }
    let dst = cache_dir().join(format!("{}.{real}", cache_key(path)));
    if valid(&dst) {
        return dst.to_string_lossy().to_string();
    }
    match std::fs::copy(p, &dst) {
        Ok(_) => dst.to_string_lossy().to_string(),
        Err(_) => path.to_string(),
    }
}

/// 生成（或复用）一个 WebView2 能显示的 JPEG 预览，返回其绝对路径。
pub fn ensure_preview(path: &str, max_edge: u32) -> Result<String, String> {
    let dst = cache_dir().join(format!("{}-{max_edge}.jpg", cache_key(path)));
    if valid(&dst) {
        return Ok(dst.to_string_lossy().to_string());
    }

    // 上一次可能留下半张图（WIC 写到一半失败），先清掉
    let _ = std::fs::remove_file(&dst);

    let src = straightened_copy(path);
    let wic_err = match unsafe { decode_wic(&src, &dst, max_edge) } {
        Ok(dim) => {
            log_size(path, dim);
            return Ok(dst.to_string_lossy().to_string());
        }
        Err(e) => {
            let _ = std::fs::remove_file(&dst);
            e
        }
    };

    // RAW / PSD / CR3 之类：容器里本来就有一张 JPEG
    match crate::rawpreview::extract(&src, &dst, max_edge) {
        Ok(dim) => {
            log_size(path, dim);
            Ok(dst.to_string_lossy().to_string())
        }
        Err(e) => {
            let _ = std::fs::remove_file(&dst);
            Err(format!("{wic_err}；内嵌预览也不可用：{e}"))
        }
    }
}

unsafe fn decode_wic(src: &str, dst: &Path, max_edge: u32) -> Result<(u32, u32), String> {
    let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    // RPC_E_CHANGED_MODE：本线程已用别的模型初始化过，仍然可用
    if hr.is_err() && hr.0 != -2147417850i32 {
        return Err(format!("COM 初始化失败: {hr:?}"));
    }
    let r = decode_wic_inner(src, dst, max_edge);
    let _ = CoUninitialize();
    r
}

unsafe fn decode_wic_inner(src: &str, dst: &Path, max_edge: u32) -> Result<(u32, u32), String> {
    let factory: IWICImagingFactory =
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("WIC 初始化失败: {e}"))?;

    let decoder = factory
        .CreateDecoderFromFilename(&HSTRING::from(src), None, GENERIC_READ, WICDecodeMetadataCacheOnLoad)
        .map_err(|e| {
            format!("系统没有这个格式的解码器（HEIC 需在商店装「HEIF 图像扩展」）: {e}")
        })?;

    let frame = decoder.GetFrame(0).map_err(|e| format!("取帧失败: {e}"))?;

    let mut w = 0u32;
    let mut h = 0u32;
    frame.GetSize(&mut w, &mut h).map_err(|e| format!("取尺寸失败: {e}"))?;
    if w == 0 || h == 0 {
        return Err("图片尺寸为 0".into());
    }

    let (tw, th) = if max_edge > 0 && w.max(h) > max_edge {
        let s = max_edge as f32 / w.max(h) as f32;
        (((w as f32 * s) as u32).max(1), ((h as f32 * s) as u32).max(1))
    } else {
        (w, h)
    };

    let scaler = factory.CreateBitmapScaler().map_err(|e| e.to_string())?;
    scaler
        .Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)
        .map_err(|e| format!("缩放失败: {e}"))?;

    let converter = factory.CreateFormatConverter().map_err(|e| e.to_string())?;
    converter
        .Initialize(
            &scaler,
            &GUID_WICPixelFormat24bppBGR,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
        .map_err(|e| format!("格式转换失败: {e}"))?;

    let stride = (tw * 3 + 3) & !3;
    let mut buf = vec![0u8; (stride * th) as usize];
    converter
        .CopyPixels(std::ptr::null(), stride, &mut buf)
        .map_err(|e| format!("读取像素失败: {e}"))?;

    // stride 可能带 3 字节对齐填充，逐行拷出来
    let mut tight = Vec::with_capacity((tw * th * 3) as usize);
    for row in 0..th as usize {
        let start = row * stride as usize;
        tight.extend_from_slice(&buf[start..start + (tw * 3) as usize]);
    }

    let img = image::RgbImage::from_raw(tw, th, tight).ok_or("像素缓冲尺寸不匹配")?;
    let file = std::fs::File::create(dst).map_err(|e| format!("写出预览失败: {e}"))?;
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(file, 90);
    enc.write_image(
        img.as_raw(),
        tw,
        th,
        image::ExtendedColorType::Rgb8,
    )
    .map_err(|e| format!("编码 JPEG 失败: {e}"))?;

    Ok((tw, th))
}

#[cfg_attr(not(debug_assertions), allow(unused_variables))]
fn log_size(path: &str, dim: (u32, u32)) {
    #[cfg(debug_assertions)]
    eprintln!("[wic] {path} -> {}x{}", dim.0, dim.1);
}

/// 判断当前系统能否解码该格式（首次启动引导用）。
#[allow(dead_code)]
pub fn can_decode(path: &str) -> bool {
    ensure_preview(path, 256).is_ok()
}

#[cfg(test)]
mod tests {
    /// RAW 兜底链路：WIC 认不出的容器，靠抽内嵌 JPEG 出图。
    #[test]
    fn raw_embedded_preview() {
        let dir = std::env::temp_dir().join("flipix_raw_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // 造一张"照片"，存成 JPEG，再塞进假 RAW 容器的中间
        let mut img = image::RgbImage::new(1600, 1200);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgb([(x % 251) as u8, (y % 241) as u8, ((x + y) % 253) as u8]);
        }
        let jpg = dir.join("inner.jpg");
        img.save(&jpg).unwrap();
        let jpeg = std::fs::read(&jpg).unwrap();
        assert!(jpeg.len() > 8 * 1024, "测试用 JPEG 应超过最小候选阈值");

        let mut raw = vec![0x49u8; 4096];
        raw.extend_from_slice(&jpeg);
        raw.extend_from_slice(&[0u8; 2048]);
        let fake = dir.join("fake.cr2");
        std::fs::write(&fake, raw).unwrap();

        let out = super::ensure_preview(fake.to_str().unwrap(), 1024)
            .expect("应从内嵌 JPEG 生成预览");
        let (w, h) = image::image_dimensions(&out).unwrap();
        println!("raw preview -> {out} {w}x{h}");
        assert!(w.max(h) <= 1024 && w.max(h) >= 640, "应落在目标边长内");
    }
}
