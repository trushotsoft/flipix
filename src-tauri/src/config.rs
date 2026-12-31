//! 本地配置：只存真正需要跨会话保留的东西。
//!
//! 位置：`%LOCALAPPDATA%\Flipix\config.json`
//! 写盘用「写临时文件再 rename」，避免断电时留下半截 JSON 导致下次启动全丢。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 数据目录名（配置、会话日志、预览与转码缓存都在这下面）
const APP_DIR: &str = "Flipix";
/// 改名前的老目录名，只在迁移时用一次
const APP_DIR_LEGACY: &str = "SlideboxWin";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// 手动指定的 ffmpeg 所在目录（留空则自动探测）
    #[serde(alias = "ffmpeg_dir")]
    pub ffmpeg_dir: Option<String>,
    /// 帮助面板是否已经自动展示过
    #[serde(alias = "seen_help")]
    pub seen_help: bool,
    #[serde(alias = "win_w")]
    pub win_w: u32,
    #[serde(alias = "win_h")]
    pub win_h: u32,
    /// 视频默认静音
    pub muted: bool,
    /// 上一次整理的目录，下次空状态时提示
    #[serde(alias = "last_dir")]
    pub last_dir: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            ffmpeg_dir: None,
            seen_help: false,
            win_w: 1280,
            win_h: 800,
            muted: true,
            last_dir: None,
        }
    }
}

pub fn dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let d = base.join(APP_DIR);
    if !d.is_dir() {
        // 老版本的数据整体改名，会话记录和缓存都不丢。
        let old = base.join(APP_DIR_LEGACY);
        if old.is_dir() {
            let _ = std::fs::rename(&old, &d);
        }
        // 改名失败（目录被占用）或和多线程撞车：新目录在就用新的，
        // 没有就继续用老目录——宁可名字旧，也不能把数据丢了或凭空造一个空目录。
        if !d.is_dir() && old.is_dir() {
            return old;
        }
    }
    let _ = std::fs::create_dir_all(&d);
    d
}

fn file() -> PathBuf {
    dir().join("config.json")
}

pub fn load() -> Config {
    std::fs::read(file())
        .ok()
        .and_then(|b| serde_json::from_slice::<Config>(&b).ok())
        .unwrap_or_default()
}

pub fn save(c: &Config) -> Result<(), String> {
    let path = file();
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_vec_pretty(c).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, body).map_err(|e| format!("写配置失败: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("保存配置失败: {e}"))
}

/// 把前端传来的补丁合并进配置，只认已知字段。
pub fn apply(mut c: Config, patch: &serde_json::Value) -> Config {
    if let Some(v) = patch.get("ffmpegDir") {
        c.ffmpeg_dir = v.as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    }
    if let Some(v) = patch.get("seenHelp").and_then(|v| v.as_bool()) {
        c.seen_help = v;
    }
    if let Some(v) = patch.get("muted").and_then(|v| v.as_bool()) {
        c.muted = v;
    }
    if let Some(v) = patch.get("lastDir").and_then(|v| v.as_str()) {
        c.last_dir = if v.is_empty() { None } else { Some(v.to_string()) };
    }
    if let Some(v) = patch.get("winW").and_then(|v| v.as_u64()) {
        c.win_w = (v as u32).clamp(960, 10000);
    }
    if let Some(v) = patch.get("winH").and_then(|v| v.as_u64()) {
        c.win_h = (v as u32).clamp(640, 10000);
    }
    c
}
