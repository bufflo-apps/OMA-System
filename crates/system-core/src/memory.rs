//! v9/v5: 실제 RAM 사용량 Top 10 (PSS 기준) + 안 쓰는 캐시 메모리 회수.
//!
//! Top 10은 RSS 합산이 아니라 `/proc/<pid>/smaps_rollup`의 PSS
//! (Proportional Set Size, 공유 페이지를 나눠 센 실제 점유량)를
//! 실행파일 단위로 합산한다. RSS를 그대로 더하면 공유 라이브러리가
//! 프로세스 수만큼 중복 계산돼 실제보다 크게 나온다. smaps를 읽을 수
//! 없는 프로세스(다른 사용자 소유 등)는 RSS로 대체하고 그 사실을
//! fallback 개수로 함께 돌려줘 화면에 표시한다. 지어낸 숫자는 없다.
//!
//! 회수는 `sync; echo 3 > /proc/sys/vm/drop_caches`다. 이 파일은
//! root만 쓸 수 있어서, 10분마다 비밀번호를 묻지 않도록 한 번만
//! 승인(pkexec)해 systemd 타이머를 설치한다. 타이머가 설치되면 앱을
//! 닫아도 10분마다 실행되고, 제거 버튼으로 완전히 지울 수 있다.
//! 비밀번호는 묻지도 저장하지도 않는다 (pkexec 시스템 창만 뜬다).

use crate::apply_child_env;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const RECLAIM_SERVICE: &str = "oma-memory-reclaim.service";
pub const RECLAIM_TIMER: &str = "oma-memory-reclaim.timer";
pub const RECLAIM_SCRIPT_PATH: &str = "/usr/local/lib/oma-memory-reclaim.sh";
pub const RECLAIM_INTERVAL_MIN: u64 = 10;

// ---------- 실제 RAM 사용량 Top 10 ----------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RamTopEntry {
    pub name: String,
    pub exe: String,
    pub count: usize,
    /// PSS 합산 (MB). smaps를 못 읽은 프로세스는 RSS로 대체돼 들어간다.
    pub pss_mb: f64,
    /// RSS 합산 (MB) — 비교용.
    pub rss_mb: f64,
    /// 전체 RAM 대비 PSS %.
    pub pct_total: f64,
    /// 이 항목 안에서 PSS를 실제로 읽은 프로세스 수.
    pub pss_known: usize,
    /// RSS로 대체한 프로세스 수.
    pub fallback: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RamTop {
    pub total_mb: f64,
    pub available_mb: f64,
    pub used_mb: f64,
    pub cached_mb: f64,
    pub entries: Vec<RamTopEntry>,
    pub measured_processes: usize,
    pub fallback_processes: usize,
}

/// smaps_rollup에서 Pss/Rss (kB)를 읽는다. "Pss_Anon:" 같은 접두
/// 항목과 헷갈리지 않게 정확히 "Pss:" / "Rss:" 줄만 본다.
pub fn parse_smaps_rollup(text: &str) -> (Option<f64>, Option<f64>) {
    let (mut pss, mut rss) = (None, None);
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("Pss:") => pss = it.next().and_then(|v| v.parse::<f64>().ok()),
            Some("Rss:") => rss = it.next().and_then(|v| v.parse::<f64>().ok()),
            _ => {}
        }
    }
    (pss, rss)
}

fn meminfo_mb(text: &str, key: &str) -> f64 {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            if let Some(kb) = rest.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()) {
                return kb / 1024.0;
            }
        }
    }
    0.0
}

fn read_file(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// proc_root 아래 프로세스를 실행파일 단위로 묶어 PSS 큰 순 limit개.
/// 테스트에서는 가짜 /proc 트리를 넣을 수 있다.
pub fn read_ram_top_from(proc_root: &Path, limit: usize) -> RamTop {
    let meminfo = read_file(&proc_root.join("meminfo"));
    let total_mb = meminfo_mb(&meminfo, "MemTotal:");
    let available_mb = meminfo_mb(&meminfo, "MemAvailable:");
    let cached_mb = meminfo_mb(&meminfo, "Cached:");
    let mut map: HashMap<String, RamTopEntry> = HashMap::new();
    let (mut measured, mut fallback_total) = (0usize, 0usize);
    if let Ok(entries) = std::fs::read_dir(proc_root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let dir = entry.path();
            let status = read_file(&dir.join("status"));
            if status.is_empty() {
                continue;
            }
            let mut comm = String::new();
            let mut rss_kb = 0.0f64;
            for line in status.lines() {
                if let Some(r) = line.strip_prefix("Name:") {
                    comm = r.trim().to_string();
                } else if let Some(r) = line.strip_prefix("VmRSS:") {
                    rss_kb = r.split_whitespace().next()
                        .and_then(|v| v.parse().ok()).unwrap_or(0.0);
                }
            }
            if rss_kb <= 0.0 {
                continue; // 커널 스레드 등 실제 RAM을 안 쓰는 것 제외
            }
            let exe = std::fs::read_link(dir.join("exe"))
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let (pss_kb, _) = parse_smaps_rollup(&read_file(&dir.join("smaps_rollup")));
            let key = if exe.is_empty() { format!("comm:{comm}") } else { exe.clone() };
            let display = if exe.is_empty() {
                comm.clone()
            } else {
                Path::new(exe.trim_end_matches(" (deleted)"))
                    .file_name().map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| comm.clone())
            };
            let g = map.entry(key).or_insert_with(|| RamTopEntry {
                name: display, exe: exe.clone(), ..Default::default()
            });
            g.count += 1;
            g.rss_mb += rss_kb / 1024.0;
            match pss_kb {
                Some(v) if v > 0.0 => {
                    g.pss_mb += v / 1024.0;
                    g.pss_known += 1;
                    measured += 1;
                }
                _ => {
                    g.pss_mb += rss_kb / 1024.0;
                    g.fallback += 1;
                    fallback_total += 1;
                }
            }
        }
    }
    let mut entries: Vec<RamTopEntry> = map.into_values().collect();
    for e in &mut entries {
        e.pct_total = if total_mb > 0.0 { e.pss_mb / total_mb * 100.0 } else { 0.0 };
    }
    entries.sort_by(|a, b| b.pss_mb.partial_cmp(&a.pss_mb)
        .unwrap_or(std::cmp::Ordering::Equal));
    entries.truncate(limit);
    RamTop {
        total_mb,
        available_mb,
        used_mb: (total_mb - available_mb).max(0.0),
        cached_mb,
        entries,
        measured_processes: measured,
        fallback_processes: fallback_total,
    }
}

pub fn read_ram_top10() -> RamTop {
    read_ram_top_from(Path::new("/proc"), 10)
}

// ---------- 안 쓰는 캐시 메모리 회수 (10분마다) ----------

pub fn reclaim_script() -> String {
    "#!/bin/sh\n# OMA: 안 쓰는 캐시 메모리 회수 (sync 후 drop_caches=3)\nsync\necho 3 > /proc/sys/vm/drop_caches\n".to_string()
}

pub fn reclaim_service_unit() -> String {
    format!(
        "[Unit]\nDescription=OMA unused cache memory reclaim (drop_caches)\n\n\
         [Service]\nType=oneshot\nExecStart={RECLAIM_SCRIPT_PATH}\n"
    )
}

pub fn reclaim_timer_unit() -> String {
    format!(
        "[Unit]\nDescription=OMA unused cache memory reclaim every {RECLAIM_INTERVAL_MIN} minutes\n\n\
         [Timer]\nOnBootSec={RECLAIM_INTERVAL_MIN}min\nOnUnitActiveSec={RECLAIM_INTERVAL_MIN}min\n\
         AccuracySec=30s\nPersistent=true\nUnit={RECLAIM_SERVICE}\n\n\
         [Install]\nWantedBy=timers.target\n"
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReclaimStatus {
    pub installed: bool,
    pub enabled: bool,
    pub active: bool,
    pub last_trigger: String,
    pub next_elapse: String,
    pub detail: String,
}

/// `systemctl show <timer> -p LastTriggerUSec -p NextElapseUSecRealtime`
/// 출력에서 두 값을 뽑는다. "n/a"는 빈 문자열로 둔다.
pub fn parse_timer_show(text: &str) -> (String, String) {
    let (mut last, mut next) = (String::new(), String::new());
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("LastTriggerUSec=") {
            if v.trim() != "n/a" { last = v.trim().to_string(); }
        } else if let Some(v) = line.strip_prefix("NextElapseUSecRealtime=") {
            if v.trim() != "n/a" { next = v.trim().to_string(); }
        }
    }
    (last, next)
}

fn run_capture(cmd: &str, args: &[&str]) -> Result<(bool, String, String), String> {
    let mut c = std::process::Command::new(cmd);
    apply_child_env(&mut c);
    let out = c.args(args).output()
        .map_err(|e| format!("{cmd} 실행 실패: {e}"))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
        String::from_utf8_lossy(&out.stderr).trim().to_string(),
    ))
}

pub fn reclaim_status() -> ReclaimStatus {
    let installed = Path::new(&format!("/etc/systemd/system/{RECLAIM_TIMER}")).exists();
    let mut st = ReclaimStatus { installed, ..Default::default() };
    match run_capture("systemctl", &["is-enabled", RECLAIM_TIMER]) {
        Ok((_, out, _)) => st.enabled = out == "enabled",
        Err(e) => st.detail = e,
    }
    if let Ok((_, out, _)) = run_capture("systemctl", &["is-active", RECLAIM_TIMER]) {
        st.active = out == "active";
    }
    if let Ok((_, out, _)) = run_capture("systemctl", &[
        "show", RECLAIM_TIMER, "-p", "LastTriggerUSec", "-p", "NextElapseUSecRealtime",
    ]) {
        let (last, next) = parse_timer_show(&out);
        st.last_trigger = last;
        st.next_elapse = next;
    }
    st
}

fn pkexec_sh(script: &str, args: &[String]) -> Result<String, String> {
    let mut c = std::process::Command::new("pkexec");
    apply_child_env(&mut c);
    let out = c.arg("/bin/sh").arg("-c").arg(script).arg("oma-memory-reclaim")
        .args(args).output()
        .map_err(|e| format!("pkexec 실행 실패 (polkit이 없을 수 있습니다): {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            format!("관리자 승인이 취소됐거나 실패했습니다 (종료 코드 {:?})", out.status.code())
        } else { err })
    }
}

/// 한 번 승인해 systemd 타이머를 설치하고 지금 한 번 회수한 뒤
/// 10분마다 자동 실행되게 한다. 앱을 닫아도 계속 돈다.
pub fn reclaim_install() -> Result<String, String> {
    let dir: PathBuf = std::env::temp_dir()
        .join(format!("oma-memory-reclaim-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("임시 폴더 생성 실패: {e}"))?;
    let script_p = dir.join("oma-memory-reclaim.sh");
    let service_p = dir.join(RECLAIM_SERVICE);
    let timer_p = dir.join(RECLAIM_TIMER);
    let write = |p: &Path, s: &str| std::fs::write(p, s)
        .map_err(|e| format!("{} 쓰기 실패: {e}", p.display()));
    let result = (|| {
        write(&script_p, &reclaim_script())?;
        write(&service_p, &reclaim_service_unit())?;
        write(&timer_p, &reclaim_timer_unit())?;
        let args: Vec<String> = [&script_p, &service_p, &timer_p]
            .iter().map(|p| p.to_string_lossy().to_string()).collect();
        pkexec_sh(
            "set -e; \
             install -m 0755 \"$1\" /usr/local/lib/oma-memory-reclaim.sh; \
             install -m 0644 \"$2\" /etc/systemd/system/oma-memory-reclaim.service; \
             install -m 0644 \"$3\" /etc/systemd/system/oma-memory-reclaim.timer; \
             systemctl daemon-reload; \
             systemctl enable --now oma-memory-reclaim.timer; \
             systemctl start oma-memory-reclaim.service",
            &args,
        )
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result.map(|_| format!(
        "설치했습니다. 지금 한 번 회수했고, 이후 {RECLAIM_INTERVAL_MIN}분마다 자동 회수합니다 (앱을 닫아도 실행됩니다)."
    ))
}

/// 타이머·서비스·스크립트를 완전히 제거한다.
pub fn reclaim_remove() -> Result<String, String> {
    pkexec_sh(
        "systemctl disable --now oma-memory-reclaim.timer 2>/dev/null; \
         systemctl stop oma-memory-reclaim.service 2>/dev/null; \
         rm -f /etc/systemd/system/oma-memory-reclaim.timer \
               /etc/systemd/system/oma-memory-reclaim.service \
               /usr/local/lib/oma-memory-reclaim.sh; \
         systemctl daemon-reload",
        &[],
    ).map(|_| "자동 회수를 제거했습니다.".to_string())
}

/// 지금 한 번 회수. root로 돌고 있으면 바로 쓰고, 아니면 pkexec 승인 창.
pub fn reclaim_now() -> Result<String, String> {
    let _ = run_capture("sync", &[]);
    if std::fs::write("/proc/sys/vm/drop_caches", "3").is_ok() {
        return Ok("안 쓰는 캐시 메모리를 회수했습니다.".to_string());
    }
    pkexec_sh("sync; echo 3 > /proc/sys/vm/drop_caches", &[])
        .map(|_| "안 쓰는 캐시 메모리를 회수했습니다.".to_string())
}
