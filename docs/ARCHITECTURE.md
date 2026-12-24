# Architecture

## Design goal

Share policy, schedule semantics, and user experience across systems without pretending that Android, macOS, Windows, and Linux expose identical enforcement APIs.

```text
                 FOCUSFORGE dashboard
             React/Tauri desktop + Compose
                         |
              versioned local policy JSON
                         |
                 Rust focus-rules
                         |
       +-----------------+------------------+
       |                 |                  |
  Browser extension  Android adapter   Desktop adapters
  (Chrome/Edge/       (Kotlin; explicit  (Swift / C# / Rust
   Firefox builds)     user consent)      per-OS modules)
```

## Shared policy model

`engine/focus-rules` evaluates whether a named rule is active for a supplied weekday and minute-of-day. It has no OS hooks, network calls, timers, or filesystem access. Platform adapters own event subscriptions and enforcement.

## Desktop shell

Tauri 2 provides a Rust host and a web frontend. The frontend is React + TypeScript and is deliberately lightweight. Tauri's capability system should be kept least-privilege and split by platform. The UI must never receive arbitrary shell execution permissions.

## Android

The Android shell is Kotlin + Jetpack Compose. Its optional AccessibilityService is configured only to observe foreground package transitions; `canRetrieveWindowContent` remains false in this starter. This can support app-level detection but cannot distinguish Instagram's DM screen from its feed. Selective in-app filtering is a separate, experimental adapter and must be tested against each app version and accessibility policy.

## Browser filtering

The browser extension handles web surfaces where DOM-level filtering is possible. It uses a small list of local selectors and a MutationObserver instead of polling continuously. Site markup changes can break selectors, so add fixture-based tests before shipping updated rules.

## Native network filters

- macOS: evaluate Apple's Network Extension content-filter provider. It requires the appropriate packaging and system approval; do not silently install a system extension.
- Windows: use Windows Filtering Platform APIs only when a proper native implementation is justified. Avoid custom kernel drivers for the first release.
- Linux: use a user-approved DNS/domain adapter first; nftables integration is optional and must show exactly which rules it installs and how it removes them.

Domain filters do not reliably distinguish `/reels/` from `/messages/` on the same host. Fine-grained page filtering belongs in the browser extension.

## Process and lifecycle

Platform adapters should be event-driven. Avoid tight polling loops. Persist only user rules, schedules, and aggregate focus-session totals; do not retain page text, screenshots, messages, or raw browsing history.
