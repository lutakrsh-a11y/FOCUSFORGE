# Changelog

## 0.2.0 (2026-12-24)

### Added
- **Shared Rust engine (`engine/focus-rules` v0.2.0):**
  - `AllowEntry` allowlist that always overrides block rules (preserving IG DMs/Stories and YT watch/search/subscriptions/playlists)
  - `RuleCategory`, `FocusSession` (start, countdown, pause), `from_json_str()`, `to_json_pretty()`
  - `evaluate_url()`, `evaluate_app_package()`, protected system package safeguards, `export_hosts_block()`, `export_dnsmasq()`
  - Cross-platform CLI (`focusforge-cli`) with `init-policy`, `validate`, `eval-url`, `eval-app`, `export-hosts`, `export-dnsmasq`
  - 12 unit tests passing
- **Android (`v0.2.0`):**
  - Dual Light/Dark frosted glass Jetpack Compose dashboard (`Home`, `Shields`, `Quests`, `Safety`)
  - Local `SharedPreferences` persistence (`FocusStateStore`)
  - Event-driven `ForegroundAppAccessibilityService` + `BlockedActivity` overlay with Emergency Pause
  - Pure Kotlin `PolicyEvaluator` + JUnit tests (`PolicyEvaluatorTest`)
  - Real AGP `8.7.3` / Kotlin `2.0.21` / `compileSdk = 35` build config + branded launcher icons
- **Browser Extension (`v0.2.2`):**
  - Frosted-glass settings popup backed by `chrome.storage.local`
  - Branded icons (`16`, `48`, `128`)
  - Shared testable `rules.js` + Node unit tests (`rules.test.mjs`)
  - Chromium & Firefox MV3 ZIP packager (`scripts/package-extension.mjs`)
- **Desktop (`v0.2.0`):**
  - Interactive React dashboard with live timer, custom domain rules, **Rule Tester**, **Export** (`policy.json` & hosts snippet), and master recovery toggle
  - Tauri backend commands wired directly to `focus-rules`
  - Branded desktop icons (`.png`, `.ico`, `.icns`)
- **Native Domain-Filter Adapters:**
  - Reversible marker-scoped hosts scripts with timestamped backups for macOS/Linux (`adapters/unix/focusforge-hosts.sh`) and Windows (`adapters/windows/focusforge-hosts.ps1`)
- **CI/CD & Documentation:**
  - GitHub Actions CI matrix (Rust across Ubuntu/macOS/Windows, Android APK build + JUnit tests, Desktop frontend, Browser extension tests + ZIP artifacts, Unix adapter lint)
  - Manual/tag-triggered cross-platform Release workflow (`release.yml`) for macOS DMG, Windows EXE/MSI, Linux AppImage/DEB, Android APK, and extension ZIPs
  - Added `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, `docs/PRIVACY.md`, `docs/BUILD.md`, `design/UI_DESIGN_SYSTEM.md`, and `android/MODULES.md`
