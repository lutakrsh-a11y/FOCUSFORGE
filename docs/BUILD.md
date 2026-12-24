# Build & Development Guide

## Prerequisites

| Component | Requirement |
|---|---|
| Shared Rules Engine (`engine/focus-rules`) | Rust stable + Cargo |
| Desktop Shell (`desktop`) | Node.js 22+ / npm + Tauri 2 OS prerequisites |
| Android App (`android`) | Android Studio / JDK 17+ / Android SDK |
| Browser Extension (`browser-extension`) | Any Chromium-based browser (or Firefox) |

## 1. Shared Rust Rules Engine

```bash
cargo test --manifest-path engine/focus-rules/Cargo.toml
```

## 2. Desktop Dashboard (Frontend Check)

```bash
cd desktop
npm install
npm run build
```

For full Tauri desktop development, see the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

## 3. Android App

Open the `android/` directory in Android Studio to sync Gradle dependencies and build/run on an emulator or device.

> Note: A Gradle wrapper (`gradlew` / `gradle-wrapper.jar`) is intentionally not bundled yet; generate it locally via Android Studio or `gradle wrapper` when configuring the Android CI job.

## 4. Browser Extension Prototype

1. Open `chrome://extensions` (or `edge://extensions`).
2. Enable **Developer mode**.
3. Click **Load unpacked** and select `browser-extension/`.
