"use strict";
const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);

const THEMES = [
  ["lavender", "Lavender (photo)"], ["dark-green", "Dark Green"], ["navy", "Navy"],
  ["dark-gray", "Dark Gray"], ["caramel", "Cafe Caramel"],
  ["light-gray", "Light Gray"], ["slate", "Slate Blue"],
];
const METRICS = [
  ["cpu", "CPU", "%"], ["mem", "Memory", "%"], ["disk", "Disk", "%"],
  ["gpu", "GPU", "%"], ["temp", "Temperature", "°"], ["net", "Network", " Mbps"],
];
const I18N = {
  en: { sortBy: "Sort by", monitor: "Monitor", apps: "Apps", customization: "Customization",
    events: "Events", theme: "Theme", language: "Language", refresh: "Refresh (sec)",
    period: "Graph period (hours)", cpuAlert: "CPU alert threshold (%)",
    tempAlert: "Temperature alert threshold (°C)", save: "Save", clear: "Clear",
    resource: "Resource Usage", activities: "App Activities", fileInfo: "File info",
    usage: "Usage", search: "Search app", na: "n/a", noEvents: "No events yet.",
    saved: "Saved.", openLoc: "Open file location", copyPath: "Copy path",
    nice: "Priority (nice)", apply: "Apply", copied: "Path copied.",
    camera: "Camera Access", mic: "Microphone", network: "Network Connection",
    location: "Location", unsupported: "Not supported on Linux",
    inUse: "in use now", notUsed: "not in use", conns: "connections",
    killConfirm: (n, c) => `Kill ${n} (${c} process${c > 1 ? "es" : ""})? Unsaved work may be lost.`,
    disableConfirm: (n) => `Disable autostart/service for ${n}?`,
    blockConfirm: (n) => `Block network for ${n}? This needs admin rights; nothing is faked if it cannot be applied.`,
    disabledNote: "Disabled = autostart off or user service masked. Use Disable in the app detail.",
    groupSystem: "System apps", groupUser: "User apps", groupHome: "Home folder apps",
    groupSnap: "Snap", groupFlatpak: "Flatpak", badgeHome: "Home", badgeDeleted: "Deleted exe",
    aboutNone: "No description found in desktop/package info.",
    name: "Name", path: "Path", size: "Size", modified: "Modified", package: "Package",
    owner: "Owner", processes: "Processes", autostart: "Autostart", yes: "yes", no: "no",
    download: "Download", upload: "Upload", diskIo: "Disk I/O", live: "Live",
    mini: "Shrink (Mini)", expand: "Expand", alwaysOnTop: "Always on top",
    miniHint: "Drag to move · double-click to expand", memory: "Memory",
    cancel: "Cancel", ok: "OK",
    forceKillConfirm: (n) => `${n} is still running after the terminate signal. Force kill (-9)? Unsaved work will be lost.`,
    killedGone: "Process ended and disappeared from the list.",
    info: "Info", processesNav: "Processes", services: "Services", autostartList: "Autostart",
    copySummary: "Copy summary", refreshNow: "Refresh", smart: "SMART", tree: "Tree", flat: "Flat",
    memAlert: "Memory alert threshold (%)", diskAlert: "Disk alert threshold (%)",
    batteryAlert: "Battery alert at or below (%)", notify: "Desktop notifications",
    battery: "Battery", allDisks: "All disks", sensors: "Sensors", interfaces: "Network interfaces",
    gpuDetail: "GPU", perCore: "Per-core CPU", summaryCopied: "Summary copied.",
    noBattery: "No battery found.", noSensors: "No sensors found.",
    pause: "Pause", resume: "Resume", start: "Start", stop: "Stop", restart: "Restart",
    enable: "Enable", disable: "Disable", on: "On", off: "Off",
    taskKill: "Killing app…", taskDisable: "Disabling…", taskBlock: "Blocking network…", taskOpen: "Opening location…", taskNice: "Applying priority…", taskClear: "Clearing events…", taskDone: "Done", taskFailed: "Failed: ",
  },
  ko: { sortBy: "정렬", monitor: "모니터", apps: "앱", customization: "맞춤 설정",
    events: "이벤트", theme: "테마", language: "언어", refresh: "갱신 주기(초)",
    period: "그래프 기간(시간)", cpuAlert: "CPU 알림 임계값(%)",
    tempAlert: "온도 알림 임계값(°C)", save: "저장", clear: "지우기",
    resource: "자원 사용량", activities: "앱 활동", fileInfo: "파일 정보",
    usage: "사용량", search: "앱 검색", na: "없음", noEvents: "아직 이벤트가 없습니다.",
    saved: "저장했습니다.", openLoc: "파일 위치 열기", copyPath: "경로 복사",
    nice: "우선순위(nice)", apply: "적용", copied: "경로를 복사했습니다.",
    camera: "카메라 사용", mic: "마이크", network: "네트워크 연결",
    location: "위치", unsupported: "리눅스에서 확인 불가",
    inUse: "지금 사용 중", notUsed: "사용 안 함", conns: "개 연결",
    killConfirm: (n, c) => `${n} 프로세스 ${c}개를 종료할까요? 저장 안 한 작업이 사라질 수 있습니다.`,
    disableConfirm: (n) => `${n}의 자동시작/서비스를 비활성화할까요?`,
    blockConfirm: (n) => `${n}의 네트워크를 차단할까요? 관리자 권한이 필요하며, 적용 못 하면 된 척하지 않고 이유를 보여줍니다.`,
    disabledNote: "Disabled = 자동시작 끔 또는 사용자 서비스 mask. 앱 상세의 Disable로 적용합니다.",
    groupSystem: "시스템 앱", groupUser: "사용자 앱", groupHome: "홈 폴더 앱",
    groupSnap: "Snap", groupFlatpak: "Flatpak", badgeHome: "홈 폴더", badgeDeleted: "삭제된 실행파일",
    aboutNone: "desktop/패키지 정보에서 설명을 찾지 못했습니다.",
    name: "이름", path: "경로", size: "크기", modified: "수정일", package: "패키지",
    owner: "소유자", processes: "프로세스", autostart: "자동시작", yes: "예", no: "아니오",
    download: "다운로드", upload: "업로드", diskIo: "디스크 I/O", live: "실시간",
    mini: "작게 줄이기", expand: "펼치기", alwaysOnTop: "항상 위",
    miniHint: "끌어서 이동 · 더블클릭하면 펼치기", memory: "메모리",
    cancel: "취소", ok: "확인",
    forceKillConfirm: (n) => `${n}가 종료 신호를 받고도 아직 실행 중입니다. 강제 종료(-9)할까요? 저장 안 한 작업이 사라집니다.`,
    killedGone: "프로세스가 종료돼 목록에서 사라졌습니다.",
    info: "정보", processesNav: "프로세스", services: "서비스", autostartList: "자동시작",
    copySummary: "요약 복사", refreshNow: "새로고침", smart: "SMART", tree: "트리", flat: "목록",
    memAlert: "메모리 알림 임계값(%)", diskAlert: "디스크 알림 임계값(%)",
    batteryAlert: "배터리 알림 (이하 %)", notify: "데스크톱 알림",
    battery: "배터리", allDisks: "전체 디스크", sensors: "센서", interfaces: "네트워크 인터페이스",
    gpuDetail: "GPU", perCore: "코어별 CPU", summaryCopied: "요약을 복사했습니다.",
    noBattery: "배터리가 없습니다.", noSensors: "센서가 없습니다.",
    pause: "일시정지", resume: "재개", start: "시작", stop: "중지", restart: "재시작",
    enable: "활성화", disable: "비활성화", on: "켬", off: "끔",
    taskKill: "앱 종료 중…", taskDisable: "비활성화 중…", taskBlock: "네트워크 차단 중…", taskOpen: "위치 여는 중…", taskNice: "우선순위 적용 중…", taskClear: "이벤트 지우는 중…", taskDone: "완료", taskFailed: "실패: ",
  },
};

let settings = { theme: "lavender", lang: "en", refresh_sec: 1, period_hours: 3, cpu_alert: 90, temp_alert: 85,
  mem_alert: 90, disk_alert: 90, battery_alert: 20, notify: true,
  mini: false, mini_always_on_top: true, mini_x: null, mini_y: null,
  normal_x: null, normal_y: null, normal_w: null, normal_h: null };
let metric = "cpu";
let history = [];
let snap = null;
let scrubEnd = null; // null = live
let selected = null; // AppGroup
let timer = null;
let collapsed = new Set();
let disabledOnly = false;
let miniSeries = []; // v4 미니 그래프용 {ts,cpu,mem} — 실제 시각 기준 90초 창
let liveTail = []; // v4 큰 그래프용 1초 실시간 점 (이력 5초와 별도, 최근 1시간)
let ticking = false; // v4 tick 겹침 방지
let extra = null; let smartDisks = null; let services = []; let autostarts = [];
let procTree = false; let extraAt = 0;

const t = () => I18N[settings.lang] || I18N.en;
function toast(msg) {
  let el = document.getElementById("appToast");
  if (!el) { el = document.createElement("div"); el.id = "appToast"; document.body.appendChild(el); }
  el.textContent = msg; el.hidden = false;
  clearTimeout(toast._h); toast._h = setTimeout(() => { el.hidden = true; }, 3600);
}

// --- common progress status window: task name, current item, real % or indeterminate ---
function progEnsure() {
  if (document.getElementById("progOverlay")) return;
  const d = document.createElement("div");
  d.id = "progOverlay"; d.hidden = true;
  d.innerHTML = '<div class="prog-card" role="status" aria-live="polite">' +
    '<div class="prog-title" id="progTitle"></div>' +
    '<div class="prog-item" id="progItem"></div>' +
    '<div class="prog-track"><div class="prog-fill indet" id="progFill"></div></div>' +
    '<div class="prog-meta"><span id="progPct"></span><span id="progCount"></span></div></div>';
  document.body.appendChild(d);
}
function progShow(title, item, total) {
  progEnsure();
  document.getElementById("progTitle").textContent = title || "";
  const it = document.getElementById("progItem");
  it.textContent = item || ""; it.title = item || "";
  const fill = document.getElementById("progFill");
  fill.className = "prog-fill indet"; fill.style.width = "";
  document.getElementById("progPct").textContent = "";
  document.getElementById("progCount").textContent = total ? `0 / ${total}` : "";
  document.getElementById("progOverlay").hidden = false;
}
function progUpdate(done, total, item) {
  progEnsure();
  if (item !== undefined) {
    const it = document.getElementById("progItem");
    it.textContent = item || ""; it.title = item || "";
  }
  const fill = document.getElementById("progFill");
  if (total > 0) {
    const pct = Math.min(100, Math.round(done * 100 / total));
    fill.className = "prog-fill"; fill.style.width = pct + "%";
    document.getElementById("progPct").textContent = pct + "%";
    document.getElementById("progCount").textContent = `${done} / ${total}`;
  } else {
    fill.className = "prog-fill indet"; fill.style.width = "";
    document.getElementById("progPct").textContent = "";
    document.getElementById("progCount").textContent = "";
  }
}
function progHide() {
  const d = document.getElementById("progOverlay");
  if (d) d.hidden = true;
}

const fmtTime = (ts) => new Date(ts * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
const fmtDateTime = (ts) => new Date(ts * 1000).toLocaleString();
function fmtBytes(bps) {
  if (bps == null) return t().na;
  if (bps < 1024) return bps.toFixed(0) + " B/s";
  if (bps < 1048576) return (bps / 1024).toFixed(1) + " KB/s";
  return (bps / 1048576).toFixed(1) + " MB/s";
}
function metricVal(s, m) {
  if (!s) return null;
  if (m === "net") return s.net_down + s.net_up;
  return s[m];
}
function metricMax(m) { return m === "temp" ? 100 : m === "net" ? null : 100; }

function applyThemeLang() {
  document.documentElement.dataset.theme = settings.theme;
  document.documentElement.lang = settings.lang;
  $("themeSel").value = settings.theme;
  $("cTheme").value = settings.theme;
  $("cLang").value = settings.lang;
  $("langBtn").textContent = settings.lang === "ko" ? "English" : "한국어";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.dataset.i18n;
    if (t()[k]) el.textContent = t()[k];
  });
  $("search").placeholder = t().search;
  $("search2").placeholder = t().search;
  $("search3").placeholder = t().search;
  $("search4").placeholder = t().search;
  $("appsNote").textContent = t().disabledNote;
  $("dOpenLoc").textContent = t().openLoc;
  $("dCopyPath").textContent = t().copyPath;
  $("dNiceApply").textContent = t().apply;
  document.querySelector("#dNiceLabel span").textContent = t().nice;
  $("pinBtn").title = t().alwaysOnTop;
  $("expandBtn").title = t().expand;
  $("miniBtn").title = t().mini;
  drawGraph(); drawOverview(); drawTempStrip();
  if (settings.mini) renderMini();
}

async function saveSettings() {
  settings = await invoke("save_settings", { settings });
  applyThemeLang();
  restartTimer();
}

// ---------- pills ----------
function renderPills() {
  const s = snap && snap.sample;
  $("pills").innerHTML = METRICS.map(([key, label, unit]) => {
    const v = metricVal(s, key);
    const val = v == null
      ? `<span class="na">${t().na}</span>`
      : `<b>${key === "net" ? v.toFixed(1) : Math.round(v)}${unit}</b>`;
    return `<button class="pill ${metric === key ? "active" : ""}" data-metric="${key}" title="${label}">${label} ${val}</button>`;
  }).join("");
  document.querySelectorAll(".pill").forEach((b) =>
    b.addEventListener("click", () => { metric = b.dataset.metric; renderPills(); drawGraph(); drawOverview(); updateUsageTitle(); }));
  updateUsageTitle();
}
function updateUsageTitle() {
  const label = METRICS.find(([k]) => k === metric)[1];
  $("usageTitle").textContent = `${label} ${t().usage}`;
}

// ---------- graph ----------
function mergedSamples() {
  // v4: 5초 이력 + 1초 실시간 점을 합친다 (같은 초는 실시간 점이 이긴다)
  const byTs = new Map();
  for (const s of history) byTs.set(s.ts, s);
  for (const s of liveTail) byTs.set(s.ts, s);
  return [...byTs.values()].sort((x, y) => x.ts - y.ts);
}
function windowSamples() {
  const periodSec = Number($("periodSel").value) * 3600;
  // v4: 끝 시각은 마지막 이력이 아니라 "지금" — 1초마다 창이 스크롤된다
  const end = scrubEnd || Math.floor(Date.now() / 1000);
  const from = end - periodSec;
  return { from, end, list: mergedSamples().filter((s) => s.ts >= from && s.ts <= end) };
}
function cssVar(name) { return getComputedStyle(document.documentElement).getPropertyValue(name).trim(); }

function drawGraph() {
  const cv = $("graph"); if (!cv.clientWidth) return;
  const dpr = window.devicePixelRatio || 1;
  cv.width = cv.clientWidth * dpr; cv.height = cv.clientHeight * dpr;
  const ctx = cv.getContext("2d"); ctx.scale(dpr, dpr);
  const W = cv.clientWidth, H = cv.clientHeight, pad = 14;
  const { from, end, list } = windowSamples();
  const vals = list.map((s) => metricVal(s, metric)).filter((v) => v != null);
  let max = metricMax(metric);
  if (max == null) max = Math.max(1, ...vals) * 1.15;
  const unit = METRICS.find(([k]) => k === metric)[2];
  $("graphMax").textContent = `${Math.round(max)}${unit}`;
  $("graphMin").textContent = `0${unit}`;
  ctx.strokeStyle = cssVar("--line-soft");
  ctx.beginPath(); ctx.moveTo(pad, H - pad); ctx.lineTo(W - pad, H - pad); ctx.stroke();
  if (!vals.length) {
    ctx.fillStyle = cssVar("--muted"); ctx.font = "14px system-ui";
    ctx.fillText(metric === "gpu" || metric === "temp" ? t().na + " / unsupported" : "…", pad + 6, H / 2);
    return;
  }
  const x = (ts) => pad + (W - pad * 2) * (ts - from) / Math.max(1, end - from);
  const y = (v) => H - pad - (H - pad * 2) * Math.min(1, v / max);
  const grad = ctx.createLinearGradient(0, 0, 0, H);
  grad.addColorStop(0, cssVar("--graph-hot"));
  grad.addColorStop(0.55, cssVar("--graph"));
  grad.addColorStop(1, cssVar("--graph"));
  // area
  ctx.beginPath();
  let started = false;
  for (const s of list) {
    const v = metricVal(s, metric); if (v == null) continue;
    if (!started) { ctx.moveTo(x(s.ts), y(v)); started = true; }
    else ctx.lineTo(x(s.ts), y(v));
  }
  // v4: CPU·메모리는 미니 그래프와 같은 색으로 구분
  const lineColor = metric === "cpu" ? cssVar("--cpu-line")
    : metric === "mem" ? cssVar("--mem-line") : grad;
  ctx.strokeStyle = lineColor; ctx.lineWidth = 2; ctx.stroke();
  if (list.length === 1) { // 점 하나만 있어도 보이게
    ctx.beginPath(); ctx.arc(x(list[0].ts), y(vals[0]), 3.5, 0, Math.PI * 2);
    ctx.fillStyle = lineColor; ctx.fill();
  }
  ctx.lineTo(x(list[list.length - 1].ts), H - pad);
  ctx.lineTo(x(list[0].ts), H - pad); ctx.closePath();
  ctx.globalAlpha = 0.16; ctx.fillStyle = lineColor; ctx.fill(); ctx.globalAlpha = 1;
  // time labels
  ctx.fillStyle = cssVar("--muted"); ctx.font = "12px system-ui";
  ctx.fillText(fmtTime(from), pad, H - 2);
  const mid = fmtTime((from + end) / 2);
  ctx.fillText(mid, W / 2 - 16, H - 2);
  ctx.fillText(fmtTime(end), W - pad - 34, H - 2);
}

function drawTempStrip() {
  const cv = $("tempStrip"); if (!cv.clientWidth) return;
  const dpr = window.devicePixelRatio || 1;
  cv.width = cv.clientWidth * dpr; cv.height = cv.clientHeight * dpr;
  const ctx = cv.getContext("2d"); ctx.scale(dpr, dpr);
  const { from, end, list } = windowSamples();
  const temps = list.map((s) => s.temp).filter((v) => v != null);
  const last = snap && snap.sample.temp;
  $("tempStripVal").textContent = last == null ? "" : `${Math.round(last)}°C`;
  if (!temps.length) return;
  const W = cv.clientWidth, H = cv.clientHeight;
  for (const s of list) {
    if (s.temp == null) continue;
    const px = W * (s.ts - from) / Math.max(1, end - from);
    const hot = Math.min(1, Math.max(0, (s.temp - 40) / 50));
    ctx.fillStyle = hot > 0.6 ? cssVar("--graph-hot") : cssVar("--graph");
    ctx.globalAlpha = 0.25 + hot * 0.75;
    ctx.fillRect(px, H / 2 - 2 - hot * 8, 3, 4 + hot * 16);
  }
  ctx.globalAlpha = 1;
}

function drawOverview() {
  const cv = $("overview"); if (!cv.clientWidth) return;
  const all = mergedSamples();
  if (all.length < 2) return;
  const dpr = window.devicePixelRatio || 1;
  cv.width = cv.clientWidth * dpr; cv.height = cv.clientHeight * dpr;
  const ctx = cv.getContext("2d"); ctx.scale(dpr, dpr);
  const W = cv.clientWidth, H = cv.clientHeight;
  const from = all[0].ts, end = Math.max(all[all.length - 1].ts, Math.floor(Date.now() / 1000));
  const vals = all.map((s) => metricVal(s, metric)).filter((v) => v != null);
  let max = metricMax(metric); if (max == null) max = Math.max(1, ...vals);
  ctx.strokeStyle = cssVar("--accent2"); ctx.lineWidth = 1.4; ctx.beginPath();
  all.forEach((s, i) => {
    const v = metricVal(s, metric); if (v == null) return;
    const px = W * (s.ts - from) / Math.max(1, end - from);
    const py = H - 3 - (H - 6) * Math.min(1, v / max);
    i === 0 ? ctx.moveTo(px, py) : ctx.lineTo(px, py);
  });
  ctx.stroke();
}

// graph tooltip: 시각·값·그때 상위 앱
$("graph").addEventListener("mousemove", (e) => {
  const { from, end, list } = windowSamples();
  if (!list.length) return;
  const rect = e.target.getBoundingClientRect();
  const ts = from + (end - from) * (e.clientX - rect.left) / rect.width;
  let best = list[0];
  for (const s of list) if (Math.abs(s.ts - ts) < Math.abs(best.ts - ts)) best = s;
  const v = metricVal(best, metric);
  const unit = METRICS.find(([k]) => k === metric)[2];
  const tip = $("graphTip");
  tip.innerHTML =
    `<div class="tipHead"><span>${fmtDateTime(best.ts)}</span><span>${v == null ? t().na : v.toFixed(1) + unit}</span></div>` +
    (best.top || []).map((a) =>
      `<div class="tipRow"><span>${escapeHtml(a.name)}</span><span>${a.cpu.toFixed(0)}%</span></div>`).join("");
  tip.hidden = false;
  const wrap = $("graphWrap").getBoundingClientRect();
  tip.style.left = Math.min(wrap.width - 230, Math.max(6, e.clientX - wrap.left + 14)) + "px";
  tip.style.top = Math.max(6, e.clientY - wrap.top - 10) + "px";
});
$("graph").addEventListener("mouseleave", () => { $("graphTip").hidden = true; });

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

// ---------- app list ----------
function sortApps(apps) {
  const mode = $("sortSel").value;
  const arr = [...apps];
  if (mode === "name") arr.sort((a, b) => a.name.localeCompare(b.name));
  else if (mode === "mem") arr.sort((a, b) => b.mem_mb - a.mem_mb);
  else if (mode === "disk") arr.sort((a, b) => (b.disk_bps || 0) - (a.disk_bps || 0));
  else if (mode === "net") arr.sort((a, b) => b.net_conn - a.net_conn);
  else arr.sort((a, b) => b.cpu - a.cpu);
  if (window.__appSortAsc) arr.reverse();
  return arr;
}
function appValue(a) {
  const mode = $("sortSel").value;
  if (mode === "mem") return a.mem_mb >= 1024 ? (a.mem_mb / 1024).toFixed(1) + " GB" : Math.round(a.mem_mb) + " MB";
  if (mode === "disk") return fmtBytes(a.disk_bps);
  if (mode === "net") return a.net_conn + "";
  return (a.cpu < 0.5 && a.cpu > 0 ? "<1%" : Math.round(a.cpu) + "%");
}
function actIcons(a) {
  return `<span class="actIcons" title="camera/microphone/network">${a.camera ? "📷" : ""}${a.mic ? "🎙" : ""}${a.net_conn ? "🌐" : ""}</span>`;
}
function badges(a) {
  return a.badges.map((b) =>
    `<span class="badge">${b === "home" ? t().badgeHome : t().badgeDeleted}</span>`).join(" ");
}
function appRow(a) {
  return `<div class="appRow" data-key="${escapeHtml(a.key)}" title="${escapeHtml(a.exe)}">
    <span class="appIcon">▣</span>
    <span class="appName">${escapeHtml(a.name)}</span>
    ${a.count > 1 ? `<span class="appCount">▸ ×${a.count}</span>` : ""}
    <span class="appMeta">${escapeHtml(a.owner)} · ${escapeHtml(a.group)}</span>
    ${badges(a)} ${actIcons(a)}
    <span class="spacer"></span>
    <canvas class="spark" data-spark="${escapeHtml(JSON.stringify(a.spark || []))}"></canvas>
    <span class="pct">${appValue(a)}</span>
  </div>`;
}
function bindRows(container) {
  container.querySelectorAll(".appRow").forEach((row) => {
    row.addEventListener("click", () => {
      const a = snap.apps.find((x) => x.key === row.dataset.key);
      if (a) openDrawer(a);
    });
  });
  container.querySelectorAll("canvas.spark").forEach((cv) => {
    const data = JSON.parse(cv.dataset.spark || "[]");
    const dpr = window.devicePixelRatio || 1;
    cv.width = 90 * dpr; cv.height = 26 * dpr;
    const ctx = cv.getContext("2d"); ctx.scale(dpr, dpr);
    if (data.length < 2) return;
    const max = Math.max(5, ...data);
    ctx.strokeStyle = cssVar("--accent2"); ctx.lineWidth = 1.4; ctx.beginPath();
    data.forEach((v, i) => {
      const px = 90 * i / (data.length - 1);
      const py = 24 - 22 * Math.min(1, v / max);
      i === 0 ? ctx.moveTo(px, py) : ctx.lineTo(px, py);
    });
    ctx.stroke();
    ctx.lineTo(90, 26); ctx.lineTo(0, 26); ctx.closePath();
    ctx.globalAlpha = 0.18; ctx.fillStyle = cssVar("--accent2"); ctx.fill();
  });
}
function renderList() {
  if (!snap) return;
  const q = $("search").value.trim().toLowerCase();
  const apps = sortApps(snap.apps.filter((a) =>
    !q || a.name.toLowerCase().includes(q) || a.exe.toLowerCase().includes(q)));
  const listEl = $("appList");
  const keepScroll = listEl.scrollTop;
  listEl.innerHTML = apps.length ? apps.map(appRow).join("") : `<div class="empty">—</div>`;
  listEl.scrollTop = keepScroll;
  bindRows(listEl);
}
function renderApps() {
  if (!snap) return;
  const q = $("search2").value.trim().toLowerCase();
  const act = $("actFilter").value;
  let apps = snap.apps.filter((a) => !q || a.name.toLowerCase().includes(q));
  if (act === "camera") apps = apps.filter((a) => a.camera);
  if (act === "mic") apps = apps.filter((a) => a.mic);
  if (act === "net") apps = apps.filter((a) => a.net_conn > 0);
  const groups = [["system", t().groupSystem], ["user", t().groupUser],
    ["home", t().groupHome], ["snap", t().groupSnap], ["flatpak", t().groupFlatpak]];
  const groupsEl = $("appsGroups");
  const keepScroll2 = groupsEl.scrollTop;
  groupsEl.innerHTML = groups.map(([key, label]) => {
    const list = sortApps(apps.filter((a) => a.group === key));
    if (!list.length) return "";
    const isCollapsed = collapsed.has(key);
    return `<div class="groupHead" data-group="${key}">
        <span class="chev">${isCollapsed ? "▸" : "▾"}</span>${label} (${list.length})</div>
      ${isCollapsed ? "" : list.map(appRow).join("")}`;
  }).join("") || `<div class="empty">—</div>`;
  document.querySelectorAll(".groupHead").forEach((h) =>
    h.addEventListener("click", () => {
      collapsed.has(h.dataset.group) ? collapsed.delete(h.dataset.group) : collapsed.add(h.dataset.group);
      renderApps();
    }));
  groupsEl.scrollTop = keepScroll2;
  bindRows(groupsEl);
}

// ---------- v5 앱 내 확인 창 ----------
function confirmDialog(message) {
  return new Promise((resolve) => {
    const ov = $("confirmOverlay");
    $("confirmMsg").textContent = message;
    $("confirmCancel").textContent = t().cancel;
    $("confirmOk").textContent = t().ok;
    ov.hidden = false;
    const done = (v) => {
      ov.hidden = true;
      $("confirmOk").onclick = $("confirmCancel").onclick = ov.onclick = null;
      document.removeEventListener("keydown", onKey);
      resolve(v);
    };
    const onKey = (e) => {
      if (e.key === "Escape") done(false);
      if (e.key === "Enter") done(true);
    };
    $("confirmOk").onclick = () => done(true);
    $("confirmCancel").onclick = () => done(false);
    ov.onclick = (e) => { if (e.target === ov) done(false); };
    document.addEventListener("keydown", onKey);
    $("confirmOk").focus();
  });
}

// ---------- drawer ----------
async function openDrawer(a) {
  selected = a;
  $("drawer").hidden = false;
  $("dMsg").textContent = "";
  $("dMoreMenu").hidden = true;
  $("dName").textContent = a.name;
  renderDrawerRes(a);
  const d = await invoke("get_app_detail", { name: a.name, exe: a.exe });
  if (!selected || selected.key !== a.key) return;
  $("dAbout").textContent = d.about || t().aboutNone;
  $("dAct").innerHTML = [
    ["📷 " + t().camera, a.camera ? t().inUse : t().notUsed],
    ["🎙 " + t().mic, a.mic ? t().inUse : t().notUsed],
    ["🌐 " + t().network, a.net_conn ? `${a.net_conn} ${t().conns}` : t().notUsed],
    ["📍 " + t().location, t().unsupported],
  ].map(([k, v]) => `<div class="kv"><span>${k}</span><span>${v}</span></div>`).join("");
  $("dFile").innerHTML = [
    [t().name, a.name], [t().path, a.exe],
    [t().size, d.size_mb == null ? t().na : d.size_mb.toFixed(1) + " MB"],
    [t().modified, d.modified ? fmtDateTime(d.modified) : t().na],
    [t().package, d.package || t().na],
    [t().owner, a.owner], [t().processes, a.count + " (" + a.pids.join(", ") + ")"],
    [t().autostart, d.autostart ? t().yes : t().no],
  ].map(([k, v]) => `<div class="kv"><span>${k}</span><span>${escapeHtml(String(v))}</span></div>`).join("");
}
function renderDrawerRes(a) {
  const net = snap ? snap.sample : null;
  $("dRes").innerHTML = [
    [a.cpu.toFixed(1) + "%", "CPU"],
    [a.mem_mb >= 1024 ? (a.mem_mb / 1024).toFixed(1) + " GB" : Math.round(a.mem_mb) + " MB", "Mem"],
    [fmtBytes(a.disk_bps), t().diskIo],
    [a.net_conn + " " + t().conns, t().network],
    [net ? net.net_down.toFixed(1) + " Mbps" : t().na, t().download + " (total)"],
    [net ? net.net_up.toFixed(1) + " Mbps" : t().na, t().upload + " (total)"],
  ].map(([v, k]) => `<div class="resBox"><b>${v}</b><span>${k}</span></div>`).join("");
}
$("dClose").addEventListener("click", () => { $("drawer").hidden = true; selected = null; });
$("dMore").addEventListener("click", () => { $("dMoreMenu").hidden = !$("dMoreMenu").hidden; });
async function drawerAction(fn, title, item) {
  $("dMsg").textContent = "";
  progShow(title || t().taskDone, item || "");
  try {
    const msg = await fn();
    $("dMsg").style.color = "var(--muted)";
    $("dMsg").textContent = msg;
    toast(msg || t().taskDone);
  } catch (e) {
    $("dMsg").style.color = "var(--danger)";
    $("dMsg").textContent = String(e);
    toast(t().taskFailed + e);
  } finally { progHide(); }
  refreshEvents();
}
$("dKill").addEventListener("click", async () => {
  if (!selected) return;
  const a = selected;
  if (!(await confirmDialog(t().killConfirm(a.name, a.count)))) return;
  $("dMsg").textContent = "";
  try {
    progShow(t().taskKill, `${a.name} (${a.count})`, a.count);
    const msg = await invoke("kill_app", { pids: a.pids, name: a.name, exe: a.exe, force: false });
    progHide();
    $("dMsg").style.color = "var(--muted)";
    $("dMsg").textContent = msg;
    toast(msg || t().taskDone);
  } catch (e) {
    progHide();
    const text = String(e);
    if (text.includes("강제 종료(-9)가 필요합니다") &&
        await confirmDialog(t().forceKillConfirm(a.name))) {
      try {
        progShow(t().taskKill, `${a.name} (${a.count})`, a.count);
        const msg = await invoke("kill_app", { pids: a.pids, name: a.name, exe: a.exe, force: true });
        progHide();
        $("dMsg").style.color = "var(--muted)";
        $("dMsg").textContent = msg;
        toast(msg || t().taskDone);
      } catch (e2) {
        progHide();
        $("dMsg").style.color = "var(--danger)";
        $("dMsg").textContent = String(e2);
        toast(t().taskFailed + e2);
      }
    } else {
      $("dMsg").style.color = "var(--danger)";
      $("dMsg").textContent = text;
      toast(t().taskFailed + text);
    }
  }
  refreshEvents();
  await tick(); // 목록 즉시 갱신
  if (selected && snap && !snap.apps.find((x) => x.key === a.key)) {
    $("dMsg").style.color = "var(--muted)";
    if (!$("dMsg").textContent) $("dMsg").textContent = t().killedGone;
    selected = null;
    $("drawer").hidden = true;
  }
});
$("dDisable").addEventListener("click", async () => {
  if (!selected || !(await confirmDialog(t().disableConfirm(selected.name)))) return;
  const a = selected;
  drawerAction(() => invoke("disable_app_cmd", { name: a.name, exe: a.exe }), t().taskDisable, a.name);
});
$("dBlock").addEventListener("click", async () => {
  if (!selected || !(await confirmDialog(t().blockConfirm(selected.name)))) return;
  const a = selected;
  drawerAction(() => invoke("block_app_cmd", { name: a.name, exe: a.exe }), t().taskBlock, a.name);
});
$("dOpenLoc").addEventListener("click", () => {
  if (selected) drawerAction(() => invoke("open_location", { exe: selected.exe }), t().taskOpen, selected.exe);
});
$("dCopyPath").addEventListener("click", async () => {
  if (!selected) return;
  await navigator.clipboard.writeText(selected.exe);
  $("dMsg").textContent = t().copied;
});
$("dNiceApply").addEventListener("click", () => {
  if (!selected) return;
  const a = selected;
  drawerAction(() => invoke("set_nice_cmd", { pids: a.pids, nice: Number($("dNice").value) }), t().taskNice, a.name);
});

// ---------- events ----------
async function refreshEvents() {
  const ev = await invoke("get_events");
  $("eventBadge").hidden = !ev.length;
  $("eventBadge").textContent = ev.length;
  $("eventList").innerHTML = ev.length
    ? ev.map((e) => `<div class="eventRow"><time>${fmtDateTime(e.ts)}</time>
        <span class="kind">${escapeHtml(e.kind)}</span><span>${escapeHtml(e.message)}</span></div>`).join("")
    : `<div class="empty">${t().noEvents}</div>`;
}
$("clearEvents").addEventListener("click", async () => {
  progShow(t().taskClear, "");
  try { await invoke("clear_events"); toast(t().taskDone); }
  catch (e) { toast(t().taskFailed + e); }
  finally { progHide(); }
  refreshEvents();
});

// ---------- navigation / controls ----------
document.querySelectorAll("#bottomNav button").forEach((b) =>
  b.addEventListener("click", () => {
    document.querySelectorAll("#bottomNav button").forEach((x) => x.classList.toggle("active", x === b));
    for (const v of ["monitor", "info", "processes", "ports", "services", "apps", "custom", "events"])
      $("view-" + v).hidden = v !== b.dataset.view;
    if (b.dataset.view === "events") refreshEvents();
    if (b.dataset.view === "info") { renderInfo(); refreshExtra(true); }
    if (b.dataset.view === "processes") renderProcesses();
    if (b.dataset.view === "services") refreshServices();
    if (b.dataset.view === "ports") refreshPorts();
    if (b.dataset.view === "monitor") { drawGraph(); drawOverview(); drawTempStrip(); }
  }));
$("settingsBtn").addEventListener("click", () =>
  document.querySelector('#bottomNav button[data-view="custom"]').click());
$("search").addEventListener("input", renderList);
$("search2").addEventListener("input", renderApps);
$("sortSel").addEventListener("change", () => { renderList(); renderApps(); });
$("actFilter").addEventListener("change", renderApps);
$("disabledBtn").addEventListener("click", () => {
  disabledOnly = !disabledOnly;
  $("disabledBtn").classList.toggle("active", disabledOnly);
  $("appsNote").textContent = t().disabledNote;
});
$("periodSel").addEventListener("change", () => { drawGraph(); drawOverview(); drawTempStrip(); });
$("scrub").addEventListener("input", () => {
  const pct = Number($("scrub").value);
  if (pct >= 100) {
    scrubEnd = null; $("liveBtn").hidden = true; $("scrubTime").textContent = "";
  } else {
    const all = mergedSamples();
    const from = all.length ? all[0].ts : 0, end = Math.floor(Date.now() / 1000);
    scrubEnd = Math.round(from + (end - from) * pct / 100);
    $("liveBtn").hidden = false;
    $("liveBtn").textContent = t().live;
    $("scrubTime").textContent = fmtTime(scrubEnd);
  }
  drawGraph(); drawTempStrip();
});
$("liveBtn").addEventListener("click", () => {
  scrubEnd = null; $("scrub").value = 100;
  $("liveBtn").hidden = true; $("scrubTime").textContent = "";
  drawGraph(); drawTempStrip();
});
$("themeSel").addEventListener("change", () => { settings.theme = $("themeSel").value; saveSettings(); });
$("langBtn").addEventListener("click", () => {
  settings.lang = settings.lang === "ko" ? "en" : "ko";
  saveSettings().then(() => { renderPills(); renderList(); renderApps(); });
});
$("cSave").addEventListener("click", async () => {
  settings.theme = $("cTheme").value;
  settings.lang = $("cLang").value;
  settings.refresh_sec = Math.max(1, Number($("cRefresh").value) || 1);
  settings.period_hours = Number($("cPeriod").value);
  settings.cpu_alert = Number($("cCpuAlert").value) || 90;
  settings.temp_alert = Number($("cTempAlert").value) || 85;
  settings.mem_alert = Number($("cMemAlert").value) || 90;
  settings.disk_alert = Number($("cDiskAlert").value) || 90;
  settings.battery_alert = Number($("cBatteryAlert").value) || 20;
  settings.notify = $("cNotify").checked;
  $("periodSel").value = String(settings.period_hours);
  await saveSettings();
  $("cMsg").textContent = t().saved;
  toast(t().saved);
  renderPills(); renderList(); renderApps();
});
window.addEventListener("resize", () => {
  if (settings.mini) drawMiniSpark();
  else { drawGraph(); drawOverview(); drawTempStrip(); }
});

// ---------- v3 미니 창 ----------
function applyMiniUI() {
  document.body.classList.toggle("mini", !!settings.mini);
  $("miniView").hidden = !settings.mini;
  $("pinBtn").classList.toggle("active", !!settings.mini_always_on_top);
  if (settings.mini) renderMini();
  restartTimer();
}
async function setMini(mini) {
  settings = await invoke("set_mini_mode", { mini });
  applyMiniUI();
  if (!mini) { drawGraph(); drawOverview(); drawTempStrip(); }
}
$("miniBtn").addEventListener("click", () => setMini(true));
const _mb2=$("miniBtn2"); if(_mb2) _mb2.addEventListener("click", () => setMini(true));
$("expandBtn").addEventListener("click", (e) => { e.stopPropagation(); setMini(false); });
$("pinBtn").addEventListener("click", async (e) => {
  e.stopPropagation();
  settings = await invoke("set_mini_always_on_top", { enabled: !settings.mini_always_on_top });
  applyMiniUI();
});
$("miniView").addEventListener("dblclick", (e) => {
  if (e.target.closest("button")) return;
  setMini(false);
});
function renderMini() {
  const s = snap && snap.sample;
  const na = `<span style="color:var(--muted);font-size:16px">${t().na}</span>`;
  const pct = (v) => v == null ? na : `${Math.round(v)}<small>%</small>`;
  const cpuAlert = s && s.cpu >= settings.cpu_alert;
  const tempAlert = s && s.temp != null && s.temp >= settings.temp_alert;
  const cells = [
    ["CPU", pct(s && s.cpu), cpuAlert],
    ["Memory", pct(s && s.mem), false],
    ["Disk", pct(s && s.disk), false],
    ["GPU", pct(s && s.gpu), false],
    ["Temperature", !s || s.temp == null ? na : `${Math.round(s.temp)}<small>°C</small>`, tempAlert],
    ["Network", !s ? na
      : `${s.net_down.toFixed(1)}<small>↓</small> ${s.net_up.toFixed(1)}<small>↑ Mbps</small>`, false],
  ];
  $("lgCpu").textContent = s ? `CPU ${Math.round(s.cpu)}%` : "CPU";
  $("lgMem").textContent = s ? `${t().memory} ${Math.round(s.mem)}%` : t().memory;
  $("miniGrid").innerHTML = cells.map(([label, val, alert]) =>
    `<div class="miniCell ${alert ? "alert" : ""}" data-tauri-drag-region>
       <span class="mLabel" data-tauri-drag-region>${label}</span>
       <span class="mVal" data-tauri-drag-region>${val}</span>
     </div>`).join("");
  // v5: 창 크기 변경 직후에는 캔버스 크기가 아직 0일 수 있어 레이아웃 뒤에 그린다
  requestAnimationFrame(drawMiniSpark);
}
function drawMiniSpark() {
  const cv = $("miniSpark"); if (!cv.clientWidth) return;
  const dpr = window.devicePixelRatio || 1;
  cv.width = cv.clientWidth * dpr; cv.height = cv.clientHeight * dpr;
  const ctx = cv.getContext("2d"); ctx.scale(dpr, dpr);
  const W = cv.clientWidth, H = cv.clientHeight;
  // 실제 시각 기준 최근 90초 창. 끝 시각을 소수 초로 잡아 선이 계속 흘러가게 한다
  const end = Math.max(Date.now() / 1000,
    miniSeries.length ? miniSeries[miniSeries.length - 1].ts : 0);
  const from = end - 90;
  const data = miniSeries.filter((p) => p.ts >= from && p.ts <= end);
  // 기준선 50%
  ctx.strokeStyle = cssVar("--line-soft"); ctx.lineWidth = 1;
  ctx.beginPath(); ctx.moveTo(0, H / 2); ctx.lineTo(W, H / 2); ctx.stroke();
  if (!data.length) return;
  const x = (ts) => W * (ts - from) / 90;
  const y = (v) => H - 3 - (H - 8) * Math.min(1, Math.max(0, v / 100));
  const line = (key, color, fill) => {
    ctx.beginPath();
    data.forEach((p, i) => {
      i === 0 ? ctx.moveTo(x(p.ts), y(p[key])) : ctx.lineTo(x(p.ts), y(p[key]));
    });
    ctx.strokeStyle = color; ctx.lineWidth = 2; ctx.stroke();
    if (data.length === 1) {
      ctx.beginPath(); ctx.arc(x(data[0].ts), y(data[0][key]), 3, 0, Math.PI * 2);
      ctx.fillStyle = color; ctx.fill();
    }
    if (fill && data.length > 1) {
      ctx.lineTo(x(data[data.length - 1].ts), H);
      ctx.lineTo(x(data[0].ts), H); ctx.closePath();
      ctx.globalAlpha = 0.14; ctx.fillStyle = color; ctx.fill(); ctx.globalAlpha = 1;
    }
  };
  line("mem", cssVar("--mem-line"), false); // 메모리 먼저, CPU를 위에
  line("cpu", cssVar("--cpu-line"), true);
  // 최신 점 표시 — 값이 같아도 새 점이 들어오는지 눈으로 확인된다
  const last = data[data.length - 1];
  for (const [key, color] of [["mem", cssVar("--mem-line")], ["cpu", cssVar("--cpu-line")]]) {
    ctx.beginPath();
    ctx.arc(Math.min(W - 3, x(last.ts)), y(last[key]), 3, 0, Math.PI * 2);
    ctx.fillStyle = color; ctx.fill();
  }
}


// ---------- v8 정보/프로세스/서비스 ----------
const fmtGB = (mb) => (mb / 1024).toFixed(1) + " GB";
const fmtUptime = (sec) => `${Math.floor(sec / 86400)}d ${Math.floor(sec % 86400 / 3600)}h ${Math.floor(sec % 3600 / 60)}m`;
function kvRows(rows) {
  return rows.map(([k, v]) => `<div class="kv"><span>${escapeHtml(k)}</span><span>${escapeHtml(String(v))}</span></div>`).join("");
}
async function refreshExtra(force) {
  if (!force && Date.now() - extraAt < 5000) return;
  extraAt = Date.now();
  try { extra = await invoke("get_system_extra"); renderInfoSections(); }
  catch (e) { $("infoMsg").textContent = String(e); }
}
function renderInfo() {
  if (!snap || !snap.info) return;
  const i = snap.info, s = snap.sample;
  const cards = [
    ["CPU", `${Math.round(s.cpu)}%`, `${i.cpu_model || ""} · ${i.cpu_cores} cores · load ${snap.load.map((v) => v.toFixed(2)).join(" ")}`],
    [t().memory, `${Math.round(s.mem)}%`, `${fmtGB(snap.mem_used_mb)} / ${fmtGB(snap.mem_total_mb)} · avail ${fmtGB(i.mem_available_mb)} · cache ${fmtGB(i.mem_cached_mb)} · swap ${fmtGB(i.swap_used_mb)} / ${fmtGB(i.swap_total_mb)}`],
    ["Disk (/)", `${Math.round(s.disk)}%`, `${snap.disk_used_gb.toFixed(1)} / ${snap.disk_total_gb.toFixed(1)} GB · R ${i.disk_read_mbps.toFixed(1)} MB/s · W ${i.disk_write_mbps.toFixed(1)} MB/s`],
    ["Network", `↓${s.net_down.toFixed(1)} ↑${s.net_up.toFixed(1)} Mbps`, `${(i.net_rx_bytes / 1e9).toFixed(1)} GB down · ${(i.net_tx_bytes / 1e9).toFixed(1)} GB up`],
    ["Temperature", s.temp == null ? t().na : `${Math.round(s.temp)}°C`, snap.temp_source || t().na],
    ["GPU", s.gpu == null ? t().na : `${Math.round(s.gpu)}%`, snap.gpu_name || t().na],
  ];
  $("infoCards").innerHTML =
    `<div class="infoMeta">${escapeHtml(i.hostname)} · ${escapeHtml(i.os_name)} · kernel ${escapeHtml(i.kernel)} · uptime ${fmtUptime(snap.uptime_sec)}</div>` +
    `<div class="infoGrid">${cards.map(([k, v, sub]) =>
      `<div class="infoCard"><span>${escapeHtml(k)}</span><b>${escapeHtml(v)}</b><small>${escapeHtml(sub)}</small></div>`).join("")}</div>` +
    `<div class="card"><h4>${t().perCore}</h4><div class="coreBars">${(i.cpu_per_core || []).map((v, idx) =>
      `<div class="coreBar"><span>${idx}</span><div class="barTrack"><div class="barFill" style="width:${Math.min(100, v)}%"></div></div><b>${Math.round(v)}%</b></div>`).join("")}</div></div>`;
  renderInfoSections();
}
function renderInfoSections() {
  if (!extra) return;
  const na = t().na;
  const bat = extra.batteries.length ? kvRows(extra.batteries.map((b) => [
    `🔋 ${b.name}${b.model ? " " + b.model : ""}`,
    `${b.percent == null ? na : Math.round(b.percent) + "%"} · ${b.status}` +
    (b.health_percent != null ? ` · health ${Math.round(b.health_percent)}%` : "") +
    (b.time_left_min != null ? ` · ${Math.floor(b.time_left_min / 60)}h ${Math.round(b.time_left_min % 60)}m` : "") +
    (b.power_w != null ? ` · ${b.power_w.toFixed(1)}W` : "")]))
    : `<div class="empty">${t().noBattery}</div>`;
  const mounts = extra.mounts.map((m) =>
    `<div class="mountRow"><span class="mountName" title="${escapeHtml(m.device)}">${escapeHtml(m.mount)}</span>
     <span class="mountMeta">${escapeHtml(m.fstype)} · ${m.used_gb.toFixed(1)} / ${m.total_gb.toFixed(1)} GB</span>
     <div class="barTrack"><div class="barFill ${m.pct >= (settings.disk_alert ?? 90) ? "hot" : ""}" style="width:${Math.min(100, m.pct)}%"></div></div>
     <b>${Math.round(m.pct)}%</b></div>`).join("");
  const sensors = extra.sensors.length ? kvRows(extra.sensors.map((x) =>
    [`${x.chip} · ${x.label}`, `${x.value.toFixed(x.kind === "fan" ? 0 : 1)} ${x.unit}`]))
    : `<div class="empty">${t().noSensors}</div>`;
  const ifaces = kvRows(extra.interfaces.map((x) => [
    `${x.wireless ? "📶" : "🌐"} ${x.name} (${x.state})`,
    `${x.ips.join(", ") || na} · ↓${(x.rx_bytes / 1e9).toFixed(2)}GB ↑${(x.tx_bytes / 1e9).toFixed(2)}GB` +
    (x.signal_dbm != null ? ` · ${x.signal_dbm} dBm` : "") + (x.mac ? ` · ${x.mac}` : "")]));
  const gpus = extra.gpus.length ? kvRows(extra.gpus.map((g) => [g.name,
    `${g.usage == null ? na : Math.round(g.usage) + "%"}` +
    (g.temp != null ? ` · ${Math.round(g.temp)}°C` : "") +
    (g.vram_total_mb != null ? ` · VRAM ${Math.round(g.vram_used_mb || 0)} / ${Math.round(g.vram_total_mb)} MB` : "") +
    (g.power_w != null ? ` · ${g.power_w.toFixed(1)}W` : "") +
    (g.clock_mhz != null ? ` · ${Math.round(g.clock_mhz)} MHz` : "")]))
    : `<div class="empty">${na}</div>`;
  const smart = smartDisks == null ? "" :
    `<div class="card"><h4>SMART</h4>${smartDisks.length ? kvRows(smartDisks.map((d) => [
      `${d.device} ${d.model} ${d.size}`,
      `${d.health}` + (d.temp_c != null ? ` · ${d.temp_c}°C` : "") +
      (d.power_on_hours != null ? ` · ${d.power_on_hours}h` : "") +
      (d.reallocated != null ? ` · realloc ${d.reallocated}` : "") +
      (d.note ? ` · ${d.note}` : "")])) : `<div class="empty">${na}</div>`}</div>`;
  $("infoSections").innerHTML =
    `<div class="card"><h4>${t().battery}</h4>${bat}</div>
     <div class="card"><h4>${t().allDisks}</h4>${mounts || `<div class="empty">${na}</div>`}</div>
     <div class="card"><h4>${t().sensors}</h4>${sensors}</div>
     <div class="card"><h4>${t().interfaces}</h4>${ifaces}</div>
     <div class="card"><h4>${t().gpuDetail}</h4>${gpus}</div>${smart}`;
}
$("infoRefreshBtn").addEventListener("click", () => { refreshExtra(true); refreshRam(true); refreshReclaim(); });
$("copySummaryBtn").addEventListener("click", async () => {
  const text = await invoke("get_summary");
  await navigator.clipboard.writeText(text);
  toast(t().summaryCopied);
});
async function exportHistory(format) {
  progShow("Export…", format);
  try { const msg = await invoke("export_history_cmd", { format }); toast(msg); $("infoMsg").textContent = msg; }
  catch (e) { toast(t().taskFailed + e); }
  finally { progHide(); }
  refreshEvents();
}
$("exportCsvBtn").addEventListener("click", () => exportHistory("csv"));
$("exportJsonBtn").addEventListener("click", () => exportHistory("json"));
$("smartBtn").addEventListener("click", async () => {
  progShow("SMART…", "");
  try { smartDisks = await invoke("get_smart"); renderInfoSections(); }
  catch (e) { toast(t().taskFailed + e); }
  finally { progHide(); }
});

// 프로세스: 검색·정렬·트리·일시정지/재개
function procRowHtml(p, depth) {
  const mem = p.mem_mb >= 1024 ? (p.mem_mb / 1024).toFixed(1) + " GB" : Math.round(p.mem_mb) + " MB";
  return `<div class="procRow" style="padding-left:${10 + depth * 22}px" title="${escapeHtml(p.exe)}">
    <span class="procName">${depth ? "└ " : ""}${escapeHtml(p.name)}</span>
    <span class="procMeta">PID ${p.pid} · PPID ${p.ppid} · ${escapeHtml(p.owner)} · ${escapeHtml(p.state)} · nice ${p.nice}</span>
    <span class="spacer"></span>
    <span class="procVal">${p.cpu.toFixed(1)}%</span><span class="procVal">${mem}</span>
    <span class="procVal">${fmtBytes(p.disk_bps)}</span><span class="procVal">🌐${p.net_conn}</span>
    <button data-proc-act="${p.state === "T" ? "cont" : "stop"}" data-pid="${p.pid}">${p.state === "T" ? t().resume : t().pause}</button>
    <button data-proc-kill="${p.pid}" data-proc-name="${escapeHtml(p.name)}" data-proc-exe="${escapeHtml(p.exe)}">Kill</button>
  </div>`;
}
function renderProcesses() {
  if (!snap) return;
  const q = $("search3").value.trim().toLowerCase();
  let list = (snap.processes || []).filter((p) =>
    !q || p.name.toLowerCase().includes(q) || p.exe.toLowerCase().includes(q) ||
    String(p.pid) === q || p.owner.toLowerCase().includes(q));
  const mode = $("procSort").value;
  const sorters = { cpu: (a, b) => b.cpu - a.cpu, mem: (a, b) => b.mem_mb - a.mem_mb,
    disk: (a, b) => (b.disk_bps || 0) - (a.disk_bps || 0), net: (a, b) => b.net_conn - a.net_conn,
    pid: (a, b) => a.pid - b.pid, name: (a, b) => a.name.localeCompare(b.name) };
  list = [...list].sort(sorters[mode] || sorters.cpu);
  if (window.__procSortAsc) list.reverse();
  $("procCount").textContent = `${list.length} / ${(snap.processes || []).length}`;
  const el = $("procList");
  const keep = el.scrollTop;
  if (procTree && !q) {
    const byPid = new Map(list.map((p) => [p.pid, p]));
    const children = new Map();
    for (const p of list) {
      const parent = byPid.has(p.ppid) ? p.ppid : 0;
      if (!children.has(parent)) children.set(parent, []);
      children.get(parent).push(p);
    }
    const seen = new Set(); let html = "";
    const walk = (pid, depth) => {
      for (const p of (children.get(pid) || [])) {
        if (seen.has(p.pid)) continue;
        seen.add(p.pid);
        html += procRowHtml(p, depth);
        walk(p.pid, depth + 1);
      }
    };
    walk(0, 0);
    el.innerHTML = html || `<div class="empty">—</div>`;
  } else {
    el.innerHTML = list.slice(0, 200).map((p) => procRowHtml(p, 0)).join("") || `<div class="empty">—</div>`;
  }
  el.scrollTop = keep;
  el.querySelectorAll("[data-proc-act]").forEach((b) => b.addEventListener("click", async () => {
    try { toast(await invoke("process_signal_cmd", { pid: Number(b.dataset.pid), action: b.dataset.procAct })); }
    catch (e) { toast(t().taskFailed + e); }
    tick();
  }));
  el.querySelectorAll("[data-proc-kill]").forEach((b) => b.addEventListener("click", async () => {
    if (!(await confirmDialog(t().killConfirm(b.dataset.procName, 1)))) return;
    try {
      toast(await invoke("kill_app", { pids: [Number(b.dataset.procKill)],
        name: b.dataset.procName, exe: b.dataset.procExe, force: false }));
    } catch (e) { toast(t().taskFailed + e); }
    refreshEvents(); tick();
  }));
}
$("search3").addEventListener("input", renderProcesses);
$("procSort").addEventListener("change", renderProcesses);
$("procSortDir").addEventListener("click", () => { window.__procSortAsc = !window.__procSortAsc; $("procSortDir").textContent = window.__procSortAsc ? "▲" : "▼"; renderProcesses(); });
$("procTreeBtn").addEventListener("click", () => {
  procTree = !procTree;
  $("procTreeBtn").classList.toggle("active", procTree);
  $("procTreeBtn").textContent = procTree ? t().flat : t().tree;
  renderProcesses();
});

// 서비스·자동시작
async function refreshServices() {
  progShow(t().services + "…", "");
  try {
    [services, autostarts] = await Promise.all([invoke("get_services"), invoke("get_autostart")]);
    renderServices();
  } catch (e) { $("svcMsg").textContent = String(e); }
  finally { progHide(); }
}
function renderServices() {
  const q = $("search4").value.trim().toLowerCase();
  const scope = $("svcScope").value, filter = $("svcFilter").value;
  const list = services.filter((s) =>
    (scope === "all" || s.scope === scope) &&
    (!q || s.unit.toLowerCase().includes(q) || s.description.toLowerCase().includes(q)) &&
    (filter === "all" || (filter === "active" && s.active === "active") ||
     (filter === "failed" && s.active === "failed") || (filter === "enabled" && s.enabled === "enabled")));
  $("svcList").innerHTML = list.slice(0, 400).map((s) =>
    `<div class="svcRow" title="${escapeHtml(s.description)}">
      <span class="svcName">${escapeHtml(s.unit)}</span>
      <span class="badge">${s.scope}</span>
      <span class="svcState ${s.active === "failed" ? "failed" : s.active === "active" ? "active" : ""}">${escapeHtml(s.active)}/${escapeHtml(s.sub)}${s.enabled ? " · " + escapeHtml(s.enabled) : ""}</span>
      <span class="svcDesc">${escapeHtml(s.description)}</span><span class="spacer"></span>
      ${s.active === "active"
        ? `<button data-svc="stop" data-scope="${s.scope}" data-unit="${escapeHtml(s.unit)}">${t().stop}</button>
           <button data-svc="restart" data-scope="${s.scope}" data-unit="${escapeHtml(s.unit)}">${t().restart}</button>`
        : `<button data-svc="start" data-scope="${s.scope}" data-unit="${escapeHtml(s.unit)}">${t().start}</button>`}
      ${s.enabled === "enabled"
        ? `<button data-svc="disable" data-scope="${s.scope}" data-unit="${escapeHtml(s.unit)}">${t().disable}</button>`
        : `<button data-svc="enable" data-scope="${s.scope}" data-unit="${escapeHtml(s.unit)}">${t().enable}</button>`}
    </div>`).join("") || `<div class="empty">—</div>`;
  $("autoList").innerHTML = autostarts.map((a) =>
    `<div class="svcRow" title="${escapeHtml(a.exec)}">
      <span class="svcName">${escapeHtml(a.name)}</span>
      <span class="badge">${a.source}</span>
      <span class="svcDesc">${escapeHtml(a.file)} · ${escapeHtml(a.exec)}</span><span class="spacer"></span>
      <button data-auto="${escapeHtml(a.file)}" data-enable="${a.enabled ? "0" : "1"}">${a.enabled ? t().off : t().on}</button>
    </div>`).join("") || `<div class="empty">—</div>`;
  document.querySelectorAll("[data-svc]").forEach((b) => b.addEventListener("click", async () => {
    if (!(await confirmDialog(`${b.dataset.unit} — ${b.dataset.svc}?`))) return;
    progShow(t().services + "…", b.dataset.unit);
    try { toast(await invoke("service_action_cmd",
      { scope: b.dataset.scope, unit: b.dataset.unit, action: b.dataset.svc })); }
    catch (e) { $("svcMsg").textContent = String(e); toast(t().taskFailed + e); }
    finally { progHide(); }
    refreshEvents(); refreshServices();
  }));
  document.querySelectorAll("[data-auto]").forEach((b) => b.addEventListener("click", async () => {
    try { toast(await invoke("autostart_toggle_cmd",
      { file: b.dataset.auto, enable: b.dataset.enable === "1" })); }
    catch (e) { toast(t().taskFailed + e); }
    refreshEvents(); refreshServices();
  }));
}
$("search4").addEventListener("input", renderServices);
$("svcScope").addEventListener("change", renderServices);
$("svcFilter").addEventListener("change", renderServices);
$("svcRefreshBtn").addEventListener("click", refreshServices);

// ---------- main loop ----------
async function tick() {
  if (ticking) return; // v4: 이전 snapshot이 안 끝났으면 겹쳐 부르지 않는다
  ticking = true;
  try {
    snap = await invoke("get_snapshot");
    const s = snap.sample;
    // v4: 미니 CPU·메모리 실제 시각 시리즈 (같은 초는 교체)
    const pt = { ts: s.ts, cpu: s.cpu, mem: s.mem };
    if (miniSeries.length && miniSeries[miniSeries.length - 1].ts === s.ts)
      miniSeries[miniSeries.length - 1] = pt; else miniSeries.push(pt);
    if (miniSeries.length > 240) miniSeries.splice(0, miniSeries.length - 200);
    // v4: 큰 그래프 1초 실시간 점 (최근 1시간)
    if (liveTail.length && liveTail[liveTail.length - 1].ts === s.ts)
      liveTail[liveTail.length - 1] = s; else liveTail.push(s);
    if (liveTail.length > 3700) liveTail.splice(0, liveTail.length - 3600);
    if (!history.length || s.ts - history[history.length - 1].ts >= 5) {
      history.push(s);
      const cutoff = s.ts - 24 * 3600;
      if (history.length > 20000) history.splice(0, history.length - 17280);
    }
    if (settings.mini) { renderMini(); return; }
    renderPills();
    if (!$("view-monitor").hidden) { if (scrubEnd == null) { drawGraph(); drawTempStrip(); } drawOverview(); }
    if (!$("view-monitor").hidden) renderList();
    if (!$("view-apps").hidden) renderApps();
    if (!$("view-info").hidden) { renderInfo(); refreshExtra(false); refreshRam(false); }
    if (!$("view-processes").hidden) renderProcesses();
    if (!$("view-monitor").hidden) refreshHw();
    if (selected && !$("drawer").hidden) {
      const fresh = snap.apps.find((a) => a.key === selected.key);
      if (fresh) { selected = fresh; renderDrawerRes(fresh); }
    }
  } catch (e) { console.error(e); } finally { ticking = false; }
}
function restartTimer() {
  if (timer) clearInterval(timer);
  const sec = settings.mini ? 1 : Math.max(1, settings.refresh_sec);
  timer = setInterval(tick, sec * 1000);
}

(async function init() {
  for (const sel of [$("themeSel"), $("cTheme")])
    sel.innerHTML = THEMES.map(([v, label]) => `<option value="${v}">${label}</option>`).join("");
  settings = await invoke("get_settings");
  history = await invoke("get_history");
  $("cRefresh").value = settings.refresh_sec;
  $("cCpuAlert").value = settings.cpu_alert;
  $("cTempAlert").value = settings.temp_alert;
  $("cMemAlert").value = settings.mem_alert ?? 90;
  $("cDiskAlert").value = settings.disk_alert ?? 90;
  $("cBatteryAlert").value = settings.battery_alert ?? 20;
  $("cNotify").checked = settings.notify !== false;
  $("cPeriod").value = String(settings.period_hours);
  $("periodSel").value = String(settings.period_hours);
  miniSeries = history.filter((h) => h.ts >= Math.floor(Date.now() / 1000) - 180)
    .map((h) => ({ ts: h.ts, cpu: h.cpu, mem: h.mem }));
  applyThemeLang();
  applyMiniUI();
  await tick();
  refreshEvents();
  restartTimer();
})();


// ---------- 실제 RAM 사용량 Top 10 (PSS) + 안 쓰는 캐시 회수 10분마다 ----------
const RAM_T = {
  en: {
    title: "Real RAM usage Top 10 (PSS)",
    note: "PSS splits shared pages between processes, so this is the RAM each app actually holds (RSS sums double-count shared libraries). Grouped by executable.",
    now: "Reclaim now",
    turnOn: "Reclaim every 10 min: turn on",
    turnOff: "Reclaim every 10 min: turn off (remove)",
    statusOn: "Auto reclaim ON — every 10 minutes (systemd timer, runs even when this app is closed)",
    statusOff: "Auto reclaim OFF — turn it on and approve once; after that it runs every 10 minutes without asking again",
    last: "last", next: "next",
    confirmOn: "Install the 10-minute auto reclaim? It runs sync + drop_caches=3 now and every 10 minutes (systemd timer). One admin approval window will appear; no password is stored. You can remove it here anytime.",
    confirmOff: "Remove the 10-minute auto reclaim timer completely?",
    procs: (n) => `${n} process${n > 1 ? "es" : ""}`,
    summary: (used, total, avail, cache) =>
      `Used ${used} / ${total} · available ${avail} · cache ${cache}`,
    fallback: (n) => n > 0
      ? `${n} process(es) could not be read via smaps (owned by another user), so RSS was used for those instead of PSS.`
      : "All processes measured by PSS.",
    empty: "No process RAM measured yet.",
  },
  ko: {
    title: "실제 RAM 사용량 Top 10 (PSS 기준)",
    note: "PSS는 공유 페이지를 프로세스끼리 나눠 센 실제 점유량이에요 (RSS를 더하면 공유 라이브러리가 중복 계산돼요). 실행파일 단위로 묶었습니다.",
    now: "지금 회수",
    turnOn: "10분마다 자동 회수 켜기",
    turnOff: "10분마다 자동 회수 끄기 (제거)",
    statusOn: "자동 회수 켜짐 — 10분마다 실행 (systemd 타이머, 앱을 닫아도 돕니다)",
    statusOff: "자동 회수 꺼짐 — 켜고 한 번만 승인하면 이후 10분마다 묻지 않고 실행돼요",
    last: "마지막", next: "다음",
    confirmOn: "10분마다 자동 회수를 설치할까요? 지금 한 번, 이후 10분마다 sync + drop_caches=3 을 실행합니다 (systemd 타이머). 관리자 승인 창이 한 번 뜨고, 비밀번호는 저장하지 않아요. 여기서 언제든 제거할 수 있어요.",
    confirmOff: "10분마다 자동 회수 타이머를 완전히 제거할까요?",
    procs: (n) => `프로세스 ${n}개`,
    summary: (used, total, avail, cache) =>
      `사용 ${used} / ${total} · 사용 가능 ${avail} · 캐시 ${cache}`,
    fallback: (n) => n > 0
      ? `프로세스 ${n}개는 smaps를 읽을 수 없어(다른 사용자 소유) PSS 대신 RSS로 계산했어요.`
      : "전부 PSS로 측정했어요.",
    empty: "아직 측정된 프로세스 RAM이 없어요.",
  },
};
const rt = () => RAM_T[settings.lang === "ko" ? "ko" : "en"];
let ramAt = 0;
let reclaimSt = null;
const fmtRamMB = (mb) => mb >= 1024 ? (mb / 1024).toFixed(2) + " GB" : Math.round(mb) + " MB";

function renderRamLabels() {
  if (!$("ramTitle")) return;
  $("ramTitle").textContent = rt().title;
  $("ramNote").textContent = rt().note;
  $("reclaimNowBtn").textContent = rt().now;
  $("reclaimToggleBtn").textContent =
    reclaimSt && reclaimSt.installed ? rt().turnOff : rt().turnOn;
  if (reclaimSt) {
    let s = reclaimSt.installed && reclaimSt.enabled ? rt().statusOn : rt().statusOff;
    if (reclaimSt.last_trigger) s += ` · ${rt().last}: ${reclaimSt.last_trigger}`;
    if (reclaimSt.next_elapse) s += ` · ${rt().next}: ${reclaimSt.next_elapse}`;
    if (reclaimSt.detail) s += ` · ${reclaimSt.detail}`;
    $("reclaimStatus").textContent = s;
  }
}
function renderRamTop(top) {
  const list = $("ramTopList");
  if (!list || !top) return;
  list.textContent = "";
  const sum = document.createElement("p");
  sum.className = "ramSummary";
  sum.textContent = rt().summary(fmtRamMB(top.used_mb), fmtRamMB(top.total_mb),
    fmtRamMB(top.available_mb), fmtRamMB(top.cached_mb));
  list.appendChild(sum);
  if (!top.entries || !top.entries.length) {
    const e = document.createElement("div");
    e.className = "ramEmpty"; e.textContent = rt().empty;
    list.appendChild(e);
  }
  const max = top.entries && top.entries.length ? top.entries[0].pss_mb : 1;
  (top.entries || []).forEach((e, i) => {
    const row = document.createElement("div");
    row.className = "ramRow";
    const rank = document.createElement("span"); rank.className = "ramRank";
    rank.textContent = String(i + 1);
    const name = document.createElement("span"); name.className = "ramName";
    name.textContent = e.name; name.title = e.exe || e.name;
    const cnt = document.createElement("span"); cnt.className = "ramCount";
    cnt.textContent = rt().procs(e.count);
    const track = document.createElement("div"); track.className = "ramTrack";
    const fill = document.createElement("div"); fill.className = "ramFill";
    fill.style.width = Math.max(1, Math.min(100, e.pss_mb / max * 100)) + "%";
    track.appendChild(fill);
    const val = document.createElement("b"); val.className = "ramVal";
    val.textContent = `${fmtRamMB(e.pss_mb)} · ${e.pct_total.toFixed(1)}%`;
    val.title = `PSS ${fmtRamMB(e.pss_mb)} / RSS ${fmtRamMB(e.rss_mb)}`;
    row.append(rank, name, cnt, track, val);
    list.appendChild(row);
  });
  $("ramFallback").textContent = rt().fallback(top.fallback_processes || 0);
}
async function refreshRam(force) {
  if (!$("ramTitle")) return;
  renderRamLabels();
  if (!force && Date.now() - ramAt < 5000) return;
  ramAt = Date.now();
  try {
    const top = await invoke("get_ram_top10");
    if (top) renderRamTop(top);
  } catch (e) { $("ramFallback").textContent = String(e); }
}
async function refreshReclaim() {
  try {
    const st = await invoke("get_reclaim_status");
    if (st) { reclaimSt = st; renderRamLabels(); }
  } catch (e) { /* 상태 조회 실패는 화면을 막지 않는다 */ }
}
async function reclaimAction(cmd) {
  progShow(rt().title, cmd === "reclaim_now_cmd" ? rt().now : "");
  try {
    const msg = await invoke(cmd);
    if (msg) toast(msg);
  } catch (e) { toast(String(e)); }
  finally { progHide(); }
  await refreshReclaim();
  await refreshRam(true);
}
if ($("reclaimNowBtn")) {
  $("reclaimNowBtn").addEventListener("click", () => reclaimAction("reclaim_now_cmd"));
  $("reclaimToggleBtn").addEventListener("click", async () => {
    const on = reclaimSt && reclaimSt.installed;
    if (!(await confirmDialog(on ? rt().confirmOff : rt().confirmOn))) return;
    reclaimAction(on ? "reclaim_remove_cmd" : "reclaim_install_cmd");
  });
  refreshReclaim();
}

// ---------- ports (SystemInformer 통합 v12) ----------
let portRows = [], portSortKey = "port", portSortAsc = true;
async function refreshPorts() {
  try { portRows = await invoke("get_ports"); renderPorts(); }
  catch (e) { toast(t().taskFailed + e); }
}
function renderPorts() {
  const q = $("searchPort").value.trim().toLowerCase();
  let list = portRows.filter((p) =>
    (!$("listenOnly").checked || p.state === "LISTEN" || p.state === "UNCONN") &&
    (!q || `${p.port} ${p.proto} ${p.pid} ${p.name} ${p.cmd} ${p.local} ${p.state}`.toLowerCase().includes(q)));
  const k = portSortKey;
  list = [...list].sort((a, b) => {
    const x = a[k], y = b[k];
    const r = (typeof x === "number") ? x - y : String(x).localeCompare(String(y));
    return portSortAsc ? r : -r;
  });
  $("portCount").textContent = `${list.length} / ${portRows.length}`;
  document.querySelectorAll("[data-psort]").forEach((th) => {
    th.textContent = th.textContent.replace(/ [▲▼]$/, "") + (th.dataset.psort === k ? (portSortAsc ? " ▲" : " ▼") : "");
  });
   $("portBody").innerHTML = list.slice(0, 300).map((p) => `<tr>
    <td><b>${p.port}</b></td><td>${p.proto}</td><td>${escapeHtml(p.local)}</td><td>${escapeHtml(p.remote)}</td>
    <td>${escapeHtml(p.state)}</td><td>${p.pid || "-"}</td><td><b>${escapeHtml(p.name)}</b></td>
    <td class="portCmd">${escapeHtml(p.cmd)}</td>
    <td>${p.pid > 1 ? `<button data-port-kill="${p.pid}" data-port-name="${escapeHtml(p.name)}" data-force="0">종료</button>
      <button class="forceKill" data-port-kill="${p.pid}" data-port-name="${escapeHtml(p.name)}" data-force="1">강제 종료</button>` : ""}</td></tr>`).join("")
    || `<tr><td colspan="9">—</td></tr>`;
  $("portBody").querySelectorAll("[data-port-kill]").forEach((b) => b.addEventListener("click", async () => {
    const force = b.dataset.force === "1";
    if (!(await confirmDialog(`${b.dataset.portName} (PID ${b.dataset.portKill}) 를 ${force ? "강제 종료" : "종료"}할까요?`))) return;
    try { toast(await invoke("kill_port_process", { pid: Number(b.dataset.portKill), force })); }
    catch (e) { toast(t().taskFailed + e); }
    setTimeout(refreshPorts, 600);
  }));
}
document.querySelectorAll("[data-psort]").forEach((th) => th.addEventListener("click", () => {
  if (portSortKey === th.dataset.psort) portSortAsc = !portSortAsc;
  else { portSortKey = th.dataset.psort; portSortAsc = true; }
  renderPorts();
}));
let __portDeb; $("searchPort").addEventListener("input", () => { clearTimeout(__portDeb); __portDeb = setTimeout(renderPorts, 150); });
$("listenOnly").addEventListener("change", renderPorts);
$("portRefresh").addEventListener("click", refreshPorts);

// ---------- CPU/GPU/디스크 온도 + 네트워크 현황 (v14) ----------
let hwPrev = null, hwLast = 0;
async function refreshHw() {
  const now = Date.now(); if (now - hwLast < 2000) return; hwLast = now;
  try {
    const hw = await invoke("get_hw_status");
    const top = (kind) => hw.temps.filter((x) => x.kind === kind).sort((a, b) => b.celsius - a.celsius)[0];
    const fmtT = (x) => x ? `${Math.round(x.celsius)}°C <small>${escapeHtml(x.name)} ${escapeHtml(x.label)}</small>` : "없음";
    const disks = hw.temps.filter((x) => x.kind === "디스크");
    const rate = (cur, prev, dt) => dt > 0 && prev != null ? Math.max(0, (cur - prev) * 8 / dt / 1e6) : 0;
    const nets = hw.ifaces.map((i) => {
      const p = hwPrev && hwPrev.ifaces.find((x) => x.name === i.name);
      const dt = hwPrev ? hw.ts - hwPrev.ts : 0;
      const down = rate(i.rx_bytes, p && p.rx_bytes, dt), up = rate(i.tx_bytes, p && p.tx_bytes, dt);
      return `<div class="hwNet"><b>${escapeHtml(i.name)}</b> ${i.state === "up" ? "연결됨" : escapeHtml(i.state)}${i.link_mbps > 0 ? ` · 링크 ${i.link_mbps} Mbps` : ""}
        · ↓ <b>${down.toFixed(1)} Mbps</b> ↑ <b>${up.toFixed(1)} Mbps</b>
        · 누적 ↓${(i.rx_bytes / 1e9).toFixed(2)}GB ↑${(i.tx_bytes / 1e9).toFixed(2)}GB · 오류 ${i.errors}</div>`;
    }).join("");
    $("hwStrip").innerHTML = `
      <div class="hwCard"><span>CPU 온도</span><b>${fmtT(top("CPU"))}</b></div>
      <div class="hwCard"><span>GPU 온도</span><b>${fmtT(top("GPU"))}</b></div>
      <div class="hwCard"><span>디스크 온도</span><b>${disks.length ? disks.map((d) => `${Math.round(d.celsius)}°C <small>${escapeHtml(d.name)}</small>`).join(" · ") : "센서 없음"}</b></div>
      <div class="hwCard hwWide"><span>네트워크 속도·현황</span>${nets || "<b>인터페이스 없음</b>"}</div>`;
    hwPrev = hw;
  } catch (e) { /* 온도/네트워크 실패가 전체 화면을 막지 않게 */ }
}
