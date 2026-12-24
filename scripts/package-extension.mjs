import { execFileSync } from "node:child_process";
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

function zipFolder(folderDir, zipPath) {
  fs.rmSync(zipPath, { force: true });
  if (process.platform === "win32") {
    execFileSync(
      "powershell",
      ["-NoProfile", "-Command", `Compress-Archive -Path '${folderDir}\\*' -DestinationPath '${zipPath}' -Force`],
      { stdio: "inherit" }
    );
  } else {
    execFileSync("zip", ["-r", "-q", zipPath, "."], { cwd: folderDir, stdio: "inherit" });
  }
}

fs.mkdirSync(outDir, { recursive: true });

// Chromium package
const chromiumDir = path.join(outDir, "focusforge-chromium");
fs.rmSync(chromiumDir, { recursive: true, force: true });
copyDir(extDir, chromiumDir);
const chromiumZip = path.join(outDir, "focusforge-chromium.zip");
zipFolder(chromiumDir, chromiumZip);

// Firefox MV3 package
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
const firefoxZip = path.join(outDir, "focusforge-firefox.zip");
zipFolder(firefoxDir, firefoxZip);

console.log(`Packaged Chromium & Firefox folders + ZIP archives in ${outDir}`);
