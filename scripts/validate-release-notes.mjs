import { readFile } from "node:fs/promises";

const readJson = async (path) => JSON.parse(await readFile(path, "utf8"));
const packageJson = await readJson("package.json");
const appNotes = await readJson("src/ui/whats-new.json");
const tauriConfig = await readJson("src-tauri/tauri.conf.json");
const version = packageJson.version;
const cargoManifest = await readFile("src-tauri/Cargo.toml", "utf8");
const markdownPath = `release-notes/v${version}.md`;
const markdown = await readFile(markdownPath, "utf8");

if (appNotes.version !== version) {
  throw new Error(`src/ui/whats-new.json must describe version ${version}.`);
}
if (tauriConfig.version !== version || !cargoManifest.includes(`version = "${version}"`)) {
  throw new Error("package.json, Cargo.toml, and tauri.conf.json versions must match.");
}
if (!Array.isArray(appNotes.items) || appNotes.items.length === 0 || appNotes.items.some((item) => !item.trim())) {
  throw new Error("The in-app release notes must contain at least one non-empty item.");
}
if (!markdown.trim()) {
  throw new Error(`${markdownPath} must not be empty.`);
}

console.log(`Release notes validated for Katch ${version}.`);
