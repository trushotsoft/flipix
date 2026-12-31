//! 相册查重。
//!
//! 判重链路移植自 `D:\Code\FileDedup`（Python + SQLite 那套），按 Rust 的内存模型
//! 重新落地，算法与阈值保持一致：
//!
//! 1. **字节级精确重复**：size 分组 → 头尾 64KB 预筛 → 桶内逐字节确认。
//!    Python 版在第三步算 BLAKE2b-160，这里直接做流式逐字节比较，零碰撞风险，
//!    而且同桶文件通常只有两三个，开销没有差别。
//! 2. **画面感知重复**：ffmpeg 把画面缩成 9×8 灰度（`flags=area`），一次拿到
//!    64 位 dHash 和 72 字节亮度轮廓。dHash 汉明距离 ≤ 8 且亮度 L1 距离 ≤ 0.20
//!    才算同一张图 —— 第二道校验是为了排除"两张不同的白底图"这类误判。
//!    视频在时长 10/30/50/70/90% 各抽一帧，五帧里至少三帧吻合才算同源。
//! 3. **分组与保留**：并查集合并证据；每组强制留下一份，图片优先像素多、格式保真，
//!    视频优先分辨率与码率，文件名带「副本 / copy / (1)」的降权。
//!
//! 结果只是"谁和谁重复"，**不删任何东西**。真正清理走 session 的暂存区，可撤销。

use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::{video, wic, Item};

/// 进度回调，由调用方决定怎么呈现（正式运行时是往前端发事件，测试里是空实现）。
pub type ProgressFn = dyn Fn(u32, u32, &str) + Send + Sync;

const HEAD_TAIL: usize = 64 * 1024;
const CHUNK: usize = 4 * 1024 * 1024;
const IMAGE_HASH_DIST: u32 = 8;
const IMAGE_LUMA_DIST: f64 = 0.20;
const VISUAL_HASH_DIST: u32 = 10;
const DURATION_TOLERANCE: f64 = 1.0;
const MIN_PIXELS: u64 = 64 * 64;
const FRAME_POINTS: [f64; 5] = [0.10, 0.30, 0.50, 0.70, 0.90];
const WORKERS: usize = 4;

/// ffmpeg 直接解不了、需要先走 WIC 转一张 JPEG 的格式。
const NEEDS_PREVIEW: &[&str] = &[
    "heic", "heif", "jxl", "tif", "tiff", "psd", "exr", "hdr", "cr2", "cr3", "nef", "arw",
    "raf", "rw2", "orf", "dng", "pef", "srw", "raw", "mos", "mrw", "kdc", "3fr", "erf", "mef",
];

const COPY_MARKS: &[&str] = &["副本", "拷贝", "备份", "copy", "backup", "(1)", "(2)", "recovered"];

// ---------------------------------------------------------------- 对外结构

#[derive(Serialize, Clone)]
pub struct DupMember {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub size: u64,
    pub keep: bool,
    pub reason: String,
    pub spec: String,
}

#[derive(Serialize, Clone)]
pub struct DupGroup {
    pub id: u32,
    /// exact = 至少一对字节完全相同；similar = 只有画面相似证据
    pub confidence: String,
    pub note: String,
    pub members: Vec<DupMember>,
}

#[derive(Serialize, Clone, Default)]
pub struct DupReport {
    pub groups: Vec<DupGroup>,
    /// 可清理的重复份数（每组保留一份不计入）
    pub files: u32,
    /// 可释放的字节数
    pub bytes: u64,
    pub scanned: u32,
    /// 没能算出画面指纹的文件数
    pub skipped: u32,
    pub note: String,
    pub generation: u64,
}

pub struct DedupState {
    pub items: Mutex<Vec<Item>>,
    pub report: Mutex<Option<DupReport>>,
    /// 每开一轮分析就 +1；旧任务发现代次变了会自己停下，结果也不会覆盖新的
    pub generation: AtomicU64,
}

impl DedupState {
    pub fn new() -> Self {
        DedupState {
            items: Mutex::new(Vec::new()),
            report: Mutex::new(None),
            generation: AtomicU64::new(0),
        }
    }
}

// ---------------------------------------------------------------- 内部特征

#[derive(Clone)]
struct Feat {
    dh: u64,
    /// 图片的 9×8 亮度轮廓；视频不用
    luma: Vec<u8>,
    /// 视频在时间点 0..4 抽到的帧哈希
    frames: Vec<(usize, u64)>,
    width: u32,
    height: u32,
    duration: f64,
    #[allow(dead_code)]
    source: String,
}

struct Dsu {
    parent: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Dsu { parent: (0..n).collect() }
    }
    fn find(&self, mut x: usize) -> usize {
        while self.parent[x] != x {
            x = self.parent[x];
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.parent[rb] = ra;
        }
    }
}

fn emit_progress(progress: &ProgressFn, done: u32, total: u32, phase: &str) {
    progress(done, total, phase);
}

// ---------------------------------------------------------------- 字节级

fn fnv1a(buf: &[u8], mut h: u64) -> u64 {
    for &b in buf {
        h ^= b as u64;
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

/// 头尾 64KB 预筛。只用来分桶，不作为"相同"的结论。
fn quick_key(path: &Path, size: u64) -> Option<u64> {
    let mut f = File::open(path).ok()?;
    let n = HEAD_TAIL.min(size as usize);
    if n == 0 {
        return None;
    }
    let mut head = vec![0u8; n];
    f.read_exact(&mut head).ok()?;
    let mut h = fnv1a(&head, 0xcbf2_9ce4_8422_2325);
    if size > (HEAD_TAIL * 2) as u64 {
        f.seek(SeekFrom::End(-(HEAD_TAIL as i64))).ok()?;
        let mut tail = vec![0u8; HEAD_TAIL];
        f.read_exact(&mut tail).ok()?;
        h = fnv1a(&tail, h);
    }
    Some(h)
}

/// 真正的逐字节确认，4MB 块流式读，任何 IO 失败都按"不相同"处理。
fn files_equal(a: &Path, b: &Path) -> bool {
    let (mut fa, mut fb) = match (File::open(a), File::open(b)) {
        (Ok(x), Ok(y)) => (x, y),
        _ => return false,
    };
    let mut ba = vec![0u8; CHUNK];
    let mut bb = vec![0u8; CHUNK];
    loop {
        let na = match fa.read(&mut ba) {
            Ok(n) => n,
            Err(_) => return false,
        };
        let nb = match fb.read(&mut bb) {
            Ok(n) => n,
            Err(_) => return false,
        };
        if na != nb || ba[..na] != bb[..nb] {
            return false;
        }
        if na == 0 {
            return true;
        }
    }
}

/// 返回所有"字节完全相同"的对，并把它们并进 dsu。
fn exact_pairs(items: &[Item], dsu: &mut Dsu) -> HashSet<(usize, usize)> {
    let mut by_size: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, it) in items.iter().enumerate() {
        if it.size > 0 {
            by_size.entry(it.size).or_default().push(i);
        }
    }
    let mut pairs = HashSet::new();
    for group in by_size.values().filter(|g| g.len() > 1) {
        let mut buckets: HashMap<u64, Vec<usize>> = HashMap::new();
        for &i in group {
            if let Some(k) = quick_key(Path::new(&items[i].path), items[i].size) {
                buckets.entry(k).or_default().push(i);
            }
        }
        for ids in buckets.values().filter(|g| g.len() > 1) {
            // 桶内逐一确认，但只和"已经确认过的代表"比，避免 k 份副本读 k² 次盘
            let mut reps: Vec<usize> = Vec::new();
            for &i in ids {
                let mut matched = None;
                for &r in &reps {
                    if files_equal(Path::new(&items[r].path), Path::new(&items[i].path)) {
                        matched = Some(r);
                        break;
                    }
                }
                match matched {
                    Some(r) => {
                        dsu.union(r, i);
                        pairs.insert(pair_key(r, i));
                    }
                    None => reps.push(i),
                }
            }
        }
    }
    pairs
}

fn pair_key(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

// ---------------------------------------------------------------- 画面指纹

fn dhash(luma: &[u8]) -> u64 {
    let mut bits = 0u64;
    for row in 0..8 {
        let base = row * 9;
        for col in 0..8 {
            bits = (bits << 1) | ((luma[base + col] > luma[base + col + 1]) as u64);
        }
    }
    bits
}

fn luma_dist(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 1.0;
    }
    let sum: u64 = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| (x as i32 - y as i32).unsigned_abs() as u64)
        .sum();
    sum as f64 / (a.len() as f64 * 255.0)
}

/// 从 ffmpeg 的 stderr 里找最大的 "WxH" —— 输入尺寸总是比 9x8 的输出大。
fn parse_dims(buf: &[u8]) -> (u32, u32) {
    let mut best = (0u32, 0u32);
    let mut i = 0;
    while i < buf.len() {
        if !buf[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let s = i;
        while i < buf.len() && buf[i].is_ascii_digit() {
            i += 1;
        }
        if i >= buf.len() || (buf[i] != b'x' && buf[i] != b'X') {
            continue;
        }
        let w = std::str::from_utf8(&buf[s..i])
            .ok()
            .and_then(|x| x.parse::<u32>().ok())
            .unwrap_or(0);
        let j = i + 1;
        let mut k = j;
        while k < buf.len() && buf[k].is_ascii_digit() {
            k += 1;
        }
        let h = std::str::from_utf8(&buf[j..k])
            .ok()
            .and_then(|x| x.parse::<u32>().ok())
            .unwrap_or(0);
        if w >= 16 && h >= 16 && w <= 20000 && h <= 20000 && (w as u64) * (h as u64) > (best.0 as u64) * (best.1 as u64)
        {
            best = (w, h);
        }
        i = k.max(i + 1);
    }
    best
}

/// 取一帧 9×8 灰度图。at 为 Some 时按时间点定位（视频抽帧用）。
fn gray_frame(exe: &Path, src: &Path, at: Option<f64>) -> Option<(Vec<u8>, (u32, u32))> {
    let mut cmd = Command::new(exe);
    cmd.args(["-hide_banner", "-nostdin", "-loglevel", "info"]);
    if let Some(t) = at {
        if t > 0.0 {
            cmd.arg("-ss").arg(format!("{t:.3}"));
        }
    }
    cmd.arg("-i")
        .arg(src)
        .args(["-frames:v", "1", "-vf", "scale=9:8:flags=area,format=gray", "-f", "rawvideo", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    video::no_window(&mut cmd);
    let out = cmd.output().ok()?;
    if !out.status.success() || out.stdout.len() < 72 {
        return None;
    }
    let dims = parse_dims(&out.stderr);
    Some((out.stdout[..72].to_vec(), dims))
}

fn feature(exe: &Path, item: &Item) -> Option<Feat> {
    if item.kind == "image" {
        let mut src = item.path.clone();
        let mut gray = gray_frame(exe, Path::new(&src), None);
        if gray.is_none() && NEEDS_PREVIEW.contains(&item.ext.as_str()) {
            if let Ok(p) = wic::ensure_preview(&item.path, 256) {
                gray = gray_frame(exe, Path::new(&p), None);
                src = p;
            }
        }
        let (buf, (w, h)) = gray?;
        Some(Feat {
            dh: dhash(&buf),
            luma: buf,
            frames: Vec::new(),
            width: w,
            height: h,
            duration: 0.0,
            source: src,
        })
    } else {
        let info = video::probe(&item.path).ok()?;
        if info.duration <= 0.0 {
            return None;
        }
        let mut frames = Vec::new();
        for (i, f) in FRAME_POINTS.iter().enumerate() {
            if let Some((buf, _)) = gray_frame(exe, Path::new(&item.path), Some(info.duration * f)) {
                frames.push((i, dhash(&buf)));
            }
        }
        if frames.is_empty() {
            return None;
        }
        Some(Feat {
            dh: frames[0].1,
            luma: Vec::new(),
            frames,
            width: info.width,
            height: info.height,
            duration: info.duration,
            source: item.path.clone(),
        })
    }
}

fn is_flat(f: &Feat) -> bool {
    // dHash 几乎全 0 或全 1 = 画面没有任何明暗结构（纯色、白墙、大块天空）。
    // 这种图的 64 位哈希对谁都一样，只剩亮度轮廓一道证据，而它只是 72 个近似相同的值：
    // 实测红/蓝两张纯色图的归一化 L1 会在 0.17~0.20 之间随尺寸和色彩转换摆动，
    // 正好压在 0.20 阈值两边。宁可漏判也不误删 —— 这类图只认字节级重复。
    let ones = f.dh.count_ones();
    if ones <= 3 || ones >= 61 {
        return true;
    }
    let min = f.luma.iter().min().copied().unwrap_or(0);
    let max = f.luma.iter().max().copied().unwrap_or(0);
    max.saturating_sub(min) <= 6
}

fn image_same(a: &Feat, b: &Feat) -> bool {
    if a.luma.is_empty() || b.luma.is_empty() {
        return false;
    }
    if is_flat(a) || is_flat(b) {
        return false;
    }
    // 太小的图标、表情包不参与感知比对，纯色块太容易撞
    if (a.width > 0 && (a.width as u64) * (a.height as u64) < MIN_PIXELS)
        || (b.width > 0 && (b.width as u64) * (b.height as u64) < MIN_PIXELS)
    {
        return false;
    }
    (a.dh ^ b.dh).count_ones() <= IMAGE_HASH_DIST && luma_dist(&a.luma, &b.luma) <= IMAGE_LUMA_DIST
}

fn video_same(a: &Feat, b: &Feat) -> bool {
    let tol = DURATION_TOLERANCE.max(a.duration.max(b.duration) * 0.05);
    if (a.duration - b.duration).abs() > tol {
        return false;
    }
    // 裁剪成不同宽高比的副本不该混为一组
    if a.width > 0 && b.width > 0 && a.height > 0 && b.height > 0 {
        let ra = a.width as f64 / a.height as f64;
        let rb = b.width as f64 / b.height as f64;
        if (ra - rb).abs() > 0.02 {
            return false;
        }
    }
    let common: Vec<(u64, u64)> = a
        .frames
        .iter()
        .filter_map(|(i, h)| b.frames.iter().find(|(j, _)| j == i).map(|(_, h2)| (*h, *h2)))
        .collect();
    if common.is_empty() {
        return false;
    }
    let hits = common
        .iter()
        .filter(|(x, y)| (*x ^ *y).count_ones() <= VISUAL_HASH_DIST)
        .count();
    hits * 5 >= common.len() * 3
}

// ---------------------------------------------------------------- 保留策略

fn format_rank(ext: &str) -> u32 {
    match ext {
        "png" | "tif" | "tiff" | "bmp" | "webp" => 3,
        "heic" | "heif" | "avif" | "jxl" | "dng" => 2,
        _ => 1,
    }
}

fn copy_penalty(name: &str) -> i32 {
    let n = name.to_lowercase();
    if COPY_MARKS.iter().any(|m| n.contains(m)) { 1 } else { 0 }
}

fn path_depth(path: &str) -> i32 {
    path.chars().filter(|&c| c == '\\' || c == '/').count() as i32
}

/// 越大越该留下。精确重复只比"名字正不正、路径浅不浅"；
/// 画面相似才需要比画质。
fn keeper_score(i: usize, items: &[Item], feats: &[Option<Feat>], exact: bool) -> (u64, u32, u64, i32, i32) {
    let it = &items[i];
    let f = feats[i].as_ref();
    let px = f.map(|x| x.width as u64 * x.height as u64).unwrap_or(0);
    let bitrate = match f {
        Some(x) if x.duration > 0.0 => (it.size as f64 / x.duration) as u64,
        _ => it.size,
    };
    let (px, fmt, rate) = if exact { (0, 0, 0) } else { (px, format_rank(&it.ext), bitrate) };
    (px, fmt, rate, -copy_penalty(&it.name), -path_depth(&it.path))
}

fn fmt_spec(f: Option<&Feat>, it: &Item) -> String {
    let dims = f
        .filter(|x| x.width > 0 && x.height > 0)
        .map(|x| format!("{}×{}", x.width, x.height));
    let tail = if it.kind == "video" {
        f.filter(|x| x.duration > 0.0)
            .map(|x| format!("{} · {}", fmt_duration(x.duration), it.ext.to_uppercase()))
            .unwrap_or_else(|| it.ext.to_uppercase())
    } else {
        it.ext.to_uppercase()
    };
    match dims {
        Some(d) => format!("{d} · {tail}"),
        None => tail,
    }
}

fn fmt_duration(s: f64) -> String {
    let t = s.max(0.0) as u64;
    format!("{:02}:{:02}", t / 60, t % 60)
}

fn keep_reason(i: usize, items: &[Item], feats: &[Option<Feat>], exact: bool, peers: &[usize]) -> String {
    if exact {
        return "字节完全相同，保留路径最正的一份".into();
    }
    let it = &items[i];
    let (px, fmt, rate) = {
        let f = feats[i].as_ref();
        let px = f.map(|x| x.width as u64 * x.height as u64).unwrap_or(0);
        let rate = match f {
            Some(x) if x.duration > 0.0 => (it.size as f64 / x.duration) as u64,
            _ => it.size,
        };
        (px, format_rank(&it.ext), rate)
    };
    let peer_px: Vec<u64> = peers
        .iter()
        .map(|&j| feats[j].as_ref().map(|x| x.width as u64 * x.height as u64).unwrap_or(0))
        .collect();
    let peer_rate: Vec<u64> = peers
        .iter()
        .map(|&j| {
            let jt = &items[j];
            match feats[j].as_ref() {
                Some(x) if x.duration > 0.0 => (jt.size as f64 / x.duration) as u64,
                _ => jt.size,
            }
        })
        .collect();
    if px > 0 && peer_px.iter().all(|&p| px > p) {
        return if it.kind == "video" { "分辨率最高" } else { "像素更多" }.into();
    }
    if fmt > 1 && peers.iter().all(|&j| format_rank(&items[j].ext) <= fmt) {
        return "格式更保真".into();
    }
    if peer_rate.iter().all(|&r| rate >= r) {
        return if it.kind == "video" { "同分辨率下码率更充足" } else { "文件更大，压缩损失更少" }.into();
    }
    "综合评分最高".into()
}

// ---------------------------------------------------------------- 主流程

pub fn analyze(
    items: &[Item],
    generation: u64,
    state: &Arc<DedupState>,
    progress: Arc<ProgressFn>,
) -> DupReport {
    let n = items.len();
    let mut report = DupReport {
        scanned: n as u32,
        generation,
        ..Default::default()
    };
    if n < 2 {
        return report;
    }

    let mut dsu = Dsu::new(n);

    // ---- 1. 字节级 ----
    let exact = exact_pairs(items, &mut dsu);
    emit_progress(progress.as_ref(), n as u32, n as u32, "hash");
    if state.generation.load(Ordering::Relaxed) != generation {
        return report;
    }

    // ---- 2. 画面指纹（4 线程并行，ffmpeg 是主要耗时）----
    let ffmpeg = video::locate("ffmpeg");
    let feats: Arc<Mutex<Vec<Option<Feat>>>> = Arc::new(Mutex::new(vec![None; n]));
    let done = Arc::new(AtomicUsize::new(0));
    if ffmpeg.is_some() {
        let exe = Arc::new(ffmpeg.clone().unwrap());
        std::thread::scope(|scope| {
            for w in 0..WORKERS {
                let exe = exe.clone();
                let feats = feats.clone();
                let done = done.clone();
                let st = state.clone();
                let progress = progress.clone();
                scope.spawn(move || {
                    let mut i = w;
                    while i < n {
                        if st.generation.load(Ordering::Relaxed) != generation {
                            break;
                        }
                        let f = feature(&exe, &items[i]);
                        if let Ok(mut g) = feats.lock() {
                            g[i] = f;
                        }
                        let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                        if d % 5 == 0 || d == n {
                            emit_progress(progress.as_ref(), d as u32, n as u32, "fingerprint");
                        }
                        i += WORKERS;
                    }
                });
            }
        });
    } else {
        report.note = "没有找到 ffmpeg，只完成了字节级查重；画面相似的版本需要在设置里指定 ffmpeg 后再分析".into();
        emit_progress(progress.as_ref(), n as u32, n as u32, "fingerprint");
    }

    if state.generation.load(Ordering::Relaxed) != generation {
        return report;
    }
    let feats = match feats.lock() {
        Ok(g) => g.clone(),
        Err(_) => return report,
    };
    report.skipped = feats.iter().filter(|f| f.is_none()).count() as u32;

    // ---- 3. 两两比对（Rust 里 64 位 popcount 极快，几千个文件全量比也就几毫秒）----
    for i in 0..n {
        let Some(fa) = &feats[i] else { continue };
        for j in (i + 1)..n {
            if items[i].kind != items[j].kind {
                continue;
            }
            let Some(fb) = &feats[j] else { continue };
            let same = if items[i].kind == "image" {
                image_same(fa, fb)
            } else {
                video_same(fa, fb)
            };
            if same {
                dsu.union(i, j);
            }
        }
    }

    // 精确重复单独记一份连通分量：A==B、B==C 合并后 A 与 C 也该算完全相同，
    // 不因为并查集只存了两条边就误标成"画面相似"。
    let mut exact_dsu = Dsu::new(n);
    for &(a, b) in &exact {
        exact_dsu.union(a, b);
    }

    // ---- 4. 组装分组 ----
    let mut comps: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..n {
        comps.entry(dsu.find(i)).or_default().push(i);
    }
    let mut groups: Vec<Vec<usize>> = comps.into_values().filter(|g| g.len() > 1).collect();
    groups.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));

    for (gi, ids) in groups.into_iter().enumerate() {
        let has_exact = exact.iter().any(|&(a, b)| ids.contains(&a) || ids.contains(&b));
        // 全组在同一个"字节相同"连通分量里 → 可以放心标成完全相同；
        // 只要掺进了画面相似证据，就一律降级成"相似"，让用户自己看一眼。
        let root = exact_dsu.find(ids[0]);
        let all_exact = has_exact && ids.iter().all(|&i| exact_dsu.find(i) == root);
        let confidence = if all_exact { "exact" } else { "similar" };
        let keeper = *ids
            .iter()
            .max_by_key(|&&i| keeper_score(i, items, &feats, all_exact))
            .unwrap();
        let peers: Vec<usize> = ids.iter().copied().filter(|&i| i != keeper).collect();
        let reason = keep_reason(keeper, items, &feats, all_exact, &peers);

        let mut members = Vec::with_capacity(ids.len());
        for &i in &ids {
            let it = &items[i];
            let keep = i == keeper;
            members.push(DupMember {
                path: it.path.clone(),
                name: it.name.clone(),
                kind: it.kind.clone(),
                size: it.size,
                keep,
                reason: if keep {
                    reason.clone()
                } else if confidence == "exact" {
                    "完全相同的副本".into()
                } else {
                    "画面相似的副本".into()
                },
                spec: fmt_spec(feats[i].as_ref(), it),
            });
            if !keep {
                report.files += 1;
                report.bytes += it.size;
            }
        }
        // 保留项排在前面，界面上先看到要留下的那份
        members.sort_by_key(|m| !m.keep);
        report.groups.push(DupGroup {
            id: (gi + 1) as u32,
            confidence: confidence.into(),
            note: if confidence == "exact" {
                "字节完全相同".into()
            } else {
                "画面内容相似".into()
            },
            members,
        });
    }

    if state.generation.load(Ordering::Relaxed) == generation {
        if let Ok(mut slot) = state.report.lock() {
            *slot = Some(report.clone());
        }
    }
    report
}

// ---------------------------------------------------------------- 测试

#[cfg(test)]
mod tests {
    use super::*;

    fn items(paths: &[&str], sizes: &[u64]) -> Vec<Item> {
        paths
            .iter()
            .zip(sizes)
            .map(|(p, &s)| Item {
                path: p.to_string(),
                name: Path::new(p).file_name().unwrap().to_string_lossy().to_string(),
                kind: "image".into(),
                ext: "jpg".into(),
                size: s,
                mtime: 0,
            })
            .collect()
    }

    #[test]
    fn dhash_is_stable_and_luma_distance_sane() {
        let flat = vec![128u8; 72];
        assert_eq!(dhash(&flat), 0);
        assert_eq!(luma_dist(&flat, &flat), 0.0);
        let mut bright = flat.clone();
        for b in bright.iter_mut() {
            *b = 200;
        }
        assert!((luma_dist(&flat, &bright) - 72.0 / 255.0).abs() < 0.001);
    }

    fn flat_feat(v: u8) -> Feat {
        Feat {
            dh: 0,
            luma: vec![v; 72],
            frames: Vec::new(),
            width: 800,
            height: 600,
            duration: 0.0,
            source: String::new(),
        }
    }

    /// 固定数值回归：红/蓝纯色图的亮度差 0.184 本来就落在 0.20 阈值以内，
    /// 必须靠"平坦图排除"挡住，而不是指望阈值卡在边界上。
    #[test]
    fn flat_colors_never_match_at_threshold_edge() {
        let red = flat_feat(76);
        let blue = flat_feat(29);
        assert!(
            luma_dist(&red.luma, &blue.luma) <= IMAGE_LUMA_DIST,
            "先确认这对图落在本会误判的区间里"
        );
        assert!(!image_same(&red, &blue));
    }

    #[test]
    fn parse_dims_picks_input_not_scale_output() {
        let s = b"Stream #0:0: Video: mjpeg, yuvj444p, 4032x3024, 25 fps\nOutput #0, rawvideo, to 'pipe:': 9x8\n";
        assert_eq!(parse_dims(s), (4032, 3024));
    }

    #[test]
    fn exact_duplicates_are_grouped_and_one_is_kept() {
        let d = std::env::temp_dir().join("flipix_dedup_test");
        let _ = std::fs::create_dir_all(&d);
        let a = d.join("IMG_0001.jpg");
        let b = d.join("IMG_0001 副本.jpg");
        let c = d.join("other.jpg");
        let blob = vec![7u8; 200_000];
        std::fs::write(&a, &blob).unwrap();
        std::fs::write(&b, &blob).unwrap();
        std::fs::write(&c, vec![9u8; 200_000]).unwrap();

        let list = items(
            &[a.to_str().unwrap(), b.to_str().unwrap(), c.to_str().unwrap()],
            &[200_000, 200_000, 200_000],
        );
        let mut dsu = Dsu::new(3);
        let pairs = exact_pairs(&list, &mut dsu);
        assert!(pairs.contains(&(0, 1)));
        assert!(!pairs.contains(&(0, 2)));
        assert_eq!(dsu.find(0), dsu.find(1));
        assert_ne!(dsu.find(0), dsu.find(2));
        let keeper = (0..2).max_by_key(|&i| keeper_score(i, &list, &vec![None, None, None], true)).unwrap();
        assert_eq!(keeper, 0, "名字带「副本」的应该被淘汰");

        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn quick_key_matches_only_when_head_and_tail_match() {
        let d = std::env::temp_dir().join("flipix_quick_test");
        let _ = std::fs::create_dir_all(&d);
        let a = d.join("a.bin");
        let b = d.join("b.bin");
        let mut x = vec![1u8; 300_000];
        let mut y = x.clone();
        y[10] = 2;
        x[250_000] = 3;
        std::fs::write(&a, &x).unwrap();
        std::fs::write(&b, &y).unwrap();
        let (ka, kb) = (quick_key(&a, 300_000), quick_key(&b, 300_000));
        assert!(ka.is_some() && kb.is_some());
        assert_ne!(ka, kb);
        assert!(!files_equal(&a, &b));
        let _ = std::fs::remove_dir_all(&d);
    }

    fn ffmpeg_or_skip() -> Option<std::path::PathBuf> {
        video::locate("ffmpeg")
    }

    fn run_ffmpeg(exe: &Path, args: &[String]) -> bool {
        let mut cmd = Command::new(exe);
        cmd.args(args).stdout(Stdio::null()).stderr(Stdio::null());
        video::no_window(&mut cmd);
        cmd.output().map(|o| o.status.success()).unwrap_or(false)
    }

    fn img_item(p: &Path, kind: &str) -> Item {
        let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(1);
        Item {
            path: p.to_string_lossy().to_string(),
            name: p.file_name().unwrap().to_string_lossy().to_string(),
            kind: kind.into(),
            ext: p.extension().unwrap().to_string_lossy().to_lowercase(),
            size,
            mtime: 0,
        }
    }

    /// 真实走一遍 ffmpeg 抽帧，确认缩放副本能配上、平坦色块不会误判。
    #[test]
    fn perceptual_hash_matches_scaled_copy_but_not_flat_colors() {
        let Some(exe) = ffmpeg_or_skip() else { return };
        let d = std::env::temp_dir().join("flipix_fp_test");
        let _ = std::fs::create_dir_all(&d);
        let a = d.join("a.png");
        let b = d.join("b.png");
        let red = d.join("red.png");
        let blue = d.join("blue.png");
        let s = |p: &Path| p.to_string_lossy().to_string();
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-f".into(), "lavfi".into(),
            "-i".into(), "testsrc=size=640x480".into(), "-frames:v".into(), "1".into(), "-y".into(), s(&a)]));
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-i".into(), s(&a),
            "-vf".into(), "scale=320:240".into(), "-y".into(), s(&b)]));
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-f".into(), "lavfi".into(),
            "-i".into(), "color=c=red:s=640x480:d=1".into(), "-frames:v".into(), "1".into(), "-y".into(), s(&red)]));
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-f".into(), "lavfi".into(),
            "-i".into(), "color=c=blue:s=640x480:d=1".into(), "-frames:v".into(), "1".into(), "-y".into(), s(&blue)]));

        let fa = feature(&exe, &img_item(&a, "image")).expect("原图应能抽帧");
        let fb = feature(&exe, &img_item(&b, "image")).expect("缩放图应能抽帧");
        let fr = feature(&exe, &img_item(&red, "image")).expect("红图应能抽帧");
        let fbl = feature(&exe, &img_item(&blue, "image")).expect("蓝图应能抽帧");
        assert_eq!(fa.luma.len(), 72);
        assert_eq!(fa.width, 640, "应从 ffmpeg stderr 解析出输入尺寸");
        assert!(image_same(&fa, &fb), "同一张图的缩放副本应判为重复");
        assert!(!image_same(&fr, &fbl), "两张不同的纯色图不该被判成重复");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// 端到端：原图 + 缩放副本 + 一张别的图 + 一个字节级副本，
    /// 应该只产出重复组，保留像素最多的原图，其余算进可清理。
    #[test]
    fn analyze_end_to_end_keeps_best_copy() {
        let Some(exe) = ffmpeg_or_skip() else { return };
        let d = std::env::temp_dir().join("flipix_e2e_test");
        let _ = std::fs::create_dir_all(&d);
        let a = d.join("photo.png");
        let b = d.join("photo-small.png");
        let c = d.join("other.png");
        let copy = d.join("photo 副本.png");
        let s = |p: &Path| p.to_string_lossy().to_string();
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-f".into(), "lavfi".into(),
            "-i".into(), "testsrc=size=640x480".into(), "-frames:v".into(), "1".into(), "-y".into(), s(&a)]));
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-i".into(), s(&a),
            "-vf".into(), "scale=320:240".into(), "-y".into(), s(&b)]));
        assert!(run_ffmpeg(&exe, &["-v".into(), "error".into(), "-f".into(), "lavfi".into(),
            "-i".into(), "smptebars=size=640x480".into(), "-frames:v".into(), "1".into(), "-y".into(), s(&c)]));
        std::fs::copy(&a, &copy).unwrap();

        let list = vec![
            img_item(&a, "image"),
            img_item(&b, "image"),
            img_item(&c, "image"),
            img_item(&copy, "image"),
        ];
        let state = Arc::new(DedupState::new());
        state.generation.store(7, Ordering::Relaxed);
        let noop: Arc<ProgressFn> = Arc::new(|_, _, _| {});
        let report = analyze(&list, 7, &state, noop);

        assert!(!report.groups.is_empty(), "至少应找到一组重复");
        let g = report
            .groups
            .iter()
            .find(|g| g.members.iter().any(|m| m.name == "photo.png"))
            .expect("原图应在重复组里");
        assert!(g.members.iter().any(|m| m.name == "photo-small.png"), "缩放副本应归到同组");
        assert!(g.members.iter().any(|m| m.name == "photo 副本.png"), "字节副本应归到同组");
        assert!(!g.members.iter().any(|m| m.name == "other.png"), "不同的图不该混进来");
        let keeper = g.members.iter().find(|m| m.keep).expect("每组必须留一份");
        assert_eq!(keeper.name, "photo.png", "应保留像素最多的原图");
        assert!(
            report
                .groups
                .iter()
                .all(|x| x.members.iter().all(|m| m.name != "other.png")),
            "不同的图不该出现在任何重复组里"
        );
        assert_eq!(report.groups.len(), 1, "四个文件只应组成一个重复组");
        assert_eq!(report.files, 2, "一组三份，留一份、可清理两份");
        assert!(report.bytes > 0);
        let _ = std::fs::remove_dir_all(&d);
    }
}
