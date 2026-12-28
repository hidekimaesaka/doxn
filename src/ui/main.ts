import { invoke, isTauri } from "@tauri-apps/api/core";
import "./style.css";

const form = document.querySelector("form")!;
const url = document.querySelector<HTMLInputElement>("#url")!;
const quality = document.querySelector<HTMLSelectElement>("#quality")!;
const button = document.querySelector("button")!;
const progress = document.querySelector("progress")!;
const status = document.querySelector<HTMLElement>('[role="status"]')!;

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (button.disabled) return;
  if (!isTauri()) {
    status.textContent = "Esta é a prévia visual. Abra o app desktop para baixar.";
    return;
  }
  button.disabled = quality.disabled = url.disabled = true;
  progress.hidden = false;
  status.textContent = "Baixando e preparando o MP4…";
  try {
    await invoke("download", { url: url.value.trim(), quality: quality.value });
    status.textContent = "Concluído · Vídeo salvo na pasta Downloads.";
  } catch (error) {
    status.textContent = String(error);
  } finally {
    button.disabled = quality.disabled = url.disabled = false;
    progress.hidden = true;
  }
});
