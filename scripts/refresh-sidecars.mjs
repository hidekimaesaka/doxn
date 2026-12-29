import { writeFile } from "node:fs/promises";
import { buildSidecarManifest } from "./sidecar-metadata.mjs";

async function releases(path) {
  const headers = { Accept: "application/vnd.github+json", "User-Agent": "Katch-sidecar-updates" };
  if (process.env.GH_TOKEN) headers.Authorization = `Bearer ${process.env.GH_TOKEN}`;
  const response = await fetch(`https://api.github.com/repos/${path}`, { headers, signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw new Error(`GitHub API: HTTP ${response.status}`);
  return response.json();
}

const [ytDlp, deno, ffmpeg] = await Promise.all([
  releases("yt-dlp/yt-dlp/releases/latest"),
  releases("denoland/deno/releases/latest"),
  releases("BtbN/FFmpeg-Builds/releases?per_page=10"),
]);
const manifest = buildSidecarManifest(ytDlp, deno, ffmpeg);
await writeFile("sidecars.json", `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`Sidecars: yt-dlp ${manifest.ytDlp.version}, FFmpeg ${manifest.ffmpeg.version}, Deno ${manifest.deno.version}`);
