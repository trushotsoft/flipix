//! 会话状态机：保留 / 跳过 / 删除（移入暂存区），带撤销栈与崩溃日志。
//!
//! 核心原则：**绝不直接删文件**。按"删除"只是把文件 move 到同盘的
//! `<根目录>\.flipix-trash\<会话ID>\` 下（同盘 move 毫秒级），
//! 会话结束时再由用户决定去回收站、彻底删除，还是全部还原。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::Item;

/// 暂存目录名：放在被整理的目录里，同盘 move 才是毫秒级。
const TRASH: &str = ".flipix-trash";
/// 改名前的暂存目录名，只用来把老目录接过来。
const TRASH_LEGACY: &str = ".slidebox-trash";

/// 老版本把删掉的文件放在 `.slidebox-trash`，改名后得把这些文件接过来，
/// 否则用户以为还原得回来、实际程序找不到。改名失败就照旧读老目录。
fn adopt_legacy_trash(root: &Path) {
    let new = root.join(TRASH);
    let old = root.join(TRASH_LEGACY);
    if new.is_dir() || !old.is_dir() {
        return;
    }
    let _ = fs::rename(&old, &new);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Pending,
    Keep,
    Skip,
    Trash,
}

impl Action {
    pub fn parse(s: &str) -> Result<Action, String> {
        Ok(match s {
            "keep" => Action::Keep,
            "skip" => Action::Skip,
            "trash" => Action::Trash,
            "pending" => Action::Pending,
            other => return Err(format!("未知动作: {other}")),
        })
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Action::Pending => "pending",
            Action::Keep => "keep",
            Action::Skip => "skip",
            Action::Trash => "trash",
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct Stats {
    pub total: u32,
    pub keep: u32,
    pub skip: u32,
    pub trash: u32,
    pub pending: u32,
}

#[derive(Serialize)]
pub struct UndoResult {
    pub path: String,
    pub prev: String,
    pub stats: Stats,
}

/// 给前端做视图筛选和「待删除」预览用的快照。
#[derive(Serialize, Clone)]
pub struct ItemState {
    pub path: String,
    pub state: String,
    pub trash: Option<String>,
}

/// 上次没走完的一轮（程序被强杀、断电、直接关窗口）。
#[derive(Serialize, Clone)]
pub struct Orphan {
    pub id: String,
    pub roots: Vec<String>,
    pub files: u32,
    pub started: u64,
}

struct Entry {
    path: PathBuf,
    root: usize,
    trashed_to: Option<PathBuf>,
    state: Action,
}

/// 一次决策，用于撤销栈。
struct Step {
    key: String,
    prev: Action,
    next: Action,
}

pub struct Session {
    pub id: String,
    roots: Vec<PathBuf>,
    entries: Vec<Entry>,
    index: HashMap<String, usize>,
    steps: Vec<Step>,
    journal: PathBuf,
    finished: bool,
}

impl Session {
    pub fn new(id: String, roots: Vec<PathBuf>, items: &[Item]) -> Result<Session, String> {
        let dir = journal_dir();
        fs::create_dir_all(&dir).map_err(|e| format!("建日志目录失败: {e}"))?;
        let journal = dir.join(format!("{id}.jsonl"));

        let mut index = HashMap::with_capacity(items.len());
        let mut entries = Vec::with_capacity(items.len());
        for it in items {
            let p = PathBuf::from(&it.path);
            let root = pick_root(&p, &roots);
            index.insert(it.path.clone(), entries.len());
            entries.push(Entry {
                path: p,
                root,
                trashed_to: None,
                state: Action::Pending,
            });
        }

        let mut s = Session {
            id,
            roots,
            entries,
            index,
            steps: Vec::new(),
            journal,
            finished: false,
        };
        s.write_meta(items.len());
        s.log("session_start", serde_json::json!({ "total": items.len() }));
        Ok(s)
    }

    /// 某个文件当前在暂存区的路径（没被删除则返回 None）。
    pub fn trash_of(&self, path: &str) -> Option<String> {
        let i = *self.index.get(path)?;
        self.entries[i]
            .trashed_to
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
    }

    pub fn snapshot(&self) -> Vec<ItemState> {
        self.entries
            .iter()
            .map(|e| ItemState {
                path: e.path.to_string_lossy().to_string(),
                state: e.state.as_str().to_string(),
                trash: e.trashed_to.as_ref().map(|p| p.to_string_lossy().to_string()),
            })
            .collect()
    }

    /// 记下根目录清单。程序崩了以后靠它把暂存区的文件送回原位——
    /// 光有 journal 是不够的，里面没记根目录。
    fn write_meta(&self, total: usize) {
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let meta = serde_json::json!({
            "id": self.id,
            "roots": self.roots.iter().map(|r| r.to_string_lossy().to_string()).collect::<Vec<_>>(),
            "total": total,
            "started": started,
        });
        if let Ok(body) = serde_json::to_vec_pretty(&meta) {
            let _ = fs::write(meta_path(&self.id), body);
        }
    }

    pub fn stats(&self) -> Stats {
        let mut st = Stats {
            total: self.entries.len() as u32,
            ..Default::default()
        };
        for e in &self.entries {
            match e.state {
                Action::Keep => st.keep += 1,
                Action::Skip => st.skip += 1,
                Action::Trash => st.trash += 1,
                Action::Pending => st.pending += 1,
            }
        }
        st
    }

    /// 对某一项做决策。重复按同一键是幂等的；改判会先回滚上一个动作。
    pub fn decide(&mut self, path: &str, action: Action) -> Result<Stats, String> {
        if self.finished {
            return Err("本轮会话已结束".into());
        }
        let i = *self
            .index
            .get(path)
            .ok_or_else(|| format!("不在本轮会话里: {path}"))?;
        let prev = self.entries[i].state;
        if prev == action {
            return Ok(self.stats());
        }
        if prev == Action::Trash {
            self.restore_file(i)?;
        }
        if action == Action::Trash {
            self.trash_file(i)?;
        }
        self.entries[i].state = action;
        self.steps.push(Step {
            key: path.to_string(),
            prev,
            next: action,
        });
        self.log(
            "decide",
            serde_json::json!({ "path": path, "from": prev.as_str(), "to": action.as_str() }),
        );
        Ok(self.stats())
    }

    /// 撤销上一步决策。返回被回滚的项，供前端跳回去。
    pub fn undo(&mut self) -> Result<Option<UndoResult>, String> {
        if self.finished {
            return Err("本轮会话已结束".into());
        }
        let step = match self.steps.pop() {
            Some(s) => s,
            None => return Ok(None),
        };
        let i = *self
            .index
            .get(&step.key)
            .ok_or_else(|| format!("撤销目标已丢失: {}", step.key))?;

        if step.next == Action::Trash {
            self.restore_file(i)?;
        } else if step.prev == Action::Trash {
            self.trash_file(i)?;
        }
        self.entries[i].state = step.prev;
        self.log(
            "undo",
            serde_json::json!({ "path": step.key, "back_to": step.prev.as_str() }),
        );
        Ok(Some(UndoResult {
            path: step.key,
            prev: step.prev.as_str().to_string(),
            stats: self.stats(),
        }))
    }

    /// 结束本轮。mode: recycle（回收站）/ purge（彻底删）/ restore（全部还原）
    pub fn finish(&mut self, mode: &str) -> Result<Stats, String> {
        let trashed: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.trashed_to.is_some())
            .map(|(i, _)| i)
            .collect();

        match mode {
            "restore" => {
                for &i in &trashed {
                    self.restore_file(i)?;
                }
            }
            "purge" => {
                for &i in &trashed {
                    if let Some(t) = self.entries[i].trashed_to.take() {
                        if t.exists() {
                            fs::remove_file(&t)
                                .map_err(|e| format!("删除失败 {}: {e}", t.display()))?;
                        }
                    }
                    self.entries[i].state = Action::Pending;
                }
            }
            "recycle" => {
                let paths: Vec<PathBuf> = trashed
                    .iter()
                    .filter_map(|&i| self.entries[i].trashed_to.clone())
                    .filter(|p| p.exists())
                    .collect();
                if !paths.is_empty() {
                    crate::shellop::recycle(&paths)?;
                }
                for &i in &trashed {
                    self.entries[i].trashed_to = None;
                    self.entries[i].state = Action::Pending;
                }
            }
            other => return Err(format!("未知结束方式: {other}")),
        }

        self.finished = true;
        // 暂存目录若已空则清掉；外层 .flipix-trash 跟着一起收，不在用户文件夹里留空壳
        for r in 0..self.roots.len() {
            let dir = self.trash_dir(r);
            tidy_trash(&self.roots[r], &dir);
        }
        let st = self.stats();
        self.log(
            "session_finish",
            serde_json::json!({ "mode": mode, "trash": st.trash }),
        );
        // 这一轮已经收尾，记录与日志都没用了，别在数据目录里越堆越多
        let _ = fs::remove_file(meta_path(&self.id));
        let _ = fs::remove_file(&self.journal);
        Ok(st)
    }

    // ---- 文件操作 ----

    fn trash_dir(&self, root_idx: usize) -> PathBuf {
        let root = &self.roots[root_idx];
        adopt_legacy_trash(root);
        root.join(TRASH).join(&self.id)
    }

    fn trash_file(&mut self, i: usize) -> Result<(), String> {
        let (root_idx, src) = {
            let e = &self.entries[i];
            (e.root, e.path.clone())
        };
        let rel = rel_path(&src, &self.roots[root_idx]);
        let dst = unique_path(&self.trash_dir(root_idx).join(rel));
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("建暂存目录失败: {e}"))?;
        }
        move_file(&src, &dst)?;
        self.entries[i].trashed_to = Some(dst);
        Ok(())
    }

    fn restore_file(&mut self, i: usize) -> Result<(), String> {
        let dst = match self.entries[i].trashed_to.take() {
            Some(d) => d,
            None => return Ok(()),
        };
        let src = self.entries[i].path.clone();
        if !dst.exists() {
            return Err(format!("暂存文件已不在: {}", dst.display()));
        }
        if src.exists() {
            return Err(format!("原位置已有同名文件，无法还原: {}", src.display()));
        }
        if let Some(parent) = src.parent() {
            let _ = fs::create_dir_all(parent);
        }
        move_file(&dst, &src)
    }

    // ---- 日志 ----

    fn log(&mut self, op: &str, extra: serde_json::Value) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let mut obj = serde_json::json!({ "ts": ts, "op": op, "session": self.id });
        if let (Some(dst), Some(src)) = (obj.as_object_mut(), extra.as_object()) {
            for (k, v) in src {
                dst.insert(k.clone(), v.clone());
            }
        }
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.journal)
        {
            let _ = writeln!(f, "{obj}");
        }
    }
}

pub(crate) fn journal_dir() -> PathBuf {
    crate::config::dir().join("sessions")
}

fn meta_path(id: &str) -> PathBuf {
    journal_dir().join(format!("{id}.meta.json"))
}

/// 收掉本轮在暂存区留下的空目录。
///
/// 分两步：先把只剩空子目录的会话目录整个删掉（`purge` 之后目录树会剩下
/// 一串空文件夹），再把空的 `.flipix-trash` 父目录一并收走——那个目录建在
/// 用户自己的照片文件夹里，留着就是个空壳。里面还有别的会话的文件时不动。
fn tidy_trash(root: &Path, dir: &Path) {
    if dir.is_dir() {
        let mut files = Vec::new();
        collect_files(dir, dir, &mut files);
        if files.is_empty() {
            let _ = fs::remove_dir_all(dir);
        }
    }
    for base in [TRASH, TRASH_LEGACY] {
        let parent = root.join(base);
        if parent.is_dir()
            && fs::read_dir(&parent)
                .map(|mut d| d.next().is_none())
                .unwrap_or(false)
        {
            let _ = fs::remove_dir(&parent);
        }
    }
}

/// 递归收集目录下的所有文件（相对路径, 绝对路径）。
fn collect_files(dir: &Path, base: &Path, out: &mut Vec<(PathBuf, PathBuf)>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_files(&p, base, out);
        } else if p.is_file() {
            let rel = p.strip_prefix(base).unwrap_or(&p).to_path_buf();
            out.push((rel, p));
        }
    }
}

/// 找出所有「有文件留在暂存区、但会话没正常结束」的轮次。
pub fn list_orphans() -> Vec<Orphan> {
    let dir = journal_dir();
    let rd = match fs::read_dir(&dir) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };

    let mut out = Vec::new();
    let mut stale: Vec<PathBuf> = Vec::new();

    for e in rd.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if !name.ends_with(".meta.json") {
            continue;
        }
        let meta: serde_json::Value = match fs::read(&p)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
        {
            Some(v) => v,
            None => {
                stale.push(p);
                continue;
            }
        };
        let id = meta.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if id.is_empty() {
            stale.push(p);
            continue;
        }
        let roots: Vec<String> = meta
            .get("roots")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let started = meta.get("started").and_then(|v| v.as_u64()).unwrap_or(0);

        let mut files = 0u32;
        for r in &roots {
            let root = PathBuf::from(r);
            adopt_legacy_trash(&root);
            // 迁移没成功时老目录还在，两个位置都数，别把待还原的文件漏掉
            for base in [TRASH, TRASH_LEGACY] {
                let tdir = root.join(base).join(&id);
                let mut v = Vec::new();
                collect_files(&tdir, &tdir, &mut v);
                files += v.len() as u32;
            }
        }

        if files == 0 {
            // 会话其实已经处理干净了，只是没来得及删标记
            stale.push(p);
            continue;
        }
        out.push(Orphan { id, roots, files, started });
    }

    for p in stale {
        let _ = fs::remove_file(p);
    }
    out.sort_by(|a, b| b.started.cmp(&a.started));
    out
}

/// 把某一轮留在暂存区的文件全部搬回原位，返回搬回的数量。
pub fn restore_orphan(id: &str) -> Result<u32, String> {
    if id.is_empty() {
        return Err("会话 ID 为空".into());
    }
    let meta: serde_json::Value = fs::read(meta_path(id))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or_else(|| format!("找不到这一轮的记录: {id}"))?;
    let roots: Vec<PathBuf> = meta
        .get("roots")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(PathBuf::from)).collect())
        .unwrap_or_default();

    let mut moved = 0u32;
    for root in &roots {
        adopt_legacy_trash(root);
        let mut tdir = root.join(TRASH).join(id);
        if !tdir.is_dir() {
            let legacy = root.join(TRASH_LEGACY).join(id);
            if legacy.is_dir() {
                tdir = legacy;
            }
        }
        let mut files = Vec::new();
        collect_files(&tdir, &tdir, &mut files);
        for (rel, src) in files {
            let dst = root.join(&rel);
            if let Some(parent) = dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let dst = unique_path(&dst);
            move_file(&src, &dst)?;
            moved += 1;
        }
        if tdir.is_dir() {
            let _ = fs::remove_dir_all(&tdir);
        }
        tidy_trash(root, &tdir);
    }

    let _ = fs::remove_file(meta_path(id));
    Ok(moved)
}


/// 取最长的匹配根目录（大小写不敏感，Windows 路径约定）。
fn pick_root(path: &Path, roots: &[PathBuf]) -> usize {
    let p = path.to_string_lossy();
    let mut best: (usize, usize) = (0, 0);
    for (i, r) in roots.iter().enumerate() {
        let rs = r.to_string_lossy();
        let n = rs.len();
        if n == 0 || n > p.len() {
            continue;
        }
        if p.as_bytes()[..n].eq_ignore_ascii_case(rs.as_bytes())
            && p.as_bytes().get(n).map(|c| *c == b'\\' || *c == b'/').unwrap_or(true)
            && n >= best.1
        {
            best = (i, n);
        }
    }
    best.0
}

fn rel_path(path: &Path, root: &Path) -> String {
    let p = path.to_string_lossy();
    let r = root.to_string_lossy();
    if r.len() <= p.len() && p.as_bytes()[..r.len()].eq_ignore_ascii_case(r.as_bytes()) {
        return p[r.len()..].trim_start_matches(['\\', '/']).to_string();
    }
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".into())
}

/// 同盘 move 是毫秒级的；跨盘（极少见）退化到复制 + 删除。
fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to).map_err(|e| format!("复制失败 {}: {e}", from.display()))?;
    fs::remove_file(from).map_err(|e| format!("删除源文件失败 {}: {e}", from.display()))?;
    Ok(())
}

fn unique_path(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());
    let ext = p.extension().map(|s| s.to_string_lossy().to_string());
    let parent = p.parent().unwrap_or(Path::new("."));
    for n in 1..10000 {
        let name = match &ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        let cand = parent.join(name);
        if !cand.exists() {
            return cand;
        }
    }
    p.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("flipix_test_{tag}"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn item(p: &Path) -> Item {
        Item {
            path: p.to_string_lossy().to_string(),
            name: p.file_name().unwrap().to_string_lossy().to_string(),
            kind: "image".into(),
            ext: "jpg".into(),
            size: 0,
            mtime: 0,
        }
    }

    #[test]
    fn trash_and_undo_roundtrip() {
        let root = tmp_dir("trash");
        let sub = root.join("2024").join("旅行");
        fs::create_dir_all(&sub).unwrap();
        let f = sub.join("a.jpg");
        fs::write(&f, b"hello").unwrap();

        let mut s = Session::new("t1".into(), vec![root.clone()], &[item(&f)]).unwrap();
        let st = s.decide(&f.to_string_lossy(), Action::Trash).unwrap();
        assert_eq!(st.trash, 1);
        assert!(!f.exists(), "原文件应已移走");

        let trashed = root.join(TRASH).join("t1").join("2024").join("旅行").join("a.jpg");
        assert!(trashed.is_file(), "应在暂存区保留相对路径: {}", trashed.display());

        let u = s.undo().unwrap().expect("应有可撤销的步骤");
        assert_eq!(u.prev, "pending");
        assert!(f.is_file(), "撤销后应回到原位置");
        assert!(!trashed.exists());
    }

    #[test]
    fn change_decision_restores_file() {
        let root = tmp_dir("change");
        let f = root.join("b.jpg");
        fs::write(&f, b"x").unwrap();
        let mut s = Session::new("t2".into(), vec![root.clone()], &[item(&f)]).unwrap();
        let key = f.to_string_lossy().to_string();

        s.decide(&key, Action::Trash).unwrap();
        assert!(!f.exists());
        let st = s.decide(&key, Action::Keep).unwrap();
        assert_eq!((st.trash, st.keep), (0, 1));
        assert!(f.is_file(), "改判为保留后文件必须回到原位");
    }

    #[test]
    fn finish_restore_puts_everything_back() {
        let root = tmp_dir("finish");
        let mut paths = Vec::new();
        for i in 0..5 {
            let f = root.join(format!("c{i}.jpg"));
            fs::write(&f, b"y").unwrap();
            paths.push(f);
        }
        let items: Vec<Item> = paths.iter().map(|p| item(p)).collect();
        let mut s = Session::new("t3".into(), vec![root.clone()], &items).unwrap();
        for p in &paths {
            s.decide(&p.to_string_lossy(), Action::Trash).unwrap();
        }
        assert!(paths.iter().all(|p| !p.exists()));
        s.finish("restore").unwrap();
        assert!(paths.iter().all(|p| p.is_file()), "全部还原后 5 个文件都应在原位");
        assert!(!root.join(TRASH).join("t3").exists(), "空的暂存目录要清掉");
        assert!(!root.join(TRASH).exists(), "外层 .flipix-trash 空了要一起收走");
    }

    #[test]
    fn finish_purge_deletes_for_real() {
        let root = tmp_dir("purge");
        let f = root.join("d.jpg");
        fs::write(&f, b"z").unwrap();
        let mut s = Session::new("t4".into(), vec![root.clone()], &[item(&f)]).unwrap();
        s.decide(&f.to_string_lossy(), Action::Trash).unwrap();
        s.finish("purge").unwrap();
        assert!(!f.exists());
        let dir = root.join(TRASH).join("t4");
        assert!(!dir.exists());
        // 只剩空子目录时也要整棵删掉，否则用户文件夹里留一个空壳 .flipix-trash
        assert!(!root.join(TRASH).exists(), "外层 .flipix-trash 空了要一起收走");
        assert!(!meta_path("t4").exists(), "收尾后 meta 标记要删掉");
        assert!(!journal_dir().join("t4.jsonl").exists(), "收尾后日志也要删掉");
    }

    /// 模拟「程序被强杀」：会话没走 finish，暂存区里还留着文件。
    #[test]
    fn orphan_session_can_be_restored() {
        let root = tmp_dir("orphan");
        let sub = root.join("2024");
        fs::create_dir_all(&sub).unwrap();
        let f = sub.join("lost.jpg");
        fs::write(&f, b"content").unwrap();

        let id = format!("TEST_ORPHAN_{}", std::process::id());
        {
            let mut s = Session::new(id.clone(), vec![root.clone()], &[item(&f)]).unwrap();
            s.decide(&f.to_string_lossy(), Action::Trash).unwrap();
            // 不调用 finish —— 等价于进程被杀
        }
        assert!(!f.exists(), "文件应已进入暂存区");
        assert!(meta_path(&id).is_file(), "meta 标记应还在");

        let found = list_orphans();
        let o = found.iter().find(|o| o.id == id).expect("应能发现这一轮");
        assert_eq!(o.files, 1);
        assert_eq!(o.roots.len(), 1);

        let n = restore_orphan(&id).unwrap();
        assert_eq!(n, 1);
        assert!(f.is_file(), "还原后文件应回到原位置");
        assert!(!root.join(TRASH).join(&id).exists(), "空的暂存目录要清掉");
        assert!(!meta_path(&id).exists(), "meta 标记也要删掉");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_trash_dir_is_adopted() {
        let root = tmp_dir("legacy");
        // 模拟旧版本留下的暂存区
        let legacy = root.join(TRASH_LEGACY).join("t9").join("2024");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("old.jpg"), b"x").unwrap();

        adopt_legacy_trash(&root);
        assert!(!root.join(TRASH_LEGACY).exists(), "老目录应已改名");
        assert!(
            root.join(TRASH).join("t9").join("2024").join("old.jpg").is_file(),
            "文件要跟着一起搬过去"
        );

        // 新目录已经存在时不该动老目录（避免半途覆盖）
        let root2 = tmp_dir("legacy2");
        fs::create_dir_all(root2.join(TRASH)).unwrap();
        fs::create_dir_all(root2.join(TRASH_LEGACY)).unwrap();
        adopt_legacy_trash(&root2);
        assert!(root2.join(TRASH_LEGACY).is_dir(), "已有新目录时保持原样");

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&root2);
    }
}
