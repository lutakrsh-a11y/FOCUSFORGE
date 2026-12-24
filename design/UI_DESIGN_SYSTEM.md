# FOCUSFORGE UI Design System

This document captures the visual identity and interaction guidelines for the FOCUSFORGE unified dashboard (Android Jetpack Compose + Desktop Tauri/React).

## Design Principles

- **Clean Typography (Material You / Google-inspired):** Clear visual hierarchy, generous whitespace, tabular numerals for countdowns and timers, and accessible contrast in both themes.
- **Frosted Glass Cards (Lightweight):** Subtle translucent card surfaces with thin light borders and soft elevation. Keep blur radii and animated layers minimal to preserve battery life and GPU headroom on mid-range Android devices.
- **Soft 3D Depth & Micro-Interactions:** Subtle press scale, smooth state transitions, and ring/bar progress animations capped to short durations without continuous background animations.
- **Motivating Progress System (Duolingo-inspired):**
  - Daily Focus Streaks and XP counters
  - Clear daily/weekly quests (e.g., *Complete 3 focus sessions*, *Zero Reels triggered today*)
  - Achievement badges with milestone progress bars
  - Positive reinforcement rather than punitive dark patterns
- **Dual Theme Support:**
  - **Light Mode:** Soft off-white / pastel lavender-blue gradients, crisp dark ink, high-contrast accent pills.
  - **Dark Mode:** Warm obsidian / charcoal frosted cards, subtle amber/violet accent highlights, low-glare typography for late-night study sessions.

## Core Dashboard Modules

| Screen / Widget | Purpose |
|---|---|
| **Focus Overview** | Daily focus progress ring, active session timer, streak counter, quick toggle cards for shields |
| **Shield Controls** | Unified switches for Instagram Shield, YouTube Shield, Web Shield, and App Shield with transparent status |
| **Schedule & Calendar** | Weekly bar chart, daily timeline blocks, recurring focus schedules |
| **Quests & Achievements** | Daily quests, XP level progression, milestone badges |
| **Permissions & Recovery** | Plain-language permission status, session end countdown, emergency pause, and uninstall guide |

## Performance Budget

- No continuous background shader animations.
- Respect system reduced-motion preferences (`ANIMATOR_DURATION_SCALE` / `prefers-reduced-motion`).
- Static fallback surface styling when real-time blur is unavailable or battery saver is active.
