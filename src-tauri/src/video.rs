//! 视频分层播放。
//!
//! - L1 直放：容器是 mp4/mov/m4v/webm 就交给 `<video>` 自己判定。装了 HEVC 扩展的
//!   WebView2 能直放 4K 10bit .mov，比按编码猜更准；播不了前端会回调 `force` 重来。
//! - L2 重封装：编码兼容但容器不认（MKV 里的 H.264），`-c:v copy` 只换壳，几十毫秒。
//! - L3 转码：编码也不认（MPEG-2/WMV/ProRes…），先抢转 15 秒让用户马上能看，
//!   同时后台转完整片，转完无缝切过去。
//!
//! 产物按「路径+大小+修改时间」散列进缓存，第二次打开零成本。

use serde::Serialize;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter};

/// 预览片段长度（秒）。P0 实测 1080p 抢转 2 秒约 300ms，15 秒约 2 秒出画面。
const PREVIEW_SECS: u32 = 15;
const TARGET_H: u32 = 720;

#[derive(Serialize, Clone, Debug, Default)]
pub struct VideoInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub vcodec: String,
    pub acodec: String,
    pub container: String,
}

#[derive(Serialize)]
pub struct PrepareResult {
    pub token: String,
    /// direct | cached | remux | transcode | segment
    pub strategy: String,
    /// 立即可播的路径；需要等待时为空
    pub src: Option<String>,
    pub info: VideoInfo,
    /// 该文件覆盖的绝对时间区间 [seg_start, seg_start+seg_len]
    pub seg_start: f64,
    pub seg_len: f64,
}

pub type JobMap = Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>;

// ------------------------------------------------------------------ 工具定位

/// 手动指定的 ffmpeg 目录（设置面板里填的）。
static MANUAL_DIR: Mutex<Option<String>> = Mutex::new(None);

pub fn set_ffmpeg_dir(dir: Option<String>) {
    if let Ok(mut m) = MANUAL_DIR.lock() {
        *m = dir;
    }
}

fn manual_dir() -> Option<String> {
    MANUAL_DIR.lock().ok().and_then(|m| m.clone())
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// 找一个可执行文件，返回完整路径。找不到返回 None。
pub(crate) fn locate(name: &str) -> Option<PathBuf> {
    let exe_name = format!("{name}.exe");
    let mut dirs: Vec<PathBuf> = Vec::new();

    if let Some(d) = manual_dir() {
        dirs.push(PathBuf::from(d));
    }
    if let Ok(d) = std::env::var("FLIPIX_FFMPEG_DIR") {
        dirs.push(PathBuf::from(d));
    }
    // 临时兼容改名前设过的环境变量，老脚本不用改
    if let Ok(d) = std::env::var("SLIDEBOX_FFMPEG_DIR") {
        dirs.push(PathBuf::from(d));
    }
    let base = exe_dir();
    dirs.push(base.join("bin"));
    dirs.push(base.join("resources").join("bin"));
    dirs.push(base.clone());

    for d in dirs {
        let p = d.join(&exe_name);
        if p.is_file() {
            return Some(p);
        }
    }

    // 最后退回系统 PATH：大部分开发机就是把 ffmpeg 装在 PATH 里
    locate_in_path(&exe_name)
}

fn locate_in_path(exe_name: &str) -> Option<PathBuf> {
    let mut cmd = Command::new("where.exe");
    cmd.arg(exe_name).stdout(Stdio::piped()).stderr(Stdio::null());
    no_window(&mut cmd);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_file())
}

fn tool(name: &str) -> String {
    match locate(name) {
        Some(p) => p.to_string_lossy().to_string(),
        // 退回 PATH：开发机上 ffmpeg 通常就在这里
        None => name.to_string(),
    }
}

/// 给设置面板用：ffmpeg 是否可用、在哪、什么版本。
pub fn status() -> serde_json::Value {
    let ff = locate("ffmpeg");
    let fp = locate("ffprobe");
    let mut version = String::new();
    let mut ok = false;

    if ff.is_some() {
        let mut cmd = Command::new(tool("ffmpeg"));
        cmd.arg("-version").stdout(Stdio::piped()).stderr(Stdio::null());
        no_window(&mut cmd);
        if let Ok(out) = cmd.output() {
            if out.status.success() {
                ok = true;
                let s = String::from_utf8_lossy(&out.stdout);
                version = s
                    .lines()
                    .next()
                    .unwrap_or("")
                    .replace("ffmpeg version ", "")
                    .split(" Copyright")
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
            }
        }
    }

    serde_json::json!({
        "ok": ok,
        "ffmpeg": ff.map(|p| p.to_string_lossy().to_string()),
        "ffprobe": fp.map(|p| p.to_string_lossy().to_string()),
        "version": version,
        "manual": manual_dir(),
    })
}

pub(crate) fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
}


struct Cmd(Vec<String>);

impl Cmd {
    fn new() -> Self {
        Cmd(vec![
            tool("ffmpeg"),
            "-v".into(),
            "error".into(),
            "-y".into(),
            "-stats_period".into(),
            "0.2".into(),
            "-progress".into(),
            "pipe:1".into(),
            "-nostats".into(),
        ])
    }
    fn a(mut self, s: impl Into<String>) -> Self {
        self.0.push(s.into());
        self
    }
    fn kv(mut self, k: &str, v: impl Into<String>) -> Self {
        self.0.push(k.into());
        self.0.push(v.into());
        self
    }
    fn build(self) -> Vec<String> {
        self.0
    }
}

// ------------------------------------------------------------------ 探测

pub fn probe(path: &str) -> Result<VideoInfo, String> {
    let mut cmd = Command::new(tool("ffprobe"));
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "stream=codec_type,codec_name,width,height",
        "-show_entries",
        "format=format_name,duration",
        "-of",
        "json",
        path,
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    no_window(&mut cmd);

    let out = cmd
        .output()
        .map_err(|e| format!("无法运行 ffprobe（请确认已装 ffmpeg 并在 PATH 里）: {e}"))?;

    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("ffprobe 输出解析失败: {e}"))?;

    let mut info = VideoInfo::default();
    if let Some(f) = v.get("format") {
        info.container = f
            .get("format_name")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        info.duration = f
            .get("duration")
            .and_then(|x| x.as_str())
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);
    }
    if let Some(streams) = v.get("streams").and_then(|s| s.as_array()) {
        for s in streams {
            match s.get("codec_type").and_then(|x| x.as_str()) {
                Some("video") if info.vcodec.is_empty() => {
                    info.vcodec = s.get("codec_name").and_then(|x| x.as_str()).unwrap_or("").into();
                    info.width = s.get("width").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
                    info.height = s.get("height").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
                }
                Some("audio") if info.acodec.is_empty() => {
                    info.acodec = s.get("codec_name").and_then(|x| x.as_str()).unwrap_or("").into();
                }
                _ => {}
            }
        }
    }
    if info.vcodec.is_empty() {
        return Err("这个文件里没有视频轨".into());
    }
    Ok(info)
}

fn container_ok(container: &str) -> bool {
    // matroska 也含 "mov"? 不会。但 mov,mp4,m4a,3gp,3g2,mj2 是一串，包含 mp4 即可。
    (container.contains("mp4") || container.contains("mov") || container.contains("webm"))
        && !container.contains("matroska")
}

/// 能"只换壳"的前提是**浏览器自己有这个解码器**。mpeg4(Part 2)/mpeg2/wmv3
/// 换到 mp4 里照样解不了，必须真转码。
fn codec_copyable(vcodec: &str) -> bool {
    matches!(vcodec, "h264" | "hevc" | "vp8" | "vp9" | "av1")
}

fn audio_copyable(acodec: &str) -> bool {
    matches!(acodec, "aac" | "mp3" | "opus" | "flac")
}

// ------------------------------------------------------------------ 缓存

pub fn new_job_map() -> JobMap {
    Arc::new(Mutex::new(HashMap::new()))
}

pub fn cache_dir() -> PathBuf {
    let dir = crate::config::dir().join("video");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn cache_key(path: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let meta = std::fs::metadata(path).ok();
    let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    size.hash(&mut h);
    mtime.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn usable(p: &Path) -> bool {
    std::fs::metadata(p).map(|m| m.len() > 1024).unwrap_or(false)
}

/// 产物先写到 `.part.mp4`，成功后 rename。否则「正在写」的半成品会被下一次
/// `usable()` 误判成已完成，播放器读到残缺文件就会卡在第一段末尾。
fn part_path(p: &Path) -> PathBuf {
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let dir = p.parent().unwrap_or(Path::new("."));
    dir.join(format!("{stem}.part.mp4"))
}

fn commit_part(p: &Path) -> bool {
    let part = part_path(p);
    if !usable(&part) {
        trace(&format!("commit FAIL 无产物 {}", part.display()));
        return false;
    }
    let _ = std::fs::remove_file(p);
    let ok = std::fs::rename(&part, p).is_ok() && usable(p);
    trace(&format!(
        "commit {} {} ({})",
        if ok { "OK" } else { "FAIL" },
        p.display(),
        std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
    ));
    ok
}

fn log_path() -> PathBuf {
    cache_dir().join("ffmpeg.log")
}

// ------------------------------------------------------------------ 执行

fn emit(
    app: &AppHandle,
    token: &str,
    stage: &str,
    percent: f64,
    src: Option<&str>,
    seg: Option<(f64, f64)>,
) {
    let mut v = serde_json::json!({ "token": token, "stage": stage, "percent": percent });
    if let Some(s) = src {
        v["src"] = serde_json::Value::String(s.to_string());
    }
    if let Some((s, l)) = seg {
        v["segStart"] = serde_json::json!(s);
        v["segLen"] = serde_json::json!(l);
    }
    trace(&format!("emit {stage} {percent:.0}% {}", src.unwrap_or("")));
    let _ = app.emit("video-state", v);
}

/// 排查用：每次状态变化追加一行到 events.log。
fn trace(msg: &str) {
    use std::io::Write;
    let p = cache_dir().join("events.log");
    // 超过 512KB 直接重开，避免长期使用后无限增长
    if std::fs::metadata(&p).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&p);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let _ = writeln!(f, "{ts} {msg}");
    }
}

/// 转码缓存上限，超了删最旧的。个人相册清理场景下 3GB 足够周转。
const CACHE_LIMIT: u64 = 3 * 1024 * 1024 * 1024;

fn trim_cache() {
    let dir = cache_dir();
    let mut files: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let mut total = 0u64;
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("mp4") {
                continue;
            }
            // 正在写的半成品不能动
            if p.to_string_lossy().contains(".part.") {
                continue;
            }
            if let Ok(m) = e.metadata() {
                total += m.len();
                files.push((p, m.len(), m.modified().unwrap_or(std::time::UNIX_EPOCH)));
            }
        }
    }
    if total <= CACHE_LIMIT {
        return;
    }
    files.sort_by_key(|(_, _, t)| *t);
    for (p, sz, _) in files {
        if total <= CACHE_LIMIT {
            break;
        }
        if std::fs::remove_file(&p).is_ok() {
            total -= sz;
            trace(&format!("cache 淘汰 {}", p.display()));
        }
    }
}

fn run(
    args: Vec<String>,
    duration: f64,
    cancel: &Arc<AtomicBool>,
    app: &AppHandle,
    token: &str,
    stage: &str,
) -> Result<(), String> {
    // 输出路径统一换成 .part.mp4，跑完由调用方 rename
    let mut args = args;
    if let Some(last) = args.last_mut() {
        if last.ends_with(".mp4") {
            let p = Path::new(last);
            *last = part_path(p).to_string_lossy().to_string();
        }
    }

    let mut cmd = Command::new(&args[0]);
    cmd.args(&args[1..]).stdout(Stdio::piped());
    // stderr 落文件，避免管道写满阻塞；失败时把尾巴带进错误信息
    let errfile = log_path();
    if let Ok(f) = std::fs::File::create(&errfile) {
        cmd.stderr(Stdio::from(f));
    } else {
        cmd.stderr(Stdio::null());
    }
    no_window(&mut cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("无法启动 ffmpeg（请确认已装 ffmpeg 并在 PATH 里）: {e}"))?;

    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Err("已取消".into());
            }
            if let Some(v) = line.strip_prefix("out_time_us=") {
                if let Ok(us) = v.trim().parse::<f64>() {
                    let pct = if duration > 0.0 {
                        (us / 1_000_000.0 / duration * 100.0).clamp(0.0, 100.0)
                    } else {
                        0.0
                    };
                    emit(app, token, stage, pct, None, None);
                }
            }
        }
    }

    let st = child.wait().map_err(|e| format!("等待 ffmpeg 结束失败: {e}"))?;
    if cancel.load(Ordering::Relaxed) {
        return Err("已取消".into());
    }
    if !st.success() {
        return Err(format!(
            "ffmpeg 退出码 {:?}：{}",
            st.code(),
            tail(&errfile, 300)
        ));
    }
    Ok(())
}

fn tail(p: &Path, n: usize) -> String {
    let s = std::fs::read_to_string(p).unwrap_or_default();
    let s = s.trim();
    if s.is_empty() {
        return "（没有输出）".into();
    }
    let chars: Vec<char> = s.chars().collect();
    let start = chars.len().saturating_sub(n);
    chars[start..].iter().collect::<String>().replace('\n', " ")
}

fn encode_args(c: Cmd, info: &VideoInfo) -> Cmd {
    let c = if info.height > TARGET_H {
        c.kv("-vf", format!("scale=-2:{TARGET_H}"))
    } else {
        c
    };
    c.kv("-c:v", "libx264")
        .kv("-preset", "veryfast")
        .kv("-crf", "26")
        .kv("-pix_fmt", "yuv420p")
        .kv("-c:a", "aac")
        .kv("-b:a", "96k")
}

// ------------------------------------------------------------------ 对外

pub fn prepare(
    app: &AppHandle,
    jobs: &JobMap,
    path: &str,
    mode: &str,
    start: f64,
    len: f64,
) -> Result<PrepareResult, String> {
    let info = probe(path)?;

    if mode == "segment" {
        return prepare_segment(app, jobs, path, info, start, len);
    }

    let key = cache_key(path);
    let dir = cache_dir();

    if mode == "auto" && container_ok(&info.container) {
        return Ok(PrepareResult {
            token: String::new(),
            strategy: "direct".into(),
            src: Some(path.to_string()),
            seg_start: 0.0,
            seg_len: info.duration,
            info,
        });
    }

    // 能搬就搬，搬不了再转。转码产物和重封装产物分开缓存，避免拿到不可用的那份。
    let remux = mode != "transcode" && codec_copyable(&info.vcodec);
    let suffix = if remux { "r" } else { "t" };
    let full = dir.join(format!("{key}-{suffix}.mp4"));
    let prev = dir.join(format!("{key}-{suffix}-p{PREVIEW_SECS}.mp4"));
    trace(&format!(
        "prepare mode={mode} container={} vcodec={} {}x{} dur={:.1} remux={remux}",
        info.container, info.vcodec, info.width, info.height, info.duration
    ));

    if usable(&full) {
        let _ = std::fs::remove_file(&prev);
        return Ok(PrepareResult {
            token: String::new(),
            strategy: "cached".into(),
            src: Some(full.to_string_lossy().to_string()),
            seg_start: 0.0,
            seg_len: info.duration,
            info,
        });
    }

    let token = new_token();
    trim_cache();
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut m) = jobs.lock() {
        m.insert(token.clone(), cancel.clone());
    }

    let app2 = app.clone();
    let jobs2 = jobs.clone();
    let tk = token.clone();
    let input = path.to_string();
    let job_info = info.clone();
    let full2 = full.clone();
    let prev2 = prev.clone();
    let duration = info.duration;

    std::thread::spawn(move || {
        let info = job_info;

        if remux {
            emit(&app2, &tk, "start", 0.0, None, None);
            let c = Cmd::new()
                .kv("-i", input.clone())
                .kv("-map", "0:v:0")
                .kv("-map", "0:a:0?")
                .kv("-c:v", "copy");
            let c = if audio_copyable(&info.acodec) {
                c.kv("-c:a", "copy")
            } else {
                c.kv("-c:a", "aac").kv("-b:a", "128k")
            };
            let args = c
                .kv("-movflags", "+faststart")
                .a(full2.to_string_lossy().to_string())
                .build();

            match run(args, duration, &cancel, &app2, &tk, "full") {
                Ok(_) if commit_part(&full2) => emit(
                    &app2,
                    &tk,
                    "full",
                    100.0,
                    Some(&full2.to_string_lossy()),
                    Some((0.0, duration)),
                ),
                Ok(_) => emit(&app2, &tk, "error", 0.0, Some("重封装产物为空"), None),
                Err(e) if !cancel.load(Ordering::Relaxed) => {
                    emit(&app2, &tk, "error", 0.0, Some(&e), None)
                }
                Err(_) => {}
            }
        } else {
            // 第一段：抢转 15 秒，先给画面
            emit(&app2, &tk, "start", 0.0, None, None);
            let args = encode_args(
                Cmd::new()
                    .kv("-ss", "0")
                    .kv("-t", PREVIEW_SECS.to_string())
                    .kv("-i", input.clone())
                    .kv("-map", "0:v:0")
                    .kv("-map", "0:a:0?"),
                &info,
            )
            .kv("-movflags", "+faststart")
            .a(prev2.to_string_lossy().to_string())
            .build();

            let seg = duration.min(PREVIEW_SECS as f64).max(0.1);
            if run(args, seg, &cancel, &app2, &tk, "preview").is_ok() && commit_part(&prev2) {
                emit(
                    &app2,
                    &tk,
                    "preview",
                    100.0,
                    Some(&prev2.to_string_lossy()),
                    Some((0.0, seg)),
                );
            }

            if !cancel.load(Ordering::Relaxed) {
                let args = encode_args(
                    Cmd::new()
                        .kv("-i", input.clone())
                        .kv("-map", "0:v:0")
                        .kv("-map", "0:a:0?"),
                    &info,
                )
                .kv("-b:a", "128k")
                .kv("-movflags", "+faststart")
                .a(full2.to_string_lossy().to_string())
                .build();

                match run(args, duration, &cancel, &app2, &tk, "full") {
                    Ok(_) if commit_part(&full2) => {
                        emit(
                            &app2,
                            &tk,
                            "full",
                            100.0,
                            Some(&full2.to_string_lossy()),
                            Some((0.0, duration)),
                        );
                        let _ = std::fs::remove_file(&prev2);
                    }
                    Ok(_) => emit(&app2, &tk, "error", 0.0, Some("转码产物为空"), None),
                    Err(e) if !cancel.load(Ordering::Relaxed) => {
                        emit(&app2, &tk, "error", 0.0, Some(&e), None)
                    }
                    Err(_) => {}
                }
            }
        }

        if let Ok(mut m) = jobs2.lock() {
            m.remove(&tk);
        }
    });

    Ok(PrepareResult {
        token,
        strategy: if remux { "remux".into() } else { "transcode".into() },
        src: None,
        seg_start: 0.0,
        seg_len: info.duration,
        info,
    })
}

/// 抢转指定区间。用于「转码期间跳到还没转到的位置」：从目标点往前 2 秒开始转
/// 一段，出画面后切过去，把时间轴偏移量交给前端。
fn prepare_segment(
    app: &AppHandle,
    jobs: &JobMap,
    path: &str,
    info: VideoInfo,
    start: f64,
    len: f64,
) -> Result<PrepareResult, String> {
    let s = start.max(0.0);
    let l = len.clamp(2.0, 120.0);
    let dir = cache_dir();
    let key = cache_key(path);
    let out = dir.join(format!("{key}-s{}l{}.mp4", s.floor() as i64, l.round() as i64));

    trace(&format!("segment from={s:.1} len={l:.0} -> {}", out.display()));

    if usable(&out) {
        return Ok(PrepareResult {
            token: String::new(),
            strategy: "segment".into(),
            src: Some(out.to_string_lossy().to_string()),
            seg_start: s,
            seg_len: l,
            info,
        });
    }

    let token = new_token();
    trim_cache();
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut m) = jobs.lock() {
        m.insert(token.clone(), cancel.clone());
    }

    let app2 = app.clone();
    let jobs2 = jobs.clone();
    let tk = token.clone();
    let input = path.to_string();
    let job_info = info.clone();
    let out2 = out.clone();

    std::thread::spawn(move || {
        emit(&app2, &tk, "start", 0.0, None, None);
        // -ss 放 -i 之前是快速定位（关键帧对齐 + 精确修正），比输出侧 -ss 快得多
        let args = encode_args(
            Cmd::new()
                .kv("-ss", format!("{s:.3}"))
                .kv("-t", format!("{l:.1}"))
                .kv("-i", input)
                .kv("-map", "0:v:0")
                .kv("-map", "0:a:0?"),
            &job_info,
        )
        .kv("-movflags", "+faststart")
        .a(out2.to_string_lossy().to_string())
        .build();

        match run(args, l, &cancel, &app2, &tk, "seg") {
            Ok(_) if commit_part(&out2) => emit(
                &app2,
                &tk,
                "seg",
                100.0,
                Some(&out2.to_string_lossy()),
                Some((s, l)),
            ),
            Ok(_) => emit(&app2, &tk, "error", 0.0, Some("分段转码产物为空"), None),
            Err(e) if !cancel.load(Ordering::Relaxed) => {
                emit(&app2, &tk, "error", 0.0, Some(&e), None)
            }
            Err(_) => {}
        }

        if let Ok(mut m) = jobs2.lock() {
            m.remove(&tk);
        }
    });

    Ok(PrepareResult {
        token,
        strategy: "segment".into(),
        src: None,
        seg_start: s,
        seg_len: l,
        info,
    })
}

fn new_token() -> String {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("v{ms}_{}", SEQ.fetch_add(1, Ordering::Relaxed))
}

pub fn cancel(jobs: &JobMap, token: &str) {
    if token.is_empty() {
        return;
    }
    if let Ok(m) = jobs.lock() {
        if let Some(f) = m.get(token) {
            f.store(true, Ordering::Relaxed);
        }
    }
}

pub fn cancel_all(jobs: &JobMap) {
    if let Ok(m) = jobs.lock() {
        for f in m.values() {
            f.store(true, Ordering::Relaxed);
        }
    }
}

// ------------------------------------------------------------------ 缩略图

/// 抽一帧当缩略图，给「待删除 / 保留」的平铺网格用。
///
/// 取第 0.3 秒而不是第一帧：不少素材开头是黑场或淡入，第一帧全黑没有信息量。
/// 短于一秒的片段会抽不出帧，再退回 0 秒兜一次。
///
/// 存在 `video/thumbs/` 而不是 `video/` 根目录，`trim_cache()` 只扫根目录的
/// `.mp4`，缩略图不会被 3GB 淘汰逻辑误删；`clear_cache` 已改为递归，能清到。
pub fn thumb(path: &str, max_edge: u32) -> Result<String, String> {
    let dir = cache_dir().join("thumbs");
    let _ = std::fs::create_dir_all(&dir);
    let dst = dir.join(format!("{}-{max_edge}.jpg", cache_key(path)));
    if usable(&dst) {
        return Ok(dst.to_string_lossy().to_string());
    }

    let exe = locate("ffmpeg").ok_or("未找到 ffmpeg，视频缩略图不可用")?;
    let mut last = String::new();
    for ss in ["0.3", "0"] {
        let _ = std::fs::remove_file(&dst);
        let mut cmd = Command::new(&exe);
        cmd.arg("-v")
            .arg("error")
            .arg("-y")
            .arg("-ss")
            .arg(ss)
            .arg("-i")
            .arg(path)
            .arg("-frames:v")
            .arg("1")
            .arg("-vf")
            .arg(format!(
                "scale={max_edge}:{max_edge}:force_original_aspect_ratio=decrease"
            ))
            .arg("-q:v")
            .arg("4")
            .arg("-f")
            .arg("image2")
            .arg(&dst)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        no_window(&mut cmd);
        match cmd.output() {
            Ok(o) if o.status.success() && usable(&dst) => {
                return Ok(dst.to_string_lossy().to_string());
            }
            Ok(o) => {
                last = String::from_utf8_lossy(&o.stderr)
                    .trim()
                    .lines()
                    .last()
                    .unwrap_or("")
                    .to_string()
            }
            Err(e) => return Err(format!("无法运行 ffmpeg: {e}")),
        }
    }
    Err(format!("抽帧失败：{last}"))
}
