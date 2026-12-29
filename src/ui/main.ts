import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { DownloadRow, type Stage, type Action } from "./row";
import "./style.css";

function el<T extends HTMLElement>(id: string) {
  return document.getElementById(id) as T;
}
const form = el<HTMLFormElement>("composer");
const url = el<HTMLInputElement>("url");
const quality = el<HTMLSelectElement>("quality");
const format = el<HTMLSelectElement>("format");
const status = el("status");
const rows = el("rows");
let current: DownloadRow | undefined;
function stage(row: DownloadRow, state: Stage) {
  const focusedAction = row.el.contains(document.activeElement);
  const label = row.setStage(state);
  if (focusedAction && (document.activeElement === document.body || (document.activeElement as HTMLElement).hidden)) {
    row.el.querySelector<HTMLButtonElement>(".pause:not([hidden]), .cancel:not([hidden]), .retry:not([hidden]), .open:not([hidden]), .remove:not([hidden])")?.focus();
  }
  if (status.textContent !== label) status.textContent = label;
  form.dataset.stage = state;
}
function count() {
  const total = rows.querySelectorAll("article").length;
  el("count").textContent = String(total);
  rows.querySelector<HTMLElement>(".empty")!.hidden = total > 0;
}
const pref = el<HTMLSelectElement>("default-quality");
pref.replaceChildren(...Array.from(quality.options, (o) => o.cloneNode(true)));
const saved = localStorage.getItem("katch.quality") ?? localStorage.getItem("doxn.quality");
if (Array.from(pref.options).some((o) => o.value === saved))
  pref.value = quality.value = saved!;
pref.onchange = () => {
  localStorage.setItem("katch.quality", pref.value);
  if (!current) quality.value = pref.value;
};
function mode() {
  const selected = new FormData(form).get("mode");
  const formats =
    selected === "audio"
      ? ["m4a", "mp3"]
      : selected === "custom"
        ? ["mp4", "mkv", "m4a", "mp3"]
        : ["mp4"];
  format.replaceChildren(...formats.map((f) => new Option(f.toUpperCase(), f)));
  format.disabled = formats.length === 1;
  quality.disabled = selected === "audio";
}
form
  .querySelectorAll("input[type=radio]")
  .forEach((input) => input.addEventListener("change", mode));
format.onchange = () => {
  quality.disabled = ["m4a", "mp3"].includes(format.value);
};
mode();
function history(): string[] {
  try {
    const entries: unknown = JSON.parse(
      localStorage.getItem("katch.history") ?? localStorage.getItem("doxn.history") ?? "[]",
    );
    return Array.isArray(entries)
      ? entries.filter((s) => typeof s === "string")
      : [];
  } catch {
    return [];
  }
}
function renderHistory() {
  const list = history();
  el("records").replaceChildren(
    ...(list.length ? list : ["Nenhum download concluído."]).map((text) => {
      const item = document.createElement("p");
      item.textContent = text;
      if (!list.length) item.className = "empty";
      return item;
    }),
  );
}
document
  .querySelectorAll<HTMLButtonElement>("[data-page]")
  .forEach((button) => {
    button.onclick = () => {
      document
        .querySelectorAll(".page")
        .forEach(
          (page) =>
            ((page as HTMLElement).hidden = page.id !== button.dataset.page),
        );
      document
        .querySelector("nav [aria-current]")
        ?.removeAttribute("aria-current");
      button.setAttribute("aria-current", "page");
      renderHistory();
    };
  });
if (isTauri()) {
  const win = getCurrentWindow();
  document.querySelector<HTMLElement>(".titlebar")!.onmousedown = (e) => {
    if (e.button || (e.target as Element).closest("button")) return;
    if (e.detail === 2) void win.toggleMaximize();
    else void win.startDragging();
  };
  document.querySelectorAll<HTMLButtonElement>("[data-window]").forEach((b) => {
    b.onclick = () =>
      win[b.dataset.window as "close" | "minimize" | "toggleMaximize"]();
  });
} else document.querySelector<HTMLElement>(".window-actions")!.hidden = true;

async function control(action: Action) {
  try {
    await invoke("control", { action });
  } catch (error) {
    status.textContent = String(error);
  }
}
form.onsubmit = async (event) => {
  event.preventDefault();
  if (current || !form.reportValidity()) return;
  if (!isTauri()) {
    status.textContent = "Abra o Katch desktop para baixar.";
    return;
  }
  const originalUrl = url.value.trim();
  const originalQuality = quality.value;
  const originalFormat = format.value;
  const originalMode = String(new FormData(form).get("mode"));
  const row = new DownloadRow(originalUrl, originalFormat, control, count, () => {
    if (current) {
      status.textContent = "Aguarde o download atual para tentar novamente.";
      return;
    }
    url.value = originalUrl;
    const selected = form.querySelector<HTMLInputElement>(`input[name="mode"][value="${originalMode}"]`);
    if (selected) selected.checked = true;
    mode();
    quality.value = originalQuality;
    format.value = originalFormat;
    quality.disabled = ["m4a", "mp3"].includes(originalFormat);
    form.requestSubmit();
  }, (path) => {
    void invoke("open_download", { path }).catch((error) => {
      status.textContent = String(error);
    });
  });
  current = row;
  rows.prepend(row.el);
  count();
  stage(row, "analysis");
  const controls = [
    url,
    el<HTMLButtonElement>("submit"),
    el<HTMLFieldSetElement>("options"),
  ];
  const focusWasInForm = form.contains(document.activeElement);
  controls.forEach((c) => (c.disabled = true));
  if (focusWasInForm) row.el.querySelector<HTMLButtonElement>(".cancel")?.focus();
  const events = new Channel<string>((line) => {
    if (current !== row) return;
    const prefix = line.split(" ", 1)[0];
    if (prefix === "ANALYZE") stage(row, "analysis");
    if (prefix === "PAUSED") stage(row, "paused");
    if (prefix === "PROCESS") stage(row, "processing");
    if (["META", "FILE", "DATA"].includes(prefix)) {
      const data = JSON.parse(line.slice(prefix.length + 1));
      if (prefix === "META") row.metadata(data);
      if (prefix === "FILE") row.filename(data);
      if (prefix === "DATA") {
        if (row.stage !== "transfer") stage(row, "transfer");
        row.progress(data);
      }
    }
  });
  try {
    await invoke("download", {
      url: url.value.trim(),
      quality: quality.value,
      format: format.value,
      events,
    });
    stage(row, "done");
    try {
      localStorage.setItem(
        "katch.history",
        JSON.stringify([row.title, ...history()].slice(0, 100)),
      );
    } catch {
      /* Storage can be full; the file is already saved. */
    }
    renderHistory();
  } catch (error) {
    const message = String(error);
    stage(row, message === "Download cancelado." ? "canceled" : "failed");
    if (row.stage === "failed") row.error(message);
  } finally {
    current = undefined;
    controls.forEach((c) => (c.disabled = false));
  }
};
