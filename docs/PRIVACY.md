# Privacy Policy & Data Handling

FOCUSFORGE is built **local-first** with zero tracking.

## What FOCUSFORGE Stores (On-Device Only)

- User-configured focus rules and schedules.
- Shield toggle states and UI theme preferences.
- Aggregate focus session totals, streaks, and XP/achievement progress.

## What FOCUSFORGE Never Collects

- No cloud account or remote sign-in required by default.
- No analytics, telemetry, crash reporting, or advertising SDKs.
- No screenshots, screen recordings, keystrokes, or passwords.
- No Instagram/YouTube message contents, contact lists, or raw browsing history.

## Permissions Transparency

- **Android AccessibilityService (optional):** Used only with explicit user consent to detect foreground transitions and enforce active focus rules. The starter implementation keeps `canRetrieveWindowContent="false"`.
- **Browser Extension:** Operates strictly on declared host permissions with local DOM selectors and `MutationObserver`. Zero external network calls.
- **Future Network / Device-Policy Adapters:** Any DNS, VPN, or `DevicePolicyManager` module must be separately opted into, disclose exactly what metadata it processes, and remain cleanly reversible by the device owner.

See [SECURITY.md](SECURITY.md) for the threat model and emergency recovery rules.
