use std::path::PathBuf;
use std::sync::Mutex;
use system_core::*;
use tauri::{LogicalPosition, LogicalSize, Manager};

struct State {
    sampler: Sampler,
    settings: Settings,
    history: Vec<Sample>,
    events: Vec<Event>,
    dir: PathBuf,
    last_history_write: i64,
    last_alert: std::collections::HashMap<String, i64>,
    last_pos_save_ms: u128,
}

impl State {
    fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }
    fn history_path(&self) -> PathBuf {
        self.dir.join("history.jsonl")
    }
    fn events_path(&self) -> PathBuf {
        self.dir.join("events.json")
    }

    fn save_settings(&self) {
        let _ = std::fs::create_dir_all(&self.dir);
        if let Ok(t) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write(self.settings_path(), t);
        }
    }
    fn save_events(&self) {
        let _ = std::fs::create_dir_all(&self.dir);
        if let Ok(t) = serde_json::to_string(&self.events) {
            let _ = std::fs::write(self.events_path(), t);
        }
    }
    fn add_event(&mut self, kind: &str, message: String) {
        self.events.push(Event {
            ts: now_ts(),
            kind: kind.to_string(),
            message,
        });
        if self.events.len() > 500 {
            let drop = self.events.len() - 500;
            self.events.drain(..drop);
        }
        self.save_events();
    }
    fn alert(&mut self, kind: &str, message: String) -> bool {
        // 같은 종류 알림은 5분에 한 번만 기록
        let now = now_ts();
        if now - self.last_alert.get(kind).copied().unwrap_or(0) < 300 {
            return false;
        }
        self.last_alert.insert(kind.to_string(), now);
        self.add_event(kind, message.clone());
        // v8: 임계값 초과 시 데스크톱 알림 (설정에서 끌 수 있음)
        if self.settings.notify {
            desktop_notify("OMA-System", &message);
        }
        true
    }
}

fn load_state() -> State {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let settings: Settings = std::fs::read_to_string(dir.join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let mut history = load_history(&dir.join("history.jsonl"));
    prune_history(&mut history, now_ts());
    let _ = save_history(&dir.join("history.jsonl"), &history); // 오래된 것 정리본으로 다시 씀
    let events: Vec<Event> = std::fs::read_to_string(dir.join("events.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    State {
        sampler: Sampler::new(),
        settings,
        history,
        events,
        dir,
        last_history_write: now_ts(),
        last_alert: Default::default(),
        last_pos_save_ms: 0,
    }
}

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, Mutex<State>>) -> Snapshot {
    let mut st = state.lock().unwrap();
    let snap = st.sampler.snapshot();
    let s = snap.sample.clone();
    // 이력은 5초마다 파일에 덧붙이고, 메모리는 24시간만 유지
    if st.history.last().map(|l| s.ts - l.ts >= 5).unwrap_or(true) {
        st.history.push(s.clone());
        prune_history(&mut st.history, s.ts);
        let path = st.history_path();
        let _ = append_history(&path, &s);
        // 장시간 실행해도 파일이 무한히 늘지 않게 6시간마다 24시간 정리본으로 다시 쓴다
        if s.ts - st.last_history_write > 6 * 3600 {
            st.last_history_write = s.ts;
            let h = st.history.clone();
            let _ = save_history(&path, &h);
        }
    }
    // v8: CPU·메모리·디스크·온도·배터리 임계값 알림
    let battery_pct = read_batteries().first().and_then(|b| b.percent);
    for (kind, msg) in threshold_alerts(&s, &st.settings.clone(), battery_pct) {
        st.alert(&kind, msg);
    }
    snap
}

#[tauri::command]
fn get_history(state: tauri::State<'_, Mutex<State>>) -> Vec<Sample> {
    state.lock().unwrap().history.clone()
}

#[tauri::command]
fn get_settings(state: tauri::State<'_, Mutex<State>>) -> Settings {
    state.lock().unwrap().settings.clone()
}

#[tauri::command]
fn save_settings(state: tauri::State<'_, Mutex<State>>, settings: Settings) -> Settings {
    let mut st = state.lock().unwrap();
    st.settings = settings;
    st.save_settings();
    st.settings.clone()
}

#[tauri::command]
fn get_events(state: tauri::State<'_, Mutex<State>>) -> Vec<Event> {
    let mut ev = state.lock().unwrap().events.clone();
    ev.reverse();
    ev
}

#[tauri::command]
fn clear_events(state: tauri::State<'_, Mutex<State>>) {
    let mut st = state.lock().unwrap();
    st.events.clear();
    st.save_events();
}

// ---------- v8 통합 정보/서비스/자동시작/SMART/내보내기 ----------
#[tauri::command]
fn get_system_extra() -> SystemExtra { system_extra() }

#[tauri::command]
fn get_smart() -> Vec<SmartDisk> { read_smart() }

#[tauri::command]
fn get_services() -> Vec<Service> { list_services() }

#[tauri::command]
fn service_action_cmd(
    state: tauri::State<'_, Mutex<State>>, scope: String, unit: String, action: String,
) -> Result<String, String> {
    let msg = service_action(&scope, &unit, &action)?;
    state.lock().unwrap().add_event("service", msg.clone());
    Ok(msg)
}

#[tauri::command]
fn get_autostart() -> Vec<Autostart> { list_autostart() }

#[tauri::command]
fn autostart_toggle_cmd(
    state: tauri::State<'_, Mutex<State>>, file: String, enable: bool,
) -> Result<String, String> {
    let msg = autostart_toggle(&file, enable)?;
    state.lock().unwrap().add_event("autostart", msg.clone());
    Ok(msg)
}

#[tauri::command]
fn process_signal_cmd(pid: i32, action: String) -> Result<String, String> {
    process_signal(pid, &action)
}

#[tauri::command]
fn get_ports() -> Vec<omasysteminformer_core::Port> { omasysteminformer_core::ports() }
#[tauri::command]
fn get_hw_status() -> omasysteminformer_core::Hw { omasysteminformer_core::hw_status() }
#[tauri::command]
fn kill_port_process(pid: i32, force: bool) -> Result<String, String> { omasysteminformer_core::kill(pid, force) }
#[tauri::command]
fn export_history_cmd(
    state: tauri::State<'_, Mutex<State>>, format: String,
) -> Result<String, String> {
    let samples = state.lock().unwrap().history.clone();
    let home = std::env::var("HOME").unwrap_or_default();
    let dir = std::path::PathBuf::from(&home).join("Downloads");
    let dir = if dir.is_dir() { dir } else { std::path::PathBuf::from(home) };
    let msg = export_history(&samples, &format, &dir)?;
    state.lock().unwrap().add_event("export", msg.clone());
    Ok(msg)
}


// ---------- v9 실제 RAM Top 10 + 안 쓰는 캐시 회수 (10분마다) ----------
#[tauri::command]
async fn get_ram_top10() -> RamTop {
    tauri::async_runtime::spawn_blocking(read_ram_top10).await.unwrap_or_default()
}

#[tauri::command]
async fn get_reclaim_status() -> ReclaimStatus {
    tauri::async_runtime::spawn_blocking(reclaim_status).await.unwrap_or_default()
}

#[tauri::command]
async fn reclaim_install_cmd(state: tauri::State<'_, Mutex<State>>) -> Result<String, String> {
    let msg = tauri::async_runtime::spawn_blocking(reclaim_install).await
        .map_err(|e| e.to_string())??;
    state.lock().unwrap().add_event("memory", msg.clone());
    Ok(msg)
}

#[tauri::command]
async fn reclaim_remove_cmd(state: tauri::State<'_, Mutex<State>>) -> Result<String, String> {
    let msg = tauri::async_runtime::spawn_blocking(reclaim_remove).await
        .map_err(|e| e.to_string())??;
    state.lock().unwrap().add_event("memory", msg.clone());
    Ok(msg)
}

#[tauri::command]
async fn reclaim_now_cmd(state: tauri::State<'_, Mutex<State>>) -> Result<String, String> {
    let msg = tauri::async_runtime::spawn_blocking(reclaim_now).await
        .map_err(|e| e.to_string())??;
    state.lock().unwrap().add_event("memory", msg.clone());
    Ok(msg)
}

#[tauri::command]
fn get_summary(state: tauri::State<'_, Mutex<State>>) -> String {
    let mut st = state.lock().unwrap();
    let snap = st.sampler.snapshot();
    summary_text(&snap)
}

#[tauri::command]
fn get_app_detail(name: String, exe: String) -> AppDetail {
    app_detail(&name, &exe)
}

#[tauri::command]
fn kill_app(
    state: tauri::State<'_, Mutex<State>>,
    pids: Vec<i32>,
    name: String,
    exe: String,
    force: bool,
) -> Result<String, String> {
    match kill_pids(&pids, &name, &exe, force) {
        Ok(msg) => {
            state.lock().unwrap().add_event("kill", msg.clone());
            Ok(msg)
        }
        Err(e) => {
            state
                .lock()
                .unwrap()
                .add_event("kill", format!("{name}: {e}"));
            Err(e)
        }
    }
}

#[tauri::command]
fn disable_app_cmd(
    state: tauri::State<'_, Mutex<State>>,
    name: String,
    exe: String,
) -> Result<String, String> {
    let msg = disable_app(&name, &exe)?;
    state
        .lock()
        .unwrap()
        .add_event("disable", format!("{name}: {msg}"));
    Ok(msg)
}

#[tauri::command]
fn block_app_cmd(
    state: tauri::State<'_, Mutex<State>>,
    name: String,
    exe: String,
) -> Result<String, String> {
    match block_app(&name, &exe) {
        Ok(msg) => {
            state
                .lock()
                .unwrap()
                .add_event("block", format!("{name}: {msg}"));
            Ok(msg)
        }
        Err(e) => {
            state.lock().unwrap().add_event(
                "block",
                format!("{name}: 네트워크 차단 요청 — 관리자 권한이 필요해 적용하지 않음"),
            );
            Err(e)
        }
    }
}

#[tauri::command]
fn set_nice_cmd(pids: Vec<i32>, nice: i32) -> Result<String, String> {
    set_nice(&pids, nice)
}

#[tauri::command]
fn open_location(exe: String) -> Result<String, String> {
    let clean = exe.trim_end_matches(" (deleted)");
    let dir = std::path::Path::new(clean)
        .parent()
        .ok_or("폴더를 알 수 없습니다.")?
        .to_path_buf();
    std::process::Command::new("xdg-open")
        .arg(&dir)
        .spawn()
        .map_err(|e| format!("파일관리자를 열지 못했습니다: {e}"))?;
    Ok(format!("{} 폴더를 열었습니다.", dir.display()))
}

// ---------- v3 미니 창 ----------
fn apply_mini(window: &tauri::WebviewWindow, st: &Settings) {
    // v5: 미니 모드에서는 타이틀바(창 장식)를 숨긴다. 이동은 본문 드래그로 한다.
    let _ = window.set_decorations(false);
    let (w, h) = mini_size(st.normal_w.unwrap_or(1180.0), st.normal_h.unwrap_or(900.0));
    let _ = window.set_min_size(Some(LogicalSize::new(300.0, 220.0)));
    let _ = window.set_size(LogicalSize::new(w, h));
    if let (Some(x), Some(y)) = (st.mini_x, st.mini_y) {
        let _ = window.set_position(LogicalPosition::new(x, y));
    }
    let _ = window.set_always_on_top(st.mini_always_on_top);
}

fn apply_normal(window: &tauri::WebviewWindow, st: &Settings) {
    // v5: 펼치면 타이틀바를 되돌린다
    let _ = window.set_decorations(true);
    let _ = window.set_always_on_top(false);
    let _ = window.set_min_size(Some(LogicalSize::new(320.0, 240.0)));
    let _ = window.set_size(LogicalSize::new(
        st.normal_w.unwrap_or(1180.0),
        st.normal_h.unwrap_or(900.0),
    ));
    if let (Some(x), Some(y)) = (st.normal_x, st.normal_y) {
        let _ = window.set_position(LogicalPosition::new(x, y));
    }
    let _ = window.set_min_size(Some(LogicalSize::new(860.0, 600.0)));
}

/// 현재 창 위치·크기(논리 단위)를 읽는다.
fn window_geometry(window: &tauri::WebviewWindow) -> Option<(i32, i32, f64, f64)> {
    let scale = window.scale_factor().unwrap_or(1.0);
    let pos = window.outer_position().ok()?;
    let size = window.inner_size().ok()?;
    Some((
        (pos.x as f64 / scale).round() as i32,
        (pos.y as f64 / scale).round() as i32,
        size.width as f64 / scale,
        size.height as f64 / scale,
    ))
}

#[tauri::command]
fn set_mini_mode(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Mutex<State>>,
    mini: bool,
) -> Settings {
    let mut st = state.lock().unwrap();
    // 떠나기 전 모드의 위치·크기를 기억해 둔다
    if let Some((x, y, w, h)) = window_geometry(&window) {
        if st.settings.mini {
            st.settings.mini_x = Some(x);
            st.settings.mini_y = Some(y);
        } else {
            st.settings.normal_x = Some(x);
            st.settings.normal_y = Some(y);
            st.settings.normal_w = Some(w);
            st.settings.normal_h = Some(h);
        }
    }
    st.settings.mini = mini;
    let settings = st.settings.clone();
    st.save_settings();
    drop(st);
    if mini {
        apply_mini(&window, &settings);
    } else {
        apply_normal(&window, &settings);
    }
    settings
}

#[tauri::command]
fn set_mini_always_on_top(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Mutex<State>>,
    enabled: bool,
) -> Settings {
    let mut st = state.lock().unwrap();
    st.settings.mini_always_on_top = enabled;
    let settings = st.settings.clone();
    st.save_settings();
    drop(st);
    if settings.mini {
        let _ = window.set_always_on_top(enabled);
    }
    settings
}

pub fn run() {
    let initial = load_state();
    let initial_settings = initial.settings.clone();
    tauri::Builder::default()
        .manage(Mutex::new(initial))
        .setup(move |app| {
            // 저장된 미니 상태·위치로 시작한다
            if let Some(window) = app.get_webview_window("main") {
                if initial_settings.mini {
                    apply_mini(&window, &initial_settings);
                } else if initial_settings.normal_w.is_some() {
                    apply_normal(&window, &initial_settings);
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // 드래그로 옮긴 위치를 저장한다 (최대 1초에 한 번 파일 쓰기)
            if let tauri::WindowEvent::Moved(pos) = event {
                let state = window.state::<Mutex<State>>();
                let mut st = state.lock().unwrap();
                let scale = window.scale_factor().unwrap_or(1.0);
                let x = (pos.x as f64 / scale).round() as i32;
                let y = (pos.y as f64 / scale).round() as i32;
                if st.settings.mini {
                    st.settings.mini_x = Some(x);
                    st.settings.mini_y = Some(y);
                } else {
                    st.settings.normal_x = Some(x);
                    st.settings.normal_y = Some(y);
                }
                let now_ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                if now_ms - st.last_pos_save_ms >= 1000 {
                    st.last_pos_save_ms = now_ms;
                    st.save_settings();
                }
            } else if let tauri::WindowEvent::CloseRequested { .. } = event {
                let state = window.state::<Mutex<State>>();
                state.lock().unwrap().save_settings();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_history,
            get_settings,
            save_settings,
            get_events,
            clear_events,
            get_app_detail,
            kill_app,
            disable_app_cmd,
            block_app_cmd,
            set_nice_cmd,
            open_location,
            set_mini_mode,
            set_mini_always_on_top,
            get_system_extra,
            get_smart,
            get_services,
            service_action_cmd,
            get_autostart,
            autostart_toggle_cmd,
            process_signal_cmd,
            export_history_cmd,
            get_ram_top10,
            get_reclaim_status,
            reclaim_install_cmd,
            reclaim_remove_cmd,
            reclaim_now_cmd,
            get_summary,
            get_ports,
            kill_port_process,
            get_hw_status
        ])
        .run(tauri::generate_context!())
        .expect("OMA-System 실행 실패");
}
