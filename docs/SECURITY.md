# Security, privacy, and recovery policy

## Data minimization

FOCUSFORGE should store only explicit rules, schedules, local preferences, and aggregate session totals. It should not collect message content, screenshots, page text, keystrokes, passwords, or raw browsing history.

## Permissions

- Ask for each OS permission at the moment it is needed and explain the exact capability.
- Explain Android Accessibility access plainly; do not disguise it as an accessibility feature if it is used for focus enforcement.
- Use Tauri's least-privilege capabilities. Do not expose shell or filesystem APIs to the frontend unless a concrete feature requires them.
- Any future network filter must disclose whether it is DNS-only or inspects other metadata.

## Recovery

- Always show when a strict session ends.
- Provide a clear emergency pause path from the app.
- Provide uninstall and permission-revocation instructions for every OS.
- Do not block Settings, Task Manager, Activity Monitor, terminal access, recovery tools, or uninstall flows.
- Never use Device Owner, MDM, root, kernel-driver, or system-extension privileges to make the app undeletable or conceal it from the device owner.

## Threat model

Protect user settings from accidental corruption and ordinary UI mistakes, not from the device owner. Strict mode can add friction such as a confirmation screen or a short cooling-off delay, but a user must retain a clearly documented recovery path.
