# FOCUSFORGE browser extension prototype

## Supported targets

- Instagram web: hides feed article cards on the home route and the Explore/Reels navigation entry points; direct routes to Explore/Reels show a focus panel. The goal is to keep Direct messages and the Stories tray available.
- YouTube web: hides Shorts shelves/links and redirects `/shorts/{id}` to the standard watch player.

## Install for local testing

1. Open your browser's extension management page.
2. Enable developer mode.
3. Choose **Load unpacked** and select this directory.
4. Open Instagram or YouTube in a new tab.

## Known limitations

Social sites frequently change their DOM and route behavior. CSS selectors may need to be updated. The Instagram Stories tray is intentionally not hidden by a broad header rule, but its availability must be verified against the current site UI. The extension cannot modify the native Android Instagram or YouTube apps. Do not market this prototype as guaranteed or complete filtering.
