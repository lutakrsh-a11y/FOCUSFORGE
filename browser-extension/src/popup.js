(() => {
  "use strict";

  const DEFAULTS = {
    masterEnabled: true,
    igHideHomeFeed: true,
    igBlockExplore: true,
    igBlockReels: true,
    ytHideShorts: true,
    ytRedirectShorts: true,
  };

  const keys = Object.keys(DEFAULTS);
  const statusText = document.getElementById("statusText");

  function setStatus(msg) {
    if (statusText) statusText.textContent = msg;
  }

  function loadSettings() {
    chrome.storage.local.get(DEFAULTS, (stored) => {
      keys.forEach((key) => {
        const el = document.getElementById(key);
        if (el) el.checked = Boolean(stored[key]);
      });
    });
  }

  function bindEvents() {
    keys.forEach((key) => {
      const el = document.getElementById(key);
      if (!el) return;
      el.addEventListener("change", () => {
        chrome.storage.local.set({ [key]: el.checked }, () => {
          setStatus("Saved locally · Updated active tabs");
        });
      });
    });
  }

  loadSettings();
  bindEvents();
})();
