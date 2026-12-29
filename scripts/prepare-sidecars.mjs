import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { chmod, copyFile, mkdir, mkdtemp, readFile, rename, rm, stat, writeFile } from "node:fs/promises";
import { execFileSync, spawn } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Readable, Transform } from "node:stream";
import { pipeline } from "node:stream/promises";

const platform = process.platform === "linux" ? "linux" : process.platform === "win32" ? "windows" : "";
if (!platform || process.arch !== "x64") {
  throw new Error("Sidecars disponíveis apenas para Linux e Windows x86_64.");
}
const target = execFileSync("rustc", ["--print", "host-tuple"], { encoding: "utf8" }).trim();
const expectedTarget = platform === "linux" ? "x86_64-unknown-linux-gnu" : "x86_64-pc-windows-msvc";
if (target !== expectedTarget) throw new Error(`Target não suportado: ${target}`);
const extension = platform === "windows" ? ".exe" : "";
const output = join("src-tauri", "binaries");
const stampPath = join(output, `manifest-${target}.json`);
const manifest = JSON.parse(await readFile("sidecars.json", "utf8"));
const manifestHash = createHash("sha256").update(JSON.stringify(manifest)).digest("hex");
const names = ["yt-dlp", "ffmpeg", "ffprobe", "deno"];
const filename = (name) => `katch-${name}-${target}${extension}`;

async function hash(path) {
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(path)) digest.update(chunk);
  return digest.digest("hex");
}

async function isReady() {
  try {
    const stamp = JSON.parse(await readFile(stampPath, "utf8"));
    if (stamp.manifest !== manifestHash) return false;
    for (const name of names) {
      if (!stamp.files[name] || (await hash(join(output, filename(name)))) !== stamp.files[name]) return false;
    }
    return true;
  } catch {
    return false;
  }
}

async function download(spec, expectedPrefix, destination) {
  const url = new URL(spec.url);
  if (url.protocol !== "https:" || url.hostname !== "github.com" || !url.pathname.startsWith(expectedPrefix)
      || !/^[a-f0-9]{64}$/.test(spec.sha256)) {
    throw new Error("Origem ou checksum de sidecar inválido.");
  }
  const response = await fetch(url, { signal: AbortSignal.timeout(300_000) });
  if (!response.ok || !response.body) throw new Error(`Falha ao baixar sidecar: HTTP ${response.status}`);
  const limit = 512 * 1024 * 1024;
  const length = Number(response.headers.get("content-length"));
  if (length > limit) throw new Error("Arquivo de sidecar excede o limite.");
  let received = 0;
  const bounded = new Transform({
    transform(chunk, _encoding, callback) {
      received += chunk.length;
      callback(received > limit ? new Error("Arquivo de sidecar excede o limite.") : null, chunk);
    },
  });
  await pipeline(Readable.fromWeb(response.body), bounded, createWriteStream(destination));
  if (await hash(destination) !== spec.sha256) {
    throw new Error("Checksum do sidecar não confere; download descartado.");
  }
}

function archiveEntry(archive, expected, zip = false) {
  const command = zip && platform === "linux" ? "unzip" : "tar";
  const args = command === "unzip" ? ["-Z1", archive] : ["-tf", archive];
  const entries = execFileSync(command, args, { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 })
    .split(/\r?\n/).filter(Boolean);
  const matches = entries.filter((entry) => entry === expected || entry.endsWith(`/${expected}`));
  if (matches.length !== 1 || matches[0].startsWith("/") || matches[0].split("/").includes("..")) {
    throw new Error(`Arquivo ${expected} não encontrado de forma inequívoca no pacote.`);
  }
  return matches[0];
}

async function extract(archive, entry, destination, zip = false) {
  const command = zip && platform === "linux" ? "unzip" : "tar";
  const args = command === "unzip" ? ["-p", archive, entry] : ["-xOf", archive, entry];
  const child = spawn(command, args, { stdio: ["ignore", "pipe", "inherit"] });
  const exit = new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code) => code === 0 ? resolve() : reject(new Error(`Extração falhou: ${code}`)));
  });
  await Promise.all([pipeline(child.stdout, createWriteStream(destination)), exit]);
}

await mkdir(output, { recursive: true });
if (await isReady()) {
  console.log("Sidecars já verificados.");
} else {
  const temporary = await mkdtemp(join(tmpdir(), "katch-sidecars-"));
  try {
    const yt = join(temporary, "yt-dlp");
    const ff = join(temporary, "ffmpeg-archive");
    const deno = join(temporary, "deno-archive");
    console.log(`Preparando yt-dlp ${manifest.ytDlp.version}, FFmpeg ${manifest.ffmpeg.version} e Deno ${manifest.deno.version}...`);
    await download(manifest.ytDlp[platform], "/yt-dlp/yt-dlp/releases/download/", yt);
    await download(manifest.ffmpeg[platform], "/FFmpeg-Builds/FFmpeg-Builds/releases/download/", ff);
    await download(manifest.deno[platform], "/denoland/deno/releases/download/", deno);
    const staged = { "yt-dlp": yt };
    for (const name of ["ffmpeg", "ffprobe"]) {
      staged[name] = join(temporary, name);
      const zip = platform === "windows";
      await extract(ff, archiveEntry(ff, `bin/${name}${extension}`, zip), staged[name], zip);
    }
    staged.deno = join(temporary, "deno");
    await extract(deno, archiveEntry(deno, `deno${extension}`, true), staged.deno, true);
    const files = {};
    for (const name of names) {
      if (!(await stat(staged[name])).size) throw new Error(`Sidecar vazio: ${name}`);
      const dest = join(output, filename(name));
      const pending = `${dest}.tmp-${process.pid}`;
      await copyFile(staged[name], pending);
      if (platform !== "windows") await chmod(pending, 0o755);
      await rename(pending, dest);
      files[name] = await hash(dest);
    }
    await writeFile(stampPath, JSON.stringify({ manifest: manifestHash, files }, null, 2));
    console.log("Sidecars preparados e verificados.");
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}
