import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./splash.css";

interface StartupEvent {
  state: "checking" | "downloading" | "installing" | "launching";
  progress: number | null;
}

const status = document.querySelector<HTMLElement>("#status")!;
const progress = document.querySelector<HTMLProgressElement>("#progress")!;
const labels: Record<StartupEvent["state"], string> = {
  checking: "Checking for updates...",
  downloading: "Downloading update...",
  installing: "Installing update...",
  launching: "Launching Katch...",
};

async function start() {
  if (!isTauri()) {
    status.textContent = labels.launching;
    return;
  }
  await listen<StartupEvent>("startup-status", ({ payload }) => {
    status.textContent = labels[payload.state];
    if (payload.progress === null) progress.removeAttribute("value");
    else progress.value = payload.progress;
  });
  await invoke("startup_begin");
}

void start().catch((error) => console.error("Startup failed:", error));
