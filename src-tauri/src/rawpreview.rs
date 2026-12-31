//! 从相机 RAW / PSD / 其他容器里直接抽出内嵌的 JPEG 预览。
//!
//! 各厂商（佳能 CR2/CR3、尼康 NEF、索尼 ARW、富士 RAF、奥林巴斯 ORF、松下 RW2、
//! Adobe DNG）都会在文件里塞一张从 1600px 到全尺寸不等的 JPEG 预览图，位置和偏移
//! 规律各不相同，但它们**都是标准 JPEG 字节流**。
//!
//! 所以不需要 LibRaw：扫一遍文件找 `FF D8 FF … FF D9`，取面积最大的候选，交给
//! image 库解码验证，就得到秒开的预览。比真正解 RAW（几十毫秒到几百毫秒）快得多，
//! 而且"判断这张要不要留"根本不需要渲染出 RAW 的全部色深。

use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageEncoder, ImageFormat};

/// 单个文件最多读这么多，避免误拖一个 giant TIFF 把内存吃光。
const MAX_BYTES: u64 = 512 * 1024 * 1024;

/// 候选 JPEG 至少要这么大，否则大概率是缩略图或噪点误判。
const MIN_JPEG_BYTES: usize = 8 * 1024;

/// 抽出内嵌预览，缩放到 max_edge 并以 JPEG 存到 dst。返回最终尺寸。
pub fn extract(path: &str, dst: &Path, max_edge: u32) -> Result<(u32, u32), String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("读取文件信息失败: {e}"))?;
    if meta.len() > MAX_BYTES {
        return Err(format!("文件太大（{} MB），跳过预览", meta.len() / 1024 / 1024));
    }
    let data = std::fs::read(path).map_err(|e| format!("读取文件失败: {e}"))?;

    let candidates = find_jpegs(&data);
    if candidates.is_empty() {
        return Err("这个文件里没有可用的内嵌预览".into());
    }

    let mut last_err = String::from("内嵌预览都无法解码");
    // 从大到小试几张，第一张能解的通常就是全尺寸预览
    for (start, end) in candidates.iter().take(6) {
        let bytes = &data[*start..*end];
        let img = match image::load_from_memory_with_format(bytes, ImageFormat::Jpeg) {
            Ok(i) => i,
            Err(e) => {
                last_err = format!("内嵌 JPEG 解码失败: {e}");
                continue;
            }
        };
        let (w, h) = (img.width(), img.height());
        // 小于 640 的多半是缩略图，放大后没法判断内容
        if w.max(h) < 640 {
            continue;
        }
        let out = fit(img, max_edge);
        let (ow, oh) = (out.width(), out.height());
        write_jpeg(&out, dst)?;
        return Ok((ow, oh));
    }
    Err(last_err)
}

fn fit(img: DynamicImage, max_edge: u32) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    if max_edge == 0 || w.max(h) <= max_edge {
        return img;
    }
    let scale = max_edge as f32 / w.max(h) as f32;
    let tw = ((w as f32 * scale).round() as u32).max(1);
    let th = ((h as f32 * scale).round() as u32).max(1);
    img.resize_exact(tw, th, image::imageops::FilterType::Lanczos3)
}

fn write_jpeg(img: &DynamicImage, dst: &Path) -> Result<(), String> {
    let rgb = img.to_rgb8();
    let file = std::fs::File::create(dst).map_err(|e| format!("写出预览失败: {e}"))?;
    let enc = JpegEncoder::new_with_quality(file, 90);
    enc.write_image(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| format!("编码 JPEG 失败: {e}"))
}

/// 扫出所有 `FF D8 FF … FF D9` 区间，按长度从大到小返回。
///
/// JPEG 熵编码段里 `FF` 一定被转义成 `FF 00`，所以 `FF D9` 只会是真的结束标记，
/// 不会在图像数据里误命中。
fn find_jpegs(data: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let n = data.len();
    let mut i = 0usize;
    while i + 3 < n {
        if data[i] == 0xFF && data[i + 1] == 0xD8 && data[i + 2] == 0xFF {
            let mut j = i + 3;
            let mut end = 0usize;
            while j + 1 < n {
                if data[j] == 0xFF && data[j + 1] == 0xD9 {
                    end = j + 2;
                    break;
                }
                j += 1;
            }
            if end == 0 {
                break;
            }
            if end - i >= MIN_JPEG_BYTES {
                out.push((i, end));
            }
            i = end;
            continue;
        }
        i += 1;
    }
    out.sort_by_key(|(s, e)| std::cmp::Reverse(e - s));
    out
}

#[cfg(test)]
mod tests {
    use super::find_jpegs;

    #[test]
    fn finds_embedded_jpeg() {
        // 造一个假容器：头部垃圾 + JPEG + 尾部垃圾
        let mut data = vec![0u8; 1024];
        data.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xE0]);
        data.extend(std::iter::repeat(0x11).take(20_000));
        data.extend_from_slice(&[0xFF, 0xD9]);
        data.extend_from_slice(&[0u8; 512]);

        let c = find_jpegs(&data);
        assert_eq!(c.len(), 1, "应找到唯一一个候选");
        assert_eq!(c[0].0, 1024);
        assert_eq!(c[0].1, 1024 + 4 + 20_000 + 2);
    }

    #[test]
    fn ignores_too_small() {
        let mut data = vec![0u8; 16];
        data.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xFF, 0xD9]);
        assert!(find_jpegs(&data).is_empty(), "过短的候选要丢弃");
    }
}
