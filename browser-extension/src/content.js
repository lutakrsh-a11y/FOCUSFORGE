(() => {
  "use strict";

  const STYLE_ID = "focusforge-style-v1";
  const isInstagram = location.hostname.endsWith("instagram.com");
  const isYouTube = location.hostname.endsWith("youtube.com");
  if (!isInstagram && !isYouTube) return;

  const css = isInstagram ? `
    /* Instagram web: preserve header/navigation and story tray; hide feed-post articles on home. */
    body[data-focusforge="home"] main article { display: none !important; }
    a[href^="/explore/"], a[href^="/reels/"] { display: none !important; }
    body[data-focusforge="blocked"] #focusforge-block-screen { display: grid !important; }
  ` : `
    ytd-reel-shelf-renderer, ytd-reel-video-renderer,
    a[href^="/shorts/"], ytd-guide-entry-renderer a[href*="shorts"],
    ytd-rich-section-renderer:has(ytd-reel-shelf-renderer) { display: none !important; }
    body[data-focusforge="blocked"] #focusforge-block-screen { display: grid !important; }
  `;

  function installStyle() {
    if (document.getElementById(STYLE_ID)) return;
    const style = document.createElement("style");
    style.id = STYLE_ID;
    style.textContent = css;
    (document.head || document.documentElement).appendChild(style);
  }

  function ensureBlockScreen(message) {
    if (document.getElementById("focusforge-block-screen")) return;
    const panel = document.createElement("div");
    panel.id = "focusforge-block-screen";
    panel.style.cssText = "display:none;position:fixed;inset:0;z-index:2147483647;place-items:center;background:radial-gradient(circle at 75% 20%,#5852bb,#171d38 70%);color:#fff;font:600 16px system-ui;text-align:center;padding:28px";
    panel.innerHTML = `<div style="max-width:440px;padding:34px;border:1px solid #ffffff44;border-radius:28px;background:#ffffff18;backdrop-filter:blur(18px)"><div style="font-size:34px;margin-bottom:12px">✦</div><div style="font-size:24px;font-weight:800;margin-bottom:8px">FOCUSFORGE</div><div>${message}</div><div style="opacity:.72;font-size:12px;margin-top:18px">Your focus rules are active on this device.</div></div>`;
    document.documentElement.appendChild(panel);
  }

  function applyRules() {
    installStyle();
    if (isInstagram) {
      const path = location.pathname;
      const body = document.body;
      if (!body) return;
      const isBlockedRoute = path.startsWith("/explore") || path.startsWith("/reels/") || path.startsWith("/reel/");
      if (isBlockedRoute) {
        body.setAttribute("data-focusforge", "blocked");
        ensureBlockScreen("Explore and Reels are paused. Direct messages remain available.");
      } else {
        const previousPanel = document.getElementById("focusforge-block-screen");
        if (previousPanel) previousPanel.remove();
        if (path === "/" || path === "") body.setAttribute("data-focusforge", "home");
        else body.removeAttribute("data-focusforge");
      }
    }
    if (isYouTube && location.pathname.startsWith("/shorts/")) {
      const videoId = location.pathname.split("/")[2];
      if (videoId) location.replace(`/watch?v=${encodeURIComponent(videoId)}`);
    }
  }

  // Run on initial document and route changes; use DOM events rather than a polling timer.
  const start = () => {
    applyRules();
    const observer = new MutationObserver(() => applyRules());
    observer.observe(document.documentElement, { childList: true, subtree: true });
    window.addEventListener("popstate", applyRules);
    window.addEventListener("yt-navigate-finish", applyRules);
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start, { once: true });
  else start();
})();
