# TailRemote Viewer

[English](README.md) | 한국어

**CokacRemote** 또는 **TailRemote** 호스트가 실행 중인 컴퓨터에 연결하기 위한 **macOS** 및 **Windows** 네이티브 데스크톱 앱입니다.

## 만든 이유

일반적으로 브라우저에서 호스트 주소로 접속하면 원격 데스크톱이 탭 안에 열립니다. 하지만 운영체제가 브라우저보다 먼저 시스템 단축키(macOS의 `⌘Tab`, `⌘Q`, `⌘Space`, Mission Control / Windows의 `Alt+Tab`, `Win`, `Win+D`, `Alt+F4`, `Ctrl+Shift+Esc` 등)를 가로채기 때문에 원격 컴퓨터로 전달되지 않습니다.

TailRemote Viewer는 이 문제를 해결합니다. 전용 창에 호스트의 웹 뷰어를 표시하고, 원격 화면이 앞에 있는 동안 **모든 키 입력(시스템 단축키 포함)을 호스트로 전송**합니다. 로컬 컴퓨터는 이 키들에 반응하지 않습니다.

그 외의 화면, 소리, 클립보드, 파일 전송, 설정은 브라우저에서 사용하던 웹 뷰어와 동일합니다.

## 스크린샷

| macOS | Windows |
| :---: | :---: |
| <img src="./assets/macos.png" alt="TailRemote Viewer macOS 런처" width="400" /> | <img src="./assets/windows.png" alt="TailRemote Viewer Windows 런처" width="400" /> |

## 설치

### macOS

서명 및 공증된 빌드는 [Releases](https://github.com/raculus/tailremote-viewer/releases) 페이지에서 받을 수 있습니다. DMG를 열고 **TailRemote Viewer**를 응용 프로그램 폴더로 드래그하세요. **macOS 13 이상**이 필요합니다.

### Windows

**Windows 10/11 (x64)** 및 **Microsoft Edge WebView2 런타임**(Windows 11 및 대부분의 Windows 10에 기본 설치)이 필요합니다. 릴리스 빌드의 `TailRemoteViewer.exe`를 실행하거나 소스에서 직접 빌드하세요([소스에서 빌드](#windows-1)).

## 사용 방법

### macOS

1. 첫 실행 시 **손쉬운 사용** 권한을 요청합니다. **시스템 설정 → 개인정보 보호 및 보안 → 손쉬운 사용**에서 **TailRemote Viewer**를 켜 주세요. 권한을 허용하기 전에는 호스트에 연결하지 않으며, 켜는 즉시 자동으로 진행됩니다. 창에 권한은 켜졌지만 키보드 캡처를 시작하지 못했다고 표시되면 앱을 종료한 뒤 다시 실행하세요.
2. 호스트 주소를 입력하세요. 예: `device.your-tailnet.ts.net` (`https://`와 `:7443`은 생략 가능). 마지막으로 연결한 호스트는 다음 실행 시 자동으로 열립니다.
3. 호스트가 비밀번호나 액세스 토큰을 요구하면 입력하세요.

앱 종료, 다른 호스트 연결, 로컬 전체 화면 등을 사용하려면 먼저 `⌃⌥⇧⌘⎋`로 키보드를 되찾은 뒤 메뉴나 마우스를 사용하세요.

### Windows

1. 실행하면 **호스트 연결** 카드(주소 입력란 + **연결** 버튼)와 최근 기기 목록이 있는 **내 기기** 카드(클릭하여 연결, 마우스를 올려 `×`로 제거)가 포함된 어두운 프레임리스 런처가 열립니다.
2. 호스트 주소를 입력하세요. 예: `device.your-tailnet.ts.net` (`https://`와 `:7443`은 생략 가능). 명령줄 인수로 호스트 URL을 넘기면 런처를 건너뛰고 바로 연결합니다.
3. 호스트가 비밀번호나 액세스 토큰을 요구하면 입력하세요.

메뉴(**연결**, **보기**, **언어**, **도움말**)를 열거나 전체 화면(`F11`)을 전환하거나 런처로 돌아가려면(**연결 → 호스트에 연결…**) 먼저 `Ctrl+Alt+Shift+Esc`로 키보드를 되찾으세요.

### 언어 설정

장치의 언어 설정이 지원되는 언어(현재 **영어**, **한국어**)이면 자동으로 선택됩니다. 양쪽 플랫폼 런처의 언어 드롭다운이나 macOS **언어(Language)** 메뉴에서 변경할 수 있습니다. **시스템 기본값**을 선택하면 자동 선택으로 돌아가고, 언어를 지정하면 다음 실행에도 유지됩니다.

번역 파일은 `locales/` 폴더에 JSON 형식(`locales/en.json`, `locales/ko.json`)으로 저장되며 공통 `tailremote-core` Rust 라이브러리에 내장됩니다. 새 언어를 추가하려면:

1. `locales/en.json`을 `locales/<언어코드>.json`으로 복사해 번역합니다.
2. `core/src/i18n.rs`의 `BUILTIN_LOCALES`에 파일 항목을 추가합니다(필요 시 `detect_system()`에 `LANGID` 매핑 추가).
3. macOS(`./build.sh`) 및/또는 Windows(`cargo build --release -p TailRemoteViewer`)를 다시 빌드합니다.

## 키 입력 처리 방식

원격 화면이 표시되고 뷰어 창이 활성화되어 있을 때 키보드가 **캡처**됩니다.

- **macOS:** 일반 키, `⌘` `⌃` `⌥` `⇧` 조합, 단독 보조키, Caps Lock, Fn (🌐), 펑션 키, 볼륨/재생 키를 WindowServer보다 앞선 HID 레벨에서 가로챕니다(`⌘Tab`, `⌘Space`, `⌘Q`, `⌘W`, `⌘H`, `⌃←/→`, `⌘⇧3/4/5`, `⌘⌥⎋`, `⌃Space` 등). 호스트에 대응 코드가 없는 키(밝기, 키보드 백라이트, 추출, 전용 Mission Control/Launchpad/받아쓰기 키)는 버립니다.
- **Windows:** 일반 키, `Ctrl` `Alt` `Shift` `Win` 조합, 단독 보조키, Caps Lock, 한/영·한자 키(`Hangul`, `Hanja`), 펑션 키, 숫자패드 키(`extended` 플래그로 `Enter`/`NumpadEnter` 및 방향키/숫자패드 구분), 미디어 키를 저수준 키보드 훅(`WH_KEYBOARD_LL`)으로 가로챕니다. `Alt+Tab`, `Win`, `Win+D`, `Win+R`, `Alt+F4`, `Ctrl+Esc`, `Ctrl+Shift+Esc` 모두 호스트로 전송됩니다.
- **해제 단축키:** 호스트에 눌려 있던 모든 키를 해제하고 캡처를 중지한 뒤 OS로 키보드를 반환합니다.
  - **macOS:** `⌃⌥⇧⌘⎋` (앱을 가림; 다시 클릭하거나 활성화하면 캡처 재개)
  - **Windows:** `Ctrl+Alt+Shift+Esc` (창을 최소화; 복원하거나 포커스를 주면 캡처 재개)

아래 경우에만 캡처가 꺼집니다.

| 상황 | 이유 |
|---|---|
| 다른 앱이 앞에 있을 때 | 다른 앱에서 입력하는 키가 이 앱을 거치지 않도록 합니다. |
| 뷰어 창이 최소화되었거나 비활성일 때 | 보고 있지 않은 원격 화면으로 키가 가지 않도록 합니다. |
| 호스트의 로그인 폼이 표시될 때 | 페이지의 유일한 텍스트 입력란이므로 로컬 입력이 필요합니다. |
| 로컬 대화상자나 런처가 열려 있을 때 | 런처/연결 대화상자, 오류 알림, 파일 선택 창 등. |

## 클립보드

- **로컬 → 호스트:** 붙여넣기 단축키(macOS의 `⌘V`, Windows의 `Ctrl+V` 또는 `Win+V`)는 호스트로 전달된 뒤 페이지에 실제 네이티브 붙여넣기 이벤트를 발생시켜 Chrome과 동일하게 동작합니다.
- **호스트 → 로컬:** 페이지의 `navigator.clipboard.writeText` 호출을 앱이 받아 시스템 클립보드에 씁니다. 연결된 호스트의 origin에서 온 요청만 허용합니다.
- **로컬 클립보드 읽기:** 호스트의 클립보드가 바뀌면 브라우저 권한 팝업 대신 앱 브리지를 통해 로컬 클립보드 텍스트를 읽습니다. 앱이 앞에 있고 원격 화면이 표시될 때만 응답하므로, 백그라운드에서 다른 앱에서 복사한 내용은 호스트로 넘어가지 않습니다.

## 화면이 멈췄을 때

연결된 원격 화면이 보이는 동안 앱은 1초마다 영상 수신, 디코딩, 표시 상태를 비교합니다. 두 번 연속 이상이 감지되면:

- 영상 패킷이나 프레임은 계속 오는데 디코딩이 멈췄다면 호스트에 키프레임을 요청합니다. 화면이 정지해 있어 전송이 없는 경우에는 최근 입력이 있었을 때만 요청합니다. 요청 간격은 최소 5초입니다.
- 디코딩은 계속되는데 표시만 멈췄다면 로그에 기록합니다. 비디오 소스를 지우거나 재연결하지 않습니다.
- 영상이 일시 정지되었다면 비디오 소스, 오디오, 입력 채널을 유지한 채 재생을 재개합니다.

카운터는 정상인데 화면이 멈춘 것처럼 보이면 마우스로 **보기 → 영상 다시 표시**를 선택하세요. 로그에 `manual refresh` 기록을 남기고 최대 5초마다 한 번 키프레임을 요청합니다.

> **macOS (WebKit) 전용:** 호스트가 `jitterBufferTarget`을 양수에서 자동으로 되돌릴 때, WebKit과 RTP `playout-delay` 확장이 맞물려 디코딩은 계속되지만 새 프레임을 표시하지 못하는 현상이 발생할 수 있습니다([timing.cc](https://github.com/WebKit/WebKit/blob/main/Source/ThirdParty/libwebrtc/Source/webrtc/modules/video_coding/timing/timing.cc), [video_render_frames.cc](https://github.com/WebKit/WebKit/blob/main/Source/ThirdParty/libwebrtc/Source/webrtc/video/render/video_render_frames.cc)). macOS에서는 전송하는 SDP offer의 비디오 섹션에서 해당 확장만 제거합니다. Windows는 Chromium(WebView2)을 사용하므로 확장을 제거하지 않고 모니터링/복구만 수행합니다.

### 진단 로그

두 플랫폼 모두 같은 위치에 UTC 로그를 기록하며, 5 MiB를 넘으면 같은 폴더의 `log.previous.txt`로 회전합니다.

- **macOS:** `~/.tailremoteclient/log.txt`
- **Windows:** `%USERPROFILE%\.tailremoteclient\log.txt` (최근 호스트는 `?token=` 비밀값이 저장되지 않도록 origin만 `settings.json`에 저장되며, WebView2 데이터는 `%LOCALAPPDATA%\TailRemoteViewer\WebView2`에 위치)

| 항목 | 의미 |
|---|---|
| `offer kind=initial playoutDelay=removed` | *(macOS)* 호스트로 보낸 비디오 offer에서 확장이 제거됨. 없었으면 `absent`. |
| `timing playoutDelay=off` / `jitterTargetMs` | 수신기 지터 타깃(ms 또는 `auto`) 및 macOS에서의 answer 확장 상태. |
| `emitted` / `rendered` / `playerFrames` | 지터 버퍼를 나온 프레임 수, WebRTC가 렌더링한 프레임 수, 비디오 요소가 센 프레임 수. |
| `frameTime` / `frameRtp` | 마지막 표시 콜백의 미디어 시각 및 RTP 타임스탬프. |
| `stream pc…` | 연결 번호, 코덱, 수신 바이트, 디코딩 속도(`fps`), 표시 속도(`shown`), 재생 시계, 손실 및 지연(`-`는 측정 불가). |
| `GAP NO-MEDIA` / `FRAME-GAP` / `DECODE-GAP` | 입력 후 수신 없음 / 수신 바이트는 증가하나 디코딩 정지 / 완전한 프레임은 증가하나 디코딩 정지. |
| `GAP PRESENT-GAP` / `CLOCK-GAP` / `PAUSED` | 표시 콜백 정지 / 표시 통계가 없고 재생 시계 정지 / 재생 일시 정지. |
| `ACTION` / `RESUMED` | 앱이 수행한 조치 / 다시 진행이 확인된 단계와 소요 시간. |
| `timer gapMs` / `main timer gapMs` | 웹 페이지 또는 앱의 타이머 지연. |
| `PANIC:` | *(Windows)* 종료 전 기록/플러시된 치명적 패닉 메시지와 위치. |

영상 진단은 최근 입력 여부만 기록하며 어떤 키를 눌렀는지는 기록하지 않습니다. 다른 줄에는 호스트 이름, 단축키, 보조키가 포함될 수 있으므로 로그를 공유할 때는 필요한 구간의 `stream` 줄만 골라내세요.

## 안전 장치

- **링크:** 호스트를 벗어나는 링크는 `http`/`https`에 한해 기본 브라우저로 엽니다.
- **macOS 전용:**
  - **시스템 단축키:** 캡처 중 `CGSSetSymbolicHotKeyEnabled`로 macOS 시스템 단축키를 비활성화해 HID 탭을 보완하고, 중지/크래시 시(또는 강제 종료 후 다음 실행 시) 즉시 복구합니다.
  - **Caps Lock:** 캡처 중 `hidutil`로 Caps Lock을 F20으로 리매핑해(기존 사용자 매핑 유지) 로컬 입력 소스가 바뀌지 않도록 하며, 앱이 크래시해도 헬퍼 프로세스가 복구합니다.
  - **응답 없음 대비:** 이벤트 탭이 응답하지 않으면 macOS가 자동으로 끄므로 `⌘⌥⎋`로 강제 종료할 수 있습니다.
  - **보안 키보드 입력:** 로그인 후 WebKit이 남긴 이 프로세스의 보안 입력을 해제하며, 다른 앱이 보안 입력을 잡고 있으면 로컬 이벤트 스트림(`via=app`)으로 키를 전달하고 창 부제목에 경고합니다.
- **Windows 전용:**
  - **주입된 이벤트 무시:** `WH_KEYBOARD_LL` 훅이 `LLKHF_INJECTED` 이벤트를 무시하므로 합성 붙여넣기 입력이 루프되지 않습니다.
  - **훅 응답성 유지:** 키보드 작업을 큐에 넣고 `WM_APP` 메시지로 비동기 처리해 Windows 훅 타임아웃을 피합니다.
  - **종료 및 크래시 안전성:** 종료 시 훅을 항상 해제하고, 패닉 훅이 종료 전 로그를 기록/플러시합니다.

## 알려진 제한 사항

### 공통

- **Caps Lock 입력 소스 전환:** CokacRemote 호스트의 입력 소스를 Caps Lock으로 전환하려면 호스트가 CokacRemote 1.3.6 이상이어야 합니다.
- **하드웨어 키:** 전원 버튼, 생체 인식 센서 등 하드웨어가 직접 관리하는 키는 가로챌 수 없습니다.

### macOS

- **키를 먼저 가져가는 다른 앱:** 이벤트 탭 아래에서 HID 장치를 독점하는 도구(예: Karabiner-Elements)나 드라이버 수준 손쉬운 사용 단축키(예: 고정 키)가 먼저 키를 받습니다.
- **비디오 코덱:** WebKit이 HEVC 대신 H.264로 연결될 수 있습니다.
- **WebKit 요소 전체 화면:** `Esc`도 호스트로 전송됩니다. 나가려면 툴바 또는 `⌃⌥⇧⌘⎋`를 사용하세요.

### Windows

- **OS 예약 단축키:** `Ctrl+Alt+Del`과 `Win+L`은 Windows 커널/SAS 수준에서 예약되어 있어 사용자 모드 훅으로 가로챌 수 없습니다.

## 소스에서 빌드

두 플랫폼 모두 공통 **`tailremote-core`** Rust 크레이트(`core/`)를 공유하며, 키 매핑, 키 라우팅 규칙, URL/origin 정규화, 내장 다국어, UTC 파일 로깅, 공통 뷰어 스크립트를 담당합니다.

### 공통 코어 (`core/`)

| 파일 | 역할 |
|---|---|
| `core/src/ffi.rs` / `core/include/tailremote_core.h` | macOS Swift 셸과 연결되는 C FFI 브리지 |
| `core/src/key_router_mac.rs` / `core/src/key_router_win.rs` | 키 전달/차단 규칙 및 해제 단축키 |
| `core/src/key_map_mac.rs` / `core/src/key_map_win.rs` | 플랫폼 키 코드 → W3C `KeyboardEvent.code` 테이블 |
| `core/src/scripts.rs` | 공통 뷰어 페이지 브리지 스크립트(`state`, 클립보드, `StreamMonitor`, `#softKeyboard` 가드) |
| `core/src/config.rs` | URL 정규화, 동일 origin 검사, origin 전용 최근 호스트 저장 |
| `core/src/i18n.rs` | 내장 JSON 언어 파일 로더, OS 언어 감지, 문자열 포맷팅 |
| `core/src/log.rs` | 5 MiB 회전 지원 백그라운드 UTC 파일 로거 |

### macOS

**Rust**(`tailremote-core` 빌드용), **Swift 5.10 이상**(Xcode Command Line Tools), 서명 인증서(로컬 ad-hoc 빌드 시 `SIGN_IDENTITY="-"`, 배포용은 `Developer ID Application`)가 필요합니다.

```sh
# build.sh가 tailremote-core 정적 라이브러리를 먼저 빌드하고 Swift 앱에 링크합니다.
SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" ./build.sh
open "/Applications/TailRemote Viewer.app"
```

테스트:
- 공통 Rust 코어: `cargo test -p tailremote-core`
- Swift 셸 / Caps Lock 리매핑: `cargo build --release -p tailremote-core && swift test -Xlinker -L"$PWD/target/release"`
- 영상 복구 결정: `node --test Tests/StreamMonitor.test.mjs`

Safari 웹 인스펙터는 `defaults write com.tailremote.viewer WebInspector -bool YES` 설정 후 재시작하면 연결할 수 있습니다.

| 파일 | 역할 |
|---|---|
| `Sources/TailRemoteViewer/CoreBridge.swift` | `tailremote-core` C FFI 문자열/URL/origin/스크립트 헬퍼 |
| `Sources/TailRemoteViewer/KeyRouter.swift` | Rust `MacKeyRouter`를 감싸는 얇은 Swift 래퍼 |
| `Sources/TailRemoteViewer/KeyCapture.swift` | HID 이벤트 탭, 시스템 단축키, 크래시 가드, 보안 입력 감지 |
| `Sources/TailRemoteViewer/StreamMonitor.swift` | 영상 진행 확인, 복구, 진단 로그 |
| `Sources/TailRemoteViewer/CapsLockRemap.swift` | macOS 캡처 중 Caps Lock을 F20으로 보고 |
| `Sources/TailRemoteViewer/ViewerController.swift` | WebKit 창, 페이지 브리지, 클립보드, 다운로드, 파일 선택 창 |
| `Sources/TailRemoteViewer/AppDelegate.swift` | 메뉴, 권한 게이트, 앱 활성화 |
| `Sources/TailRemoteViewer/L10n.swift` | Rust `i18n`을 감싸는 얇은 Swift 래퍼 |
| `Sources/TailRemoteViewer/Log.swift` | Rust `log`를 감싸는 얇은 Swift 래퍼 |

#### macOS 릴리스 빌드

`Packaging/Info.plist`의 버전을 올리고 커밋한 뒤 Mac에서 `scripts/make-dmg.sh`를 실행하세요. 빌드, 서명, 공증 후 `dist/`에 DMG, `SHA256SUMS.txt`, 릴리스 노트를 생성하고 `v<version>` 태그를 붙입니다. 옵션은 `scripts/make-dmg.sh --help`로 확인할 수 있습니다.

### Windows

Rust (`x86_64-pc-windows-msvc`), Visual Studio 2022 C++ Build Tools, Microsoft Edge WebView2 런타임이 필요합니다.

```powershell
# Developer PowerShell/Command Prompt에서 실행 (또는 vcvars64.bat 호출 후 실행)
cargo test -p tailremote-core
cargo build --release -p TailRemoteViewer
# 출력: target\release\TailRemoteViewer.exe
```

| 파일 | 역할 |
|---|---|
| `windows/src/main.rs` | Win32 창, DPI 스케일링, 메뉴, DWM 다크/라운드 스타일, WebView2 호스트, 앱 아이콘, 클립보드, 다운로드, 패닉 훅 |
| `windows/src/launcher.rs` | 내장 다크 프레임리스 리사이즈 가능 런처 UI (HTML/CSS/JS) |
| `windows/src/key_capture.rs` | `WH_KEYBOARD_LL` 훅, 보조키 추적, 비동기 작업 큐 |
| `windows/build.rs` / `windows/tailremote.rc` | `Packaging/TailRemoteViewer.ico`를 컴파일해 `.exe`에 임베드 |

### WebKit playout-delay 회귀 테스트 (Linux)

실제 TailRTC 송신기와 Playwright WebKit을 연결하는 선택적 테스트입니다. Swift, CMake, OpenSSL 3 개발 파일, libx264 지원 FFmpeg, WebKit 포함 Python Playwright, [cokactail](https://github.com/kstost/cokactail)의 `tailrtc` 폴더(`--rtc`로 전달)가 필요합니다.

```sh
python3 Tests/playout/replay.py --ip <이 컴퓨터의 IPv4 주소>
```

## 면책 조항

TailRemote Viewer는 어떠한 명시적 또는 묵시적 보증 없이 무료로 "있는 그대로(AS IS)" 제공됩니다. 본 소프트웨어에는 버그, 오류, 보안 취약점 또는 기타 결함이 포함될 수 있으며 모든 상황에서 정확하고 안정적이며 안전하게 동작함을 보장하지 않습니다.

**본 소프트웨어의 사용에 따른 모든 책임은 전적으로 사용자에게 있습니다.**

관련 법률이 허용하는 최대 범위 내에서, 개발자 및 기여자는 본 소프트웨어의 사용 또는 사용 불가로 인해 발생하는 데이터 손실, 데이터 손상, 개인정보 유출, 무단 접근, 의도하지 않은 원격 동작, 시스템 장애, 금전적 손실, 업무 중단 및 기타 모든 직접적·간접적·부수적·결과적 손해에 대해 책임을 지지 않습니다.

사용자는 적절한 백업 유지, 보안 조치 적용, 사용 목적에의 적합성 판단에 대한 책임을 집니다.

## 라이선스

TailRemote Viewer는 [GNU Affero General Public License v3.0](LICENSE) 하에 배포됩니다. 소스 코드는 <https://github.com/raculus/tailremote-viewer>에 있습니다.
