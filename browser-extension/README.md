# FOCUSFORGE Browser Extension (v0.2.0)

Manifest V3 extension for Chrome, Edge, Brave, and compatible Chromium browsers that filters distracting Instagram and YouTube surfaces using **local-only** `chrome.storage.local` settings.

## Features

- **Master Shield Toggle** directly from the frosted-glass popup.
- **Instagram (Keep DMs & Stories):**
  - Hide Home Feed posts on `/` (preserves Stories tray and Direct Messages)
  - Block `/explore` and hide Explore navigation links
  - Block `/reels`, `/reel/` and hide Reels links
- **YouTube (Keep Standard Videos):**
  - Hide Shorts shelves and sidebar/navigation links (desktop + mobile web)
  - Redirect `/shorts/<id>` directly to `/watch?v=<id>`
- **Zero tracking:** No analytics, no remote requests, no account system.

## Load Unpacked

1. Open `chrome://extensions` (or `edge://extensions` / `brave://extensions`).
2. Enable **Developer mode**.
3. Click **Load unpacked** and select this `browser-extension/` folder.
4. Click the FOCUSFORGE toolbar icon to toggle individual rules live (no page reload needed).

> Note: Instagram and YouTube occasionally change DOM markup; selectors are heuristic and will be covered with fixture tests in future releases.
