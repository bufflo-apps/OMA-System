# OMA-System

Linux system manager in the style of the reference screenshots: CPU / Memory /
Disk / GPU / Temperature / Network pills, a large gradient graph with a
temperature strip, a 3-hour time scrubber with hover tooltip (time, value, top
apps at that moment), an app list grouped by executable, an app detail panel
(Kill / Disable / Block / More), Apps grouped by source, Customization, and
Events. Rust + Tauri. Default theme is the photo lavender; the six Bufflo
themes (Dark Green, Navy, Dark Gray, Cafe Caramel, Light Gray, Slate Blue)
are selectable and saved. English by default, Korean switchable.

All numbers are measured on Linux: `/proc/stat`, `/proc/meminfo`,
`/proc/net/dev`, `df`, hwmon temperatures, NVIDIA (`nvidia-smi`) / AMD
(`gpu_busy_percent`) GPU usage. Anything not measurable (for example Intel GPU
usage, or temperature when no hwmon sensor exists) is shown as n/a instead of
being invented. History samples are kept for 24 hours in
`~/.local/share/bufflosystem/history.jsonl`, so the graph continues after a
restart. Settings and events live in the same folder and are never deleted by
updates.

Kill asks for confirmation (in-app dialog), refuses PID 1, kernel threads,
and itself, and verifies the process actually exited; if it ignores the
terminate signal you are asked before a force kill (-9). Core system
processes get a strong warning. Disable turns off the autostart
`.desktop` entry (Hidden=true copy in `~/.config/autostart`) or masks a user
systemd service when one exists, and says so when neither exists. Network
Block needs admin rights: the app never asks for or stores a password and
never pretends it applied a rule it could not apply; it explains exactly what
is needed.

## Mini window (v3, updated v4–v5)

The **Mini** button in the top bar shrinks the window to about a quarter of
its area (half the width and height, clamped to 320–460 × 240–360) so it can
sit beside your work. The mini window has no title bar (drag the body to move
it) and shows only the numbers — CPU, Memory, Disk, GPU, Temperature,
Network — plus a small CPU + memory two-line graph (last 90 seconds),
refreshed every second. Expanding restores the title bar. On the main screen
the pills and graph stay fixed at the top and only the app list scrolls. Missing sensors/GPU show as n/a, and CPU/temperature turn red past
your alert thresholds. Drag it to move it, toggle always-on-top with the pin
button, and double-click (or press Expand) to return to the previous size and
position. Mini state, position, and the always-on-top choice are saved and
restored on the next start.

## Build

```bash
unzip bufflosystem-261223-v6.zip
cd bufflosystem
./build-appimage.sh --install-deps --install
```

Ubuntu (apt) and Arch (pacman) are supported. Installing does not change your
default file manager or any default app.

---

# OMA-System (한국어)

사진 화면과 같은 모양의 리눅스 시스템 매니저입니다. CPU·Memory·Disk·GPU·
Temperature·Network 알약 버튼, 큰 그라데이션 그래프와 아래 온도 띠, 3시간
시간 스크러버와 마우스오버 툴팁(시각·값·그때 상위 앱), 실행파일 단위 앱
목록, 앱 상세 패널(Kill/Disable/Block/More), 출처별 Apps, 맞춤 설정,
이벤트 기록이 들어 있습니다. Rust+Tauri 기반이고, 기본 색상은 사진의 연한
라벤더이며 사용하던 테마 6종(다크그린·곤색·다크그레이·카페 카라멜·
연한그레이·슬레이트 블루)을 골라 저장할 수 있습니다. 영어 기본, 한국어
전환이 됩니다.

숫자는 전부 리눅스 실측입니다. 측정할 수 없는 항목(Intel GPU 사용률, 센서가
없을 때 온도 등)은 지어내지 않고 없음으로 표시합니다. 이력은
`~/.local/share/bufflosystem/history.jsonl`에 24시간 보관돼 앱을 껐다 켜도
그래프가 이어집니다.

Kill은 앱 내 확인 창을 거치고 PID 1·커널 스레드·자기 자신은 거부하며,
신호만 보내는 게 아니라 실제로 종료됐는지 확인합니다. 종료 신호를 무시하면
강제 종료(-9) 전에 다시 묻습니다. Disable은
자동시작을 끄거나 사용자 systemd 서비스를 mask하고, 대상이 없으면 이유를
말합니다. 네트워크 Block은 관리자 권한이 필요하며, 비밀번호를 묻거나 저장하지
않고 적용 못 한 것을 된 척하지 않습니다.

## 미니 창 (v3, v4~v5 갱신)

상단의 **[미니]** 버튼을 누르면 창이 지금의 약 1/4 크기(가로·세로 절반,
320~460 × 240~360 범위로 제한)로 줄어들어 화면 옆에 띄워놓을 수 있습니다.
미니 창은 타이틀바 없이 나오고(본문을 끌어서 이동, 펼치면 타이틀바 복귀)
CPU·Memory·Disk·GPU·Temperature·Network 숫자와 CPU·메모리 두 선 작은
그래프(최근 90초)만 1초마다 갱신됩니다. 기본 화면에서는 위 알약·그래프가
고정되고 앱 목록만 스크롤됩니다. 없는 센서/GPU는 없음으로 표시되고,
CPU·온도가 임계값을 넘으면 붉게 표시됩니다. 끌어서 이동하고, 핀 버튼으로
항상 위를 켜고 끄고, 더블클릭이나 [펼치기]로 원래 크기·위치로 돌아갑니다.
미니 상태와 위치, 항상 위 선택은 저장돼 다시 켜도 유지됩니다.

## 빌드

```bash
unzip bufflosystem-261223-v6.zip
cd bufflosystem
./build-appimage.sh --install-deps --install
```

## v6 (2026-12-23)

Progress status window for long work (task name, current item, real % with bar and done/total where known, indeterminate bar where not — never a fake %), plus completion and failure notifications. Existing preview/confirm flows, design, menus and features unchanged; nothing runs automatically. Previous version v5 should not be built.
