# Platform Support & Verification Matrix

| Component | Status | Automated Verification | Remaining Real-Device / Signing Work |
|---|---|---|---|
| Shared Rust Engine (`engine/focus-rules`) | Implemented (`v0.2.0`) | Unit tests & release CLI build across **Linux, macOS, Windows** in GitHub Actions | Optional JNI bindings for direct Android Rust execution |
| Cross-Platform CLI (`focusforge-cli`) | Implemented | Tested `init-policy`, `validate`, `eval-url`, `eval-app`, `export-hosts`, `export-dnsmasq` | Optional signed binary releases |
| Browser Extension (`browser-extension/`) | Implemented (`v0.2.1`) | Syntax checks, Node unit tests (`rules.test.mjs`), Chromium & Firefox MV3 packaging | Periodic live-site selector testing when IG/YT change markup |
| Desktop Dashboard (`desktop/`) | Implemented | TypeScript check + Vite production build | Signed Tauri installers (Apple Developer / Windows Authenticode) |
| Tauri Backend Commands (`desktop/src-tauri/`) | Implemented | Wired directly to `focus-rules` crate | Full native Tauri bundle test per OS |
| Android App (`android/`) | Implemented (dashboard + app-level Accessibility blocking + `BlockedActivity` + Kotlin `PolicyEvaluator`) | Syntax balance verified locally | JDK 17 + Android Studio Gradle APK build & physical-device testing (DM/Stories compatibility inside IG app) |
| macOS / Linux Domain Filter (`adapters/unix/`) | Implemented | `bash -n` syntax check + backup/marker-scoped design | Optional Apple Network Extension / Linux nftables daemon |
| Windows Domain Filter (`adapters/windows/`) | Implemented | Reversible PowerShell script with backup/marker scoping | Optional signed Windows Filtering Platform (WFP) service |
