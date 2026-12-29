//! v8: OMA-SystemInfo 통합 + 배터리·전체 디스크·센서·서비스·자동시작·SMART.
//! 없는 값은 None/빈 목록으로 두고 화면에서 없음으로 표시한다.
use crate::{now_ts, Sample, Settings, Snapshot};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

fn read(p: &Path) -> String { std::fs::read_to_string(p).unwrap_or_default() }
fn read_str(p: &str) -> String { std::fs::read_to_string(p).unwrap_or_default() }

// ---------- AppImage 자식 프로세스 환경 정리 (SystemInfo에서 가져옴) ----------
pub const CHILD_ENV_REMOVE: &[&str] = &[
    "APPDIR", "APPIMAGE", "ARGV0", "OWD", "LD_PRELOAD",
    "WEBKIT_EXEC_PATH", "GTK_PATH", "GTK_EXE_PREFIX",
    "GDK_PIXBUF_MODULEDIR", "GDK_PIXBUF_MODULE_FILE", "GIO_MODULE_DIR",
    "GSETTINGS_SCHEMA_DIR", "GST_PLUGIN_PATH", "GST_PLUGIN_SYSTEM_PATH",
];
pub fn clean_child_env<I>(vars: I) -> Vec<(String, String)>
where I: IntoIterator<Item = (String, String)> {
    let mut out = Vec::new();
    for (key, value) in vars {
        if CHILD_ENV_REMOVE.contains(&key.as_str()) { continue; }
        if ["LD_LIBRARY_PATH", "PATH", "XDG_DATA_DIRS"].contains(&key.as_str()) {
            let kept: Vec<&str> = value.split(':')
                .filter(|e| !e.is_empty() && !e.starts_with("/tmp/.mount_")).collect();
            if kept.is_empty() {
                if key == "PATH" { out.push((key, "/usr/local/bin:/usr/bin:/bin".into())); }
                continue;
            }
            out.push((key, kept.join(":")));
            continue;
        }
        out.push((key, value));
    }
    out
}
pub fn apply_child_env(cmd: &mut std::process::Command) {
    let vars = std::env::vars_os()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v.to_string_lossy().into_owned()));
    cmd.env_clear();
    for (k, v) in clean_child_env(vars) { cmd.env(k, v); }
}
pub fn run_cmd(cmd: &str, args: &[&str]) -> Result<String, String> {
    let mut c = std::process::Command::new(cmd);
    apply_child_env(&mut c);
    let out = c.args(args).output().map_err(|e| format!("{cmd} 실행 실패: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { format!("{cmd} 종료 코드 {:?}", out.status.code()) } else { err })
    }
}

// ---------- 데이터 ----------
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Battery {
    pub name: String, pub percent: Option<f64>, pub status: String,
    pub health_percent: Option<f64>, pub time_left_min: Option<f64>,
    pub power_w: Option<f64>, pub model: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Mount {
    pub device: String, pub fstype: String, pub mount: String,
    pub total_gb: f64, pub used_gb: f64, pub avail_gb: f64, pub pct: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Sensor {
    pub chip: String, pub label: String, pub kind: String,
    pub value: f64, pub unit: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetIface {
    pub name: String, pub state: String, pub mac: String,
    pub rx_bytes: u64, pub tx_bytes: u64, pub ips: Vec<String>,
    pub wireless: bool, pub signal_dbm: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuDetail {
    pub name: String, pub usage: Option<f64>, pub temp: Option<f64>,
    pub vram_used_mb: Option<f64>, pub vram_total_mb: Option<f64>,
    pub power_w: Option<f64>, pub clock_mhz: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SystemExtra {
    pub batteries: Vec<Battery>, pub mounts: Vec<Mount>,
    pub sensors: Vec<Sensor>, pub interfaces: Vec<NetIface>,
    pub gpus: Vec<GpuDetail>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SmartDisk {
    pub device: String, pub model: String, pub size: String,
    pub health: String, pub temp_c: Option<f64>,
    pub power_on_hours: Option<f64>, pub reallocated: Option<f64>,
    pub note: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Service {
    pub unit: String, pub scope: String, pub load: String,
    pub active: String, pub sub: String, pub description: String,
    pub enabled: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Autostart {
    pub file: String, pub name: String, pub exec: String,
    pub source: String, pub enabled: bool,
}

// ---------- 배터리 ----------
pub fn read_batteries_from(base: &Path) -> Vec<Battery> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(base) else { return out };
    for e in entries.flatten() {
        let dir = e.path();
        if read(&dir.join("type")).trim() != "Battery" { continue; }
        let num = |f: &str| read(&dir.join(f)).trim().parse::<f64>().ok();
        let percent = num("capacity").or_else(|| {
            let (now, full) = (num("energy_now").or(num("charge_now"))?,
                               num("energy_full").or(num("charge_full"))?);
            if full > 0.0 { Some(100.0 * now / full) } else { None }
        });
        let health = match (num("energy_full").or(num("charge_full")),
                            num("energy_full_design").or(num("charge_full_design"))) {
            (Some(full), Some(design)) if design > 0.0 => Some(100.0 * full / design),
            _ => None,
        };
        let status = read(&dir.join("status")).trim().to_string();
        // 남은 시간: energy_now / power_now (µWh/µW = 시간), 충전 중이면 가득까지
        let power_uw = num("power_now").or_else(|| {
            match (num("current_now"), num("voltage_now")) {
                (Some(i), Some(v)) => Some(i * v / 1_000_000.0), _ => None,
            }
        });
        let time_left_min = match (num("energy_now"), num("energy_full"), power_uw) {
            (Some(now), Some(full), Some(p)) if p > 0.0 => {
                let wh = if status == "Charging" { (full - now).max(0.0) } else { now };
                Some(wh / p * 60.0)
            }
            _ => None,
        };
        out.push(Battery {
            name: e.file_name().to_string_lossy().to_string(),
            percent, status, health_percent: health, time_left_min,
            power_w: power_uw.map(|p| p / 1_000_000.0),
            model: read(&dir.join("model_name")).trim().to_string(),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}
pub fn read_batteries() -> Vec<Battery> { read_batteries_from(Path::new("/sys/class/power_supply")) }

// ---------- 전체 디스크 (df -P -k -T) ----------
const PSEUDO_FS: &[&str] = &["tmpfs", "devtmpfs", "squashfs", "overlay", "proc", "sysfs",
    "cgroup", "cgroup2", "devpts", "mqueue", "securityfs", "debugfs", "tracefs",
    "configfs", "fusectl", "ramfs", "autofs", "binfmt_misc", "efivarfs", "pstore",
    "bpf", "hugetlbfs", "nsfs", "fuse.gvfsd-fuse", "fuse.portal"];
pub fn parse_df_all(text: &str) -> Vec<Mount> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 7 { continue; }
        let (device, fstype) = (f[0], f[1]);
        let mount = f[6..].join(" ");
        if PSEUDO_FS.contains(&fstype) { continue; }
        if !seen.insert((device.to_string(), mount.clone())) { continue; }
        let kb = |i: usize| f[i].parse::<f64>().unwrap_or(0.0) / 1_048_576.0;
        out.push(Mount {
            device: device.into(), fstype: fstype.into(), mount,
            total_gb: kb(2), used_gb: kb(3), avail_gb: kb(4),
            pct: f[5].trim_end_matches('%').parse().unwrap_or(0.0),
        });
    }
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}
pub fn read_mounts() -> Vec<Mount> {
    run_cmd("df", &["-P", "-k", "-T"]).map(|t| parse_df_all(&t)).unwrap_or_default()
}

// ---------- 센서 전부 ----------
pub fn read_sensors_from(base: &Path) -> Vec<Sensor> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(base) else { return out };
    for e in entries.flatten() {
        let dir = e.path();
        let chip = read(&dir.join("name")).trim().to_string();
        let Ok(files) = std::fs::read_dir(&dir) else { continue };
        let mut names: Vec<String> = files.flatten()
            .map(|f| f.file_name().to_string_lossy().to_string()).collect();
        names.sort();
        for fname in names {
            let Some((kind, unit, scale)) = sensor_kind(&fname) else { continue };
            let Ok(raw) = read(&dir.join(&fname)).trim().parse::<f64>() else { continue };
            let stem = fname.trim_end_matches("_input");
            let label = {
                let l = read(&dir.join(format!("{stem}_label"))).trim().to_string();
                if l.is_empty() { stem.to_string() } else { l }
            };
            let value = raw / scale;
            if kind == "temp" && !(0.0..150.0).contains(&value) { continue; }
            out.push(Sensor { chip: chip.clone(), label, kind: kind.into(),
                              value, unit: unit.into() });
        }
    }
    out.sort_by(|a, b| (a.chip.clone(), a.kind.clone(), a.label.clone())
        .cmp(&(b.chip.clone(), b.kind.clone(), b.label.clone())));
    out
}
fn sensor_kind(fname: &str) -> Option<(&'static str, &'static str, f64)> {
    if !fname.ends_with("_input") { return None; }
    if fname.starts_with("temp") { Some(("temp", "°C", 1000.0)) }
    else if fname.starts_with("fan") { Some(("fan", "RPM", 1.0)) }
    else if fname.starts_with("in") { Some(("voltage", "V", 1000.0)) }
    else if fname.starts_with("power") { Some(("power", "W", 1_000_000.0)) }
    else if fname.starts_with("curr") { Some(("current", "A", 1000.0)) }
    else { None }
}
pub fn read_sensors() -> Vec<Sensor> { read_sensors_from(Path::new("/sys/class/hwmon")) }

// ---------- 네트워크 인터페이스 ----------
pub fn parse_ip_brief(text: &str) -> std::collections::HashMap<String, Vec<String>> {
    let mut map: std::collections::HashMap<String, Vec<String>> = Default::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() >= 3 {
            map.insert(f[0].trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-').to_string(),
                       f[2..].iter().map(|s| s.to_string()).collect());
        }
    }
    map
}
pub fn parse_wireless(text: &str) -> std::collections::HashMap<String, f64> {
    let mut map: std::collections::HashMap<String, f64> = Default::default();
    for line in text.lines().skip(2) {
        if let Some((iface, rest)) = line.split_once(':') {
            let f: Vec<&str> = rest.split_whitespace().collect();
            // status link level noise: level은 3번째
            if let Some(level) = f.get(2).and_then(|s| s.trim_end_matches('.').parse::<f64>().ok()) {
                map.insert(iface.trim().to_string(), level);
            }
        }
    }
    map
}
pub fn read_interfaces() -> Vec<NetIface> {
    let ips = run_cmd("ip", &["-brief", "addr"]).map(|t| parse_ip_brief(&t)).unwrap_or_default();
    let wifi = parse_wireless(&read_str("/proc/net/wireless"));
    let mut out = Vec::new();
    for line in read_str("/proc/net/dev").lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else { continue };
        let name = iface.trim().to_string();
        let v: Vec<u64> = rest.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if v.len() < 9 { continue; }
        let sys = PathBuf::from(format!("/sys/class/net/{name}"));
        out.push(NetIface {
            state: read(&sys.join("operstate")).trim().to_string(),
            mac: read(&sys.join("address")).trim().to_string(),
            rx_bytes: v[0], tx_bytes: v[8],
            ips: ips.get(&name).cloned().unwrap_or_default(),
            wireless: sys.join("wireless").exists() || wifi.contains_key(&name),
            signal_dbm: wifi.get(&name).copied(),
            name,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

// ---------- GPU 상세 ----------
pub fn parse_nvidia_detail(text: &str) -> Vec<GpuDetail> {
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if f.len() < 7 { return None; }
        Some(GpuDetail {
            name: f[0].into(), usage: f[1].parse().ok(), temp: f[2].parse().ok(),
            vram_used_mb: f[3].parse().ok(), vram_total_mb: f[4].parse().ok(),
            power_w: f[5].parse().ok(), clock_mhz: f[6].parse().ok(),
        })
    }).collect()
}
pub fn read_gpu_details() -> Vec<GpuDetail> {
    if let Ok(t) = run_cmd("nvidia-smi", &[
        "--query-gpu=name,utilization.gpu,temperature.gpu,memory.used,memory.total,power.draw,clocks.sm",
        "--format=csv,noheader,nounits"]) {
        let v = parse_nvidia_detail(&t);
        if !v.is_empty() { return v; }
    }
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with("card") || name.contains('-') { continue; }
            let dev = e.path().join("device");
            let vendor = read(&dev.join("vendor")).trim().to_string();
            let busy = read(&dev.join("gpu_busy_percent")).trim().parse::<f64>().ok();
            let vram_used = read(&dev.join("mem_info_vram_used")).trim().parse::<f64>().ok()
                .map(|b| b / 1_048_576.0);
            let vram_total = read(&dev.join("mem_info_vram_total")).trim().parse::<f64>().ok()
                .map(|b| b / 1_048_576.0);
            // hwmon 전력/온도
            let (mut temp, mut power) = (None, None);
            if let Ok(hwmons) = std::fs::read_dir(dev.join("hwmon")) {
                for h in hwmons.flatten() {
                    for s in read_sensors_from(&h.path().parent().unwrap_or(&h.path()).to_path_buf()) {
                        if s.kind == "temp" && temp.is_none() { temp = Some(s.value); }
                        if s.kind == "power" && power.is_none() { power = Some(s.value); }
                    }
                }
            }
            let label = match vendor.as_str() {
                "0x1002" => "AMD GPU", "0x8086" => "Intel GPU",
                "0x10de" => "NVIDIA GPU", _ => "GPU",
            };
            out.push(GpuDetail { name: label.into(), usage: busy, temp,
                                 vram_used_mb: vram_used, vram_total_mb: vram_total,
                                 power_w: power, clock_mhz: None });
        }
    }
    out
}

pub fn system_extra() -> SystemExtra {
    SystemExtra {
        batteries: read_batteries(), mounts: read_mounts(),
        sensors: read_sensors(), interfaces: read_interfaces(),
        gpus: read_gpu_details(),
    }
}

// ---------- SMART ----------
pub fn parse_lsblk_disks(text: &str) -> Vec<(String, String, String)> {
    // NAME TYPE SIZE MODEL... (모델에 공백 가능)
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 3 || f[1] != "disk" { return None; }
        Some((f[0].into(), f[2].into(), f[3..].join(" ")))
    }).collect()
}
pub fn parse_smartctl(text: &str) -> (String, Option<f64>, Option<f64>, Option<f64>) {
    let mut health = String::new();
    let (mut temp, mut hours, mut realloc) = (None, None, None);
    for line in text.lines() {
        let l = line.trim();
        if l.contains("overall-health") || l.contains("SMART Health Status") {
            health = l.rsplit(':').next().unwrap_or("").trim().to_string();
        }
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() >= 10 {
            // ID NAME FLAG VALUE WORST THRESH TYPE UPDATED WHEN_FAILED RAW
            let raw = f[9].parse::<f64>().ok();
            match f[1] {
                "Temperature_Celsius" | "Airflow_Temperature_Cel" => temp = raw,
                "Power_On_Hours" => hours = raw,
                "Reallocated_Sector_Ct" => realloc = raw,
                _ => {}
            }
        }
        if let Some(rest) = l.strip_prefix("Temperature:") {
            temp = rest.split_whitespace().next().and_then(|s| s.parse().ok()).or(temp);
        }
        if let Some(rest) = l.strip_prefix("Power On Hours:") {
            hours = rest.replace(',', "").split_whitespace().next()
                .and_then(|s| s.parse().ok()).or(hours);
        }
    }
    (health, temp, hours, realloc)
}
pub fn read_smart() -> Vec<SmartDisk> {
    let disks = run_cmd("lsblk", &["-d", "-n", "-o", "NAME,TYPE,SIZE,MODEL"])
        .map(|t| parse_lsblk_disks(&t)).unwrap_or_default();
    let has_smartctl = std::process::Command::new("smartctl").arg("--version")
        .output().map(|o| o.status.success()).unwrap_or(false);
    disks.into_iter().map(|(name, size, model)| {
        let device = format!("/dev/{name}");
        if !has_smartctl {
            return SmartDisk { device, model, size, health: "n/a".into(),
                note: "smartctl(smartmontools)이 설치돼 있지 않아 SMART를 읽을 수 없습니다.".into(),
                ..Default::default() };
        }
        match run_cmd("smartctl", &["-H", "-A", &device]) {
            Ok(t) => {
                let (health, temp, hours, realloc) = parse_smartctl(&t);
                SmartDisk { device, model, size,
                    health: if health.is_empty() { "n/a".into() } else { health },
                    temp_c: temp, power_on_hours: hours, reallocated: realloc,
                    note: String::new() }
            }
            Err(e) => SmartDisk { device, model, size, health: "n/a".into(),
                note: format!("SMART 읽기 실패(권한이 필요할 수 있음): {e}"),
                ..Default::default() },
        }
    }).collect()
}

// ---------- systemd 서비스 ----------
pub fn parse_systemctl_units(text: &str, scope: &str) -> Vec<Service> {
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 4 || !f[0].ends_with(".service") { return None; }
        Some(Service {
            unit: f[0].into(), scope: scope.into(), load: f[1].into(),
            active: f[2].into(), sub: f[3].into(),
            description: f[4..].join(" "), enabled: String::new(),
        })
    }).collect()
}
pub fn parse_unit_files(text: &str) -> std::collections::HashMap<String, String> {
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() >= 2 && f[0].ends_with(".service") {
            Some((f[0].to_string(), f[1].to_string()))
        } else { None }
    }).collect()
}
pub fn list_services() -> Vec<Service> {
    let mut out = Vec::new();
    for scope in ["user", "system"] {
        let mut args: Vec<&str> = Vec::new();
        if scope == "user" { args.push("--user"); }
        let mut a = args.clone();
        a.extend(["list-units", "--type=service", "--all", "--no-legend", "--plain", "--no-pager"]);
        let mut services = run_cmd("systemctl", &a)
            .map(|t| parse_systemctl_units(&t, scope)).unwrap_or_default();
        let mut b = args;
        b.extend(["list-unit-files", "--type=service", "--no-legend", "--plain", "--no-pager"]);
        let enabled = run_cmd("systemctl", &b).map(|t| parse_unit_files(&t)).unwrap_or_default();
        for s in &mut services {
            if let Some(e) = enabled.get(&s.unit) { s.enabled = e.clone(); }
        }
        // 실행 중이 아닌데 enabled인 서비스도 보이게
        let known: std::collections::HashSet<String> =
            services.iter().map(|s| s.unit.clone()).collect();
        for (unit, state) in &enabled {
            if !known.contains(unit) && (state == "enabled" || state == "static") {
                services.push(Service { unit: unit.clone(), scope: scope.into(),
                    load: "loaded".into(), active: "inactive".into(), sub: "dead".into(),
                    description: String::new(), enabled: state.clone() });
            }
        }
        out.extend(services);
    }
    out.sort_by(|a, b| (a.scope.clone(), a.unit.clone()).cmp(&(b.scope.clone(), b.unit.clone())));
    out
}
pub fn service_action(scope: &str, unit: &str, action: &str) -> Result<String, String> {
    if !unit.ends_with(".service")
        || !unit.chars().all(|c| c.is_ascii_alphanumeric() || "._@:-".contains(c)) {
        return Err(format!("잘못된 서비스 이름: {unit}"));
    }
    if !["start", "stop", "restart", "enable", "disable"].contains(&action) {
        return Err(format!("허용되지 않은 동작: {action}"));
    }
    let mut args: Vec<&str> = Vec::new();
    if scope == "user" { args.push("--user"); }
    else if scope != "system" { return Err(format!("잘못된 범위: {scope}")); }
    args.extend([action, unit]);
    run_cmd("systemctl", &args)
        .map(|_| format!("{scope} 서비스 {unit} {action} 완료"))
        .map_err(|e| format!("{scope} 서비스 {unit} {action} 실패: {e}"))
}

// ---------- 자동시작 ----------
pub fn parse_desktop_entry(text: &str) -> (String, String, bool) {
    let (mut name, mut exec, mut hidden) = (String::new(), String::new(), false);
    let mut in_entry = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') { in_entry = l == "[Desktop Entry]"; continue; }
        if !in_entry { continue; }
        if let Some(v) = l.strip_prefix("Name=") { if name.is_empty() { name = v.into(); } }
        else if let Some(v) = l.strip_prefix("Exec=") { exec = v.into(); }
        else if l == "Hidden=true" || l == "X-GNOME-Autostart-enabled=false" { hidden = true; }
    }
    (name, exec, hidden)
}
pub fn list_autostart_from(user_dir: &Path, sys_dir: &Path) -> Vec<Autostart> {
    let mut map: std::collections::HashMap<String, Autostart> = Default::default();
    for (dir, source) in [(sys_dir, "system"), (user_dir, "user")] {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().map(|x| x != "desktop").unwrap_or(true) { continue; }
            let fname = e.file_name().to_string_lossy().to_string();
            let (name, exec, hidden) = parse_desktop_entry(&read(&p));
            map.insert(fname.clone(), Autostart {
                file: fname,
                name: if name.is_empty() { e.file_name().to_string_lossy().to_string() } else { name },
                exec, source: source.into(), enabled: !hidden,
            });
        }
    }
    let mut out: Vec<Autostart> = map.into_values().collect();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}
pub fn autostart_dirs() -> (PathBuf, PathBuf) {
    let home = std::env::var("HOME").unwrap_or_default();
    (PathBuf::from(home).join(".config/autostart"), PathBuf::from("/etc/xdg/autostart"))
}
pub fn list_autostart() -> Vec<Autostart> {
    let (u, s) = autostart_dirs();
    list_autostart_from(&u, &s)
}
/// 켜기/끄기: 사용자 폴더에 Hidden 값을 쓴 복사본을 둔다(시스템 파일은 안 건드림).
pub fn autostart_toggle(file: &str, enable: bool) -> Result<String, String> {
    if file.contains('/') || !file.ends_with(".desktop") {
        return Err(format!("잘못된 자동시작 파일: {file}"));
    }
    let (user_dir, sys_dir) = autostart_dirs();
    let user_path = user_dir.join(file);
    let sys_path = sys_dir.join(file);
    let src = if user_path.exists() { &user_path }
              else if sys_path.exists() { &sys_path }
              else { return Err(format!("자동시작 파일을 찾지 못했습니다: {file}")); };
    let mut text = read(src);
    text = text.replace("Hidden=true", "Hidden=false")
               .replace("X-GNOME-Autostart-enabled=false", "X-GNOME-Autostart-enabled=true");
    if !enable {
        if text.contains("Hidden=false") {
            text = text.replace("Hidden=false", "Hidden=true");
        } else {
            text.push_str("\nHidden=true\nX-GNOME-Autostart-enabled=false\n");
        }
    }
    std::fs::create_dir_all(&user_dir).map_err(|e| e.to_string())?;
    std::fs::write(&user_path, text).map_err(|e| e.to_string())?;
    Ok(format!("자동시작 {}: {file}", if enable { "켬" } else { "끔" }))
}

// ---------- 프로세스 일시정지/재개 ----------
pub fn process_signal(pid: i32, action: &str) -> Result<String, String> {
    let own = std::process::id() as i32;
    if pid <= 1 || pid == own {
        return Err(format!("PID {pid}에는 신호를 보낼 수 없습니다."));
    }
    let sig = match action {
        "stop" => "-STOP", "cont" => "-CONT",
        _ => return Err(format!("허용되지 않은 동작: {action}")),
    };
    run_cmd("kill", &[sig, &pid.to_string()])
        .map(|_| format!("PID {pid} {}", if action == "stop" { "일시정지" } else { "재개" }))
        .map_err(|e| format!("PID {pid} 신호 실패: {e}"))
}

// ---------- 임계값 알림 ----------
pub fn threshold_alerts(s: &Sample, st: &Settings, battery_pct: Option<f64>)
    -> Vec<(String, String)> {
    let mut out = Vec::new();
    if s.cpu >= st.cpu_alert {
        out.push(("cpu".into(), format!("CPU {:.0}% (임계값 {:.0}%)", s.cpu, st.cpu_alert)));
    }
    if s.mem >= st.mem_alert {
        out.push(("mem".into(), format!("메모리 {:.0}% (임계값 {:.0}%)", s.mem, st.mem_alert)));
    }
    if s.disk >= st.disk_alert {
        out.push(("disk".into(), format!("디스크 {:.0}% (임계값 {:.0}%)", s.disk, st.disk_alert)));
    }
    if let Some(t) = s.temp {
        if t >= st.temp_alert {
            out.push(("temp".into(), format!("온도 {:.0}°C (임계값 {:.0}°C)", t, st.temp_alert)));
        }
    }
    if let Some(b) = battery_pct {
        if b <= st.battery_alert {
            out.push(("battery".into(),
                format!("배터리 {:.0}% (임계값 {:.0}% 이하)", b, st.battery_alert)));
        }
    }
    out
}
pub fn desktop_notify(title: &str, body: &str) {
    let mut c = std::process::Command::new("notify-send");
    apply_child_env(&mut c);
    let _ = c.args(["-a", "OMA-System", title, body]).spawn();
}

// ---------- 이력 내보내기 / 요약 ----------
pub fn history_csv(samples: &[Sample]) -> String {
    let mut out = String::from("ts,iso,cpu_pct,mem_pct,disk_pct,gpu_pct,temp_c,net_down_mbps,net_up_mbps,top_app\n");
    for s in samples {
        out.push_str(&format!("{},{},{:.1},{:.1},{:.1},{},{},{:.2},{:.2},{}\n",
            s.ts, iso_time(s.ts), s.cpu, s.mem, s.disk,
            s.gpu.map(|v| format!("{v:.1}")).unwrap_or_default(),
            s.temp.map(|v| format!("{v:.1}")).unwrap_or_default(),
            s.net_down, s.net_up,
            s.top.first().map(|a| a.name.replace(',', " ")).unwrap_or_default()));
    }
    out
}
pub fn iso_time(ts: i64) -> String {
    // UTC ISO8601 (외부 crate 없이 계산)
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    let (mut y, mut rem) = (1970i64, days);
    loop {
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        let dy = if leap { 366 } else { 365 };
        if rem < dy { break; }
        rem -= dy; y += 1;
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mdays = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let (mut m, mut d) = (0usize, rem);
    while d >= mdays[m] as i64 { d -= mdays[m] as i64; m += 1; }
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y, m + 1, d + 1, secs / 3600, (secs % 3600) / 60, secs % 60)
}
pub fn export_history(samples: &[Sample], format: &str, dir: &Path) -> Result<String, String> {
    let (ext, body) = match format {
        "csv" => ("csv", history_csv(samples)),
        "json" => ("json", serde_json::to_string_pretty(samples).map_err(|e| e.to_string())?),
        _ => return Err(format!("지원하지 않는 형식: {format}")),
    };
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let stamp = iso_time(now_ts()).replace(['-', ':', 'T', 'Z'], "");
    let mut path = dir.join(format!("oma-system-history-{stamp}.{ext}"));
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("oma-system-history-{stamp}-{n}.{ext}"));
        n += 1;
    }
    std::fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(format!("이력 {}건을 저장했습니다: {}", samples.len(), path.display()))
}
pub fn summary_text(snap: &Snapshot) -> String {
    let s = &snap.sample;
    let i = &snap.info;
    let opt = |v: Option<f64>, u: &str| v.map(|x| format!("{x:.0}{u}"))
        .unwrap_or_else(|| "n/a".into());
    [
        format!("OMA-System — {}", if i.hostname.is_empty() { "this computer" } else { &i.hostname }),
        format!("OS: {} (kernel {})", i.os_name, i.kernel),
        format!("CPU: {:.0}%  {} ({} cores)  load {:.2} {:.2} {:.2}",
            s.cpu, i.cpu_model, i.cpu_cores, snap.load[0], snap.load[1], snap.load[2]),
        format!("Memory: {:.0}%  {:.1} / {:.1} GB, swap {:.1} / {:.1} GB",
            s.mem, snap.mem_used_mb / 1024.0, snap.mem_total_mb / 1024.0,
            i.swap_used_mb / 1024.0, i.swap_total_mb / 1024.0),
        format!("Disk (/): {:.0}%  {:.1} / {:.1} GB  read {:.1} MB/s, write {:.1} MB/s",
            s.disk, snap.disk_used_gb, snap.disk_total_gb,
            i.disk_read_mbps, i.disk_write_mbps),
        format!("Network: down {:.1} Mbps, up {:.1} Mbps", s.net_down, s.net_up),
        format!("Temperature: {} ({})", opt(s.temp, "°C"),
            snap.temp_source.as_deref().unwrap_or("no sensor")),
        format!("GPU: {}  {}", snap.gpu_name.as_deref().unwrap_or("n/a"), opt(s.gpu, "%")),
        format!("Uptime: {}h {}m", snap.uptime_sec / 3600, (snap.uptime_sec % 3600) / 60),
    ].join("\n")
}
