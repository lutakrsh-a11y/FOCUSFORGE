# Installation Guide

## Browser Extension (Chrome, Edge, Brave, Firefox)

1. Download `focusforge-chromium.zip` or `focusforge-firefox.zip` from GitHub Actions artifacts / Releases, or build locally with:
   ```bash
   node scripts/package-extension.mjs
   ```
2. **Chromium (Chrome / Edge / Brave):**
   - Open `chrome://extensions` (or `edge://extensions` / `brave://extensions`).
   - Enable **Developer mode**.
   - Click **Load unpacked** and select `dist-packages/focusforge-chromium` (or `browser-extension/`).
3. **Firefox:**
   - Open `about:debugging#/runtime/this-firefox`.
   - Click **Load Temporary Add-on…** and select `dist-packages/focusforge-firefox/manifest.json`.
4. Click the FOCUSFORGE icon in your toolbar to toggle rules live.

## Android App

1. Download `app-debug.apk` from the **GitHub Actions `CI` workflow artifact** (`focusforge-android-debug-apk`), or open `android/` in Android Studio and run **Build → Build APK(s)**.
2. Enable **Install unknown apps** for your file manager/browser only when installing the APK.
3. Open **FOCUSFORGE → Safety** to optionally enable the **Accessibility Observer** (package transitions only — zero message/screen content reading).
4. To remove completely: disable the observer in Android Settings → Accessibility → FOCUSFORGE, then uninstall normally.

## Desktop Policy CLI (`focusforge-cli`)

Build from source on macOS, Linux, or Windows:

```bash
cargo build --release --manifest-path engine/focus-rules/Cargo.toml --bin focusforge-cli
```

Generate a policy and apply reversible domain filters (see [adapters/README.md](../adapters/README.md)):

```bash
./engine/focus-rules/target/release/focusforge-cli init-policy policy.json
./engine/focus-rules/target/release/focusforge-cli export-hosts policy.json > focusforge-hosts.txt
```

## Desktop App (Tauri)

Run the **Release Installers** GitHub Actions workflow (or tag `v*`) to generate `.dmg` (macOS), `.exe`/`.msi` (Windows), and `.AppImage`/`.deb` (Linux) installers. Unsigned builds may display OS security prompts (Gatekeeper / SmartScreen) until signed with developer certificates.
