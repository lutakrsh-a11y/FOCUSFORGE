/**
 * Pure, testable URL & route classification helpers shared between
 * the FOCUSFORGE content script and automated Node unit tests.
 */
(function (root, factory) {
  if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.FocusForgeRules = factory();
  }
})(typeof globalThis !== "undefined" ? globalThis : this, () => {
  const DEFAULTS = {
    masterEnabled: true,
    igHideHomeFeed: true,
    igBlockExplore: true,
    igBlockReels: true,
    ytHideShorts: true,
    ytRedirectShorts: true,
  };

  function classifyRoute(hostname, pathname, rawSettings = {}) {
    const settings = { ...DEFAULTS, ...rawSettings };
    const host = String(hostname || "").toLowerCase();
    const path = String(pathname || "/");

    if (!settings.masterEnabled) {
      return { action: "allow", mode: "none", redirectTo: null };
    }

    const isInstagram = host === "instagram.com" || host.endsWith(".instagram.com");
    const isYouTube = host === "youtube.com" || host.endsWith(".youtube.com");

    if (isInstagram) {
      // Never block Direct Messages or Stories.
      if (path.startsWith("/direct") || path.startsWith("/stories")) {
        return { action: "allow", mode: "preserve", redirectTo: null };
      }
      if (settings.igBlockExplore && path.startsWith("/explore")) {
        return {
          action: "block",
          mode: "blocked",
          redirectTo: null,
          message: "Explore is paused. Direct messages and Stories remain available.",
        };
      }
      if (settings.igBlockReels && (path.startsWith("/reels") || path.startsWith("/reel/"))) {
        return {
          action: "block",
          mode: "blocked",
          redirectTo: null,
          message: "Reels are paused. Direct messages and Stories remain available.",
        };
      }
      if (settings.igHideHomeFeed && (path === "/" || path === "")) {
        return { action: "filter", mode: "home", redirectTo: null };
      }
      return { action: "allow", mode: "none", redirectTo: null };
    }

    if (isYouTube) {
      if (settings.ytRedirectShorts && path.startsWith("/shorts/")) {
        const videoId = path.split("/")[2];
        if (videoId) {
          return {
            action: "redirect",
            mode: "none",
            redirectTo: `/watch?v=${encodeURIComponent(videoId)}`,
          };
        }
      }
      return { action: "filter", mode: "none", redirectTo: null };
    }

    return { action: "allow", mode: "none", redirectTo: null };
  }

  return { DEFAULTS, classifyRoute };
});
