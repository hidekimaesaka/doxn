import { readdir, readFile, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";

const directory = "release-upload";
const tag = process.env.GITHUB_REF_NAME;
const repository = process.env.GITHUB_REPOSITORY;
if (!tag || !/^v\d+\.\d+\.\d+$/.test(tag) || !repository) {
  throw new Error("A release tag in vMAJOR.MINOR.PATCH format and repository are required.");
}
const files = await readdir(directory);
async function platform(extension) {
  const matches = files.filter((name) => name.endsWith(extension));
  if (matches.length !== 1) throw new Error(`Expected exactly one ${extension} asset.`);
  const asset = basename(matches[0]);
  const signature = (await readFile(join(directory, `${asset}.sig`), "utf8")).trim();
  if (!signature) throw new Error(`Missing signature for ${asset}.`);
  return {
    signature,
    url: `https://github.com/${repository}/releases/download/${tag}/${encodeURIComponent(asset)}`,
  };
}
const manifest = {
  version: tag,
  pub_date: new Date().toISOString(),
  platforms: {
    "linux-x86_64": await platform(".AppImage"),
    "windows-x86_64": await platform("-setup.exe"),
  },
};
await writeFile(join(directory, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
