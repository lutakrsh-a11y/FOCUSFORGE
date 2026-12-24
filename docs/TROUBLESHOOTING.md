# Troubleshooting & Recovery

## Instagram or YouTube changed layout
Social sites periodically change DOM markup. Update selectors in `browser-extension/src/content.js`, run `node --test browser-extension/tests/rules.test.mjs`, and reload the unpacked extension.

## Instagram DMs or Stories look affected
- Verify you are using the **browser extension** or **App Shield** intentionally.
- Open the extension popup and toggle **Master Shield** off to verify immediately.
- Domain-level hosts blocking (`export-hosts`) intentionally skips `instagram.com` and `youtube.com` so DMs, Stories, search, and regular videos remain intact.

## Android App Shield is not pausing a selected app
1. Open **FOCUSFORGE → Safety** and verify **Accessibility Observer** is **Enabled**.
2. Confirm **App Shield** is switched ON in **Shields**.
3. Confirm a **Focus Session** is actively running on **Home** (App Shield only pauses selected apps while a session is active).
4. System Settings, Installer, Dialer, and FOCUSFORGE itself are intentionally protected and will never be blocked.

## Emergency Pause / Uninstall
- **Android:** Tap **Emergency Pause Session** on the block screen or in **Safety**, or disable FOCUSFORGE in **Settings → Accessibility** and uninstall normally.
- **macOS / Linux hosts adapter:** `sudo bash adapters/unix/focusforge-hosts.sh remove`
- **Windows hosts adapter:** `.\adapters\windows\focusforge-hosts.ps1 -Action remove`
- **Browser extension:** Toggle **Master Shield** off or remove it from `chrome://extensions`.
