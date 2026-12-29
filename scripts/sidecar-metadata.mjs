function asset(release, name, prefix) {
  const match = release.assets.filter((item) => item.name === name);
  if (match.length !== 1 || !/^sha256:[a-f0-9]{64}$/.test(match[0].digest ?? "")) {
    throw new Error(`Asset ou checksum ausente: ${name}`);
  }
  const url = new URL(match[0].browser_download_url);
  if (url.protocol !== "https:" || url.hostname !== "github.com" || !url.pathname.startsWith(prefix)) {
    throw new Error(`Origem inválida: ${name}`);
  }
  return { url: url.href, sha256: match[0].digest.slice("sha256:".length) };
}

export function buildSidecarManifest(ytDlp, deno, releases) {
  if (!/^\d{4}\.\d{2}\.\d{2}(?:\.\d+)?$/.test(ytDlp.tag_name)
      || !/^v\d+\.\d+\.\d+$/.test(deno.tag_name)) {
    throw new Error("Versão upstream inválida.");
  }
  const ffmpeg = releases.find((release) => /^autobuild-\d{4}-\d{2}-\d{2}-\d{2}-\d{2}$/.test(release.tag_name));
  if (!ffmpeg) throw new Error("Release versionada do FFmpeg não encontrada.");
  const findFfmpeg = (suffix) => {
    const matches = ffmpeg.assets.filter((item) =>
      new RegExp(`^ffmpeg-n8\\.1\\.[0-9]+-[A-Za-z0-9-]+-${suffix}$`).test(item.name));
    if (matches.length !== 1) throw new Error(`Asset FFmpeg não encontrado: ${suffix}`);
    return matches[0].name;
  };
  return {
    ytDlp: {
      version: ytDlp.tag_name,
      linux: asset(ytDlp, "yt-dlp_linux", "/yt-dlp/yt-dlp/releases/download/"),
      windows: asset(ytDlp, "yt-dlp.exe", "/yt-dlp/yt-dlp/releases/download/"),
    },
    ffmpeg: {
      version: ffmpeg.tag_name,
      linux: asset(ffmpeg, findFfmpeg("linux64-gpl-8\\.1\\.tar\\.xz"), "/FFmpeg-Builds/FFmpeg-Builds/releases/download/"),
      windows: asset(ffmpeg, findFfmpeg("win64-gpl-8\\.1\\.zip"), "/FFmpeg-Builds/FFmpeg-Builds/releases/download/"),
    },
    deno: {
      version: deno.tag_name,
      linux: asset(deno, "deno-x86_64-unknown-linux-gnu.zip", "/denoland/deno/releases/download/"),
      windows: asset(deno, "deno-x86_64-pc-windows-msvc.zip", "/denoland/deno/releases/download/"),
    },
  };
}
