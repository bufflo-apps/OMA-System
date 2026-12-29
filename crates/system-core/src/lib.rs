//! OMA-System core: Linux 실측 파싱·프로세스 그룹핑·이력·이벤트.
//! Tauri 없이 테스트 가능하게 분리했다. 없는 값은 지어내지 않고 None/미지원으로 둔다.
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub mod extra;
pub use extra::*;
pub mod memory;
pub use memory::*;

pub fn now_ts() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

// ---------- 데이터 ----------
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TopApp { pub name: String, pub cpu: f64 }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Sample {
    pub ts: i64,
    pub cpu: f64,            // %
    pub mem: f64,            // %
    pub disk: f64,           // 루트 파일시스템 사용 %
    pub gpu: Option<f64>,    // % (미지원이면 None)
    pub temp: Option<f64>,   // °C (센서 없으면 None)
    pub net_down: f64,       // Mbps
    pub net_up: f64,         // Mbps
    pub top: Vec<TopApp>,    // 그때 CPU 상위 앱 (툴팁용)
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppGroup {
    pub key: String,
    pub name: String,
    pub exe: String,
    pub owner: String,
    pub group: String,       // system / user / snap / flatpak / home
    pub count: usize,
    pub pids: Vec<i32>,
    pub cpu: f64,            // %
    pub mem_mb: f64,
    pub disk_bps: Option<f64>,
    pub net_conn: usize,     // 열린 네트워크 소켓 수 (확인되는 것만)
    pub camera: bool,
    pub mic: bool,
    pub badges: Vec<String>, // home / deleted 등 확인 가능한 표시만
    pub spark: Vec<f64>,
}

/// v8: OMA-SystemInfo에서 통합한 상세 정보
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SysInfo {
    pub hostname: String, pub os_name: String, pub kernel: String,
    pub cpu_model: String, pub cpu_cores: usize, pub cpu_per_core: Vec<f64>,
    pub mem_available_mb: f64, pub mem_cached_mb: f64, pub mem_buffers_mb: f64,
    pub swap_total_mb: f64, pub swap_used_mb: f64,
    pub disk_read_mbps: f64, pub disk_write_mbps: f64,
    pub net_rx_bytes: u64, pub net_tx_bytes: u64,
}

/// v8: 프로세스 단위 행 (트리·검색·정렬용)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProcRow {
    pub pid: i32, pub ppid: i32, pub name: String, pub exe: String,
    pub owner: String, pub state: String, pub nice: i32,
    pub cpu: f64, pub mem_mb: f64, pub disk_bps: Option<f64>,
    pub net_conn: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Snapshot {
    pub sample: Sample,
    pub apps: Vec<AppGroup>,
    pub gpu_name: Option<String>,
    pub temp_source: Option<String>,
    pub mem_total_mb: f64,
    pub mem_used_mb: f64,
    pub disk_total_gb: f64,
    pub disk_used_gb: f64,
    pub load: [f64; 3],
    pub uptime_sec: u64,
    #[serde(default)]
    pub info: SysInfo,
    #[serde(default)]
    pub processes: Vec<ProcRow>,
}

fn default_true() -> bool { true }
fn default_mem_alert() -> f64 { 90.0 }
fn default_disk_alert() -> f64 { 90.0 }
fn default_battery_alert() -> f64 { 20.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub lang: String,
    pub refresh_sec: u64,
    pub period_hours: f64,
    pub cpu_alert: f64,
    pub temp_alert: f64,
    // v8 임계값 알림 (옛 settings.json에도 기본값으로 읽힌다)
    #[serde(default = "default_mem_alert")]
    pub mem_alert: f64,
    #[serde(default = "default_disk_alert")]
    pub disk_alert: f64,
    #[serde(default = "default_battery_alert")]
    pub battery_alert: f64,
    #[serde(default = "default_true")]
    pub notify: bool,
    // v3 미니 창 (옛 settings.json에 없어도 기본값으로 읽힌다)
    #[serde(default)]
    pub mini: bool,
    #[serde(default = "default_true")]
    pub mini_always_on_top: bool,
    #[serde(default)]
    pub mini_x: Option<i32>,
    #[serde(default)]
    pub mini_y: Option<i32>,
    #[serde(default)]
    pub normal_x: Option<i32>,
    #[serde(default)]
    pub normal_y: Option<i32>,
    #[serde(default)]
    pub normal_w: Option<f64>,
    #[serde(default)]
    pub normal_h: Option<f64>,
}
impl Default for Settings {
    fn default() -> Self {
        Self { theme: "lavender".into(), lang: "en".into(), refresh_sec: 1,
               period_hours: 3.0, cpu_alert: 90.0, temp_alert: 85.0,
               mem_alert: 90.0, disk_alert: 90.0, battery_alert: 20.0, notify: true,
               mini: false, mini_always_on_top: true,
               mini_x: None, mini_y: None,
               normal_x: None, normal_y: None, normal_w: None, normal_h: None }
    }
}

/// 미니 창 크기: 원래 창의 가로·세로 절반(=면적 약 1/4)을 기준으로 하되,
/// 숫자 6개와 스파크라인이 들어가는 범위(320~460 × 240~360)로 제한한다.
pub fn mini_size(normal_w: f64, normal_h: f64) -> (f64, f64) {
    ((normal_w / 2.0).clamp(320.0, 460.0), (normal_h / 2.0).clamp(240.0, 360.0))
}

/// 미니 숫자 경고 색 여부 (CPU·온도 임계값 기준). (cpu경고, 온도경고)
pub fn mini_alerts(cpu: f64, temp: Option<f64>, cpu_alert: f64, temp_alert: f64) -> (bool, bool) {
    (cpu >= cpu_alert, temp.map(|t| t >= temp_alert).unwrap_or(false))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event { pub ts: i64, pub kind: String, pub message: String }

// ---------- /proc 파싱 (순수 함수) ----------
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CpuTimes { pub total: u64, pub idle: u64 }

pub fn parse_cpu_stat(text: &str) -> Option<CpuTimes> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("cpu ") {
            let v: Vec<u64> = rest.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            if v.len() < 5 { return None; }
            let total: u64 = v.iter().sum();
            let idle = v[3] + v[4]; // idle + iowait
            return Some(CpuTimes { total, idle });
        }
    }
    None
}

pub fn cpu_percent(prev: CpuTimes, cur: CpuTimes) -> f64 {
    let dt = cur.total.saturating_sub(prev.total);
    if dt == 0 { return 0.0; }
    let di = cur.idle.saturating_sub(prev.idle);
    (100.0 * (1.0 - di as f64 / dt as f64)).clamp(0.0, 100.0)
}

/// (전체 MB, 사용 MB, 사용 %)
pub fn parse_meminfo(text: &str) -> (f64, f64, f64) {
    let mut total = 0f64; let mut avail = 0f64;
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("MemTotal:") => total = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
            Some("MemAvailable:") => avail = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
            _ => {}
        }
    }
    if total <= 0.0 { return (0.0, 0.0, 0.0); }
    let used = (total - avail).max(0.0);
    (total / 1024.0, used / 1024.0, 100.0 * used / total)
}

pub fn parse_cpu_lines(text: &str) -> Vec<(String, CpuTimes)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let Some(name) = it.next() else { continue };
        if name != "cpu" && !(name.len() > 3 && name.starts_with("cpu")
            && name[3..].chars().all(|c| c.is_ascii_digit())) { continue; }
        let v: Vec<u64> = it.filter_map(|s| s.parse().ok()).collect();
        if v.len() < 5 { continue; }
        out.push((name.to_string(), CpuTimes { total: v.iter().sum(), idle: v[3] + v[4] }));
    }
    out
}

/// (available MB, cached MB, buffers MB, swap total MB, swap used MB)
pub fn parse_meminfo_detail(text: &str) -> (f64, f64, f64, f64, f64) {
    let (mut avail, mut cached, mut buffers, mut swap_total, mut swap_free) =
        (0f64, 0f64, 0f64, 0f64, 0f64);
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let kb = |it: &mut std::str::SplitWhitespace|
            it.next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0;
        match it.next() {
            Some("MemAvailable:") => avail = kb(&mut it),
            Some("Cached:") => cached = kb(&mut it),
            Some("Buffers:") => buffers = kb(&mut it),
            Some("SwapTotal:") => swap_total = kb(&mut it),
            Some("SwapFree:") => swap_free = kb(&mut it),
            _ => {}
        }
    }
    (avail, cached, buffers, swap_total, (swap_total - swap_free).max(0.0))
}

pub fn parse_cpu_model(text: &str) -> String {
    for key in ["model name", "Model", "Hardware"] {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim() == key && !v.trim().is_empty() { return v.trim().to_string(); }
            }
        }
    }
    String::new()
}

pub fn parse_os_release(text: &str) -> String {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
            return rest.trim().trim_matches('"').to_string();
        }
    }
    String::new()
}

/// 루프백 제외 (수신 바이트, 송신 바이트) 합계
pub fn parse_net_dev(text: &str) -> (u64, u64) {
    let (mut rx, mut tx) = (0u64, 0u64);
    for line in text.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else { continue };
        if iface.trim() == "lo" { continue; }
        let v: Vec<u64> = rest.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if v.len() >= 9 { rx += v[0]; tx += v[8]; }
    }
    (rx, tx)
}

/// 디스크 전체 (읽은 섹터, 쓴 섹터) — 파티션 중복 제외를 위해 디스크 이름만
pub fn parse_diskstats(text: &str) -> (u64, u64) {
    let (mut rd, mut wr) = (0u64, 0u64);
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 10 { continue; }
        let name = f[2];
        let is_disk = (name.starts_with("sd") || name.starts_with("vd") || name.starts_with("xvd"))
            && name.chars().last().map(|c| c.is_ascii_alphabetic()).unwrap_or(false)
            || (name.starts_with("nvme") && name.contains('n') && !name.contains('p'))
            || (name.starts_with("mmcblk") && !name.contains('p'));
        if !is_disk { continue; }
        rd += f[5].parse::<u64>().unwrap_or(0);
        wr += f[9].parse::<u64>().unwrap_or(0);
    }
    (rd, wr)
}

pub fn parse_hwmon_temp(milli: &str) -> Option<f64> {
    milli.trim().parse::<f64>().ok().map(|v| v / 1000.0).filter(|v| *v > 0.0 && *v < 150.0)
}

#[derive(Debug, Clone, Default)]
pub struct ProcInfo {
    pub pid: i32,
    pub ppid: i32,
    pub comm: String,
    pub exe: String,
    pub uid: u32,
    pub cpu_ticks: u64, // utime+stime
    pub rss_mb: f64,
    pub io_bytes: Option<u64>,
    pub camera: bool,
    pub mic: bool,
    pub net_conn: usize,
    pub state: String,
    pub nice: i32,
}

/// /proc/<pid>/stat 파싱. comm에 괄호·공백이 있어도 마지막 ')' 기준으로 자른다.
pub fn parse_proc_stat(text: &str) -> Option<(i32, String, i32, u64)> {
    parse_proc_stat_full(text).map(|(pid, comm, ppid, ticks, _, _)| (pid, comm, ppid, ticks))
}

/// (pid, comm, ppid, ticks, state, nice)
pub fn parse_proc_stat_full(text: &str) -> Option<(i32, String, i32, u64, String, i32)> {
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    let pid: i32 = text[..open].trim().parse().ok()?;
    let comm = text[open + 1..close].to_string();
    let rest: Vec<&str> = text[close + 1..].split_whitespace().collect();
    // rest[0]=state, rest[1]=ppid, rest[11]=utime, rest[12]=stime (필드 14,15)
    // rest[15]=priority, rest[16]=nice (필드 18,19)
    if rest.len() < 13 { return None; }
    let ppid: i32 = rest[1].parse().ok()?;
    let utime: u64 = rest[11].parse().ok()?;
    let stime: u64 = rest[12].parse().ok()?;
    let nice: i32 = rest.get(16).and_then(|v| v.parse().ok()).unwrap_or(0);
    Some((pid, comm, ppid, utime + stime, rest[0].to_string(), nice))
}

pub fn parse_status(text: &str) -> (u32, f64) {
    let (mut uid, mut rss_kb) = (0u32, 0f64);
    for line in text.lines() {
        if let Some(r) = line.strip_prefix("Uid:") {
            uid = r.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
        } else if let Some(r) = line.strip_prefix("VmRSS:") {
            rss_kb = r.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        }
    }
    (uid, rss_kb / 1024.0)
}

pub fn owner_name(uid: u32, passwd: &str) -> String {
    for line in passwd.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 3 && f[2].parse::<u32>().ok() == Some(uid) { return f[0].to_string(); }
    }
    uid.to_string()
}

pub fn group_of(exe: &str, home: &str) -> &'static str {
    let e = exe.trim_end_matches(" (deleted)");
    if e.contains("/snap/") { "snap" }
    else if e.contains("/flatpak/") || e.contains("/.local/share/flatpak/") { "flatpak" }
    else if !home.is_empty() && e.starts_with(home) { "home" }
    else if e.starts_with("/usr/") || e.starts_with("/bin/") || e.starts_with("/sbin/")
        || e.starts_with("/lib") || e.starts_with("/opt/") { "system" }
    else { "user" }
}

/// 프로세스들을 실행파일 단위 앱으로 묶는다. cpu_map: pid -> CPU%
pub fn group_processes(
    procs: &[ProcInfo],
    cpu_map: &HashMap<i32, f64>,
    disk_map: &HashMap<i32, f64>,
    passwd: &str,
    home: &str,
    sparks: &HashMap<String, Vec<f64>>,
) -> Vec<AppGroup> {
    let mut map: HashMap<String, AppGroup> = HashMap::new();
    for p in procs {
        if p.exe.is_empty() { continue; } // 커널 스레드 제외
        let key = p.exe.clone();
        let name = Path::new(p.exe.trim_end_matches(" (deleted)"))
            .file_name().map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| p.comm.clone());
        let g = map.entry(key.clone()).or_insert_with(|| AppGroup {
            key: key.clone(), name, exe: p.exe.clone(),
            owner: owner_name(p.uid, passwd),
            group: group_of(&p.exe, home).to_string(),
            spark: sparks.get(&key).cloned().unwrap_or_default(),
            ..Default::default()
        });
        g.count += 1;
        g.pids.push(p.pid);
        g.cpu += cpu_map.get(&p.pid).copied().unwrap_or(0.0);
        g.mem_mb += p.rss_mb;
        if let Some(d) = disk_map.get(&p.pid) {
            g.disk_bps = Some(g.disk_bps.unwrap_or(0.0) + d);
        }
        g.net_conn += p.net_conn;
        g.camera |= p.camera;
        g.mic |= p.mic;
        if p.exe.ends_with(" (deleted)") && !g.badges.iter().any(|b| b == "deleted") {
            g.badges.push("deleted".into());
        }
        if g.group == "home" && !g.badges.iter().any(|b| b == "home") {
            g.badges.push("home".into());
        }
    }
    let mut apps: Vec<AppGroup> = map.into_values().collect();
    apps.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));
    apps
}

// ---------- Kill 검증 ----------
pub const CORE_NAMES: &[&str] = &[
    "systemd", "init", "kthreadd", "dbus-daemon", "systemd-journald",
    "systemd-udevd", "systemd-logind", "NetworkManager", "sshd",
];

/// Ok(경고문구 Option) / Err(거부 이유)
pub fn validate_kill(pid: i32, name: &str, exe: &str, own_pid: i32) -> Result<Option<String>, String> {
    if pid <= 1 { return Err(format!("PID {pid}는 시스템 핵심이라 종료할 수 없습니다.")); }
    if pid == own_pid { return Err("OMA-System 자신은 종료할 수 없습니다.".into()); }
    if exe.is_empty() { return Err("커널 스레드는 종료할 수 없습니다.".into()); }
    let base = Path::new(exe.trim_end_matches(" (deleted)"))
        .file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| name.to_string());
    if CORE_NAMES.contains(&base.as_str()) {
        return Ok(Some(format!("{base}는 시스템 핵심 프로세스입니다. 종료하면 시스템이 불안정해질 수 있습니다.")));
    }
    Ok(None)
}

// ---------- 이력 ----------
pub const HISTORY_KEEP_SEC: i64 = 24 * 3600;

pub fn prune_history(samples: &mut Vec<Sample>, now: i64) {
    samples.retain(|s| s.ts >= now - HISTORY_KEEP_SEC);
}

pub fn history_range(samples: &[Sample], from: i64, to: i64) -> Vec<Sample> {
    samples.iter().filter(|s| s.ts >= from && s.ts <= to).cloned().collect()
}

pub fn save_history(path: &Path, samples: &[Sample]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    let mut out = String::new();
    for s in samples {
        if let Ok(line) = serde_json::to_string(s) { out.push_str(&line); out.push('\n'); }
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, out)?;
    std::fs::rename(&tmp, path)
}

pub fn append_history(path: &Path, s: &Sample) -> std::io::Result<()> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "{}", serde_json::to_string(s).unwrap_or_default())
}

pub fn load_history(path: &Path) -> Vec<Sample> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let mut v: Vec<Sample> = text.lines()
        .filter_map(|l| serde_json::from_str(l).ok()).collect();
    v.sort_by_key(|s| s.ts);
    v
}

// ---------- 실측 수집 ----------
fn read(p: &str) -> String { std::fs::read_to_string(p).unwrap_or_default() }

pub fn read_temp() -> (Option<f64>, Option<String>) {
    let base = Path::new("/sys/class/hwmon");
    let Ok(entries) = std::fs::read_dir(base) else { return (None, None) };
    let mut best: Option<(i32, f64, String)> = None; // (우선순위, 온도, 이름)
    for e in entries.flatten() {
        let dir = e.path();
        let name = read(&dir.join("name").to_string_lossy()).trim().to_string();
        let prio = match name.as_str() {
            "coretemp" | "k10temp" | "zenpower" | "cpu_thermal" => 3,
            "acpitz" => 2,
            _ => 1,
        };
        if let Ok(files) = std::fs::read_dir(&dir) {
            for f in files.flatten() {
                let fname = f.file_name().to_string_lossy().to_string();
                if fname.starts_with("temp") && fname.ends_with("_input") {
                    if let Some(t) = parse_hwmon_temp(&read(&f.path().to_string_lossy())) {
                        let better = match &best {
                            None => true,
                            Some((p, bt, _)) => prio > *p || (prio == *p && t > *bt),
                        };
                        if better { best = Some((prio, t, name.clone())); }
                    }
                }
            }
        }
    }
    match best { Some((_, t, n)) => (Some(t), Some(n)), None => (None, None) }
}

pub fn read_gpu() -> (Option<f64>, Option<String>, Option<f64>) {
    // NVIDIA
    if let Ok(out) = std::process::Command::new("nvidia-smi")
        .args(["--query-gpu=utilization.gpu,temperature.gpu,name", "--format=csv,noheader,nounits"])
        .output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().next() {
                let f: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if f.len() >= 3 {
                    return (f[0].parse().ok(), Some(f[2].to_string()), f[1].parse().ok());
                }
            }
        }
    }
    // AMD sysfs
    if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
        for e in entries.flatten() {
            let busy = e.path().join("device/gpu_busy_percent");
            if let Ok(v) = std::fs::read_to_string(&busy) {
                if let Ok(pct) = v.trim().parse::<f64>() {
                    return (Some(pct), Some("AMD GPU".into()), None);
                }
            }
        }
    }
    (None, None, None) // Intel 등은 사용률 실측 방법이 없어 미지원으로 둔다
}

/// (사용 %, 전체 GB, 사용 GB) — df 실측
pub fn read_disk_root() -> (f64, f64, f64) {
    if let Ok(out) = std::process::Command::new("df").args(["-P", "-k", "/"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = text.lines().nth(1) {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() >= 5 {
                let total_kb: f64 = f[1].parse().unwrap_or(0.0);
                let used_kb: f64 = f[2].parse().unwrap_or(0.0);
                let pct: f64 = f[4].trim_end_matches('%').parse().unwrap_or(0.0);
                return (pct, total_kb / 1_048_576.0, used_kb / 1_048_576.0);
            }
        }
    }
    (0.0, 0.0, 0.0)
}

fn socket_inodes() -> HashSet<String> {
    let mut set = HashSet::new();
    for f in ["/proc/net/tcp", "/proc/net/tcp6", "/proc/net/udp", "/proc/net/udp6"] {
        for line in read(f).lines().skip(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() > 9 { set.insert(cols[9].to_string()); }
        }
    }
    set
}

pub fn read_processes() -> Vec<ProcInfo> {
    let inodes = socket_inodes();
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else { return out };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(pid) = name.parse::<i32>() else { continue };
        let dir = e.path();
        let Some((_, comm, ppid, ticks, state, nice)) =
            parse_proc_stat_full(&read(&dir.join("stat").to_string_lossy())) else { continue };
        let exe = std::fs::read_link(dir.join("exe"))
            .map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let (uid, rss_mb) = parse_status(&read(&dir.join("status").to_string_lossy()));
        let io_bytes = {
            let t = read(&dir.join("io").to_string_lossy());
            let mut sum: Option<u64> = None;
            for line in t.lines() {
                if let Some(r) = line.strip_prefix("read_bytes:").or(line.strip_prefix("write_bytes:")) {
                    let v: u64 = r.trim().parse().unwrap_or(0);
                    sum = Some(sum.unwrap_or(0) + v);
                }
            }
            sum
        };
        let (mut camera, mut mic, mut net_conn) = (false, false, 0usize);
        if let Ok(fds) = std::fs::read_dir(dir.join("fd")) {
            for fd in fds.flatten() {
                if let Ok(target) = std::fs::read_link(fd.path()) {
                    let t = target.to_string_lossy();
                    if t.starts_with("/dev/video") { camera = true; }
                    else if t.starts_with("/dev/snd/") { mic = true; }
                    else if let Some(inode) = t.strip_prefix("socket:[").and_then(|s| s.strip_suffix(']')) {
                        if inodes.contains(inode) { net_conn += 1; }
                    }
                }
            }
        }
        out.push(ProcInfo { pid, ppid, comm, exe, uid, cpu_ticks: ticks, rss_mb,
                            io_bytes, camera, mic, net_conn, state, nice });
    }
    out
}

const CLK_TCK: f64 = 100.0; // Linux USER_HZ (대부분 100)

pub struct Sampler {
    prev_cpu: Option<CpuTimes>,
    prev_net: Option<(u64, u64)>,
    // v4: 경과시간은 초 단위 ts가 아니라 실제 Instant로 잰다
    // (호출이 겹치거나 늦어져도 네트워크·프로세스 %가 왜곡되지 않게)
    prev_instant: Option<Instant>,
    prev_ticks: HashMap<i32, u64>,
    prev_io: HashMap<i32, u64>,
    sparks: HashMap<String, Vec<f64>>,
    passwd: String,
    home: String,
    gpu_cache: (i64, Option<f64>, Option<String>, Option<f64>),
    prev_cores: Vec<CpuTimes>,
    prev_disk: Option<(u64, u64)>,
    hostname: String, os_name: String, kernel: String, cpu_model: String,
}

impl Default for Sampler { fn default() -> Self { Self::new() } }

impl Sampler {
    pub fn new() -> Self {
        Self {
            prev_cpu: None, prev_net: None, prev_instant: None,
            prev_ticks: HashMap::new(), prev_io: HashMap::new(),
            sparks: HashMap::new(),
            passwd: read("/etc/passwd"),
            home: std::env::var("HOME").unwrap_or_default(),
            gpu_cache: (0, None, None, None),
            prev_cores: Vec::new(), prev_disk: None,
            hostname: read("/proc/sys/kernel/hostname").trim().to_string(),
            os_name: parse_os_release(&read("/etc/os-release")),
            kernel: read("/proc/sys/kernel/osrelease").trim().to_string(),
            cpu_model: parse_cpu_model(&read("/proc/cpuinfo")),
        }
    }

    pub fn snapshot(&mut self) -> Snapshot {
        let ts = now_ts();
        let now_instant = Instant::now();
        let elapsed = self.prev_instant
            .map(|p| now_instant.duration_since(p).as_secs_f64())
            .filter(|e| *e >= 0.05)
            .unwrap_or(1.0);

        let stat_text = read("/proc/stat");
        let cpu_lines = parse_cpu_lines(&stat_text);
        let cur_cpu = cpu_lines.first().map(|(_, t)| *t)
            .unwrap_or_else(|| parse_cpu_stat(&stat_text).unwrap_or_default());
        let cpu = self.prev_cpu.map(|p| cpu_percent(p, cur_cpu)).unwrap_or(0.0);
        self.prev_cpu = Some(cur_cpu);
        let cores_now: Vec<CpuTimes> = cpu_lines.iter().skip(1).map(|(_, t)| *t).collect();
        let cpu_per_core: Vec<f64> = if self.prev_cores.len() == cores_now.len() {
            self.prev_cores.iter().zip(cores_now.iter())
                .map(|(p, c)| cpu_percent(*p, *c)).collect()
        } else { vec![0.0; cores_now.len()] };
        let cpu_cores = cores_now.len();
        self.prev_cores = cores_now;

        let meminfo_text = read("/proc/meminfo");
        let (mem_total, mem_used, mem_pct) = parse_meminfo(&meminfo_text);
        let (mem_avail, mem_cached, mem_buffers, swap_total, swap_used) =
            parse_meminfo_detail(&meminfo_text);
        let disk_sectors = parse_diskstats(&read("/proc/diskstats"));
        let (disk_read_mbps, disk_write_mbps) = match self.prev_disk {
            Some((prd, pwr)) => (
                disk_sectors.0.saturating_sub(prd) as f64 * 512.0 / elapsed / 1_000_000.0,
                disk_sectors.1.saturating_sub(pwr) as f64 * 512.0 / elapsed / 1_000_000.0,
            ),
            None => (0.0, 0.0),
        };
        self.prev_disk = Some(disk_sectors);
        let (disk_pct, disk_total, disk_used) = read_disk_root();

        let net = parse_net_dev(&read("/proc/net/dev"));
        let (net_down, net_up) = match self.prev_net {
            Some((prx, ptx)) => (
                net.0.saturating_sub(prx) as f64 * 8.0 / elapsed / 1_000_000.0,
                net.1.saturating_sub(ptx) as f64 * 8.0 / elapsed / 1_000_000.0,
            ),
            None => (0.0, 0.0),
        };
        self.prev_net = Some(net);

        // GPU는 nvidia-smi 호출 비용이 있어 2초 캐시
        if ts - self.gpu_cache.0 >= 2 {
            let (g, n, gt) = read_gpu();
            self.gpu_cache = (ts, g, n, gt);
        }
        let (gpu, gpu_name, gpu_temp) = (self.gpu_cache.1, self.gpu_cache.2.clone(), self.gpu_cache.3);
        let (mut temp, temp_source) = read_temp();
        if temp.is_none() { temp = gpu_temp; }

        let procs = read_processes();
        let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
        let mut cpu_map = HashMap::new();
        let mut disk_map = HashMap::new();
        for p in &procs {
            if let Some(prev) = self.prev_ticks.get(&p.pid) {
                let pct = (p.cpu_ticks.saturating_sub(*prev) as f64 / CLK_TCK) / elapsed * 100.0;
                cpu_map.insert(p.pid, (pct / ncpu).clamp(0.0, 100.0));
            }
            if let (Some(io), Some(prev)) = (p.io_bytes, self.prev_io.get(&p.pid)) {
                disk_map.insert(p.pid, io.saturating_sub(*prev) as f64 / elapsed);
            }
        }
        self.prev_ticks = procs.iter().map(|p| (p.pid, p.cpu_ticks)).collect();
        self.prev_io = procs.iter().filter_map(|p| p.io_bytes.map(|io| (p.pid, io))).collect();
        self.prev_instant = Some(now_instant);

        let mut apps = group_processes(&procs, &cpu_map, &disk_map, &self.passwd, &self.home, &self.sparks);
        // 장시간 실행 시 사라진 앱의 스파크 이력이 쌓이지 않게 현재 앱만 남긴다
        let live_keys: HashSet<&str> = apps.iter().map(|a| a.key.as_str()).collect();
        self.sparks.retain(|k, _| live_keys.contains(k.as_str()));
        for a in &apps {
            let s = self.sparks.entry(a.key.clone()).or_default();
            s.push(a.cpu);
            if s.len() > 30 { s.remove(0); }
        }
        for a in &mut apps {
            a.spark = self.sparks.get(&a.key).cloned().unwrap_or_default();
        }

        let top: Vec<TopApp> = apps.iter().take(5)
            .map(|a| TopApp { name: a.name.clone(), cpu: a.cpu }).collect();

        let load_text = read("/proc/loadavg");
        let lf: Vec<f64> = load_text.split_whitespace().take(3)
            .filter_map(|s| s.parse().ok()).collect();
        let uptime = read("/proc/uptime").split_whitespace().next()
            .and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0) as u64;

        let processes: Vec<ProcRow> = procs.iter().map(|p| ProcRow {
            pid: p.pid, ppid: p.ppid,
            name: if p.exe.is_empty() { p.comm.clone() } else {
                Path::new(p.exe.trim_end_matches(" (deleted)")).file_name()
                    .map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| p.comm.clone())
            },
            exe: p.exe.clone(), owner: owner_name(p.uid, &self.passwd),
            state: p.state.clone(), nice: p.nice,
            cpu: cpu_map.get(&p.pid).copied().unwrap_or(0.0),
            mem_mb: p.rss_mb, disk_bps: disk_map.get(&p.pid).copied(),
            net_conn: p.net_conn,
        }).collect();

        Snapshot {
            info: SysInfo {
                hostname: self.hostname.clone(), os_name: self.os_name.clone(),
                kernel: self.kernel.clone(), cpu_model: self.cpu_model.clone(),
                cpu_cores, cpu_per_core,
                mem_available_mb: mem_avail, mem_cached_mb: mem_cached,
                mem_buffers_mb: mem_buffers, swap_total_mb: swap_total,
                swap_used_mb: swap_used, disk_read_mbps, disk_write_mbps,
                net_rx_bytes: net.0, net_tx_bytes: net.1,
            },
            processes,
            sample: Sample { ts, cpu, mem: mem_pct, disk: disk_pct, gpu, temp,
                             net_down, net_up, top },
            apps, gpu_name, temp_source,
            mem_total_mb: mem_total, mem_used_mb: mem_used,
            disk_total_gb: disk_total, disk_used_gb: disk_used,
            load: [lf.first().copied().unwrap_or(0.0),
                   lf.get(1).copied().unwrap_or(0.0),
                   lf.get(2).copied().unwrap_or(0.0)],
            uptime_sec: uptime,
        }
    }
}

// ---------- 앱 상세 / 동작 ----------
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppDetail {
    pub name: String,
    pub exe: String,
    pub about: Option<String>,
    pub package: Option<String>,
    pub desktop_file: Option<String>,
    pub size_mb: Option<f64>,
    pub modified: Option<i64>,
    pub autostart: bool,
    pub systemd_unit: Option<String>,
}

pub fn find_desktop(exe: &str) -> Option<(PathBuf, String, String)> {
    let base = Path::new(exe.trim_end_matches(" (deleted)"))
        .file_name()?.to_string_lossy().to_string();
    let home = std::env::var("HOME").unwrap_or_default();
    for dir in [format!("{home}/.local/share/applications"),
                "/usr/share/applications".into(),
                "/var/lib/flatpak/exports/share/applications".into(),
                format!("{home}/.local/share/flatpak/exports/share/applications")] {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().map(|x| x != "desktop").unwrap_or(true) { continue; }
            let text = read(&p.to_string_lossy());
            let mut exec = ""; let mut name = ""; let mut comment = "";
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("Exec=") { exec = v; }
                else if let Some(v) = line.strip_prefix("Name=") { if name.is_empty() { name = v; } }
                else if let Some(v) = line.strip_prefix("Comment=") { comment = v; }
            }
            let exec_base = exec.split_whitespace().next().unwrap_or("");
            let exec_name = Path::new(exec_base).file_name()
                .map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if exec_name == base || exec_base == exe {
                return Some((p, name.to_string(), comment.to_string()));
            }
        }
    }
    None
}

pub fn package_of(exe: &str) -> Option<String> {
    for (cmd, args) in [("dpkg", vec!["-S", exe]), ("pacman", vec!["-Qo", exe])] {
        if let Ok(out) = std::process::Command::new(cmd).args(&args).output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(first) = text.lines().next() {
                    return Some(first.trim().to_string());
                }
            }
        }
    }
    None
}

pub fn app_detail(name: &str, exe: &str) -> AppDetail {
    let clean = exe.trim_end_matches(" (deleted)");
    let meta = std::fs::metadata(clean).ok();
    let desktop = find_desktop(exe);
    let home = std::env::var("HOME").unwrap_or_default();
    let autostart = desktop.as_ref().map(|(p, _, _)| {
        let fname = p.file_name().unwrap_or_default();
        Path::new(&format!("{home}/.config/autostart")).join(fname).exists()
            || Path::new("/etc/xdg/autostart").join(fname).exists()
    }).unwrap_or(false);
    let systemd_unit = find_user_unit(name);
    AppDetail {
        name: name.to_string(),
        exe: exe.to_string(),
        about: desktop.as_ref().map(|(_, n, c)| {
            if c.is_empty() { n.clone() } else { format!("{n} — {c}") }
        }).filter(|s| !s.is_empty()),
        package: package_of(clean),
        desktop_file: desktop.map(|(p, _, _)| p.to_string_lossy().to_string()),
        size_mb: meta.as_ref().map(|m| m.len() as f64 / 1_048_576.0),
        modified: meta.and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        autostart,
        systemd_unit,
    }
}

pub fn find_user_unit(name: &str) -> Option<String> {
    let out = std::process::Command::new("systemctl")
        .args(["--user", "list-unit-files", "--no-legend", "--plain"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let lower = name.to_lowercase();
    for line in text.lines() {
        let unit = line.split_whitespace().next().unwrap_or("");
        if unit.to_lowercase().contains(&lower) && unit.ends_with(".service") {
            return Some(unit.to_string());
        }
    }
    None
}

/// Disable: 자동시작 .desktop을 사용자 폴더에 Hidden=true로 복사하거나,
/// 사용자 systemd 서비스가 있으면 mask. 둘 다 없으면 이유를 돌려준다.
pub fn disable_app(name: &str, exe: &str) -> Result<String, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME을 알 수 없습니다.".to_string())?;
    if let Some((desktop, _, _)) = find_desktop(exe) {
        let fname = desktop.file_name().ok_or("desktop 파일 이름 오류")?.to_os_string();
        let user_auto = Path::new(&home).join(".config/autostart").join(&fname);
        let sys_auto = Path::new("/etc/xdg/autostart").join(&fname);
        if user_auto.exists() || sys_auto.exists() {
            let src = if user_auto.exists() { &user_auto } else { &sys_auto };
            let mut text = read(&src.to_string_lossy());
            if !text.contains("Hidden=") {
                text.push_str("\nHidden=true\nX-GNOME-Autostart-enabled=false\n");
            } else {
                text = text.replace("Hidden=false", "Hidden=true");
            }
            if let Some(parent) = user_auto.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&user_auto, text).map_err(|e| e.to_string())?;
            return Ok(format!("자동시작을 껐습니다: {}", user_auto.display()));
        }
    }
    if let Some(unit) = find_user_unit(name) {
        let out = std::process::Command::new("systemctl")
            .args(["--user", "mask", "--now", &unit]).output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            return Ok(format!("사용자 서비스 {unit}를 mask 했습니다."));
        }
        return Err(format!("systemctl mask 실패: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Err("자동시작 항목도 사용자 systemd 서비스도 찾지 못해 비활성화할 대상이 없습니다. 지금 실행 중인 프로세스를 끄려면 Kill을 쓰세요.".into())
}

/// Block: 네트워크 차단은 관리자 권한이 필요하다. 가짜로 된 척하지 않고
/// 필요한 명령을 정확히 안내한다. root로 실행 중일 때만 nft 규칙을 적용한다.
pub fn block_app(name: &str, exe: &str) -> Result<String, String> {
    let uid = read("/proc/self/status");
    let (my_uid, _) = parse_status(&uid);
    let rule = format!(
        "sudo nft add table inet bufflosystem 2>/dev/null; \
         sudo nft 'add chain inet bufflosystem output {{ type filter hook output priority 0; }}' 2>/dev/null; \
         sudo nft add rule inet bufflosystem output meta skuid != 0 socket cgroupv2 level 2 \"{}\" drop",
        name);
    if my_uid != 0 {
        return Err(format!(
            "네트워크 차단은 관리자(root) 권한이 필요합니다. OMA-System은 비밀번호를 묻거나 저장하지 않으므로 직접 적용하지 않았습니다. \
             앱 단위 차단은 cgroup 설정이 먼저 필요해서, 가장 확실한 방법은 방화벽 GUI(예: gufw)에서 {exe} 를 차단하거나, \
             터미널에서 다음을 검토 후 실행하는 것입니다:\n{rule}"));
    }
    Err("root 실행 상태에서도 cgroup 단위 규칙은 앱별 설정이 필요해 자동 적용하지 않았습니다.".into())
}

/// 프로세스가 아직 살아 있는지 /proc로 확인한다. 좀비(Z)·죽음(X)은 종료된 것으로 본다.
pub fn pid_alive(pid: i32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { return false };
    // comm에 괄호·공백이 있을 수 있어 마지막 ')' 뒤 첫 필드가 상태다
    match stat.rfind(')') {
        Some(i) => {
            let state = stat[i + 1..].split_whitespace().next().unwrap_or("");
            state != "Z" && state != "X" && state != "x"
        }
        None => false,
    }
}

pub fn kill_pids(pids: &[i32], name: &str, exe: &str, force: bool) -> Result<String, String> {
    let own = std::process::id() as i32;
    let mut warnings = Vec::new();
    for pid in pids {
        if let Some(w) = validate_kill(*pid, name, exe, own)? { warnings.push(w); }
    }
    let sig = if force { "-9" } else { "-TERM" };
    let mut sent: Vec<i32> = Vec::new();
    let mut errs = Vec::new();
    for pid in pids {
        match std::process::Command::new("kill").args([sig, &pid.to_string()]).output() {
            Ok(o) if o.status.success() => sent.push(*pid),
            Ok(o) => errs.push(format!("{pid}: {}", String::from_utf8_lossy(&o.stderr).trim())),
            Err(e) => errs.push(format!("{pid}: {e}")),
        }
    }
    if sent.is_empty() {
        return Err(format!("종료하지 못했습니다. {}", errs.join(" / ")));
    }
    // v5: 신호만 보내고 끝내지 않고 실제로 죽었는지 확인한다 (최대 약 1.5초)
    let mut still: Vec<i32> = sent.clone();
    for _ in 0..15 {
        still.retain(|pid| pid_alive(*pid));
        if still.is_empty() { break; }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    still.retain(|pid| pid_alive(*pid));
    if !still.is_empty() {
        if force {
            return Err(format!(
                "{name} 프로세스 {:?}에 강제 종료(-9)를 보냈지만 아직 실행 중입니다. 권한이나 커널 대기 상태를 확인하세요.",
                still));
        }
        return Err(format!(
            "{name} 프로세스 {:?}가 종료 신호(-TERM)를 받고도 아직 실행 중입니다. 강제 종료(-9)가 필요합니다.",
            still));
    }
    let mut msg = format!("{name} 프로세스 {}개를 종료했습니다. (신호 {sig}, 종료 확인됨)", sent.len());
    if !warnings.is_empty() { msg.push_str(&format!(" 주의: {}", warnings.join(" "))); }
    if !errs.is_empty() { msg.push_str(&format!(" 실패: {}", errs.join(" / "))); }
    Ok(msg)
}

pub fn set_nice(pids: &[i32], nice: i32) -> Result<String, String> {
    if !(-20..=19).contains(&nice) { return Err("nice 값은 -20~19 사이여야 합니다.".into()); }
    let mut done = 0; let mut errs = Vec::new();
    for pid in pids {
        match std::process::Command::new("renice")
            .args(["-n", &nice.to_string(), "-p", &pid.to_string()]).output() {
            Ok(o) if o.status.success() => done += 1,
            Ok(o) => errs.push(String::from_utf8_lossy(&o.stderr).trim().to_string()),
            Err(e) => errs.push(e.to_string()),
        }
    }
    if done == 0 {
        return Err(format!("우선순위를 바꾸지 못했습니다. {} (높은 우선순위는 관리자 권한이 필요할 수 있습니다)", errs.join(" / ")));
    }
    Ok(format!("프로세스 {done}개의 nice를 {nice}로 바꿨습니다."))
}

pub fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() { return PathBuf::from(x).join("bufflosystem"); }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".local/share/bufflosystem")
}
