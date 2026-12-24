# Planned Android Modules

This directory outlines the modular Android architecture under `android/`. Each shield is kept isolated so it can be audited, toggled, and tested independently without coupling to the rest of the app.

Currently active Gradle module: `:app` (`android/app/`). The directories below define the planned module boundaries and will be wired into `settings.gradle.kts` as each adapter is implemented:

- `core/` — Shared Kotlin policy models, Room/SQLite persistence, theme tokens, and JNI bridge to `engine/focus-rules`.
- `accessibility/` — Opt-in event-driven `AccessibilityService` adapter with explicit permission onboarding and low-CPU event filtering.
- `instagram-shield/` — Experimental selective surface filtering rules (aiming to keep DMs/Stories accessible while reducing Feed/Explore/Reels exposure). Version-sensitive; requires multi-version testing.
- `youtube-shield/` — Shorts detection and redirection rules for app/browser surfaces.
- `web-shield/` — Local browser-path and optional domain-level filtering adapter.
- `focus-engine/` — Focus timers, schedules (`WorkManager`), streaks, XP quests, and cooldown overlays.
- `device-policy/` — Transparent, user-consented `DevicePolicyManager` helpers with visible unlock timers and documented owner recovery paths. Never designed to permanently lock out the device owner.
