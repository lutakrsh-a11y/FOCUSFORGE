(() => {
  "use strict";

  const STYLE_ID = "focusforge-style-v2";
  const BLOCK_ID = "focusforge-block-screen";
  const isInstagram = location.hostname.endsWith("instagram.com");
  const isYouTube = location.hostname.endsWith("youtube.com");
  if (!isInstagram && !isYouTube) return;

  const DEFAULTS = {
    masterEnabled: true,
    igHideHomeFeed: true,
    igBlockExplore: true,
    igBlockReels: true,
    ytHideShorts: true,
    ytRedirectShorts: true,
  };

  let settings = { ...DEFAULTS };

  function buildCss() {
    if (!settings.masterEnabled) return "";

    if (isInstagram) {
      const rules = [
        `body[data-focusforge="blocked"] #${BLOCK_ID} { display: grid !important; }`,
      ];
      if (settings.igHideHomeFeed) {
        rules.push(`body[data-focusforge="home"] main article { display: none !important; }`);
      }
      if (settings.igBlockExplore) {
        rules.push(`a[href^="/explore/"], a[href="/explore"] { display: none !important; }`);
      }
      if (settings.igBlockReels) {
        rules.push(`a[href^="/reels/"], a[href="/reels"], a[href^="/reel/"] { display: none !important; }`);
      }
      return rules.join("\n");
    }

    if (isYouTube && settings.ytHideShorts) {
      return `
        ytd-reel-shelf-renderer,
        ytd-reel-video-renderer,
        ytm-reel-shelf-renderer,
        a[href^="/shorts/"],
        ytd-guide-entry-renderer a[href*="shorts"],
        ytd-mini-guide-entry-renderer a[href*="shorts"],
        ytd-rich-section-renderer:has(ytd-reel-shelf-renderer),
        ytd-rich-section-renderer:has(a[href^="/shorts/"]) { display: none !important; }
      `;
    }
    return "";
  }

  function syncStyle() {
    let style = document.getElementById(STYLE_ID);
    const nextCss = buildCss();
    if (!nextCss) {
      if (style) style.remove();
      return;
    }
    if (!style) {
      style = document.createElement("style");
      style.id = STYLE_ID;
      (document.head || document.documentElement).appendChild(style);
    }
    if (style.textContent !== nextCss) {
      style.textContent = nextCss;
    }
  }

  function ensureBlockScreen(message) {
    let panel = document.getElementById(BLOCK_ID);
    if (panel) {
      const msgEl = panel.querySelector("[data-ff-msg]");
      if (msgEl && msgEl.textContent !== message) msgEl.textContent = message;
      return;
    }
    panel = document.createElement("div");
    panel.id = BLOCK_ID;
    panel.style.cssText =
      "display:none;position:fixed;inset:0;z-index:2147483647;place-items:center;background:radial-gradient(circle at 75% 20%,#5852bb,#171d38 70%);color:#fff;font:600 16px system-ui;text-align:center;padding:28px";

    const card = document.createElement("div");
    card.style.cssText =
      "max-width:440px;padding:34px;border:1px solid #ffffff44;border-radius:28px;background:#ffffff18;backdrop-filter:blur(18px)";

    const star = document.createElement("div");
    star.textContent = "✦";
    star.style.cssText = "font-size:34px;margin-bottom:12px";

    const heading = document.createElement("div");
    heading.textContent = "FOCUSFORGE";
    heading.style.cssText = "font-size:24px;font-weight:800;margin-bottom:8px;letter-spacing:2px";

    const bodyMsg = document.createElement("div");
    bodyMsg.setAttribute("data-ff-msg", "true");
    bodyMsg.textContent = message;

    const note = document.createElement("div");
    note.textContent = "Your focus rules are stored locally on this device.";
    note.style.cssText = "opacity:.72;font-size:12px;margin-top:18px";

    card.append(star, heading, bodyMsg, note);
    panel.appendChild(card);
    document.documentElement.appendChild(panel);
  }

  function removeBlockScreen() {
    const existing = document.getElementById(BLOCK_ID);
    if (existing) existing.remove();
  }

  function applyRules() {
    syncStyle();
    const body = document.body;
    if (!body) return;

    if (!settings.masterEnabled) {
      body.removeAttribute("data-focusforge");
      removeBlockScreen();
      return;
    }

    if (isInstagram) {
      const path = location.pathname;
      const blockedExplore = settings.igBlockExplore && path.startsWith("/explore");
      const blockedReels = settings.igBlockReels && (path.startsWith("/reels") || path.startsWith("/reel/"));
      if (blockedExplore || blockedReels) {
        body.setAttribute("data-focusforge", "blocked");
        ensureBlockScreen("Explore and Reels are paused. Direct messages and Stories remain available.");
      } else {
        removeBlockScreen();
        if (settings.igHideHomeFeed && (path === "/" || path === "")) {
          body.setAttribute("data-focusforge", "home");
        } else {
          body.removeAttribute("data-focusforge");
        }
      }
    }

    if (isYouTube && settings.ytRedirectShorts && location.pathname.startsWith("/shorts/")) {
      const videoId = location.pathname.split("/")[2];
      if (videoId) location.replace(`/watch?v=${encodeURIComponent(videoId)}`);
    }
  }

  function start() {
    const storageApi = typeof chrome !== "undefined" && chrome.storage?.local;
    if (storageApi) {
      chrome.storage.local.get(DEFAULTS, (stored) => {
        settings = { ...DEFAULTS, ...stored };
        applyRules();
      });
      chrome.storage.onChanged.addListener((changes, area) => {
        if (area !== "local") return;
        Object.keys(changes).forEach((k) => {
          if (k in DEFAULTS) settings[k] = changes[k].newValue;
        });
        applyRules();
      });
    } else {
      applyRules();
    }

    const observer = new MutationObserver(() => applyRules());
    observer.observe(document.documentElement, { childList: true, subtree: true });
    window.addEventListener("popstate", applyRules);
    window.addEventListener("yt-navigate-finish", applyRules);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start, { once: true });
  } else {
    start();
  }
})();
