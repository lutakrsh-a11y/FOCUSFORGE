import assert from "node:assert/strict";
import { createRequire } from "node:module";
import test from "node:test";

const require = createRequire(import.meta.url);
const { classifyRoute } = require("../src/rules.js");

test("Instagram Direct messages, Stories, notifications, and profiles are preserved", () => {
  assert.equal(classifyRoute("www.instagram.com", "/direct/inbox/").action, "allow");
  assert.equal(classifyRoute("www.instagram.com", "/direct/t/12345").action, "allow");
  assert.equal(classifyRoute("www.instagram.com", "/stories/friend/987/").action, "allow");
  assert.equal(classifyRoute("www.instagram.com", "/someuser/").action, "allow");
});

test("Instagram Home hides feed posts while preserving stories tray", () => {
  const res = classifyRoute("www.instagram.com", "/");
  assert.equal(res.action, "filter");
  assert.equal(res.mode, "home");
});

test("Instagram Explore and Reels routes are blocked", () => {
  assert.equal(classifyRoute("www.instagram.com", "/explore/").action, "block");
  assert.equal(classifyRoute("instagram.com", "/reels/").action, "block");
  assert.equal(classifyRoute("m.instagram.com", "/reel/C123abc/").action, "block");
});

test("YouTube Shorts redirects to standard watch player", () => {
  const res = classifyRoute("www.youtube.com", "/shorts/dQw4w9WgXcQ");
  assert.equal(res.action, "redirect");
  assert.equal(res.redirectTo, "/watch?v=dQw4w9WgXcQ");
});

test("YouTube watch, search, subscriptions, and playlists remain accessible", () => {
  for (const path of ["/watch", "/results", "/feed/subscriptions", "/playlist"]) {
    const res = classifyRoute("www.youtube.com", path);
    assert.notEqual(res.action, "block");
    assert.equal(res.redirectTo, null);
  }
});

test("Master toggle off allows all routes", () => {
  assert.equal(classifyRoute("www.instagram.com", "/reels/abc", { masterEnabled: false }).action, "allow");
  assert.equal(classifyRoute("www.youtube.com", "/shorts/abc", { masterEnabled: false }).action, "allow");
});
