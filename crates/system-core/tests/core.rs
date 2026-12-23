use std::collections::HashMap;
use system_core::*;

#[test]
fn proc_parsing() {
    let a = parse_cpu_stat("cpu  100 0 100 800 0 0 0 0 0 0\ncpu0 1 2 3 4 0 0 0 0 0 0\n").unwrap();
    let b = parse_cpu_stat("cpu  200 0 200 1600 0 0 0 0 0 0\n").unwrap();
    assert!((cpu_percent(a, b) - 20.0).abs() < 0.01);

    let (total, used, pct) = parse_meminfo("MemTotal:       16384000 kB\nMemAvailable:    8192000 kB\n");
    assert!((total - 16000.0).abs() < 1.0);
    assert!((used - 8000.0).abs() < 1.0);
    assert!((pct - 50.0).abs() < 0.1);

    let (rx, tx) = parse_net_dev(
        "Inter-| Receive | Transmit\n face |bytes packets|bytes packets\n\
           lo: 1000 1 0 0 0 0 0 0 1000 1 0 0 0 0 0 0\n\
         eth0: 5000 1 0 0 0 0 0 0 3000 1 0 0 0 0 0 0\n");
    assert_eq!((rx, tx), (5000, 3000));

    let (rd, wr) = parse_diskstats(
        "   8       0 sda 1 0 100 0 1 0 200 0 0 0 0\n   8       1 sda1 1 0 999 0 1 0 999 0 0 0 0\n\
         259       0 nvme0n1 1 0 300 0 1 0 400 0 0 0 0\n 259       1 nvme0n1p1 1 0 999 0 1 0 999 0 0 0 0\n");
    assert_eq!((rd, wr), (400, 600));

    assert_eq!(parse_hwmon_temp("67500\n"), Some(67.5));
    assert_eq!(parse_hwmon_temp("0"), None);
}

#[test]
fn proc_stat_with_parens() {
    let (pid, comm, ppid, ticks) =
        parse_proc_stat("1234 (my (weird) app) S 1 1234 1234 0 -1 0 0 0 0 0 50 30 0 0 20 0 1 0").unwrap();
    assert_eq!(pid, 1234);
    assert_eq!(comm, "my (weird) app");
    assert_eq!(ppid, 1);
    assert_eq!(ticks, 80);
    let (uid, rss) = parse_status("Uid:\t1000\t1000\t1000\t1000\nVmRSS:\t  204800 kB\n");
    assert_eq!(uid, 1000);
    assert!((rss - 200.0).abs() < 0.1);
}

#[test]
fn grouping_and_badges() {
    let mk = |pid, exe: &str, uid| ProcInfo {
        pid, ppid: 1, comm: "x".into(), exe: exe.into(), uid,
        cpu_ticks: 0, rss_mb: 100.0, io_bytes: None,
        camera: pid == 10, mic: false, net_conn: 1,
    };
    let procs = vec![
        mk(10, "/usr/bin/chrome", 1000),
        mk(11, "/usr/bin/chrome", 1000),
        mk(12, "/home/z/myapp (deleted)", 1000),
        mk(2, "", 0), // 커널 스레드 제외
    ];
    let cpu: HashMap<i32, f64> = [(10, 5.0), (11, 3.0), (12, 1.0)].into_iter().collect();
    let apps = group_processes(&procs, &cpu, &HashMap::new(),
        "z:x:1000:1000::/home/z:/bin/bash\nroot:x:0:0::/root:/bin/bash\n",
        "/home/z", &HashMap::new());
    assert_eq!(apps.len(), 2);
    assert_eq!(apps[0].name, "chrome");
    assert_eq!(apps[0].count, 2);
    assert!((apps[0].cpu - 8.0).abs() < 0.01);
    assert_eq!(apps[0].owner, "z");
    assert_eq!(apps[0].group, "system");
    assert!(apps[0].camera);
    assert_eq!(apps[1].group, "home");
    assert!(apps[1].badges.contains(&"deleted".to_string()));
    assert!(apps[1].badges.contains(&"home".to_string()));
}

#[test]
fn history_save_load_range_prune() {
    let dir = std::env::temp_dir().join(format!("bufflosystem-test-{}", std::process::id()));
    let path = dir.join("history.jsonl");
    let now = now_ts();
    let mk = |ts, cpu| Sample { ts, cpu, ..Default::default() };
    let mut samples = vec![mk(now - 90_000, 1.0), mk(now - 3600, 2.0), mk(now, 3.0)];
    save_history(&path, &samples).unwrap();
    append_history(&path, &mk(now + 5, 4.0)).unwrap();
    let loaded = load_history(&path);
    assert_eq!(loaded.len(), 4);
    assert_eq!(history_range(&loaded, now - 3600, now).len(), 2);
    prune_history(&mut samples, now);
    assert_eq!(samples.len(), 2); // 25시간 전 것은 정리
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn kill_validation() {
    assert!(validate_kill(1, "systemd", "/usr/lib/systemd/systemd", 999).is_err());
    assert!(validate_kill(999, "bufflosystem", "/usr/bin/bufflosystem", 999).is_err());
    assert!(validate_kill(50, "kthreadd", "", 999).is_err());
    let warn = validate_kill(60, "systemd-journald", "/usr/lib/systemd/systemd-journald", 999).unwrap();
    assert!(warn.is_some());
    let ok = validate_kill(100, "chrome", "/usr/bin/chrome", 999).unwrap();
    assert!(ok.is_none());
}

#[test]
fn real_sampler_reads_this_machine() {
    let mut s = Sampler::new();
    let _first = s.snapshot();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let snap = s.snapshot();
    assert!(snap.mem_total_mb > 0.0, "메모리 실측 실패");
    assert!(!snap.apps.is_empty(), "프로세스 목록 비어 있음");
    assert!(snap.sample.cpu >= 0.0 && snap.sample.cpu <= 100.0);
    assert!(snap.uptime_sec > 0);
    println!("cpu={:.1}% mem={:.1}% apps={} top={:?} temp={:?} gpu={:?}",
        snap.sample.cpu, snap.sample.mem, snap.apps.len(),
        snap.apps.first().map(|a| a.name.clone()), snap.sample.temp, snap.sample.gpu);
}

#[test]
fn mini_size_and_alerts() {
    // 1180x900의 절반은 590x450이지만 미니 범위 상한으로 제한된다
    assert_eq!(mini_size(1180.0, 900.0), (460.0, 360.0));
    assert_eq!(mini_size(800.0, 600.0), (400.0, 300.0));
    assert_eq!(mini_size(500.0, 400.0), (320.0, 240.0));
    assert_eq!(mini_alerts(95.0, Some(90.0), 90.0, 85.0), (true, true));
    assert_eq!(mini_alerts(10.0, None, 90.0, 85.0), (false, false));
    // 옛 settings.json(미니 필드 없음)도 기본값으로 읽혀야 한다
    let old = r#"{"theme":"lavender","lang":"ko","refresh_sec":1,"period_hours":3,"cpu_alert":90.0,"temp_alert":85.0}"#;
    let st: Settings = serde_json::from_str(old).unwrap();
    assert!(!st.mini && st.mini_always_on_top && st.mini_x.is_none());
}

#[test]
fn kill_real_sleep_process() {
    // 실제 sleep 프로세스를 띄워 Kill 로직(-TERM)으로 종료되는지 확인
    let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
    let pid = child.id() as i32;
    assert!(pid_alive(pid), "sleep이 살아 있어야 한다");
    let started = std::time::Instant::now();
    let msg = kill_pids(&[pid], "sleep", "/usr/bin/sleep", false).unwrap();
    let took = started.elapsed();
    println!("kill sleep pid={pid} msg={msg} took={took:?}");
    assert!(msg.contains("종료 확인됨"), "{msg}");
    let status = child.wait().unwrap();
    assert!(!status.success(), "신호로 종료돼야 한다: {status}");
    assert!(!pid_alive(pid));
}

#[test]
fn kill_force_after_term_ignored() {
    // SIGTERM을 무시하는 프로세스: -TERM으로는 안 죽고, 강제 종료(-9)로 죽어야 한다
    let mut child = std::process::Command::new("bash")
        .args(["-c", "trap '' TERM; exec sleep 30"]).spawn().unwrap();
    let pid = child.id() as i32;
    std::thread::sleep(std::time::Duration::from_millis(200));
    let err = kill_pids(&[pid], "sleep", "/usr/bin/sleep", false).unwrap_err();
    println!("term-ignored pid={pid} err={err}");
    assert!(err.contains("강제 종료(-9)가 필요합니다"), "{err}");
    assert!(pid_alive(pid), "TERM 무시 프로세스는 아직 살아 있어야 한다");
    let msg = kill_pids(&[pid], "sleep", "/usr/bin/sleep", true).unwrap();
    println!("force kill pid={pid} msg={msg}");
    assert!(msg.contains("종료 확인됨"), "{msg}");
    let status = child.wait().unwrap();
    assert!(!status.success());
    assert!(!pid_alive(pid));
}

#[test]
fn kill_refusals_and_missing_pid() {
    let own = std::process::id() as i32;
    // PID 1 / 자기 자신 / 커널 스레드(빈 exe)는 신호를 보내기 전에 거부
    assert!(kill_pids(&[1], "systemd", "/usr/lib/systemd/systemd", false).is_err());
    assert!(kill_pids(&[own], "bufflosystem", "/usr/bin/bufflosystem", false).is_err());
    assert!(kill_pids(&[2], "kthreadd", "", false).is_err());
    // 없는 PID는 오류로 돌아오고 성공한 척하지 않는다
    let err = kill_pids(&[999_999], "sleep", "/usr/bin/sleep", false).unwrap_err();
    println!("missing pid err={err}");
    assert!(err.contains("종료하지 못했습니다"), "{err}");
    assert!(pid_alive(own));
    assert!(!pid_alive(999_999));
}

#[test]
fn sampler_series_changes_over_time() {
    // 미니 그래프 자료: 1초 간격 샘플이 쌓이고 ts가 전진하는지 확인
    let mut s = Sampler::new();
    let mut series = Vec::new();
    for _ in 0..4 {
        let snap = s.snapshot();
        series.push((snap.sample.ts, snap.sample.cpu, snap.sample.mem));
        std::thread::sleep(std::time::Duration::from_millis(1100));
    }
    println!("series={series:?}");
    assert_eq!(series.len(), 4);
    for w in series.windows(2) {
        assert!(w[1].0 > w[0].0, "ts가 전진해야 한다: {series:?}");
    }
    assert!(series.iter().all(|(_, cpu, mem)| *cpu >= 0.0 && *cpu <= 100.0 && *mem > 0.0));
}
