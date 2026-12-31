use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

mod config;
mod dedup;
mod rawpreview;
mod session;
mod shellop;
mod video;
mod wic;

use session::{Action, ItemState, Orphan, Session, Stats, UndoResult};

#[derive(Serialize, Clone)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub ext: String,
    pub size: u64,
    pub mtime: u64,
}

#[derive(Serialize)]
pub struct SessionInfo {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub items: Vec<Item>,
    pub roots: Vec<String>,
}

#[derive(Serialize)]
pub struct DecideResult {
    pub stats: Stats,
    /// 被删除项的暂存路径，前端拿它来在「待删除」视图里继续显示
    pub trash: Option<String>,
    pub state: String,
}

struct AppState {
    session: Mutex<Option<Session>>,
    jobs: video::JobMap,
    config: Mutex<config::Config>,
    dup: Arc<dedup::DedupState>,
}

impl AppState {
    fn load() -> AppState {
        let cfg = config::load();
        video::set_ffmpeg_dir(cfg.ffmpeg_dir.clone());
        AppState {
            session: Mutex::new(None),
            jobs: video::new_job_map(),
            config: Mutex::new(cfg),
            dup: Arc::new(dedup::DedupState::new()),
        }
    }
}

const IMAGE_EXT: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "tif", "tiff", "avif", "heic", "heif", "jxl",
    "psd", "exr", "hdr", "tga", "dds", "qoi", "cr2", "cr3", "nef", "arw", "raf", "rw2", "orf",
    "dng", "pef", "srw", "raw", "mos", "mrw", "kdc", "3fr", "erf", "mef",
];

const VIDEO_EXT: &[&str] = &[
    "mp4", "mov", "m4v", "mkv", "avi", "wmv", "flv", "f4v", "ts", "m2ts", "mts", "webm", "3gp",
    "3g2", "vob", "mpg", "mpeg", "asf", "divx", "ogv", "rmvb", "rm",
];

fn classify(ext: &str) -> Option<&'static str> {
    if IMAGE_EXT.contains(&ext) {
        Some("image")
    } else if VIDEO_EXT.contains(&ext) {
        Some("video")
    } else {
        None
    }
}

fn is_ignored(p: &Path) -> bool {
    match p.file_name().and_then(|n| n.to_str()) {
        Some(n) => {
            n.starts_with('.')
                || n == "$RECYCLE.BIN"
                || n == "System Volume Information"
                || n == "node_modules"
        }
        None => true,
    }
}

/// 统一成反斜杠、压掉重复分隔符。Windows API 其实两种都吃，但显示出来太丑，
/// 而且 `canonicalize` 会带上 `\\?\` 前缀，不适合写进配置。
fn normalize_path(p: &str) -> String {
    let s = p.replace('/', "\\");
    let (prefix, rest) = match s.strip_prefix("\\\\") {
        Some(r) => ("\\\\", r),
        None => ("", s.as_str()),
    };
    let mut out = String::from(prefix);
    let mut prev_sep = false;
    for ch in rest.chars() {
        if ch == '\\' {
            if prev_sep {
                continue;
            }
            prev_sep = true;
        } else {
            prev_sep = false;
        }
        out.push(ch);
    }
    out
}

fn make_item(p: &Path, meta: &std::fs::Metadata, kind: &str, ext: String) -> Item {
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Item {
        path: p.to_string_lossy().to_string(),
        name: p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
        kind: kind.to_string(),
        ext,
        size: meta.len(),
        mtime,
    }
}

fn ext_of(p: &Path) -> String {
    p.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
}

/// 按文件头猜真实格式，返回值一定是 `IMAGE_EXT` / `VIDEO_EXT` 里的成员。
///
/// 光信扩展名不够：网页、聊天软件导出的图经常是 HEIC/AVIF 却顶着 `.png` 后缀，
/// 前端会把它当 PNG 交给 WebView2，而 Chromium 没有 HEIC 解码器 —— 结果是一片空白。
pub(crate) fn sniff_ext(p: &Path) -> Option<&'static str> {
    use std::io::Read;

    let mut buf = [0u8; 16];
    let mut f = std::fs::File::open(p).ok()?;
    let n = f.read(&mut buf).ok()?;
    if n < 12 {
        return None;
    }
    let b = &buf[..n];

    if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("png");
    }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }
    if b.starts_with(b"GIF8") {
        return Some("gif");
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        return Some("tif");
    }
    if b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        return Some("webp");
    }
    // BMP 只有两字节魔数，太容易撞，要求保留位为 0 才认
    if b.starts_with(b"BM") && n >= 16 && b[6] == 0 && b[7] == 0 {
        return Some("bmp");
    }
    // ISO-BMFF：HEIC / AVIF / MP4 / MOV 共用 ftyp 头，差别只在 major brand
    if &b[4..8] == b"ftyp" {
        let brand = &b[8..12];
        if brand == b"heic"
            || brand == b"heix"
            || brand == b"heim"
            || brand == b"heis"
            || brand == b"hevc"
            || brand == b"hevx"
            || brand == b"mif1"
            || brand == b"msf1"
        {
            return Some("heic");
        }
        if brand == b"avif" || brand == b"avis" {
            return Some("avif");
        }
        if brand == b"qt  " {
            return Some("mov");
        }
        if brand == b"isom"
            || brand == b"iso2"
            || brand == b"iso4"
            || brand == b"iso5"
            || brand == b"iso6"
            || brand == b"mp41"
            || brand == b"mp42"
            || brand == b"M4V "
            || brand == b"m4v"
            || brand == b"dash"
            || brand == b"mmp4"
            || brand == b"3gp4"
            || brand == b"3gp5"
            || brand == b"3g2a"
        {
            return Some("mp4");
        }
    }
    None
}

/// 真实扩展名：文件头认得出来就以内容为准，认不出来才退回后缀。
fn real_ext(p: &Path, fallback: String) -> String {
    match sniff_ext(p) {
        Some(e) => e.to_string(),
        None => fallback,
    }
}

fn walk(dir: &Path, recursive: bool, out: &mut Vec<Item>, depth: usize) {
    if depth > 24 {
        return;
    }
    let rd = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for entry in rd.flatten() {
        let p = entry.path();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            if recursive && !is_ignored(&p) {
                walk(&p, recursive, out, depth + 1);
            }
            continue;
        }
        if !meta.is_file() {
            continue;
        }
        let ext0 = ext_of(&p);
        if classify(&ext0).is_none() {
            continue;
        }
        // 后缀可能是错的（HEIC 被改名成 .png），内容说了算
        let ext = real_ext(&p, ext0);
        let kind = match classify(&ext) {
            Some(k) => k,
            None => continue,
        };
        out.push(make_item(&p, &meta, kind, ext));
    }
}

/// 扫描并返回 (条目, 根目录列表)。根目录用于把"删除"落到同盘的暂存区。
fn scan(paths: Vec<String>, recursive: bool) -> Result<(Vec<Item>, Vec<PathBuf>), String> {
    let mut out: Vec<Item> = Vec::new();
    let mut roots: Vec<PathBuf> = Vec::new();

    for raw in paths {
        let raw = normalize_path(&raw);
        let p = PathBuf::from(&raw);
        if p.is_file() {
            let ext0 = ext_of(&p);
            if classify(&ext0).is_some() {
                let ext = real_ext(&p, ext0);
                if let Some(kind) = classify(&ext) {
                    let meta = std::fs::metadata(&p).map_err(|e| format!("{}: {}", raw, e))?;
                    out.push(make_item(&p, &meta, kind, ext));
                }
            }
            if let Some(parent) = p.parent() {
                roots.push(parent.to_path_buf());
            }
        } else if p.is_dir() {
            walk(&p, recursive, &mut out, 0);
            roots.push(p.clone());
        } else {
            return Err(format!("路径不存在: {}", raw));
        }
    }

    roots.sort_by_key(|r| std::cmp::Reverse(r.as_os_str().len()));
    roots.dedup();
    out.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.path.cmp(&b.path))
    });
    Ok((out, roots))
}

fn new_session_id() -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("S{ms}")
}

// ------------------------------------------------------------------ 会话

/// 开始一轮整理。会先扫描，再建立会话（暂存目录 + 日志）。
#[tauri::command]
fn start_session(
    state: tauri::State<'_, AppState>,
    paths: Vec<String>,
    recursive: bool,
) -> Result<SessionInfo, String> {
    let last_dir = paths.first().map(|p| normalize_path(p));
    let (items, roots) = scan(paths, recursive)?;
    if items.is_empty() {
        return Err("这个位置没有找到图片或视频".into());
    }

    let mut guard = state.session.lock().map_err(|e| e.to_string())?;
    if let Some(prev) = guard.as_ref() {
        let st = prev.stats();
        if st.trash > 0 {
            return Err(format!(
                "还有 {} 个文件停在上轮的暂存区，先结束上一轮再开新的",
                st.trash
            ));
        }
    }

    let id = new_session_id();
    let sess = Session::new(id.clone(), roots.clone(), &items)?;
    *guard = Some(sess);

    // 开启新一轮：把文件清单交给查重，同时让上一轮还在跑的分析任务失效
    if let Ok(mut list) = state.dup.items.lock() {
        *list = items.clone();
    }
    if let Ok(mut r) = state.dup.report.lock() {
        *r = None;
    }
    state.dup.generation.fetch_add(1, Ordering::Relaxed);

    // 记住这次整理的目录，下次从空状态可以一键回来
    if let Ok(mut c) = state.config.lock() {
        c.last_dir = last_dir;
    }
    save_config_silent(&state);

    Ok(SessionInfo {
        session_id: id,
        items,
        roots: roots.iter().map(|r| r.to_string_lossy().to_string()).collect(),
    })
}

/// 对当前项做决策：keep / skip / trash。
#[tauri::command]
fn decide(state: tauri::State<'_, AppState>, path: String, action: String) -> Result<DecideResult, String> {
    let act = Action::parse(&action)?;
    let mut guard = state.session.lock().map_err(|e| e.to_string())?;
    let sess = guard.as_mut().ok_or("没有进行中的会话")?;
    let stats = sess.decide(&path, act)?;
    Ok(DecideResult {
        stats,
        trash: sess.trash_of(&path),
        state: act.as_str().to_string(),
    })
}

/// 撤销上一步。
#[tauri::command]
fn undo_decide(state: tauri::State<'_, AppState>) -> Result<Option<UndoResult>, String> {
    let mut guard = state.session.lock().map_err(|e| e.to_string())?;
    let sess = guard.as_mut().ok_or("没有进行中的会话")?;
    sess.undo()
}

/// 结束本轮：recycle（送回收站）/ purge（彻底删）/ restore（全部还原）。
#[tauri::command]
fn finish_session(state: tauri::State<'_, AppState>, mode: String) -> Result<Stats, String> {
    let mut guard = state.session.lock().map_err(|e| e.to_string())?;
    let sess = guard.as_mut().ok_or("没有进行中的会话")?;
    let st = sess.finish(&mode)?;
    *guard = None;
    Ok(st)
}

/// 当前会话每条的状态（切换视图、撤销后同步用）。
#[tauri::command]
fn session_snapshot(state: tauri::State<'_, AppState>) -> Result<Vec<ItemState>, String> {
    let guard = state.session.lock().map_err(|e| e.to_string())?;
    Ok(guard.as_ref().map(|s| s.snapshot()).unwrap_or_default())
}

/// 上次没走完、暂存区还有文件的轮次。
#[tauri::command]
fn unfinished_sessions() -> Vec<Orphan> {
    session::list_orphans()
}

/// 把某一轮留在暂存区的文件全部搬回原位。
#[tauri::command]
fn restore_orphan(id: String) -> Result<u32, String> {
    session::restore_orphan(&id)
}

// ------------------------------------------------------------------ 查重

#[derive(Serialize)]
struct TrashManyResult {
    stats: Stats,
    /// 真正新移进暂存区的数量（已在暂存区的不重复计，撤销时按这个数回退）
    moved: u32,
}

#[derive(Serialize)]
struct UndoManyResult {
    undone: u32,
    stats: Stats,
}

/// 后台分析当前会话的重复文件。结果同时返回并缓存，进度走 `dedup-progress` 事件。
#[tauri::command]
async fn analyze_duplicates(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<dedup::DupReport, String> {
    let items = state
        .dup
        .items
        .lock()
        .map(|v| v.clone())
        .map_err(|e| e.to_string())?;
    if items.len() < 2 {
        return Ok(dedup::DupReport::default());
    }
    let generation = state.dup.generation.fetch_add(1, Ordering::Relaxed) + 1;
    let dup = state.dup.clone();
    let progress: Arc<dedup::ProgressFn> = Arc::new(move |done: u32, total: u32, phase: &str| {
        use tauri::Emitter;
        let _ = app.emit(
            "dedup-progress",
            serde_json::json!({
                "done": done, "total": total, "phase": phase, "generation": generation
            }),
        );
    });
    tauri::async_runtime::spawn_blocking(move || dedup::analyze(&items, generation, &dup, progress))
        .await
        .map_err(|e| format!("查重任务异常: {e}"))
}

/// 取最近一次分析结果（重开面板、视图刷新时用）。
#[tauri::command]
fn dedup_report(state: tauri::State<'_, AppState>) -> dedup::DupReport {
    state
        .dup
        .report
        .lock()
        .ok()
        .and_then(|r| r.clone())
        .unwrap_or_default()
}

/// 一键清理：把选中的重复项标记为"删除"，走和按 ↓ 完全相同的暂存区流程。
#[tauri::command]
fn trash_duplicates(
    state: tauri::State<'_, AppState>,
    paths: Vec<String>,
) -> Result<TrashManyResult, String> {
    let mut guard = state.session.lock().map_err(|e| e.to_string())?;
    let sess = guard.as_mut().ok_or("没有进行中的会话")?;
    let mut moved = 0u32;
    let mut stats = sess.stats();
    for p in &paths {
        if sess.trash_of(p).is_some() {
            continue;
        }
        match sess.decide(p, Action::Trash) {
            Ok(s) => {
                stats = s;
                moved += 1;
            }
            // 不在本轮会话里、或文件已不在原位：跳过，不影响其他项
            Err(_) => continue,
        }
    }
    Ok(TrashManyResult { stats, moved })
}

/// 一次性撤销刚才的批量清理。之后用户若又按过键，前端会主动清掉这个入口。
#[tauri::command]
fn undo_many(state: tauri::State<'_, AppState>, count: u32) -> Result<UndoManyResult, String> {
    let mut guard = state.session.lock().map_err(|e| e.to_string())?;
    let sess = guard.as_mut().ok_or("没有进行中的会话")?;
    let mut undone = 0u32;
    let mut stats = sess.stats();
    for _ in 0..count.min(1000) {
        match sess.undo()? {
            Some(r) => {
                stats = r.stats;
                undone += 1;
            }
            None => break,
        }
    }
    Ok(UndoManyResult { undone, stats })
}

// ------------------------------------------------------------------ 媒体

/// 为 WebView2 不支持的格式（HEIC/JXL/RAW 等）生成可显示的 JPEG 预览。
#[tauri::command]
fn make_preview(path: String, max_edge: Option<u32>) -> Result<String, String> {
    wic::ensure_preview(&path, max_edge.unwrap_or(2048))
}

/// 探测视频信息（时长/分辨率/编码/容器）。
#[tauri::command]
fn probe_video(path: String) -> Result<video::VideoInfo, String> {
    video::probe(&path)
}

/// 视频抽帧缩略图，给平铺网格用。ffmpeg 是外部进程，放阻塞线程池里等，
/// 否则一屏二十张会占满 IPC 线程，界面跟着卡。
#[tauri::command]
async fn video_thumb(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || video::thumb(&path, 320))
        .await
        .map_err(|e| format!("缩略图任务异常: {e}"))?
}

/// 决定怎么播：直放 / 重封装 / 转码 / 抢转某一段。需要等待时通过 `video-state` 事件回报。
/// mode: auto（默认）/ no_direct（直放已失败）/ transcode（强制转码）/ segment（抢转区间）
#[tauri::command]
fn prepare_video(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    path: String,
    mode: Option<String>,
    start: Option<f64>,
    len: Option<f64>,
) -> Result<video::PrepareResult, String> {
    video::prepare(
        &app,
        &state.jobs,
        &path,
        mode.as_deref().unwrap_or("auto"),
        start.unwrap_or(0.0),
        len.unwrap_or(60.0),
    )
}

/// 取消某个（或全部）转码任务。
#[tauri::command]
fn cancel_video(state: tauri::State<'_, AppState>, token: Option<String>) {
    match token.as_deref() {
        Some(t) if !t.is_empty() => video::cancel(&state.jobs, t),
        _ => video::cancel_all(&state.jobs),
    }
}

// ------------------------------------------------------------------ 系统集成

/// 用系统默认程序打开（外部播放器看图/看视频）。
#[tauri::command]
fn open_external(path: String) -> Result<(), String> {
    shellop::shell_open(&path)
}

/// 在资源管理器里定位到该文件。
#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    shellop::shell_reveal(&path)
}

/// 弹系统文件夹选择框，返回选中的路径（用户取消时为空）。
#[tauri::command]
async fn pick_folder(window: tauri::Window) -> Result<Option<String>, String> {
    let owner = window.hwnd().ok().map(|h| h.0 as isize);
    tauri::async_runtime::spawn_blocking(move || shellop::pick_folder(owner))
        .await
        .map_err(|e| format!("选择框线程异常: {e}"))?
}

/// ffmpeg 探测结果，给设置面板显示。
#[tauri::command]
fn ffmpeg_status() -> serde_json::Value {
    video::status()
}

/// 本软件自己产生的缓存目录：预览图与转码产物。
/// 都只为本机显示服务，删掉之后按需重建，不影响任何原始文件。
fn cache_dirs() -> Vec<PathBuf> {
    vec![preview_dir(), video::cache_dir()]
}

/// 递归统计目录下的文件数与字节数。
fn dir_usage(dir: &Path) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => stack.push(e.path()),
                Ok(t) if t.is_file() => {
                    if let Ok(m) = e.metadata() {
                        bytes += m.len();
                        files += 1;
                    }
                }
                _ => {}
            }
        }
    }
    (bytes, files)
}

/// 递归清空一个缓存目录，保留 `.log`（排查问题要用）。缩略图放在子目录里，
/// 只扫一层的旧实现会漏掉它们。
fn clear_dir(dir: &Path, freed: &mut u64, files: &mut u64) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            clear_dir(&p, freed, files);
            let _ = std::fs::remove_dir(&p);
            continue;
        }
        let is_log = p
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.ends_with(".log"))
            .unwrap_or(false);
        if is_log {
            continue;
        }
        if let Ok(m) = e.metadata() {
            if m.is_file() && std::fs::remove_file(&p).is_ok() {
                *freed += m.len();
                *files += 1;
            }
        }
    }
}

/// 缓存占用（预览图 + 转码产物）。
#[tauri::command]
fn cache_stats() -> serde_json::Value {
    let (pb, pf) = dir_usage(&preview_dir());
    let (vb, vf) = dir_usage(&video::cache_dir());
    serde_json::json!({
        "bytes": pb + vb,
        "files": pf + vf,
        "preview": pb,
        "video": vb,
    })
}

/// 清理缓存：预览图、转码产物，以及已结束会话遗留的日志。
#[tauri::command]
fn clear_cache(state: tauri::State<'_, AppState>) -> serde_json::Value {
    video::cancel_all(&state.jobs);
    let mut freed = 0u64;
    let mut files = 0u64;

    for dir in cache_dirs() {
        clear_dir(&dir, &mut freed, &mut files);
    }

    // 会话日志：没有同名 .meta.json 的说明这一轮已经处理完，日志只是残留
    let journal = session::journal_dir();
    if let Ok(rd) = std::fs::read_dir(&journal) {
        for e in rd.flatten() {
            let p = e.path();
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let Some(id) = name.strip_suffix(".jsonl") else {
                continue;
            };
            if journal.join(format!("{id}.meta.json")).exists() {
                continue;
            }
            if let Ok(m) = e.metadata() {
                if m.is_file() && std::fs::remove_file(&p).is_ok() {
                    freed += m.len();
                    files += 1;
                }
            }
        }
    }

    serde_json::json!({ "freed": freed, "files": files })
}

fn preview_dir() -> PathBuf {
    config::dir().join("preview")
}

// ------------------------------------------------------------------ 配置

fn save_config_silent(state: &tauri::State<'_, AppState>) {
    if let Ok(c) = state.config.lock() {
        let _ = config::save(&c);
    }
}

#[tauri::command]
fn get_config(state: tauri::State<'_, AppState>) -> config::Config {
    state.config.lock().map(|c| c.clone()).unwrap_or_default()
}

/// 前端改配置：只合并认识的字段，然后立刻落盘。
#[tauri::command]
fn save_config(
    state: tauri::State<'_, AppState>,
    patch: serde_json::Value,
) -> Result<config::Config, String> {
    let mut guard = state.config.lock().map_err(|e| e.to_string())?;
    let next = config::apply(guard.clone(), &patch);
    config::save(&next)?;
    let ffmpeg_changed = next.ffmpeg_dir != guard.ffmpeg_dir;
    *guard = next.clone();
    drop(guard);
    if ffmpeg_changed {
        video::set_ffmpeg_dir(next.ffmpeg_dir.clone());
    }
    Ok(next)
}

/// 窗口尺寸记忆（前端在 resize 结束后防抖调用）。
#[tauri::command]
fn save_window(state: tauri::State<'_, AppState>, w: u32, h: u32) {
    if let Ok(mut c) = state.config.lock() {
        c.win_w = w.clamp(960, 10000);
        c.win_h = h.clamp(640, 10000);
        let _ = config::save(&c);
    }
}

/// 前端排查日志（播放状态、关键分支），写到 ui.log。不参与业务逻辑。
#[tauri::command]
fn trace_log(msg: String) {
    use std::io::Write;
    let path = config::dir().join("ui.log");
    if std::fs::metadata(&path).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let _ = writeln!(f, "{ts} {msg}");
    }
}

/// 启动参数里带的路径（拖到 exe 图标上、"打开方式"都会走这里）。
#[tauri::command]
fn startup_path() -> Option<String> {
    std::env::args().skip(1).find(|a| !a.starts_with('-'))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use tauri::Manager;

    tauri::Builder::default()
        .manage(AppState::load())
        .setup(|app| {
            let (w, h) = app
                .state::<AppState>()
                .config
                .lock()
                .map(|c| (c.win_w, c.win_h))
                .unwrap_or((1280, 800));
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_size(tauri::LogicalSize::new(w as f64, h as f64));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_session,
            decide,
            undo_decide,
            finish_session,
            session_snapshot,
            unfinished_sessions,
            restore_orphan,
            analyze_duplicates,
            dedup_report,
            trash_duplicates,
            undo_many,
            make_preview,
            probe_video,
            video_thumb,
            prepare_video,
            cancel_video,
            open_external,
            reveal_path,
            pick_folder,
            ffmpeg_status,
            cache_stats,
            clear_cache,
            get_config,
            save_config,
            save_window,
            trace_log,
            startup_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
