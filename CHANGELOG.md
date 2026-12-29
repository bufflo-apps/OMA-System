## v11 (0.14.0) — 2026-12-29
- Mini shrink button made prominent: "작게 줄이기" in top bar and in the RAM panel header (was small "Mini" top-right, easy to miss). Mini window behavior unchanged: about quarter size, always-on-top pin, drag to move, double-click/Expand restores previous size/position, state saved.
- RAM Top 10 (PSS) + reclaim now / every-10-min buttons kept on first screen (Monitor top).

## v10 (2026-12-29)

- v10: RAM Top 10 + reclaim buttons moved to first screen (Monitor top), visible without opening Info tab.

# OMA-System changelog

## v9 (0.9.0) — 2026-12-29
- Info tab: real RAM usage Top 10 by PSS (`/proc/<pid>/smaps_rollup`,
  shared pages split between processes), grouped by executable with
  process count, PSS, % of total RAM, used/available/cache summary.
  Unreadable smaps fall back to RSS and the count is shown.
- Unused-cache reclaim (`sync` + `drop_caches=3`) every 10 minutes:
  one pkexec approval installs systemd timer
  `oma-memory-reclaim.timer` (OnUnitActiveSec=10min), reclaims once
  immediately, then every 10 minutes even with the app closed.
  Status (on/off, last, next), remove completely, reclaim now.
  Off until turned on; no password stored.

## v8 (0.8.0) — 2026-12-28
- OMA-SystemInfo integrated (Info tab) + battery, all mounts, all
  sensors, interfaces, GPU detail, SMART, process tree/search/sort/
  pause, systemd services + autostart management, threshold desktop
  alerts, history CSV/JSON export.

## v7 — 2026-12-24
- Display name unified to OMA-System. No functional change.

## v6 — 2026-12-23
- Progress status window + completion/failure notifications.

## v12 (2026-12-29)
- System + SystemInfo + SystemInformer 통합: 포트 탭 추가(포트별 사용 프로그램, 듣는 포트만, 검색, 종료·강제 종료).
- 정렬: 포트 표 머리글 클릭 정렬(오름/내림), 프로세스 정렬 방향 버튼.

## v13 (2026-12-29)
- 메모리·속도: 포트 조회 시 필요한 소켓만 찾고 프로그램 이름은 찾은 것만 읽음, 그래프 기록 정리 방식 개선, 숨은 화면 그래프 안 그림, 프로세스 200개·포트 300개까지만 표시, 검색 입력 지연.
- 화면 깨짐: 하단 메뉴 가로 스크롤·간격 축소, 포트 표 가로 스크롤, 긴 이름 말줄임, 좁은 창 대응.

## v14 (2026-12-29)
- 모니터 첫 화면에 CPU 온도·GPU 온도·디스크 온도(NVMe 포함) 카드와 네트워크 인터페이스별 속도(↓↑ Mbps)·연결 상태·링크 속도·누적 전송량·오류 현황 추가. 센서 없으면 없다고 표시.
