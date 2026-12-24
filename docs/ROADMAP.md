# Roadmap

## Phase 0 — Starter foundation (this archive)

- [x] Four-platform architecture documented
- [x] Rust policy model with unit tests
- [x] Tauri desktop dashboard shell
- [x] Kotlin/Compose Android shell
- [x] Browser extension prototype for Instagram and YouTube web pages
- [x] Privacy and recovery policy

## Phase 1 — Functional browser filtering

- [x] Add settings popup UI and `chrome.storage.local` schema to the extension.
- [ ] Add fixture-based selector tests for Instagram feed, Explore, Reels, Direct, and Stories.
- [ ] Add automated YouTube Shorts URL redirection and shelves/entry-point tests.
- [ ] Build Chromium and Firefox release packages and run browser integration tests.

## Phase 2 — Android app-level focus blocking

- [x] Unified Compose glass dashboard UI (Home, Shields, Quests, Safety), light/dark themes, live focus timer, local `SharedPreferences` persistence, and Accessibility status link.
- [ ] Add user-created app rules, Room persistence, and JNI bridge to `engine/focus-rules`.
- [ ] Build explicit onboarding for AccessibilityService; disclose exactly what is observed.
- [ ] Add app-level block overlay and cooldown-assisted emergency pause.
- [ ] Research selective in-app screen filtering separately; do not claim DM/Stories precision until tested on multiple app versions.

## Phase 3 — Desktop native adapters

- macOS: user-approved app-focus observer and optional Network Extension domain filter.
- Windows: user-mode process observer and optional WFP/DNS domain adapter.
- Linux: desktop-environment adapters and optional nftables/DNS module.
- Each adapter must have installer/uninstaller tests and visible status.

## Phase 4 — Quality and releases

- Battery/RAM profiling on real devices.
- OS/browser compatibility matrix and automated tests.
- Signed installers, accessibility review, security review, and reproducible release artifacts.
