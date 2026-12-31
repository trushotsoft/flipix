const T = window.__TAURI__ || {};
const invoke = T.core?.invoke ?? T.tauri?.invoke;
const convertFileSrc = T.core?.convertFileSrc ?? T.tauri?.convertFileSrc;

const $ = (id) => document.getElementById(id);
const els = {
  card: $("card"), photo: $("photo"), video: $("video"), empty: $("empty"),
  bar: $("bar"), fname: $("fname"), ftag: $("ftag"), fmeta: $("fmeta"),
  fpos: $("fpos"), findex: $("findex"), progressFill: $("progressFill"),
  pathInput: $("pathInput"), toast: $("toast"), badge: $("badge"), flash: $("flash"),
  summary: $("summary"), lblLeft: $("lblLeft"), lblRight: $("lblRight"),
  stat: $("stat"), sKeep: $("sKeep"), sTrash: $("sTrash"), sSkip: $("sSkip"),
  sPending: $("sPending"), btnRecycle: $("btnRecycle"), btnRestore: $("btnRestore"),
  btnPurge: $("btnPurge"), btnContinue: $("btnContinue"), btnReviewSkip: $("btnReviewSkip"),
  sumNote: $("sumNote"),
  vbar: $("vbar"), vbarTrack: $("vbarTrack"), vbarFill: $("vbarFill"),
  vbarReady: $("vbarReady"), vbarKnob: $("vbarKnob"),
  vwait: $("vwait"), vwaitText: $("vwaitText"), vwaitBar: $("vwaitBar"), vwaitPct: $("vwaitPct"),
  topbar: $("topbar"), topCount: $("topCount"),
  banner: $("banner"), bannerText: $("bannerText"), btnRecover: $("btnRecover"), btnDismiss: $("btnDismiss"),
  drop: $("drop"), help: $("help"), settings: $("settings"),
  ffDot: $("ffDot"), ffText: $("ffText"), ffInput: $("ffInput"), btnFfSave: $("btnFfSave"),
  cacheText: $("cacheText"), btnClearCache: $("btnClearCache"), btnShowHelp: $("btnShowHelp"),
  dataDir: $("dataDir"), btnLastDir: $("btnLastDir"), btnPick: $("btnPick"), btnOpen: $("btnOpen"),
  btnHelp: $("btnHelp"), btnSettings: $("btnSettings"),
  dupTools: $("dupTools"), btnDup: $("btnDup"), dupText: $("dupText"), dupCount: $("dupCount"),
  btnCleanDup: $("btnCleanDup"), dup: $("dup"), dupList: $("dupList"), dupEmpty: $("dupEmpty"),
  dupGroups: $("dupGroups"), dupFiles: $("dupFiles"), dupBytes: $("dupBytes"),
  btnDupToggle: $("btnDupToggle"), btnDupUndo: $("btnDupUndo"), btnDupClose: $("btnDupClose"),
  btnDupClean: $("btnDupClean"), fdup: $("fdup"),
  // V2 骨架新增的挂载点
  screenReview: $("screenReview"), floatcard: $("floatcard"),
  fcTitle: $("fcTitle"), fcQuote: $("fcQuote"), fcMeta: $("fcMeta"), fcBarFill: $("fcBarFill"),
  sideTrash: $("sideTrash"), sideHint: $("sideHint"),
  trashTools: $("trashTools"), trashHint: $("trashHint"), btnGoSummary: $("btnGoSummary"),
  gridwrap: $("gridwrap"), layoutTools: $("layoutTools"),
  wsName: $("wsName"), wsSwitch: $("wsSwitch"), crumb: $("crumb"),
};

const S = {
  sid: null,
  items: [],
  states: [],
  trash: [],
  view: "all",
  order: [],
  pos: 0,
  finished: false,
  transitioning: false,
  queued: null,
  muted: true,
  loading: false,
  panel: null,
  // 查重
  dedup: null,
  dedupGen: 0,
  dedupBusy: false,
  dupPathSet: new Set(),
  dupSel: new Set(),
  dupClean: 0,
  // 图片查看
  zoom: 1,
  panX: 0,
  panY: 0,
  rot: 0,
  // 平铺审阅：layout 是当前形态，fromGrid 记「是从平铺点进来的」，Esc 才回得去
  layout: "single",
  fromGrid: false,
  // 缩略图路径缓存：切视图回来不重新解码，键用显示路径（暂存态会变）
  thumbs: new Map(),
};

const V = {
  token: null,
  strategy: null,
  src: null,
  dur: 0,
  win: { s: 0, e: 0 },
  step: 0,
  encodePct: null,
  fullReady: false,
  segBusy: false,
  chaining: false,
  segReq: null,
  // 拖动 / 长按加速时只改这个值，播放位置等松手后才真正跳
  showT: null,
};

let renderToken = 0;
let toastTimer = null;
let flashTimer = null;

// ---------------------------------------------------------------- 工具

function showToast(msg, ms = 2000) {
  els.toast.textContent = msg;
  els.toast.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (els.toast.hidden = true), ms);
}

function hideToast() {
  clearTimeout(toastTimer);
  els.toast.hidden = true;
}

/** 失败提示：界面只说动作与下一步，原始错误写进 ui.log 备查。 */
function showErr(action, e) {
  const raw = e && e.message ? e.message : String(e);
  TLOG(`[error] ${action}: ${raw}`);
  showToast(`${action}失败，可重试`, 6000);
}

function fmtSize(n) {
  if (n < 1024) return n + " B";
  if (n < 1024 * 1024) return (n / 1024).toFixed(0) + " KB";
  if (n < 1024 * 1024 * 1024) return (n / 1024 / 1024).toFixed(1) + " MB";
  return (n / 1024 / 1024 / 1024).toFixed(2) + " GB";
}

/** 时长：不足一小时用 mm:ss，超过一小时补出小时位，避免出现 125:30 这种读法。 */
function fmtTime(s) {
  if (!isFinite(s) || s < 0) s = 0;
  const t = Math.floor(s);
  const h = Math.floor(t / 3600);
  const m = Math.floor((t % 3600) / 60);
  const sec = t % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(sec).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

const NEEDS_DECODE = new Set([
  "heic", "heif", "jxl", "tif", "tiff", "psd", "exr", "hdr",
  "cr2", "cr3", "nef", "arw", "raf", "rw2", "orf", "dng", "pef", "srw", "raw",
  "mos", "mrw", "kdc", "3fr", "erf", "mef",
]);

const LABELS = { keep: "保留", trash: "待删除", skip: "跳过", pending: "未处理" };

/** 用平铺网格审阅的视图。这两个集合的决策已经落定，用户回来是「整体扫一遍」，
    需要同时看见很多张；跳过与全部是逐张判断，单张大图才是对的形态。 */
const GRID_VIEWS = new Set(["trash", "keep"]);
/** 一屏二十来张，同时只解四张，多了会和主线程抢 WIC。 */
const THUMB_CONC = 4;

// 排查用：把播放状态写进 %LOCALAPPDATA%\Flipix\ui.log
function TLOG(m) {
  try {
    invoke("trace_log", { msg: String(m) });
  } catch (_) {}
}

// ---------------------------------------------------------------- 队列

function idx() {
  return S.order[S.pos];
}

function current() {
  const i = idx();
  return i == null ? null : S.items[i];
}

/** 已删除的文件在原位置已经没有了，要用暂存路径去显示。 */
function displayPath(i) {
  return S.trash[i] || S.items[i].path;
}

function matchView(i, view) {
  const st = S.states[i];
  if (view === "all") return true;
  if (view === "todo") return st === "pending" || st === "skip";
  return st === view;
}

function buildOrder(view) {
  S.view = view;
  S.order = [];
  for (let i = 0; i < S.items.length; i++) {
    if (matchView(i, view)) S.order.push(i);
  }
  S.pos = 0;
  document.querySelectorAll("[data-view]").forEach((c) => {
    c.classList.toggle("on", c.dataset.view === view);
  });
  updateStat();
}

async function setView(view) {
  if (!S.items.length) return;
  // 待删除视图里文件已经被移走，需要从后端拿暂存路径
  if (view === "trash" || view === "all") await syncSnapshot();
  // 每次进视图都回到该视图的默认形态：平铺切走再回来，不会停在上次的大图状态
  S.layout = GRID_VIEWS.has(view) ? "grid" : "single";
  S.fromGrid = false;
  buildOrder(view);
  if (!S.order.length) {
    showToast(view === "trash" ? "暂存区为空" : "该视图无内容", 2000);
    buildOrder("all");
    S.layout = "single";
  }
  S.finished = false;
  els.summary.hidden = true;
  hideWait();
  render();
  fadeIn(true);
}

async function syncSnapshot() {
  try {
    const snap = await invoke("session_snapshot");
    if (!Array.isArray(snap)) return;
    const byPath = new Map();
    for (const s of snap) byPath.set(s.path, s);
    for (let i = 0; i < S.items.length; i++) {
      const s = byPath.get(S.items[i].path);
      if (!s) continue;
      S.states[i] = s.state;
      S.trash[i] = s.trash || null;
    }
  } catch (_) {}
}

// ---------------------------------------------------------------- 载入

async function load(paths) {
  if (S.loading) return;
  S.loading = true;
  closePanel();
  showToast("扫描中…", 60000);
  try {
    const info = await invoke("start_session", { paths, recursive: true });
    S.sid = info.sessionId;
    S.items = info.items || [];
    S.states = S.items.map(() => "pending");
    S.trash = S.items.map(() => null);
    S.finished = false;
    S.queued = null;
    S.view = "all";
    S.panel = null;
    // 新一轮：形态回单张，缩略图缓存全部作废（路径来自上一个文件夹）
    S.layout = "single";
    S.fromGrid = false;
    S.thumbs.clear();
    els.summary.hidden = true;

    if (!S.items.length) {
      hideToast();
      showToast("未找到图片或视频", 3000);
      return;
    }
    hideToast();
    setRootLabel(paths);
    els.empty.hidden = true;
    els.bar.hidden = false;
    els.topbar.hidden = false;
    buildOrder("all");
    render();
    fadeIn(true);
    startDedup();
  } catch (e) {
    hideToast();
    const msg = String(e);
    if (msg.includes("暂存区")) {
      // 上一轮还没结束：直接把汇总面板拉起来，让用户先处理掉
      showSummary();
      showToast("请先结束当前会话", 4000);
    } else {
      showErr("打开", e);
    }
  } finally {
    S.loading = false;
  }
}

// ---------------------------------------------------------------- 渲染

function render() {
  if (S.layout === "grid") {
    // 网格不挂媒体，但上一条视频可能还在播，得先收干净
    cancelCurrentJob();
    releaseMedia();
    hideWait();
    S.encodePct = null;
    V.src = null;
    renderGrid();
    return;
  }
  const i = idx();
  const it = i == null ? null : S.items[i];
  if (!it) return;
  const token = ++renderToken;

  cancelCurrentJob();
  hideWait();
  S.encodePct = null;
  V.segReq = null;
  V.fullReady = false;
  V.chaining = false;
  els.video.pause();
  els.video.hidden = true;
  els.video.removeAttribute("src");
  els.video.load();
  V.src = null;
  els.photo.hidden = true;
  els.photo.removeAttribute("src");
  delete els.photo.dataset.retried;
  els.fpos.textContent = "";
  V.showT = null;
  els.vbar.hidden = true;
  els.vbar.classList.remove("fast", "drag");
  paintBar(0, 0);
  markReady(0, 0);

  S.zoom = 1;
  S.panX = 0;
  S.panY = 0;
  S.rot = 0;
  els.photo.classList.remove("zoomed");

  if (it.kind === "video") {
    els.video.hidden = false;
    els.video.muted = S.muted;
    mountVideo(it, i, token);
  } else {
    els.photo.hidden = false;
    const src = displayPath(i);
    if (NEEDS_DECODE.has(it.ext)) {
      invoke("make_preview", { path: src, maxEdge: 2048 })
        .then((p) => {
          if (token === renderToken) els.photo.src = convertFileSrc(p);
        })
        .catch((e) => {
          TLOG(`[error] 解码 ${it.ext}: ${e}`);
          if (token === renderToken) showToast(`${it.ext.toUpperCase()} 无法解码，可换用系统看图工具`, 6000);
        });
    } else {
      els.photo.src = convertFileSrc(src);
    }
  }

  els.fname.textContent = it.name;
  els.ftag.textContent = it.ext.toUpperCase();
  els.fmeta.textContent = fmtSize(it.size);
  els.findex.textContent = `${S.pos + 1} / ${S.order.length}`;
  els.progressFill.style.width = ((S.pos + 1) / S.order.length) * 100 + "%";

  if (it.kind === "video") {
    els.lblLeft.textContent = "快退 5 秒";
    els.lblRight.textContent = "快进 5 秒";
  } else {
    els.lblLeft.textContent = "上一张";
    els.lblRight.textContent = "下一张";
  }

  updateBadge();
  applyView();
  prefetch(S.pos + 1);
  syncChrome();
}

function prefetch(p) {
  const i = S.order[p];
  if (i == null) return;
  const it = S.items[i];
  if (it.kind !== "image" || NEEDS_DECODE.has(it.ext)) return;
  const im = new Image();
  im.src = convertFileSrc(displayPath(i));
}

/** 缩放 / 平移 / 旋转只作用于当前显示，不改文件。 */
function applyView() {
  const img = els.photo;
  if (img.hidden) {
    img.style.transform = "";
    img.style.maxWidth = "";
    img.style.maxHeight = "";
    return;
  }
  // 转 90° 时把可用宽高对调，否则画面会被裁掉。
  // 可用区要先减掉 .media 的留白（上给类型标签、下给信息条），否则旋转后仍会压边。
  if (S.rot % 180 !== 0) {
    const cs = getComputedStyle(els.card);
    const px = parseFloat(cs.paddingLeft) + parseFloat(cs.paddingRight);
    const py = parseFloat(cs.paddingTop) + parseFloat(cs.paddingBottom);
    const availW = Math.max(0, els.card.clientWidth - px);
    const availH = Math.max(0, els.card.clientHeight - py);
    img.style.maxWidth = availH + "px";
    img.style.maxHeight = availW + "px";
  } else {
    img.style.maxWidth = "";
    img.style.maxHeight = "";
  }
  const parts = [];
  if (S.panX || S.panY) parts.push(`translate(${S.panX}px, ${S.panY}px)`);
  if (S.zoom !== 1) parts.push(`scale(${S.zoom})`);
  if (S.rot) parts.push(`rotate(${S.rot}deg)`);
  img.style.transform = parts.join(" ");
  img.classList.toggle("zoomed", S.zoom > 1);
}

// ---------------------------------------------------------------- 视频

function showWait(text, pct) {
  els.vwait.hidden = false;
  els.vwaitText.textContent = text;
  const p = Math.max(0, Math.min(100, pct));
  els.vwaitBar.style.width = p + "%";
  els.vwaitPct.textContent = Math.round(p) + "%";
}

function hideWait() {
  els.vwait.hidden = true;
}

function cancelCurrentJob() {
  if (V.token) {
    invoke("cancel_video", { token: V.token }).catch(() => {});
    V.token = null;
  }
}

/** 当前播放位置的"绝对时间"（相对整个视频，不是分段文件内部时间）。 */
function absTime() {
  const v = els.video;
  if (!v || v.hidden) return 0;
  return V.win.s + (isFinite(v.currentTime) ? v.currentTime : 0);
}

function totalDur() {
  if (V.dur > 0) return V.dur;
  const d = els.video.duration;
  return isFinite(d) && d > 0 ? V.win.s + d : 0;
}

function attachVideo(src, segStart, segEnd, seekTo) {
  const off = Math.max(0, (seekTo == null ? segStart : seekTo) - segStart);
  V.src = convertFileSrc(src);
  V.win = { s: segStart, e: segEnd };
  V.chaining = false;
  els.video.hidden = false;
  els.video.muted = S.muted;
  els.video.src = V.src;
  els.video.onloadedmetadata = () => {
    if (off > 0) {
      try {
        els.video.currentTime = off;
      } catch (_) {}
    }
    // 元数据到手后才知道总时长，进度条此时才能算比例
    updatePos();
    markReady(V.win.s, V.win.e);
  };
  els.video.play().catch(() => {});
  markReady(segStart, segEnd);
  vlog("attach seg=" + segStart.toFixed(1) + "-" + segEnd.toFixed(1) + " seek=" + off.toFixed(1));
}

function vlog(tag) {
  const v = els.video;
  const dur = isFinite(v.duration) ? v.duration.toFixed(1) : "-";
  TLOG(
    `${tag} t=${v.currentTime.toFixed(2)} dur=${dur} paused=${v.paused} ready=${v.readyState} win=${V.win.s.toFixed(
      1
    )}-${V.win.e.toFixed(1)}`
  );
}

["loadedmetadata", "loadeddata", "playing", "pause", "waiting", "stalled", "ended", "seeking", "seeked", "error"].forEach(
  (ev) => els.video.addEventListener(ev, () => vlog("ev:" + ev))
);

setInterval(() => {
  if (!els.video.hidden) vlog("tick");
}, 5000);

async function mountVideo(it, i, token) {
  V.step = 0;
  V.dur = 0;
  showWait("正在准备…", 0);
  try {
    const r = await invoke("prepare_video", { path: displayPath(i), mode: "auto" });
    if (token !== renderToken) {
      if (r.token) invoke("cancel_video", { token: r.token }).catch(() => {});
      return;
    }
    V.token = r.token || null;
    V.strategy = r.strategy;
    V.dur = r.info?.duration || 0;
    if (V.dur > 0) els.fmeta.textContent = `${fmtSize(it.size)} · ${fmtTime(V.dur)}`;

    if (r.src) {
      hideWait();
      attachVideo(r.src, r.segStart || 0, (r.segStart || 0) + (r.segLen || V.dur), 0);
    } else {
      showWait(r.strategy === "remux" ? "正在转换容器…" : "正在转码…", 0);
    }
  } catch (e) {
    hideWait();
    showErr("读取视频", e);
  }
}

// 直放失败 → 换容器 → 还不行就真转码
els.video.addEventListener("error", async () => {
  if (!els.video.src || els.video.src !== V.src) return;
  // 换 src 时会先触发一次中断错误，此时 video.error 还没有真正的错误码
  if (!els.video.error) return;
  const it = current();
  if (!it || it.kind !== "video" || S.finished) return;
  if (V.strategy !== "direct") return; // 转码产物出错另有提示，不在这里反复重来

  if (V.step < 2) {
    V.step++;
    const mode = V.step === 1 ? "no_direct" : "transcode";
    showWait(V.step === 1 ? "格式不支持，正在转换…" : "正在转码…", 0);
    try {
      const r = await invoke("prepare_video", { path: displayPath(idx()), mode });
      V.token = r.token || null;
      V.strategy = r.strategy;
      if (r.src) {
        hideWait();
        attachVideo(r.src, r.segStart || 0, (r.segStart || 0) + (r.segLen || V.dur), 0);
      }
    } catch (e) {
      hideWait();
      showErr("转换", e);
    }
    return;
  }
  hideWait();
  showToast("无法解码，按 O 用系统播放器打开", 6000);
});

// 直放失败 → 让后端走系统解码兜一次（后缀写着 .png、内容其实是 HEIC 的图就靠这条）
els.photo.addEventListener("error", () => {
  if (!els.photo.getAttribute("src")) return; // 切图时清空 src 也会触发，忽略
  const i = idx();
  if (i == null || S.finished) return;
  const it = S.items[i];
  if (!it || it.kind !== "image") return;
  if (NEEDS_DECODE.has(it.ext)) return; // 已经在走解码通道了，出错会另有提示
  const src = displayPath(i);
  if (!src || els.photo.dataset.retried === src) return; // 试过了，别再循环
  els.photo.dataset.retried = src;
  const token = renderToken;
  invoke("make_preview", { path: src, maxEdge: 2048 })
    .then((p) => {
      if (token === renderToken) els.photo.src = convertFileSrc(p);
    })
    .catch((e) => {
      TLOG(`[error] 显示 ${it.name}: ${e}`);
      if (token === renderToken) showToast("该文件无法显示，可换用系统看图工具", 6000);
    });
});

/** 跳到绝对时间 t。超出当前分段覆盖范围时抢转一小段。返回目标位置。 */
function seekAbs(t) {
  const v = els.video;
  if (v.hidden) return t;
  const total = totalDur();
  if (!(total > 0)) return t;
  t = Math.max(0, Math.min(total - 0.2, t));

  // 正在抢转码：目标先记着不回退，等新分段接上再跳（tick 里同时冻结累加）
  if (V.segBusy) return t;

  if (t >= V.win.s - 0.05 && t <= V.win.e - 0.3) {
    v.currentTime = t - V.win.s;
    updatePos();
    return t;
  }
  requestSegment(t);
  return t;
}

async function requestSegment(t) {
  if (V.segBusy) return;
  const token = renderToken;
  const i = idx();
  if (i == null) return;
  const it = S.items[i];
  if (!it || it.kind !== "video") return;

  V.segBusy = true;
  V.segReq = { start: Math.max(0, t - 2), len: 60, t };
  showWait("正在转码…", 0);
  try {
    const r = await invoke("prepare_video", {
      path: displayPath(i),
      mode: "segment",
      start: V.segReq.start,
      len: V.segReq.len,
    });
    if (token !== renderToken) {
      if (r.token) invoke("cancel_video", { token: r.token }).catch(() => {});
      return;
    }
    V.token = r.token || V.token;
    if (r.src) {
      hideWait();
      attachVideo(r.src, r.segStart, r.segStart + r.segLen, t);
      V.segReq = null;
    }
  } catch (e) {
    V.chaining = false;
    hideWait();
    showErr("分段转码", e);
  } finally {
    V.segBusy = false;
  }
}

/** 分段播到尾巴时，自动接下一段（整片还没转好之前用）。 */
function maybeChain() {
  if (V.dur <= 0 || V.chaining || V.segBusy || V.fullReady) return;
  if (V.win.e >= V.dur - 1.5) return;
  if (absTime() < V.win.e - 1.2) return;
  V.chaining = true;
  requestSegment(V.win.e + 0.2);
}

// 转码进度
if (T.event?.listen) {
  T.event.listen("video-state", (ev) => {
    const p = ev.payload || {};
    if (!p.token || p.token !== V.token) return;

    if (p.stage === "error") {
      hideWait();
      S.encodePct = null;
      V.chaining = false;
      showErr("视频处理", p.src || "未知错误");
      return;
    }

    if (p.src) {
      hideWait();
      const start = typeof p.segStart === "number" ? p.segStart : 0;
      const len = typeof p.segLen === "number" ? p.segLen : V.dur;

      if (p.stage === "seg") {
        const t = V.segReq ? V.segReq.t : start;
        V.segReq = null;
        attachVideo(p.src, start, start + len, t);
        S.encodePct = null;
      } else if (p.stage === "full") {
        V.fullReady = true;
        S.encodePct = null;
        V.dur = len > 0 ? len : V.dur;
        attachVideo(p.src, 0, V.dur, absTime());
      } else {
        attachVideo(p.src, start, start + len, start);
      }
      updatePos();
      return;
    }

    if (p.stage === "full") {
      // 已经在放预览了，把进度塞到底部时间后面，不再压住画面
      S.encodePct = p.percent || 0;
      updatePos();
    } else {
      showWait("正在转码…", p.percent || 0);
    }
  }).catch(() => {});
}

// 查重进度（后台任务在 Rust 线程里跑，这里只负责把百分比顶到顶栏）
if (T.event?.listen) {
  T.event.listen("dedup-progress", (ev) => {
    const p = ev.payload || {};
    if (!S.dedupBusy || p.phase !== "fingerprint" || !p.total) return;
    const pct = Math.round((p.done / p.total) * 100);
    setDupChip("busy", 0, pct);
    if (!els.floatcard.hidden) {
      els.fcMeta.innerHTML = `<svg class="ico sm"><use href="#i-clock"/></svg> 已完成 ${pct}%`;
      els.fcBarFill.style.width = pct + "%";
    }
  }).catch(() => {});
}

// ---------------------------------------------------------------- 动画

const EXIT = { up: [0, -40], down: [0, 40], left: [-60, 0], right: [60, 0] };

function playExit(dir) {
  const [x, y] = EXIT[dir] || [0, 0];
  return new Promise((res) => {
    els.card.style.transition = "transform 150ms ease, opacity 150ms ease";
    els.card.style.transform = `translate(${x}px, ${y}px)`;
    els.card.style.opacity = "0";
    setTimeout(res, 150);
  });
}

function fadeIn(instant) {
  els.card.style.transition = "none";
  els.card.style.transform = "none";
  if (instant) {
    els.card.style.opacity = "1";
    return;
  }
  els.card.style.opacity = "0";
  requestAnimationFrame(() => {
    els.card.style.transition = "opacity 120ms ease";
    els.card.style.opacity = "1";
  });
}

function flash(action) {
  const icon = action === "keep" ? "i-check" : action === "trash" ? "i-trash" : "i-skip";
  els.flash.className = action;
  els.flash.innerHTML = `<div class="glyph"><svg><use href="#${icon}"/></svg></div>`;
  els.flash.hidden = false;
  clearTimeout(flashTimer);
  flashTimer = setTimeout(() => (els.flash.hidden = true), 200);
}

/** 释放媒体文件句柄——不释放的话 Windows 会拒绝 move（共享冲突）。 */
function releaseMedia() {
  try {
    els.video.pause();
  } catch (_) {}
  els.video.removeAttribute("src");
  els.video.load();
  els.photo.removeAttribute("src");
}

// ---------------------------------------------------------------- 平铺审阅

// 缩略图解码队列。一屏二十多张同时压 WIC 会让界面掉帧，限制并发到 THUMB_CONC。
const thumbQ = [];
let thumbRunning = 0;
let gridGen = 0;
let thumbIO = null;

function pumpThumbs() {
  while (thumbRunning < THUMB_CONC && thumbQ.length) {
    const job = thumbQ.shift();
    thumbRunning++;
    Promise.resolve()
      .then(job)
      .catch(() => {})
      .then(() => {
        thumbRunning--;
        pumpThumbs();
      });
  }
}

/** 分组标题：用完整目录，截断由 CSS 负责；只有文件名说明在根目录里。 */
function dirOf(p) {
  const parts = String(p).split(/[\\/]/).filter(Boolean);
  parts.pop();
  return parts.length ? parts.join("\\") : "根目录";
}

/** 缩略图地址。图片与视频各走一条路，结果缓存起来，切视图回来不重新解。 */
async function thumbSrc(it, i) {
  const p = displayPath(i);
  const hit = S.thumbs.get(p);
  if (hit !== undefined) return hit;
  try {
    let src;
    if (it.kind === "video") {
      src = convertFileSrc(await invoke("video_thumb", { path: p }));
    } else if (NEEDS_DECODE.has(it.ext)) {
      src = convertFileSrc(await invoke("make_preview", { path: p, maxEdge: 320 }));
    } else {
      src = convertFileSrc(p);
    }
    S.thumbs.set(p, src);
    return src;
  } catch (_) {
    // 记下失败，否则每滚过一次就重试一次：没装 ffmpeg 时视频会反复抽帧失败
    S.thumbs.set(p, "");
    return "";
  }
}

function renderGrid() {
  const gen = ++gridGen;
  if (thumbIO) thumbIO.disconnect();
  // 上一次渲染排队的任务已经失效，清掉免得白占并发额度
  thumbQ.length = 0;
  const host = els.gridwrap;
  host.textContent = "";
  if (!S.order.length) {
    syncChrome();
    return;
  }

  // 按所在文件夹分组。后端按目录遍历，S.order 天然是聚在一起的，这里只切段不排序。
  const groups = [];
  let cur = null;
  for (const i of S.order) {
    const dir = dirOf(S.items[i].path);
    if (!cur || cur.dir !== dir) {
      cur = { dir, items: [] };
      groups.push(cur);
    }
    cur.items.push(i);
  }

  const frag = document.createDocumentFragment();
  for (const g of groups) {
    const head = document.createElement("div");
    head.className = "ghead";
    head.title = g.dir;
    head.innerHTML = `<span class="nm">${escapeHtml(g.dir)}</span><span class="n">${g.items.length} 个</span>`;
    frag.appendChild(head);

    const grid = document.createElement("div");
    grid.className = "grid";
    for (const i of g.items) {
      const it = S.items[i];
      const tags = [];
      if (it.kind === "video") tags.push(`<span class="tag">视频</span>`);
      if (S.dupPathSet.has(it.path)) tags.push(`<span class="tag dup">重复</span>`);
      const cell = document.createElement("div");
      cell.className = "cell";
      cell.dataset.i = String(i);
      cell.title = it.path;
      cell.innerHTML =
        `<div class="ph"><img alt="" data-i="${i}" />${tags.join("")}</div>` +
        `<div class="meta"><span class="nm">${escapeHtml(it.name)}</span>` +
        `<span class="sz">${fmtSize(it.size)}</span></div>` +
        `<div class="act"><button type="button" data-restore="${i}">` +
        `<svg class="ico sm"><use href="#i-restore"/></svg>还原</button></div>`;
      grid.appendChild(cell);
    }
    frag.appendChild(grid);
  }
  host.appendChild(frag);

  // 只给进入视野的卡片发请求，几百张一次性解会直接卡住
  thumbIO = new IntersectionObserver(
    (entries) => {
      for (const en of entries) {
        if (!en.isIntersecting) continue;
        const img = en.target;
        thumbIO.unobserve(img);
        const i = Number(img.dataset.i);
        const it = S.items[i];
        if (!it) continue;
        thumbQ.push(() =>
          thumbSrc(it, i).then((src) => {
            // 期间换过视图就别回填了，代不对会写到已成废物的节点上
            if (!src || gen !== gridGen) return;
            img.src = src;
            img.classList.add("on");
          })
        );
        pumpThumbs();
      }
    },
    { root: host, rootMargin: "300px 0px" }
  );
  host.querySelectorAll(".cell .ph img").forEach((img) => thumbIO.observe(img));

  syncChrome();
}

/** 还原或改判之后重建：当前视图可能已经空了，那就退回全部视图。 */
function afterGridChange() {
  const view = S.view;
  buildOrder(view);
  if (!S.order.length) {
    S.layout = "single";
    S.fromGrid = false;
    buildOrder("all");
    render();
    showToast(view === "trash" ? "待删除已清空" : "该视图已无内容", 2000);
    return;
  }
  render();
}

/** 网格里唯一的动作：捞回原处。删除入口刻意不给，删除统一走汇总页。 */
async function restoreOne(i) {
  const it = S.items[i];
  if (!it) return;
  const cell = els.gridwrap.querySelector(`.cell[data-i="${i}"]`);
  if (cell) cell.classList.add("gone");
  try {
    await invoke("decide", { path: it.path, action: "keep" });
    S.states[i] = "keep";
    S.trash[i] = null;
    updateStat();
    showToast("已还原到原处", 1600);
    afterGridChange();
  } catch (e) {
    if (cell) cell.classList.remove("gone");
    showErr("还原", e);
  }
}

function openFromGrid(i) {
  const p = S.order.indexOf(i);
  if (p < 0) return;
  S.pos = p;
  S.layout = "single";
  S.fromGrid = true;
  render();
  fadeIn(true);
}

// ---------------------------------------------------------------- 决策

function counts() {
  const c = { keep: 0, trash: 0, skip: 0, pending: 0 };
  for (const s of S.states) c[s] = (c[s] || 0) + 1;
  return c;
}

function updateStat() {
  const c = counts();
  const done = c.keep + c.trash + c.skip;
  els.stat.textContent = `保留 ${c.keep} · 待删除 ${c.trash} · 跳过 ${c.skip} · 进度 ${done}/${S.states.length}`;
  els.topCount.textContent = `${S.states.length - done} 个待整理`;
  syncChrome();
}

function updateBadge() {
  const i = idx();
  const st = i == null ? null : S.states[i];
  els.fdup.hidden = !(i != null && S.dupPathSet.has(S.items[i].path));
  if (!st || st === "pending") {
    els.badge.hidden = true;
    return;
  }
  const icon = st === "keep" ? "i-check" : st === "trash" ? "i-trash" : "i-skip";
  els.badge.className = "t " + st;
  els.badge.innerHTML = `<svg class="ico" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><use href="#${icon}"/></svg><span>${LABELS[st]}</span>`;
  els.badge.hidden = false;
}

const DIR = { keep: "up", trash: "down", skip: "right" };

async function commit(action) {
  if (S.finished || !S.items.length) return;
  // 用户又开始手动整理了，批量清理的一次性撤销入口就此作废
  S.dupClean = 0;
  els.btnDupUndo.hidden = true;
  if (S.transitioning) {
    S.queued = action;
    return;
  }
  const i = idx();
  if (i == null) return;
  S.transitioning = true;

  const it = S.items[i];
  const prev = S.states[i];
  // 导航（跳过）对已有决策不覆盖；↑/↓ 永远覆盖
  const record = action === "skip" ? prev === "pending" : true;

  els.banner.hidden = true;
  flash(action);
  await playExit(DIR[action] || "right");
  releaseMedia();

  if (record) {
    S.states[i] = action;
    if (action !== "trash") S.trash[i] = null;
    updateStat();
    invoke("decide", { path: it.path, action })
      .then((r) => {
        if (r && r.trash) S.trash[i] = r.trash;
      })
      .catch((e) => {
        S.states[i] = prev;
        updateStat();
        showErr("操作", e);
        // 回到出错的那一项，避免操作和界面不一致
        const p = S.order.indexOf(i);
        if (p >= 0) {
          S.pos = p;
          render();
          fadeIn(true);
        }
      });
  }

  // 在筛选视图里，改判后不再属于本视图的就从队列里拿掉
  if (S.view !== "all" && !matchView(i, S.view)) {
    S.order.splice(S.pos, 1);
  } else {
    S.pos++;
  }

  if (S.pos >= S.order.length) {
    S.transitioning = false;
    showSummary();
    return;
  }
  render();
  fadeIn();
  S.transitioning = false;
  drainQueue();
}

async function back() {
  if (S.transitioning || S.finished || S.pos === 0) return;
  S.transitioning = true;
  await playExit("left");
  S.pos--;
  render();
  fadeIn();
  S.transitioning = false;
}

function drainQueue() {
  if (S.queued && !S.transitioning && !S.finished) {
    const q = S.queued;
    S.queued = null;
    commit(q);
  }
}

// ---------------------------------------------------------------- 撤销

async function undo() {
  if (S.finished || !S.sid) return;
  S.dupClean = 0;
  els.btnDupUndo.hidden = true;
  try {
    const r = await invoke("undo_decide");
    if (!r) {
      showToast("没有可撤销的操作", 1500);
      return;
    }
    const i = S.items.findIndex((x) => x.path === r.path);
    // 后端的撤销会真的把文件搬回/搬进暂存区，状态和暂存路径都要重新对齐
    await syncSnapshot();
    showToast(`已撤销，恢复为「${LABELS[r.prev] || r.prev}」`, 1500);

    // 平铺视图是按 order 渲染的，撤销改变了成员，整块重建比找单张更稳
    if (S.layout === "grid") {
      buildOrder(S.view);
      if (!S.order.length) {
        S.layout = "single";
        buildOrder("all");
      }
      render();
      return;
    }

    if (i >= 0) {
      let p = S.order.indexOf(i);
      if (p < 0) {
        buildOrder("all");
        p = S.order.indexOf(i);
      }
      if (p >= 0) {
        S.pos = p;
        render();
        fadeIn(true);
      }
    } else {
      updateBadge();
    }
  } catch (e) {
    showErr("撤销", e);
  }
}

// ---------------------------------------------------------------- 查重

function escapeHtml(s) {
  const map = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };
  return String(s == null ? "" : s).replace(/[&<>"']/g, (c) => map[c]);
}

function setDupChip(state, count, pct) {
  els.btnDup.classList.remove("busy", "found", "none");
  if (state !== "idle") els.btnDup.classList.add(state);
  els.dupText.textContent = state === "busy" ? "查重中" : "重复文件";
  els.dupCount.textContent =
    state === "busy" ? `${pct || 0}%` : state === "found" ? String(count) : "0";
}

function isTrashed(path) {
  const i = S.items.findIndex((x) => x.path === path);
  return i >= 0 && S.states[i] === "trash";
}

function dupCandidates() {
  const out = [];
  for (const g of (S.dedup && S.dedup.groups) || []) {
    for (const m of g.members) {
      if (!m.keep && !isTrashed(m.path)) out.push(m.path);
    }
  }
  return out;
}

/** 载入完成后自动在后台跑一轮，结果回来只认最新的那一次。 */
function startDedup() {
  const gen = ++S.dedupGen;
  S.dedup = null;
  S.dedupBusy = true;
  S.dupPathSet = new Set();
  S.dupSel.clear();
  S.dupClean = 0;
  els.btnDupUndo.hidden = true;
  els.btnCleanDup.hidden = true;
  els.fdup.hidden = true;
  els.dupTools.hidden = false;
  els.dupList.innerHTML = "";
  els.dupEmpty.hidden = true;
  setDupChip("busy", 0, 0);
  els.floatcard.hidden = false;
  els.fcTitle.textContent = "查重分析";
  els.fcQuote.textContent = `正在比对 ${S.items.length} 个文件…`;
  els.fcMeta.innerHTML = '<svg class="ico sm"><use href="#i-clock"/></svg> 准备中';
  els.fcBarFill.style.width = "0%";
  TLOG("dedup-start items=" + S.items.length);

  invoke("analyze_duplicates")
    .then((r) => {
      if (gen !== S.dedupGen) return;
      S.dedupBusy = false;
      S.dedup = r || null;
      TLOG(
        "dedup-done groups=" + (r?.groups?.length || 0) +
          " files=" + (r?.files || 0) +
          " bytes=" + (r?.bytes || 0) +
          " skipped=" + (r?.skipped || 0) +
          " note=" + (r?.note || "")
      );
      applyDedupReport(S.dedup);
    })
    .catch((e) => {
      if (gen !== S.dedupGen) return;
      S.dedupBusy = false;
      TLOG("dedup-error " + e);
      setDupChip("none", 0);
      showErr("查重", e);
    });
}

function applyDedupReport(r) {
  const groups = (r && Array.isArray(r.groups) && r.groups) || [];
  S.dupPathSet = new Set();
  S.dupSel.clear();
  for (const g of groups) {
    for (const m of g.members) S.dupPathSet.add(m.path);
  }
  dupCandidates().forEach((p) => S.dupSel.add(p));

  els.dupGroups.textContent = groups.length;
  els.dupFiles.textContent = (r && r.files) || 0;
  els.dupBytes.textContent = fmtSize((r && r.bytes) || 0);

  if (!groups.length) {
    setDupChip("none", 0);
    els.btnCleanDup.hidden = true;
    els.dupList.innerHTML = "";
    els.dupEmpty.hidden = false;
    if (r && r.note) showToast(r.note, 7000);
  } else {
    setDupChip("found", groups.length);
    els.dupEmpty.hidden = true;
  }
  if (S.panel === "dup") renderDupPanel();
  updateDupCleanButton();
  updateBadge();
  if (groups.length) {
    els.floatcard.hidden = false;
    els.fcTitle.textContent = "查重完成";
    els.fcQuote.textContent = `共 ${groups.length} 组重复，可清理 ${r.files} 个，释放 ${fmtSize(r.bytes)}。`;
    els.fcMeta.innerHTML = `<svg class="ico sm"><use href="#i-clock"/></svg> 已完成 ${S.items.length} 个文件`;
    els.fcBarFill.style.width = "100%";
  } else {
    els.floatcard.hidden = true;
  }
  syncChrome();
}

function updateDupCleanButton() {
  const n = [...S.dupSel].filter((p) => !isTrashed(p)).length;
  const candidates = dupCandidates();
  els.btnDupClean.disabled = n === 0;
  els.btnDupClean.textContent = `清理选中 ${n} 个`;
  els.btnCleanDup.hidden = !(S.dedup && S.dedup.groups.length && n > 0);
  const all = candidates.length > 0 && candidates.every((p) => S.dupSel.has(p));
  els.btnDupToggle.textContent = all ? "取消全选" : "全选";
}

function renderDupPanel() {
  const groups = (S.dedup && S.dedup.groups) || [];
  if (!groups.length) {
    els.dupList.innerHTML = "";
    els.dupEmpty.hidden = false;
    els.btnDupClean.disabled = true;
    return;
  }
  els.dupEmpty.hidden = true;
  els.dupList.innerHTML = groups
    .map((g) => {
      const total = g.members.reduce((s, m) => s + m.size, 0);
      const rows = g.members
        .map((m) => {
          const trashed = isTrashed(m.path);
          const checked = !m.keep && !trashed && S.dupSel.has(m.path);
          const lead = m.keep
            ? '<span class="check on" title="这一份会被保留"><svg class="ico"><use href="#i-check"/></svg></span>'
            : `<label class="check${checked ? " on" : ""}"><input type="checkbox" data-p="${escapeHtml(m.path)}"${checked ? " checked" : ""}${trashed ? " disabled" : ""} /><svg class="ico"><use href="#i-check"/></svg></label>`;
          const icon = m.kind === "video" ? "i-film" : "i-image";
          const tag = m.keep
            ? '<span class="pill keep">保留</span>'
            : trashed
            ? '<span class="pill">已清理</span>'
            : "";
          return `<div class="list-row${checked ? " on" : ""}${trashed ? " cleaned" : ""}">
            ${lead}
            <span class="thumb"><svg class="ico sm"><use href="#${icon}"/></svg></span>
            <span class="nm" title="${escapeHtml(m.path)}">${escapeHtml(m.name)}</span>
            <span class="tag">${tag}</span>
            <span class="sz">${fmtSize(m.size)}</span>
          </div>`;
        })
        .join("");
      const conf = g.confidence === "exact" ? "完全相同" : "画面相似";
      return `<div class="list-group">
        <svg class="ico sm" style="color:var(--accent-hover)"><use href="#i-copy"/></svg>${conf}
        <span class="cnt">第 ${g.id} 组</span>
        <span class="r">${g.members.length} 个文件 · ${fmtSize(total)}</span>
      </div>${rows}`;
    })
    .join("");

  els.dupList.querySelectorAll('input[type="checkbox"]').forEach((box) => {
    box.addEventListener("change", () => {
      if (box.checked) S.dupSel.add(box.dataset.p);
      else S.dupSel.delete(box.dataset.p);
      const row = box.closest(".list-row");
      const check = box.closest(".check");
      if (row) row.classList.toggle("on", box.checked);
      if (check) check.classList.toggle("on", box.checked);
      updateDupCleanButton();
    });
  });
  updateDupCleanButton();
}

function openDupPanel() {
  openPanel("dup");
  if (S.dedupBusy) {
    els.dupEmpty.hidden = true;
    els.dupList.innerHTML = '<p class="pane-note">正在分析…</p>';
    return;
  }
  renderDupPanel();
}

function toggleDupSelect() {
  const candidates = dupCandidates();
  const all = candidates.length > 0 && candidates.every((p) => S.dupSel.has(p));
  if (all) S.dupSel.clear();
  else candidates.forEach((p) => S.dupSel.add(p));
  renderDupPanel();
}

let cleaning = false;

/** 一键清理：走和按 ↓ 完全相同的暂存区流程，随时可还原。 */
async function cleanDuplicates(paths) {
  if (cleaning || !paths.length) return;
  cleaning = true;
  els.btnDupClean.disabled = true;
  els.btnCleanDup.disabled = true;
  showToast(`正在移入暂存区 ${paths.length} 个文件…`, 60000);
  try {
    const r = await invoke("trash_duplicates", { paths });
    S.dupClean = r.moved;
    await syncSnapshot();
    paths.forEach((p) => S.dupSel.delete(p));
    hideToast();
    showToast(`已移入暂存区 ${r.moved} 个，可撤销`, 6000);
    els.btnDupUndo.hidden = r.moved === 0;
    if (S.panel === "dup") renderDupPanel();
    if (S.view !== "all") buildOrder(S.view);
    render();
    updateStat();
    updateBadge();
  } catch (e) {
    hideToast();
    showErr("清理", e);
  } finally {
    cleaning = false;
    els.btnDupClean.disabled = false;
    els.btnCleanDup.disabled = false;
    updateDupCleanButton();
  }
}

async function undoClean() {
  if (!S.dupClean) return;
  els.btnDupUndo.disabled = true;
  showToast("正在撤销…", 60000);
  try {
    const r = await invoke("undo_many", { count: S.dupClean });
    S.dupClean = 0;
    await syncSnapshot();
    dupCandidates().forEach((p) => S.dupSel.add(p));
    hideToast();
    showToast(`已还原 ${r.undone} 个文件`, 4000);
    els.btnDupUndo.hidden = true;
    if (S.panel === "dup") renderDupPanel();
    if (S.view !== "all") buildOrder(S.view);
    render();
    updateStat();
    updateBadge();
  } catch (e) {
    hideToast();
    showErr("撤销", e);
  } finally {
    els.btnDupUndo.disabled = false;
    updateDupCleanButton();
  }
}

// ---------------------------------------------------------------- 汇总

function showSummary() {
  const c = counts();
  els.sKeep.textContent = c.keep;
  els.sTrash.textContent = c.trash;
  els.sSkip.textContent = c.skip;
  els.sPending.textContent = c.pending;
  els.summary.hidden = false;
  S.finished = true;
  els.progressFill.style.width = "100%";
}

// 彻底删除要二次确认：同一个按钮点两次，4 秒内不再点就自动撤销。
// 两句文案必须同为 4 个字——汇总页五个按钮横排的总宽余量只有 28px，
// 多一个字整行就会换行，「送回收站可找回」那行说明会被顶到下一行去。
const SUM_NOTE = "送回收站可找回，彻底删除不可恢复。";
const SUM_NOTE_ARMED = "再次点击确认删除，4 秒后自动取消。";
let purgeArmed = 0;

function disarmPurge() {
  purgeArmed = 0;
  els.btnPurge.textContent = "彻底删除";
  els.btnPurge.style.color = "";
  els.sumNote.textContent = SUM_NOTE;
}

els.btnPurge.addEventListener("click", () => {
  if (Date.now() - purgeArmed < 4000) {
    disarmPurge();
    finish("purge");
    return;
  }
  purgeArmed = Date.now();
  els.btnPurge.textContent = "确认删除";
  els.btnPurge.style.color = "var(--danger)";
  els.sumNote.textContent = SUM_NOTE_ARMED;
  setTimeout(() => {
    if (Date.now() - purgeArmed >= 4000) disarmPurge();
  }, 4200);
});

function resetToEmpty(message) {
  S.items = [];
  S.states = [];
  S.trash = [];
  S.order = [];
  S.pos = 0;
  S.sid = null;
  S.finished = false;
  closePanel();
  // 让还在后台跑的查重任务结果作废，并收起所有查重痕迹
  S.dedupGen++;
  S.dedup = null;
  S.dedupBusy = false;
  S.dupPathSet = new Set();
  S.dupSel.clear();
  S.dupClean = 0;
  els.dupTools.hidden = true;
  els.btnCleanDup.hidden = true;
  els.btnDupUndo.hidden = true;
  els.fdup.hidden = true;
  els.dupList.innerHTML = "";
  els.dupEmpty.hidden = true;
  els.summary.hidden = true;
  els.bar.hidden = false;
  els.topbar.hidden = false;
  els.empty.hidden = false;
  els.card.style.opacity = "0";
  els.progressFill.style.width = "0";
  els.toast.hidden = true;
  [els.btnRecycle, els.btnRestore, els.btnPurge, els.btnContinue, els.btnReviewSkip].forEach(
    (b) => (b.disabled = false)
  );
  disarmPurge();
  setRootLabel(null);
  syncChrome();
  refreshLastDir();
  if (message) showToast(message, 5000);
}

async function finish(mode) {
  if (!S.sid) return;
  const btns = [els.btnRecycle, els.btnRestore, els.btnPurge, els.btnContinue, els.btnReviewSkip];
  btns.forEach((b) => (b.disabled = true));
  const busyText =
    mode === "restore" ? "正在还原…" : mode === "purge" ? "正在彻底删除…" : "正在送入回收站…";
  showToast(busyText, 60000);

  try {
    await invoke("finish_session", { mode });
    const c = counts();
    const msg =
      mode === "restore"
        ? `已还原 ${c.trash} 个文件`
        : mode === "purge"
        ? `已彻底删除 ${c.trash} 个文件`
        : `已送回收站 ${c.trash} 个文件`;
    resetToEmpty(msg);
  } catch (e) {
    showErr("处理", e);
    btns.forEach((b) => (b.disabled = false));
  }
}

els.btnRecycle.addEventListener("click", () => finish("recycle"));
els.btnRestore.addEventListener("click", () => finish("restore"));

els.btnContinue.addEventListener("click", () => {
  const c = counts();
  if (!c.pending && !c.skip) {
    showToast("没有待处理项", 2000);
    return;
  }
  buildOrder("todo");
  if (!S.order.length) {
    showToast("没有待处理项", 2000);
    return;
  }
  // 待处理视图是逐张判断，一定回单张大图；否则从平铺按 Esc 到汇总再点这里会继续平铺
  S.layout = "single";
  S.fromGrid = false;
  els.summary.hidden = true;
  S.finished = false;
  render();
  fadeIn(true);
});

els.btnReviewSkip.addEventListener("click", () => {
  els.summary.hidden = true;
  S.finished = false;
  setView("skip");
});

// ---------------------------------------------------------------- 键盘

function panelOpen() {
  return S.panel !== null;
}

function closePanel() {
  if (!S.panel) return;
  els[S.panel].hidden = true;
  S.panel = null;
}

function openPanel(name) {
  closePanel();
  S.panel = name;
  els[name].hidden = false;
}

window.addEventListener("keydown", (e) => {
  if (e.target === els.pathInput || e.target === els.ffInput) return;

  if (e.key === "Escape") {
    e.preventDefault();
    if (panelOpen()) {
      closePanel();
    } else if (S.fromGrid) {
      // 从平铺点进来的，Esc 退回平铺，而不是一路跳到汇总页
      S.fromGrid = false;
      S.layout = "grid";
      render();
    } else if (S.items.length && !S.finished) {
      showSummary();
    }
    return;
  }
  if (e.ctrlKey && !e.shiftKey && !e.altKey && (e.key === "o" || e.key === "O")) {
    e.preventDefault();
    openFolderPicker();
    return;
  }

  if (panelOpen()) return;
  if (!els.summary.hidden) return;
  if (!S.items.length || S.finished) return;

  // 平铺界面是纯鼠标界面：方向键与判断键一律不响应。
  // 「↑ 保留 / ↓ 删除」是单张模式练出来的肌肉记忆，在网格里误按一次就是误删。
  if (S.layout === "grid") {
    if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", " ", "Backspace", "Enter"].includes(e.key)) {
      e.preventDefault();
      return;
    }
  }

  if (e.ctrlKey && !e.shiftKey && !e.altKey && (e.key === "z" || e.key === "Z")) {
    e.preventDefault();
    undo();
    return;
  }
  if (e.ctrlKey || e.altKey || e.metaKey) return;

  const it = current();
  const isVideo = it && it.kind === "video";

  switch (e.key) {
    case "d":
    case "D":
      e.preventDefault();
      if (!e.repeat && S.dedup && S.dedup.groups.length) openDupPanel();
      else if (!e.repeat) showToast(S.dedupBusy ? "查重进行中" : "本轮未发现重复文件", 2500);
      break;
    case "ArrowUp":
      e.preventDefault();
      if (!e.repeat) commit("keep");
      break;
    case "ArrowDown":
      e.preventDefault();
      if (!e.repeat) commit("trash");
      break;
    case " ":
      e.preventDefault();
      if (!e.repeat) commit("skip");
      break;
    case "Backspace":
      e.preventDefault();
      if (!e.repeat) back();
      break;
    case "Tab":
      e.preventDefault();
      if (!e.repeat) {
        const seq = ["all", "skip", "keep", "trash"];
        const next = seq[(seq.indexOf(S.view) + 1) % seq.length];
        setView(next);
      }
      break;
    case "ArrowRight":
      e.preventDefault();
      if (isVideo) {
        // 系统重复触发的 keydown 不能重启长按，否则计时器被反复清零，永远进不了加速档
        if (!e.repeat) {
          seekAbs(absTime() + (e.shiftKey ? 1 : 5));
          startHold(1);
        }
      } else if (!e.repeat) {
        commit("skip");
      }
      break;
    case "ArrowLeft":
      e.preventDefault();
      if (isVideo) {
        if (!e.repeat) {
          seekAbs(absTime() - (e.shiftKey ? 1 : 5));
          startHold(-1);
        }
      } else if (!e.repeat) {
        back();
      }
      break;
    case "r":
    case "R":
      S.rot = (S.rot + 90) % 360;
      applyView();
      break;
    case "m":
    case "M":
      S.muted = !S.muted;
      els.video.muted = S.muted;
      saveConfig({ muted: S.muted });
      showToast(S.muted ? "已静音" : "已取消静音", 1200);
      break;
    case "k":
    case "K":
      if (isVideo) {
        if (els.video.paused) els.video.play().catch(() => {});
        else els.video.pause();
      }
      break;
    case "f":
    case "F":
      if (it) invoke("reveal_path", { path: displayPath(idx()) }).catch((err) => showErr("打开所在文件夹", err));
      break;
    case "o":
    case "O":
      if (it) invoke("open_external", { path: displayPath(idx()) }).catch((err) => showErr("打开文件", err));
      break;
    case "?":
      openPanel("help");
      break;
    case ",":
      openSettings();
      break;
    default:
      break;
  }
});

window.addEventListener("keyup", (e) => {
  if (e.key === "ArrowLeft" || e.key === "ArrowRight") stopHold();
});

window.addEventListener("blur", stopHold);

// 长按连续快进：起步 3 秒/秒，每 600ms 翻一档，最高 96 秒/秒（约 1.6 分钟/秒）。
// 超过 12 秒/秒就不再真去 seek 画面，只推进度条与时码——高倍速下一段 60 秒的分段
// 零点几秒就播完，真去转码会变成一秒转两次、整个卡住；松手时一次性跳到目标位置。
const HOLD_LEVELS = [3, 6, 12, 24, 48, 96];
const HOLD_DELAY = 350;      // 起跳延迟，短按不会误判成长按
const HOLD_STEP = 600;       // 每档停留多久再翻倍
const HOLD_LIVE_MAX = 12;    // 这一档以内画面跟着走，再快就只走进度条
const HOLD_SEEK_GAP = 100;   // 真 seek 每 100ms 一次，逐帧 seek 会直接把解码器压死

const hold = { dir: 0, t0: 0, tPrev: 0, tSeek: 0, raf: 0, target: 0, preview: false };

function holdSpeed(elapsed) {
  const i = Math.floor((elapsed - HOLD_DELAY) / HOLD_STEP);
  return HOLD_LEVELS[Math.max(0, Math.min(HOLD_LEVELS.length - 1, i))];
}

function startHold(dir) {
  if (els.video.hidden) return;
  stopHold();
  if (!(totalDur() > 0)) return;
  hold.dir = dir;
  hold.t0 = performance.now();
  hold.tPrev = hold.t0;
  hold.tSeek = 0;
  hold.target = absTime();
  const tick = () => {
    if (!hold.dir) return;
    const now = performance.now();
    const elapsed = now - hold.t0;
    // 正在抢转码：冻结累加，等新分段接上（否则会一秒连发几十个请求把上一次全取消掉）
    if (V.segBusy) {
      hold.tPrev = now;
      hold.raf = requestAnimationFrame(tick);
      return;
    }
    if (elapsed > HOLD_DELAY) {
      // 时间上限 0.1 秒：切后台再切回来时不会一口气飞出几分钟
      const dt = Math.min(0.1, (now - hold.tPrev) / 1000);
      const limit = totalDur() - 0.2;
      hold.target = Math.min(limit, Math.max(0, hold.target + hold.dir * holdSpeed(elapsed) * dt));
      const edge = hold.dir > 0 ? hold.target >= limit : hold.target <= 0;

      if (holdSpeed(elapsed) <= HOLD_LIVE_MAX) {
        hold.preview = false;
        V.showT = null;
        els.vbar.classList.remove("fast");
        if (now - hold.tSeek >= HOLD_SEEK_GAP) {
          hold.tSeek = now;
          hold.target = seekAbs(hold.target);
        }
        if (edge) {
          seekAbs(hold.target);
          stopHold();
          return;
        }
      } else if (edge) {
        hold.preview = false;
        V.showT = null;
        seekAbs(hold.target);
        updatePos();
        stopHold();
        return;
      } else {
        hold.preview = true;
        V.showT = hold.target;
        els.vbar.classList.add("fast");
        updatePos();
      }
    }
    hold.tPrev = now;
    hold.raf = requestAnimationFrame(tick);
  };
  hold.raf = requestAnimationFrame(tick);
}

function stopHold() {
  const wasPreview = hold.preview;
  hold.dir = 0;
  hold.preview = false;
  if (hold.raf) cancelAnimationFrame(hold.raf);
  hold.raf = 0;
  els.vbar.classList.remove("fast");
  if (wasPreview) {
    V.showT = null;
    seekAbs(hold.target);
    updatePos();
  }
}

// ---------------------------------------------------------------- 视频交互

els.video.addEventListener("timeupdate", () => {
  updatePos();
  maybeChain();
});

/** 进度条与时间码。V.showT 非空时显示的是手指／长按所在位置，不是实际播放位置。 */
function updatePos() {
  if (els.video.hidden) {
    els.vbar.hidden = true;
    return;
  }
  const total = totalDur();
  if (!(total > 0)) {
    els.vbar.hidden = true;
    return;
  }
  els.vbar.hidden = false;
  const t = V.showT == null ? absTime() : V.showT;
  const base = `${fmtTime(t)} / ${fmtTime(total)}`;
  els.fpos.textContent = S.encodePct == null ? base : `${base} · 转码 ${Math.round(S.encodePct)}%`;
  paintBar(t, total);
}

function paintBar(t, total) {
  const p = total > 0 ? Math.min(100, Math.max(0, (t / total) * 100)) : 0;
  els.vbarFill.style.width = p + "%";
  els.vbarKnob.style.left = p + "%";
}

/** 已转码区间：只有这一段落在窗口内，点它才是即点即播，点外面要重新转码。 */
function markReady(s, e) {
  const total = totalDur();
  if (!(total > 0) || !(e > s)) {
    els.vbarReady.style.width = "0%";
    return;
  }
  els.vbarReady.style.left = Math.min(100, Math.max(0, (s / total) * 100)) + "%";
  els.vbarReady.style.width = Math.min(100, Math.max(0, ((e - s) / total) * 100)) + "%";
}

// 进度条：按下即定位、可按住拖动。拖动过程只改显示，松手才真跳——
// 边拖边跳的话一次拖拽会连发几十个分段转码请求，每次都把上一次取消掉。
(function initSeekbar() {
  const vb = els.vbar;
  let drag = false;

  const posAt = (clientX) => {
    const r = els.vbarTrack.getBoundingClientRect();
    const total = totalDur();
    if (!(r.width > 0) || !(total > 0)) return null;
    return Math.min(1, Math.max(0, (clientX - r.left) / r.width)) * total;
  };

  vb.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    const t = posAt(e.clientX);
    if (t == null) return;
    e.preventDefault();
    drag = true;
    vb.classList.add("drag");
    try {
      vb.setPointerCapture(e.pointerId);
    } catch (_) {}
    V.showT = t;
    updatePos();
  });

  vb.addEventListener("pointermove", (e) => {
    if (!drag) return;
    const t = posAt(e.clientX);
    if (t == null) return;
    V.showT = t;
    updatePos();
  });

  const end = () => {
    if (!drag) return;
    drag = false;
    vb.classList.remove("drag");
    const t = V.showT;
    V.showT = null;
    if (t != null) seekAbs(t);
    updatePos();
  };

  vb.addEventListener("pointerup", end);
  vb.addEventListener("pointercancel", end);
})();

els.video.addEventListener("click", () => {
  if (els.video.paused) els.video.play().catch(() => {});
  else els.video.pause();
});

els.video.addEventListener("ended", () => {
  // 分段播完但整片还没转好：接着要下一段
  if (V.win.e < V.dur - 1.5 && !V.fullReady) {
    V.chaining = true;
    requestSegment(V.win.e + 0.2);
  }
});

// ---------------------------------------------------------------- 图片缩放

els.card.addEventListener(
  "wheel",
  (e) => {
    if (els.photo.hidden || !els.photo.src) return;
    e.preventDefault();
    const step = e.deltaY < 0 ? 1.15 : 1 / 1.15;
    S.zoom = Math.min(6, Math.max(1, S.zoom * step));
    if (S.zoom === 1) {
      S.panX = 0;
      S.panY = 0;
    }
    applyView();
  },
  { passive: false }
);

let drag = null;
els.photo.addEventListener("mousedown", (e) => {
  if (S.zoom <= 1) return;
  drag = { x: e.clientX, y: e.clientY, px: S.panX, py: S.panY };
  e.preventDefault();
});

window.addEventListener("mousemove", (e) => {
  if (!drag) return;
  S.panX = drag.px + (e.clientX - drag.x);
  S.panY = drag.py + (e.clientY - drag.y);
  applyView();
});

window.addEventListener("mouseup", () => {
  drag = null;
});

// ---------------------------------------------------------------- 视图 / 面板

// 左栏导航与工具条共用同一套视图切换
document.querySelectorAll("[data-view]").forEach((c) => {
  c.addEventListener("click", () => setView(c.dataset.view));
});

// 平铺网格：点卡片看大图，卡片里的还原按钮单独拦下来
els.gridwrap.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-restore]");
  if (btn) {
    e.stopPropagation();
    restoreOne(Number(btn.dataset.restore));
    return;
  }
  const cell = e.target.closest(".cell");
  if (cell && cell.dataset.i) openFromGrid(Number(cell.dataset.i));
});

// 平铺 / 大图切换：切到大图后 Esc 退回平铺，不回汇总页
document.querySelectorAll("[data-layout]").forEach((b) => {
  b.addEventListener("click", () => {
    const next = b.dataset.layout;
    if (S.layout === next) return;
    S.layout = next;
    S.fromGrid = next === "single";
    render();
  });
});

els.btnDup.addEventListener("click", openDupPanel);
const dupTargets = () => [...S.dupSel].filter((p) => !isTrashed(p));
els.btnCleanDup.addEventListener("click", () => cleanDuplicates(dupTargets()));
els.btnDupClean.addEventListener("click", () => cleanDuplicates(dupTargets()));
els.btnDupToggle.addEventListener("click", toggleDupSelect);
els.btnDupUndo.addEventListener("click", undoClean);
els.btnDupClose.addEventListener("click", closePanel);

els.btnHelp.addEventListener("click", () => openPanel("help"));
els.btnSettings.addEventListener("click", () => openSettings());
els.btnGoSummary.addEventListener("click", () => {
  if (S.items.length) showSummary();
});

document.querySelectorAll("[data-close]").forEach((b) => {
  b.addEventListener("click", closePanel);
});

document.querySelectorAll(".modal").forEach((o) => {
  o.addEventListener("mousedown", (e) => {
    if (e.target === o) closePanel();
  });
});

els.btnShowHelp.addEventListener("click", () => openPanel("help"));

// ---------------------------------------------------------------- V2 骨架同步

/** 业务层仍然只控制各元素自己的 hidden；这里把它们折叠成「当前屏」，
    再同步属性面板、左栏计数与浮层卡，不需要改原有状态机。 */
function currentScreen() {
  if (!els.summary.hidden) return "summary";
  if (!els.dup.hidden) return "dup";
  if (!els.empty.hidden) return "start";
  return "review";
}

function syncChrome() {
  const screen = currentScreen();
  els.screenReview.hidden = screen !== "review";
  document.querySelectorAll("[data-props]").forEach((el) => {
    el.hidden = el.dataset.props !== screen;
  });
  document.querySelectorAll(".nav-item[data-act]").forEach((b) => {
    b.classList.toggle(
      "on",
      (b.dataset.act === "dup" && screen === "dup") ||
        (b.dataset.act === "summary" && screen === "summary")
    );
  });

  const c = counts();
  // 待删除视图只有一条出路：汇总页。新用户不知道文件最终在哪删，所以直接给按钮
  els.trashTools.hidden = !(screen === "review" && S.view === "trash");
  els.trashHint.textContent = `待删除 ${c.trash} 个`;

  // 平铺与单张共用一个屏，形态靠 class 切换
  const gridOn = screen === "review" && S.layout === "grid";
  els.screenReview.classList.toggle("mode-grid", gridOn);
  els.gridwrap.hidden = !gridOn;
  els.layoutTools.hidden = !(screen === "review" && GRID_VIEWS.has(S.view));
  document.querySelectorAll("[data-layout]").forEach((b) => {
    b.classList.toggle("on", b.dataset.layout === S.layout);
  });
  // 平铺模式没有键盘操作：把方向键与空格的提示换掉，避免用户照着按。
  // Ctrl+Z 在平铺里仍然有效，所以那一条不藏。
  document.querySelectorAll("#bar .kbdnav").forEach((k) => {
    k.hidden = gridOn;
  });
  document.querySelectorAll("#bar .gridhint").forEach((k) => {
    k.hidden = !gridOn;
  });
  const total = S.items.length;
  const groups = (S.dedup && S.dedup.groups) || [];
  const cntMap = {
    all: String(total),
    todo: String(c.pending + c.skip),
    keep: String(c.keep),
    skip: String(c.skip),
    trash: String(c.trash),
    dup: groups.length + " 组",
  };
  document.querySelectorAll("[data-cnt]").forEach((el) => {
    el.textContent = cntMap[el.dataset.cnt] ?? "0";
  });
  els.sideTrash.textContent = `暂存区 ${c.trash} 个`;
  els.sideHint.hidden = total > 0 || !els.btnLastDir.hidden;

  const it = current();
  const i = idx();
  const st = i == null ? null : S.states[i];
  let folder = "—";
  if (it) {
    const parts = String(it.path).split(/[\\/]/);
    folder = parts.length > 1 ? parts[parts.length - 2] : it.path;
  }
  const bindMap = {
    state: st ? LABELS[st] : "未处理",
    format: it ? it.ext.toUpperCase() + (it.kind === "video" ? " · 视频" : " · 图片") : "—",
    size: it ? fmtSize(it.size) : "—",
    folder: folder,
    dupTitle: groups.length
      ? `${groups.length} 组重复文件`
      : S.dedupBusy
      ? "正在查重"
      : "本轮未发现重复文件",
    groups: String(groups.length),
    files: String((S.dedup && S.dedup.files) || 0),
    bytes: fmtSize((S.dedup && S.dedup.bytes) || 0),
    total: String(total),
    keep: String(c.keep),
    trash: String(c.trash),
  };
  document.querySelectorAll("[data-bind]").forEach((el) => {
    const v = bindMap[el.dataset.bind];
    if (v !== undefined) el.textContent = v;
  });
  const statePill = document.querySelector('[data-bind="state"]');
  if (statePill) {
    statePill.classList.remove("keep", "del", "dup", "warn");
    // 未处理与跳过都是「无结论」，保持中性；只有保留与删给颜色
    if (st === "keep") statePill.classList.add("keep");
    else if (st === "trash") statePill.classList.add("del");
  }

  if (screen === "start") {
    els.fname.textContent = "未选择文件夹";
    els.floatcard.hidden = true;
  } else if (screen === "summary") {
    els.fname.textContent = "本轮汇总";
  } else if (screen === "dup") {
    els.fname.textContent = "重复文件";
  } else if (gridOn) {
    // 平铺没有「当前这一张」，写文件名是错的；换成视图名
    els.fname.textContent = LABELS[S.view] || "审阅";
  }
  // 文件路径只在真的在翻某一张时才有意义，其余屏幕藏掉，别写一句假路径
  els.crumb.hidden = screen !== "review";
  els.crumb.classList.toggle("plain", gridOn);
}

// 新增的图标按钮统一走 data-act，避免为装饰性控件写一堆 id 绑定
document.querySelectorAll("[data-act]").forEach((b) => {
  b.addEventListener("click", () => {
    const act = b.dataset.act;
    if (act === "undo") {
      if (S.items.length) undo();
    } else if (act === "help") {
      openPanel("help");
    } else if (act === "settings") {
      openSettings();
    } else if (act === "dup") {
      openDupPanel();
    } else if (act === "summary") {
      if (S.items.length) showSummary();
    } else if (act === "lastDir") {
      if (els.btnLastDir.hidden) showToast("暂无上次记录", 2000);
      else els.btnLastDir.click();
    } else if (act === "closeFloat") {
      els.floatcard.hidden = true;
    } else if (act === "restore") {
      finish("restore");
    } else if (act === "play") {
      if (els.video.paused) els.video.play().catch(() => {});
      else els.video.pause();
    } else if (act === "mute") {
      S.muted = !S.muted;
      els.video.muted = S.muted;
      saveConfig({ muted: S.muted });
      showToast(S.muted ? "已静音" : "已取消静音", 1200);
    } else if (act === "rotate") {
      S.rot = (S.rot + 90) % 360;
      applyView();
    } else if (act === "reveal") {
      const cur = current();
      const j = idx();
      if (cur && j != null) invoke("reveal_path", { path: displayPath(j) }).catch((err) => showErr("打开所在文件夹", err));
    }
  });
});

// 只观察四个屏幕开关；syncChrome 自己改的属性不在观察列表里，不会循环触发
const screenObserver = new MutationObserver(() => syncChrome());
[els.empty, els.summary, els.dup, els.topbar, els.bar].forEach((el) => {
  screenObserver.observe(el, { attributes: true, attributeFilter: ["hidden"] });
});
syncChrome();

// ---------------------------------------------------------------- 设置

let cfgCache = {};

async function saveConfig(patch) {
  try {
    cfgCache = await invoke("save_config", { patch });
    return cfgCache;
  } catch (e) {
    showErr("保存设置", e);
    return cfgCache;
  }
}

async function openSettings() {
  openPanel("settings");
  els.ffInput.value = cfgCache.ffmpegDir || "";
  els.dataDir.textContent = "%LOCALAPPDATA%\\Flipix";
  await refreshFfmpeg();
  await refreshCache();
}

async function refreshFfmpeg() {
  els.ffDot.className = "dot";
  els.ffText.textContent = "检查中…";
  try {
    const s = await invoke("ffmpeg_status");
    if (s.ok) {
      els.ffDot.className = "dot ok";
      els.ffText.textContent = `已就绪 · ${s.version || "ffmpeg"}`;
      els.ffText.title = s.ffmpeg || "";
    } else {
      els.ffDot.className = "dot bad";
      els.ffText.textContent = "未检测到 ffmpeg";
      els.ffText.title = "";
    }
  } catch (e) {
    els.ffDot.className = "dot bad";
    els.ffText.textContent = "检测失败";
    els.ffText.title = String(e);
  }
}

async function refreshCache() {
  try {
    const c = await invoke("cache_stats");
    els.cacheText.textContent = `${fmtSize(c.bytes || 0)} · ${c.files || 0} 个文件`;
    els.cacheText.title = `预览 ${fmtSize(c.preview || 0)} · 转码 ${fmtSize(c.video || 0)}`;
  } catch (_) {
    els.cacheText.textContent = "—";
    els.cacheText.removeAttribute("title");
  }
}

els.btnFfSave.addEventListener("click", async () => {
  const v = els.ffInput.value.trim();
  await saveConfig({ ffmpegDir: v });
  // 换了 ffmpeg 路径，之前抽帧失败记下的空结果要作废，否则视频格一直是空的
  S.thumbs.clear();
  showToast("已保存，正在检测…", 1500);
  await refreshFfmpeg();
});

els.btnClearCache.addEventListener("click", async () => {
  els.btnClearCache.disabled = true;
  try {
    const r = await invoke("clear_cache");
    showToast(`已清理缓存，释放 ${fmtSize(r.freed || 0)}`, 3000);
    await refreshCache();
  } catch (e) {
    showErr("清理缓存", e);
  } finally {
    els.btnClearCache.disabled = false;
  }
});

// ---------------------------------------------------------------- 恢复 / 横幅

let orphans = [];

async function checkOrphans() {
  try {
    orphans = await invoke("unfinished_sessions");
  } catch (_) {
    orphans = [];
  }
  if (!orphans || !orphans.length) {
    els.banner.hidden = true;
    return;
  }
  const total = orphans.reduce((n, o) => n + (o.files || 0), 0);
  els.bannerText.textContent = `上次有 ${total} 个文件未还原`;
  els.banner.hidden = false;
}

els.btnRecover.addEventListener("click", async () => {
  let n = 0;
  for (const o of orphans) {
    try {
      n += await invoke("restore_orphan", { id: o.id });
    } catch (e) {
      showErr("还原", e);
    }
  }
  els.banner.hidden = true;
  orphans = [];
  showToast(`已还原 ${n} 个文件`, 4000);
});

els.btnDismiss.addEventListener("click", () => {
  els.banner.hidden = true;
});

// ---------------------------------------------------------------- 空状态

// 左栏顶部显示当前整理的文件夹，产品名只在窗口标题栏出现一次
function setRootLabel(paths) {
  const p = (paths && paths[0]) || "";
  const name = p ? String(p).split(/[\\/]/).filter(Boolean).pop() || p : "";
  els.wsName.textContent = name || "选择文件夹";
  els.wsSwitch.title = p || "未选择文件夹";
}

async function refreshLastDir() {
  try {
    const cfg = await invoke("get_config");
    cfgCache = cfg;
    if (cfg.lastDir) {
      const nm = String(cfg.lastDir).split(/[\\/]/).filter(Boolean).pop() || cfg.lastDir;
      els.btnLastDir.querySelector(".nm").textContent = nm;
      els.btnLastDir.title = cfg.lastDir;
      els.btnLastDir.hidden = false;
      els.btnLastDir.onclick = () => load([cfg.lastDir]);
    } else {
      els.btnLastDir.hidden = true;
    }
  } catch (_) {}
}

els.pathInput?.addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    const v = els.pathInput.value.trim();
    if (v) load([v]);
  }
});

// 系统文件夹选择框。取消返回空值，什么都不做。
let picking = false;
async function openFolderPicker() {
  if (S.loading || picking) return;
  picking = true;
  try {
    const dir = await invoke("pick_folder");
    if (dir) load([dir]);
  } catch (e) {
    showErr("打开选择框", e);
  } finally {
    picking = false;
  }
}

els.btnPick?.addEventListener("click", openFolderPicker);
els.btnOpen?.addEventListener("click", openFolderPicker);

// ---------------------------------------------------------------- 拖拽

(async () => {
  try {
    const wv = T.webview?.getCurrentWebview?.();
    if (wv?.onDragDropEvent) {
      await wv.onDragDropEvent((ev) => {
        const p = ev.payload || {};
        if (p.type === "enter" || p.type === "over") {
          els.drop.hidden = false;
        } else if (p.type === "drop") {
          els.drop.hidden = true;
          if (p.paths?.length) load(p.paths);
        } else {
          els.drop.hidden = true;
        }
      });
    }
  } catch (err) {
    console.error("drag-drop 绑定失败", err);
  }
})();

// ---------------------------------------------------------------- 窗口尺寸

let resizeTimer = null;
window.addEventListener("resize", () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(() => {
    const w = Math.round(window.innerWidth);
    const h = Math.round(window.innerHeight);
    invoke("save_window", { w, h }).catch(() => {});
  }, 600);
  applyView();
});

// ---------------------------------------------------------------- 入口

(async () => {
  try {
    const cfg = await invoke("get_config");
    cfgCache = cfg;
    S.muted = cfg.muted !== false;
  } catch (_) {}

  await checkOrphans();
  await refreshLastDir();

  // 启动参数里带的路径（拖到 exe 上、"打开方式"传进来）
  try {
    const p = await invoke("startup_path");
    if (p) load([p]);
  } catch (err) {
    console.error("读取启动参数失败", err);
  }

  // 首次打开自动展示一次说明
  if (!cfgCache.seenHelp) {
    openPanel("help");
    saveConfig({ seenHelp: true });
  }
})();
