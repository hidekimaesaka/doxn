import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const script = join(dirname(fileURLToPath(import.meta.url)), "create-update-manifest.mjs");
const prepare = join(dirname(fileURLToPath(import.meta.url)), "prepare-updater-config.mjs");

test("manifest contains the exact signed NSIS and AppImage assets", async () => {
  const root = await mkdtemp(join(tmpdir(), "katch-manifest-"));
  try {
    const dir = join(root, "release-upload");
    await mkdir(dir);
    for (const name of ["katch_0.3.0_amd64.AppImage", "katch_0.3.0_x64-setup.exe"]) {
      await writeFile(join(dir, name), "fixture");
      await writeFile(join(dir, `${name}.sig`), `signature-${name}`);
    }
    execFileSync(process.execPath, [script], {
      cwd: root,
      env: { ...process.env, GITHUB_REF_NAME: "v0.3.0", GITHUB_REPOSITORY: "hidekimaesaka/katch" },
    });
    const data = JSON.parse(await readFile(join(dir, "latest.json"), "utf8"));
    assert.equal(data.version, "v0.3.0");
    assert.equal(data.platforms["linux-x86_64"].signature, "signature-katch_0.3.0_amd64.AppImage");
    assert.match(data.platforms["windows-x86_64"].url, /katch_0\.3\.0_x64-setup\.exe$/);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("manifest creation fails closed if a signature is missing", async () => {
  const root = await mkdtemp(join(tmpdir(), "katch-manifest-"));
  try {
    const dir = join(root, "release-upload");
    await mkdir(dir);
    await writeFile(join(dir, "katch.AppImage"), "fixture");
    assert.throws(() => execFileSync(process.execPath, [script], {
      cwd: root,
      env: { ...process.env, GITHUB_REF_NAME: "v0.3.0", GITHUB_REPOSITORY: "hidekimaesaka/katch" },
      stdio: "pipe",
    }));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("release configuration includes the public key and enables signatures", async () => {
  const root = await mkdtemp(join(tmpdir(), "katch-updater-config-"));
  try {
    const dir = join(root, "src-tauri");
    await mkdir(dir);
    await writeFile(join(dir, "tauri.updater.conf.json"), JSON.stringify({
      bundle: { createUpdaterArtifacts: true },
    }));
    execFileSync(process.execPath, [prepare], {
      cwd: root,
      env: { ...process.env, KATCH_UPDATER_PUBLIC_KEY: "test-public-key" },
    });
    const config = JSON.parse(await readFile(join(dir, "tauri.updater.generated.json"), "utf8"));
    assert.equal(config.bundle.createUpdaterArtifacts, true);
    assert.equal(config.plugins.updater.pubkey, "test-public-key");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("release configuration fails closed without a public key", async () => {
  const root = await mkdtemp(join(tmpdir(), "katch-updater-config-"));
  try {
    assert.throws(() => execFileSync(process.execPath, [prepare], {
      cwd: root,
      env: { ...process.env, KATCH_UPDATER_PUBLIC_KEY: "" },
      stdio: "pipe",
    }));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
