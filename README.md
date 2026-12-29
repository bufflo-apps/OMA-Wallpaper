# OMA-Wallpaper

Wallpaper changer for Linux (OneMoreApp). Core only: random photo from
your own folder, online photo, previous wallpaper, optional schedule.
Rust + Tauri. Pastel caramel icon and theme by default, 10 themes,
English default / Korean in Settings.

## Build

```sh
./build-appimage.sh --install-deps --install
```

Runtime needs: `curl` for online photos (usually already installed).
On KDE Plasma, `qdbus` (Kubuntu/Xubuntu KDE: `sudo apt install qdbus-qt5`,
Arch: `sudo pacman -S qt6-tools`) or `plasma-apply-wallpaperimage`.
Folder picker uses `kdialog` or `zenity` when present; you can also type
the path by hand.

## How it works

- **Change now (my folder)** picks a random photo (jpg/png/webp/bmp/gif/
  avif) from your folder, subfolders included if you keep that on, and
  avoids repeating the current one. Clicking a photo in the list sets
  that exact photo. Folder scans stop at 20,000 photos.
- **Online photo now** downloads a random photo from
  [Lorem Picsum](https://picsum.photos) — no account or API key. The
  photographer credit and source page are shown in the app. Downloads
  are kept in `~/.local/share/omawallpaper/online/` (newest 30 kept).
- **Previous wallpaper** goes back through the last 50 wallpapers this
  app set.
- **Schedule is OFF by default.** Nothing changes by itself until you
  turn on "Change automatically on a schedule" and pick an interval
  (5–1440 minutes) and source (my folder / online). It only runs while
  the app is open; "Start on login" in Settings is a separate opt-in.
  Turning the schedule on starts the timer from that moment — the first
  change is one interval later, never immediate.
- **KDE Plasma** (the main target, Xubuntu/Kubuntu KDE X11 and Arch):
  the wallpaper is set on every screen/activity through the Plasma
  shell (`org.kde.PlasmaShell.evaluateScript` via qdbus), then read
  back to verify; `plasma-apply-wallpaperimage` is the fallback. Your
  existing fill mode is left untouched.
- **Other desktops**, as far as their tools allow: GNOME/Cinnamon/MATE
  via `gsettings`, XFCE via `xfconf-query` (every backdrop property),
  LXQt via `pcmanfm-qt`, Sway via `swaymsg`, Hyprland via `hyprpaper`
  (must be running). Unknown desktops fall back to `feh`/`xwallpaper`,
  which only last until logout — the app says so when it uses them.
- Every change shows progress, then success (with the method used) or
  the failure reason with an install hint.
- State lives in `~/.local/share/omawallpaper/state.json`.

Version: omawallpaper-v4 · v0.4.0

v4: favorites/excluded, recent-repeat avoidance, history next, fair scan cap, unreadable-folder report, symlink option, virtual list, CSP hardening. v3 and below: do not build.

---

# OMA-Wallpaper (한국어)

리눅스 배경화면 교체 프로그램 (OneMoreApp). 핵심만: 내 폴더 사진 무작위
교체, 온라인 사진, 이전 사진 되돌리기, 선택 예약. Rust + Tauri.
파스텔 카라멜 아이콘·테마 기본, 테마 10종, 영어 기본 / 설정에서 한국어.

## 빌드

```sh
./build-appimage.sh --install-deps --install
```

실행에 필요한 것: 온라인 사진용 `curl`(보통 이미 있음). KDE Plasma에서는
`qdbus`(우분투 계열 `sudo apt install qdbus-qt5`, Arch
`sudo pacman -S qt6-tools`) 또는 `plasma-apply-wallpaperimage`.
폴더 선택창은 `kdialog`나 `zenity`가 있으면 쓰고, 경로를 직접 입력해도 돼요.

## 사용법

- **지금 바꾸기 (내 폴더)**: 폴더 안 사진(jpg/png/webp/bmp/gif/avif) 중
  무작위로 골라 바꿔요. 하위 폴더 포함을 켜면 하위까지 보고, 지금 사진과
  같은 건 피해요. 목록에서 사진을 누르면 그 사진으로 바로 바뀌어요.
  스캔은 최대 20,000장까지예요.
- **온라인 사진으로 바꾸기**: [Lorem Picsum](https://picsum.photos)에서
  무작위 사진을 받아요. 계정·키가 필요 없고, 사진가 출처와 출처 페이지를
  앱에 표시해요. 받은 사진은 `~/.local/share/omawallpaper/online/`에
  최신 30장까지 보관해요.
- **이전 사진으로 되돌리기**: 이 앱이 바꿨던 최근 50장 안에서 되돌아가요.
- **예약은 기본 꺼짐이에요.** "예약해서 자동으로 바꾸기"를 켜고 간격
  (5~1440분)과 가져올 곳(내 폴더/온라인)을 정해야만 동작하고, 앱이 열려
  있을 때만 돌아가요. "로그인할 때 시작"은 설정에서 따로 켜는 선택이에요.
  예약을 켜면 그때부터 시간을 세서, 첫 교체는 간격이 지난 뒤예요.
- **KDE Plasma**(주 대상, Xubuntu/Kubuntu KDE X11과 Arch): Plasma 셸
  (`qdbus`로 `evaluateScript`)을 통해 모든 화면에 적용하고, 적용됐는지
  다시 읽어 확인해요. 안 되면 `plasma-apply-wallpaperimage`로 시도해요.
  기존 채우기 방식(FillMode)은 건드리지 않아요.
- **기타 데스크톱**은 도구 범위에서 지원해요: GNOME/Cinnamon/MATE는
  `gsettings`, XFCE는 `xfconf-query`(배경 속성 전부), LXQt는
  `pcmanfm-qt`, Sway는 `swaymsg`, Hyprland는 `hyprpaper`(실행 중이어야
  함). 모르는 데스크톱은 `feh`/`xwallpaper`로 바꾸는데 로그아웃하면
  풀리며, 그 경우 앱에 그렇게 표시해요.
- 교체할 때마다 진행 중 → 완료(사용한 방식 표시) 또는 실패 이유와 설치
  안내를 보여줘요.
- 상태 파일: `~/.local/share/omawallpaper/state.json`

버전: omawallpaper-v1 · v0.1.0

## v2 (2026-12-23)

Progress status window for long work (task name, current item, real % with bar and done/total where known, indeterminate bar where not — never a fake %), plus completion and failure notifications. Existing preview/confirm flows, design, menus and features unchanged; nothing runs automatically. Previous version v1 should not be built.
