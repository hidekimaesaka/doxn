import { readFile, writeFile } from "node:fs/promises";

const key = process.env.KATCH_UPDATER_PUBLIC_KEY?.trim();
if (!key) throw new Error("KATCH_UPDATER_PUBLIC_KEY is required.");

const config = JSON.parse(await readFile("src-tauri/tauri.updater.conf.json", "utf8"));
config.plugins = { updater: { pubkey: key } };
await writeFile("src-tauri/tauri.updater.generated.json", `${JSON.stringify(config, null, 2)}\n`);
