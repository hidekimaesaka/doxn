import { defineConfig } from "vite";
import { readFileSync } from "node:fs";

const { version } = JSON.parse(
  readFileSync(new URL("./package.json", import.meta.url), "utf8"),
) as { version: string };

export default defineConfig({
  define: {
    __KATCH_VERSION__: JSON.stringify(version),
  },
  build: {
    rollupOptions: {
      input: {
        main: "index.html",
        splash: "splash.html",
      },
    },
  },
});
