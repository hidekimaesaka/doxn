import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { buildSidecarManifest } from "./sidecar-metadata.mjs";

const current = JSON.parse(await readFile(new URL("../sidecars.json", import.meta.url), "utf8"));
const asset = ({ url, sha256 }) => ({
  name: new URL(url).pathname.split("/").pop(),
  browser_download_url: url,
  digest: `sha256:${sha256}`,
});
const ytDlp = { tag_name: current.ytDlp.version, assets: [asset(current.ytDlp.linux), asset(current.ytDlp.windows)] };
const deno = { tag_name: current.deno.version, assets: [asset(current.deno.linux), asset(current.deno.windows)] };
const ffmpeg = { tag_name: current.ffmpeg.version, assets: [asset(current.ffmpeg.linux), asset(current.ffmpeg.windows)] };

test("reconstrói versões e checksums fixados", () => {
  assert.deepEqual(buildSidecarManifest(ytDlp, deno, [ffmpeg]), current);
});

test("rejeita releases sem checksum ou com origem não confiável", () => {
  const missing = structuredClone(ytDlp);
  missing.assets[0].digest = null;
  assert.throws(() => buildSidecarManifest(missing, deno, [ffmpeg]));
  const badUrl = structuredClone(deno);
  badUrl.assets[0].browser_download_url = "https://evil.example/deno.zip";
  assert.throws(() => buildSidecarManifest(ytDlp, badUrl, [ffmpeg]));
});
