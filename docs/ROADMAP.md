# Roadmap

## Phase 0 — Starter foundation (this archive)

- [x] Four-platform architecture documented
- [x] Rust policy model with unit tests
- [x] Tauri desktop dashboard shell
- [x] Kotlin/Compose Android shell
- [x] Browser extension prototype for Instagram and YouTube web pages
- [x] Privacy and recovery policy

## Phase 1 — Functional browser filtering

- Add settings UI and storage schema to the extension.
- Add selectors/tests for Instagram feed, Explore, Reels, Direct, and Stories.
- Add YouTube Shorts URL redirection and shelves/entry-point tests.
- Build Chromium and Firefox packages and run browser integration tests.

## Phase 2 — Android app-level focus blocking

- Add user-created app rules and schedule persistence.
- Build explicit onboarding for AccessibilityService; disclose exactly what is observed.
- Add app-level block overlay and emergency pause.
- Research selective in-app screen filtering separately; do not claim DM/Stories precision until tested on multiple app versions.

## Phase 3 — Desktop native adapters

- macOS: user-approved app-focus observer and optional Network Extension domain filter.
- Windows: user-mode process observer and optional WFP/DNS domain adapter.
- Linux: desktop-environment adapters and optional nftables/DNS module.
- Each adapter must have installer/uninstaller tests and visible status.

## Phase 4 — Quality and releases

- Battery/RAM profiling on real devices.
- OS/browser compatibility matrix and automated tests.
- Signed installers, accessibility review, security review, and reproducible release artifacts.
