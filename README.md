# FOCUSFORGE

**One focus system. Four platforms. One shared rule model.**

FOCUSFORGE is an open-source, local-first digital-distraction blocker for Android, macOS, Windows, and Linux. The repository is a starter implementation: it contains a shared Rust rules engine, a desktop dashboard shell, an Android Compose shell, and a browser extension prototype. It is **not yet a finished OS-level blocker**.

## What this starter includes

- `engine/focus-rules`: shared, platform-neutral schedule and rule evaluation in Rust.
- `desktop`: Tauri 2 + React dashboard shell for macOS, Windows, and Linux.
- `android`: Kotlin + Jetpack Compose dashboard shell and an opt-in foreground-package observer.
- `browser-extension`: Manifest V3 prototype that hides selected Instagram and YouTube surfaces on supported desktop browsers.
- `docs`: architecture, platform limits, privacy and recovery policy, build guide, and implementation roadmap.
- `design`: visual identity and UI design system guidelines (glass cards, Material You typography, streaks/quests, dark/light themes).
- Planned Android module map: see [android/MODULES.md](android/MODULES.md) (`core`, `accessibility`, `instagram-shield`, `youtube-shield`, `web-shield`, `focus-engine`, `device-policy`).

## Platform plan

| Platform | Starter present | Planned blocking path | Important limitation |
|---|---:|---|---|
| Android phones/tablets | Yes | Kotlin app; explicit AccessibilityService consent for app-level focus detection; optional local VPN/domain filter later | A separate app cannot reliably remove individual views inside every third-party app. Accessibility-based page detection is version-sensitive. |
| macOS | Desktop shell | Browser extension; optional Network Extension system extension for domain filtering; app-focus monitor with user approval | Network Extension deployment requires Apple's supported entitlement/configuration and user approval. |
| Windows 10/11 | Desktop shell | Browser extension; optional Windows Filtering Platform integration for network filtering; app-focus monitor | Deep system filtering needs careful native implementation, signing, and administrator consent. |
| Linux | Desktop shell | Browser extension; optional nftables/DNS integration; desktop-environment app-focus adapter | nftables changes need elevated privileges; Wayland/X11 behavior differs. |

The browser extension is the first cross-desktop enforcement layer because it can target specific web pages while keeping useful site features available. Native system-wide filters are separate adapters, not one universal switch.

## Build prerequisites

- Rust stable toolchain (Cargo)
- Node.js LTS + npm
- Tauri 2 prerequisites for the current desktop OS (WebView2 on Windows, WebKitGTK on Linux, WebKit on macOS)
- Android Studio with a compatible JDK, Android SDK, and Gradle installation for the Android project

See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) before building the desktop shell.

## Quick checks

```bash
cargo test --manifest-path engine/focus-rules/Cargo.toml
cd desktop && npm install && npm run build
```

Open `android/` in Android Studio to sync and run the Android shell. This repository currently does not include a Gradle wrapper JAR.

## Browser extension prototype

Load `browser-extension/` as an unpacked extension in a Chromium-based browser. It contains no analytics, remote scripts, or account system. The Instagram/YouTube page selectors are heuristic and may need updating when those sites change their markup. It is a prototype, not a guarantee of complete filtering.

## Privacy principles

- No account, telemetry, analytics, advertising, or cloud sync by default.
- Rules and settings stay local.
- The Android observer is opt-in and observes app package transitions only; it does not request access to window text or screenshots in this starter.
- The browser extension runs only on its declared site permissions.
- Network-level filtering should use domain-level metadata only; do not collect page contents or browsing history.

## Safety and recovery

FOCUSFORGE is a self-control tool, not device-management malware. It will not attempt to make itself undeletable, hide from the owner, block operating-system Settings, or prevent a user from uninstalling it. Strict sessions should have a visible end time, emergency exit, and documented recovery path. Any later administrator-level integration must be transparent, reversible, and separately consented to.

## Status

This is an initial source scaffold. The UI shells and shared rules engine are present; OS adapters, full app blocking, accessibility-tested page selectors, signed installers, and release automation remain roadmap work. See [ROADMAP.md](docs/ROADMAP.md).

## License

MIT. Third-party projects listed in the documentation are research references only; no external source code has been copied into this starter.
