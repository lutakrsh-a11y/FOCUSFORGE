import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "..");
const extDir = path.join(root, "browser-extension");
const outDir = path.join(root, "dist-packages");

const baseManifest = JSON.parse(fs.readFileSync(path.join(extDir, "manifest.json"), "utf8"));

function copyDir(src, dest) {
  fs.mkdirSync(dest, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    if (entry.name === "tests") continue;
    const s = path.join(src, entry.name);
    const d = path.join(dest, entry.name);
    if (entry.isDirectory()) copyDir(s, d);
    else fs.copyFileSync(s, d);
  }
}

// Chromium unpacked package
const chromiumDir = path.join(outDir, "focusforge-chromium");
fs.rmSync(chromiumDir, { recursive: true, force: true });
copyDir(extDir, chromiumDir);

// Firefox MV3 package (adds browser_specific_settings.gecko)
const firefoxDir = path.join(outDir, "focusforge-firefox");
fs.rmSync(firefoxDir, { recursive: true, force: true });
copyDir(extDir, firefoxDir);
const ffManifest = {
  ...baseManifest,
  browser_specific_settings: {
    gecko: {
      id: "focusforge@local.extension",
      strict_min_version: "121.0",
    },
  },
};
fs.writeFileSync(path.join(firefoxDir, "manifest.json"), JSON.stringify(ffManifest, null, 2) + "\n");

console.log(`Packaged Chromium & Firefox builds in ${outDir}`);
