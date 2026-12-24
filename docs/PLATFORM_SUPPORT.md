# Platform support matrix

Legend: **Scaffold** means source shell exists; **Prototype** means limited local behavior exists; **Planned** means no production adapter is included yet.

| Capability | Android | macOS | Windows | Linux | Browser extension |
|---|---|---|---|---|---|
| Dashboard shell | Scaffold | Scaffold | Scaffold | Scaffold | N/A |
| Shared schedule evaluation | Rust core | Rust core | Rust core | Rust core | Planned bridge |
| Whole-app focus rules | Planned | Planned | Planned | Planned | N/A |
| Instagram web Feed/Explore/Reels filtering | Browser-based route only when using supported browser on Android is not guaranteed | Prototype | Prototype | Prototype | Prototype |
| Instagram Direct/messages kept available | Web extension target | Web extension target | Web extension target | Web extension target | Prototype |
| Instagram Stories kept available | Selector-sensitive | Selector-sensitive | Selector-sensitive | Selector-sensitive | Prototype; validate per site update |
| YouTube Shorts filtering | Planned native/browser route | Prototype | Prototype | Prototype | Prototype |
| System-wide domain filtering | Planned local VPN/DNS | Planned Network Extension | Planned WFP/DNS | Planned nftables/DNS | N/A |
| Emergency exit / remove blocker | Required | Required | Required | Required | Browser extension can be disabled by user |

## Reality checks

- Selective parts of Instagram/YouTube are web-page features. A DNS filter sees domains, not the UI route or page component.
- A native Android blocker can detect the foreground app without reading its content. Distinguishing a DM screen from a Reels screen needs additional, user-consented accessibility inspection or a separate browser experience.
- macOS and Windows system-level enforcement is not equivalent to a browser extension and should be delivered as independently reviewable modules.
- No platform should be described as fully supported until tests cover current OS/browser versions and uninstall/recovery paths.
