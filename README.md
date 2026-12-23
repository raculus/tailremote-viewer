# TailRemote Viewer

English | [한국어](README.ko.md)

A native desktop app for **macOS** and **Windows** for connecting to a computer that runs a **CokacRemote** or **TailRemote** host.

## Why it exists

Those hosts are normally used from a browser: you open the host's address and the remote desktop appears in a tab. That works, but the operating system keeps system shortcuts for itself—`⌘Tab`, `⌘Q`, `⌘Space`, Mission Control on macOS, or `Alt+Tab`, `Win`, `Win+D`, `Alt+F4`, `Ctrl+Shift+Esc` on Windows—because the OS acts on them before the browser sees them.

TailRemote Viewer closes that gap. It shows the host's own web viewer in a dedicated window and, while the remote screen is in front, sends **every key to the host**, system shortcuts included. Your local computer reacts to none of them.

Everything else is the host's web viewer as you know it from the browser: the same picture, sound, clipboard, file transfer and settings.

## Screenshots

| macOS | Windows |
| :---: | :---: |
| <img src="./assets/macos.png" alt="TailRemote Viewer macOS launcher" width="400" /> | <img src="./assets/windows.png" alt="TailRemote Viewer Windows launcher" width="400" /> |

## Install

### macOS

A signed and notarized build is on the [Releases](https://github.com/raculus/tailremote-viewer/releases) page. Open the DMG and drag **TailRemote Viewer** to Applications. Requires **macOS 13 or later**.

### Windows

Requires **Windows 10/11 (x64)** and the **Microsoft Edge WebView2 Runtime** (preinstalled on Windows 11 and most Windows 10 systems). Run `TailRemoteViewer.exe` from a release build, or build it from source (see [Build from source](#windows-1)).

## Use

### macOS

1. On first launch the app asks for **Accessibility** permission. Turn on **TailRemote Viewer** in **System Settings → Privacy & Security → Accessibility**. The app does not connect until you do, and continues automatically once enabled. If the window says permission is enabled but keyboard capture did not start, quit and reopen the app.
2. Enter the host's address, for example `device.your-tailnet.ts.net` (`https://` and `:7443` can be left out). The last host you connected to is opened automatically next time.
3. If the host asks for a password or an access token, type it.

To quit the app, connect to another host or use local full screen, first take the keyboard back with `⌃⌥⇧⌘⎋`, then use the menu or the mouse.

### Windows

1. On launch, a compact dark frameless launcher opens with a **Connect to Host** card (address input + **Connect** button) and a **My Devices** card listing recent hosts (click to connect, hover `×` to remove).
2. Enter the host's address, for example `device.your-tailnet.ts.net` (`https://` and `:7443` can be left out). Passing a host URL on the command line skips the launcher and connects directly.
3. If the host asks for a password or an access token, type it.

To use the menus (**Connection**, **View**, **Language**, **Help**), toggle full screen (`F11`), or return to the launcher (**Connection → Connect to Host…**), first take the keyboard back with `Ctrl+Alt+Shift+Esc`.

### Language

The app automatically selects the language based on your device's language settings when supported (currently **English** and **Korean**). You can choose a language from the launcher dropdown on either platform or the macOS **Language** menu; choose **System Default** to return to automatic selection.

Translations live in `locales/` as JSON files (`locales/en.json`, `locales/ko.json`) and are embedded in the shared `tailremote-core` Rust library. To add a new language:

1. Copy `locales/en.json` to `locales/<code>.json` and translate the values.
2. Add the file to `BUILTIN_LOCALES` in `core/src/i18n.rs` (and optionally map its primary `LANGID` in `detect_system()`).
3. Rebuild on macOS (`./build.sh`) and/or Windows (`cargo build --release -p TailRemoteViewer`).

## How keys are handled

When the remote screen is visible and the viewer window is active, the keyboard is **captured**:

- **macOS:** ordinary keys, combinations with `⌘` `⌃` `⌥` `⇧`, modifiers pressed alone, Caps Lock, Fn (🌐), function keys, and volume/playback keys are intercepted at the HID level before WindowServer acts on them (`⌘Tab`, `⌘Space`, `⌘Q`, `⌘W`, `⌘H`, `⌃←/→`, `⌘⇧3/4/5`, `⌘⌥⎋`, `⌃Space`, etc.). Keys the host has no code for (brightness, keyboard backlight, eject, dedicated Mission Control/Launchpad/Dictation keys) are dropped.
- **Windows:** ordinary keys, combinations with `Ctrl` `Alt` `Shift` `Win`, modifiers pressed alone, Caps Lock, Korean/IME keys (`Hangul`, `Hanja`), function keys, numpad keys (distinguishing `Enter`/`NumpadEnter` and navigation/numpad via extended flag), and media keys are intercepted by a low-level keyboard hook (`WH_KEYBOARD_LL`). Shortcuts such as `Alt+Tab`, `Win`, `Win+D`, `Win+R`, `Alt+F4`, `Ctrl+Esc`, and `Ctrl+Shift+Esc` all go to the host.
- **Release chord:** releases every key still held on the host, stops capturing, and hands the keyboard back to the OS:
  - **macOS:** `⌃⌥⇧⌘⎋` (hides the app; click or activate it to capture again)
  - **Windows:** `Ctrl+Alt+Shift+Esc` (minimizes the window; restore or focus it to capture again)

Capture is off only in the cases below.

| When | Why |
|---|---|
| Another app is in front | Keyboard capture is suspended so keys typed in other apps never pass through this one. |
| The viewer window is minimized or unfocused | Keys should not go to a remote screen you are not looking at. |
| The host's sign-in form is showing | It is the only text field on the page, so typing has to stay local. |
| A local dialog or launcher is open | The launcher/connect dialog, an error prompt, or a file chooser. |

## Clipboard

- **Local → host:** the paste shortcut (`⌘V` on macOS, `Ctrl+V` or `Win+V` on Windows) is captured for the host and followed by a real native paste event in the page, so clipboard sync behaves like Chrome.
- **Host → local:** the page's `navigator.clipboard.writeText` is received by the app and written to the system clipboard. Only requests from the connected host's origin are honoured.
- **Reading the local clipboard:** when the host's clipboard changes, the page reads local clipboard text through the app bridge instead of showing a browser permission prompt. The app answers only while it is in front and showing the remote screen, so text copied in other apps while the viewer is in the background is never handed to the host.

## When the picture freezes

While a connected remote screen is visible, the app compares video reception, decoding and presentation once a second. If something is wrong in two consecutive samples:

- If video packets or frames keep arriving but decoding has stopped, it asks the host for a keyframe. When the screen is still and nothing is being sent, it asks only if there was recent input. Requests are at least 5 seconds apart.
- If decoding continues and only presentation has stopped, it writes that to the log. It does not clear the video source or reconnect.
- If the video is paused, it resumes playback, keeping the video source, audio and input channel.

If the picture looks frozen while the counters look normal, choose **View → Refresh Video** with the mouse. This writes a `manual refresh` mark to the log and asks for a keyframe, at most once every 5 seconds.

> **macOS (WebKit) only:** when the host resets `jitterBufferTarget` from a positive number back to automatic, WebKit can combine with the RTP `playout-delay` extension so decoding continues without presenting new frames (see [timing.cc](https://github.com/WebKit/WebKit/blob/main/Source/ThirdParty/libwebrtc/Source/webrtc/modules/video_coding/timing/timing.cc) and [video_render_frames.cc](https://github.com/WebKit/WebKit/blob/main/Source/ThirdParty/libwebrtc/Source/webrtc/video/render/video_render_frames.cc)). On macOS, the app removes only that extension from the video section of outgoing SDP offers; Windows uses Chromium (WebView2) and keeps monitoring/recovery without stripping it.

### Diagnostic log

Both platforms write UTC logs to the same location and rotate past 5 MiB to `log.previous.txt` in the same folder:

- **macOS:** `~/.tailremoteclient/log.txt`
- **Windows:** `%USERPROFILE%\.tailremoteclient\log.txt` (recent hosts are saved origin-only in `settings.json`, so `?token=` secrets are never written to disk; WebView2 data lives in `%LOCALAPPDATA%\TailRemoteViewer\WebView2`)

| Entry | Meaning |
|---|---|
| `offer kind=initial playoutDelay=removed` | *(macOS)* The extension was removed from the video offer sent to the host. `absent` if it was not there. |
| `timing playoutDelay=off` / `jitterTargetMs` | Receiver jitter target in milliseconds or `auto` (and answer extension status on macOS). |
| `emitted` / `rendered` / `playerFrames` | Frames that left the video jitter buffer, frames rendered by WebRTC, and frames counted by the video element. |
| `frameTime` / `frameRtp` | Media time and RTP timestamp from the last presentation callback. |
| `stream pc…` | Connection number, codec, bytes received, decode rate (`fps`), presentation rate (`shown`), playback clock, loss and delay. `-` means not measurable. |
| `GAP NO-MEDIA` / `FRAME-GAP` / `DECODE-GAP` | Nothing received after input / decoding stopped while received bytes grew / decoding stopped while complete frames grew. |
| `GAP PRESENT-GAP` / `CLOCK-GAP` / `PAUSED` | Presentation callbacks stopped / no presentation statistics and the playback clock stopped / playback paused. |
| `ACTION` / `RESUMED` | What the app did / the stage at which progress was seen again, and how long it took. |
| `timer gapMs` / `main timer gapMs` | Timer delay in the web page or in the app. |
| `PANIC:` | *(Windows)* Fatal panic message and source location flushed before exit. |

The video diagnostics record only whether there was recent input, never which keys. Other lines can contain host names, shortcuts and modifier keys, so pick out the `stream` lines for the period you need when sharing a log.

## Safeguards

- **Links:** links leaving the host open in your default browser, and only for `http` or `https` URLs.
- **macOS-specific:**
  - **System shortcuts:** backs up the HID tap by disabling macOS system shortcuts while capturing via `CGSSetSymbolicHotKeyEnabled` and restoring them immediately on stop/crash (or next launch after a force-quit).
  - **Caps Lock:** remaps Caps Lock to F20 via `hidutil` while capturing (keeping your own mappings) so macOS does not switch its local input source, and restores it via a helper process even if the app crashes.
  - **If the app hangs:** macOS switches off an unresponsive event tap, returning the keyboard so you can force-quit with `⌘⌥⎋`.
  - **Secure keyboard entry:** clears this process's own Secure Event Input left behind by WebKit after signing in; if another app holds it, routes keys through the local event stream (`via=app`) and warns in the window subtitle.
- **Windows-specific:**
  - **Injected events:** the `WH_KEYBOARD_LL` hook ignores `LLKHF_INJECTED` events so synthetic native paste input never loops.
  - **Hook responsiveness:** keyboard actions are queued and posted via `WM_APP` so the hook callback returns immediately without hitting Windows' hook timeout.
  - **Non-blocking shutdown & crash safety:** the hook is always removed on exit, and a panic hook logs and flushes before exiting.

## Known limits

### Shared

- **Caps Lock as the input source key:** switching a CokacRemote host's input source with Caps Lock needs CokacRemote 1.3.6 or later on the host.
- **Hardware keys:** power buttons, biometric sensors, and hardware-managed keys cannot be intercepted.

### macOS

- **Other apps that take keys first:** tools that seize the HID device below the event tap (e.g., Karabiner-Elements) and driver-level accessibility shortcuts (e.g., Sticky Keys) still see keys first.
- **Video codec:** WebKit may connect with H.264 instead of HEVC.
- **WebKit element full screen:** `Esc` goes to the host as well; leave with the toolbar or `⌃⌥⇧⌘⎋`.

### Windows

- **OS-reserved shortcuts:** Windows reserves `Ctrl+Alt+Del` and `Win+L` at the kernel/SAS level, so they cannot be intercepted by a user-mode hook.

## Build from source

Both platforms share the **`tailremote-core`** Rust crate (`core/`), which owns key mapping, key routing rules, URL/origin normalization, embedded localization, UTC file logging, and shared viewer scripts.

### Shared Core (`core/`)

| File | Role |
|---|---|
| `core/src/ffi.rs` / `core/include/tailremote_core.h` | C FFI bridge linked into the macOS Swift shell |
| `core/src/key_router_mac.rs` / `core/src/key_router_win.rs` | Key forwarding/blocking rules and release chords |
| `core/src/key_map_mac.rs` / `core/src/key_map_win.rs` | Platform key codes to W3C `KeyboardEvent.code` tables |
| `core/src/scripts.rs` | Shared viewer page bridge scripts (`state`, clipboard, `StreamMonitor`, `#softKeyboard` guard) |
| `core/src/config.rs` | URL normalization, same-origin checks, and origin-only recent-hosts persistence |
| `core/src/i18n.rs` | Embedded JSON locale loader, OS language detection, and formatting |
| `core/src/log.rs` | Background UTC file logger with 5 MiB rotation |

### macOS

Requires **Rust** (to build `tailremote-core`), **Swift 5.10 or later** (Xcode Command Line Tools), and a signing identity (use `SIGN_IDENTITY="-"` for ad-hoc local builds, or a `Developer ID Application` certificate for distribution).

```sh
# build.sh compiles tailremote-core as a static library and links it into the Swift app
SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" ./build.sh
open "/Applications/TailRemote Viewer.app"
```

Tests:
- Shared Rust core: `cargo test -p tailremote-core`
- Swift shell / Caps Lock remap: `cargo build --release -p tailremote-core && swift test -Xlinker -L"$PWD/target/release"`
- Video recovery decisions: `node --test Tests/StreamMonitor.test.mjs`

Safari's Web Inspector can attach only after `defaults write com.tailremote.viewer WebInspector -bool YES` and a restart.

| File | Role |
|---|---|
| `Sources/TailRemoteViewer/CoreBridge.swift` | C FFI string/URL/origin/script helpers for `tailremote-core` |
| `Sources/TailRemoteViewer/KeyRouter.swift` | Thin Swift wrapper over Rust `MacKeyRouter` |
| `Sources/TailRemoteViewer/KeyCapture.swift` | HID event tap, system shortcuts, crash guard, and secure-input detection |
| `Sources/TailRemoteViewer/StreamMonitor.swift` | Video progress checks, recovery, and diagnostic log |
| `Sources/TailRemoteViewer/CapsLockRemap.swift` | Reports Caps Lock as F20 while capturing on macOS |
| `Sources/TailRemoteViewer/ViewerController.swift` | WebKit window, page bridge, clipboard, downloads, and file chooser |
| `Sources/TailRemoteViewer/AppDelegate.swift` | Menus, permission gate, and app activation |
| `Sources/TailRemoteViewer/L10n.swift` | Thin Swift wrapper over Rust `i18n` |
| `Sources/TailRemoteViewer/Log.swift` | Thin Swift wrapper over Rust `log` |

#### Making a macOS release

Raise the version in `Packaging/Info.plist`, commit, and run `scripts/make-dmg.sh` on a Mac. It builds, signs and notarizes, writes the DMG, `SHA256SUMS.txt` and release notes to `dist/`, and tags the commit `v<version>`. `scripts/make-dmg.sh --help` lists the options.

### Windows

Requires Rust (`x86_64-pc-windows-msvc`), Visual Studio 2022 C++ Build Tools, and the Microsoft Edge WebView2 Runtime.

```powershell
# Run from a Developer PowerShell/Command Prompt (or after calling vcvars64.bat)
cargo test -p tailremote-core
cargo build --release -p TailRemoteViewer
# Output: target\release\TailRemoteViewer.exe
```

| File | Role |
|---|---|
| `windows/src/main.rs` | Win32 window, DPI scaling, menus, DWM dark/rounded styling, WebView2 host, app icon, clipboard, downloads, panic hook |
| `windows/src/launcher.rs` | Built-in dark frameless resizable launcher UI (HTML/CSS/JS) |
| `windows/src/key_capture.rs` | `WH_KEYBOARD_LL` hook, modifier tracking, and async action queue |
| `windows/build.rs` / `windows/tailremote.rc` | Compiles and embeds `Packaging/TailRemoteViewer.ico` into the `.exe` |

### WebKit playout-delay regression test (Linux)

An optional test that connects a real TailRTC sender to Playwright WebKit. Needs Swift, CMake, OpenSSL 3 dev files, FFmpeg with libx264, Python Playwright with WebKit, and the `tailrtc` folder from [cokactail](https://github.com/kstost/cokactail) (pass with `--rtc`):

```sh
python3 Tests/playout/replay.py --ip <this computer's IPv4 address>
```

## Disclaimer

TailRemote Viewer is provided free of charge, "AS IS", without warranty of any kind, either express or implied. The software may contain bugs, errors, security vulnerabilities, or other defects and is not guaranteed to operate correctly, reliably, or securely under all circumstances.

**Use this software entirely at your own risk.**

To the maximum extent permitted by applicable law, the developers and contributors shall not be held liable for any damages or losses arising from the use of or inability to use this software, including but not limited to data loss, data corruption, privacy breaches, unauthorized access, unintended remote actions, system failures, financial losses, business interruptions, or any other direct, indirect, incidental, or consequential damages.

Users are responsible for maintaining appropriate backups, implementing adequate security measures, and ensuring that the software is suitable for their intended use.

## License

TailRemote Viewer is released under the [GNU Affero General Public License v3.0](LICENSE). The source code is at <https://github.com/raculus/tailremote-viewer>.
