import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import releaseNotes from "./whats-new.json";
import { DownloadRow, type Action, type Stage } from "./row";
import "./style.css";

declare const __KATCH_VERSION__: string;

type HistoryRecord = {
  title: string;
  path?: string;
  platform?: string;
  format?: string;
};
type QueueItem = {
  url: string;
  quality: string;
  format: string;
  row: DownloadRow;
};
type DirectoryInfo = {
  path: string;
  is_default: boolean;
  available: boolean;
};
type Preview = {
  title?: string;
  thumbnail?: string;
  duration?: number;
};

function el<T extends HTMLElement>(id: string) {
  return document.getElementById(id) as T;
}
const form = el<HTMLFormElement>("composer");
const urlsInput = el<HTMLTextAreaElement>("urls");
const quality = el<HTMLSelectElement>("quality");
const format = el<HTMLSelectElement>("format");
const status = el("status");
const rows = el("rows");
const pending: QueueItem[] = [];
let current: QueueItem | undefined;
let processingQueue = false;
let destination: DirectoryInfo | undefined;
let previewRequest = 0;

function stage(row: DownloadRow, state: Stage) {
  const focusedAction = row.el.contains(document.activeElement);
  const label = row.setStage(state);
  if (
    focusedAction &&
    (document.activeElement === document.body ||
      (document.activeElement as HTMLElement).hidden)
  ) {
    row.el
      .querySelector<HTMLButtonElement>(
        ".pause:not([hidden]), .cancel:not([hidden]), .retry:not([hidden]), .open:not([hidden]), .remove:not([hidden])",
      )
      ?.focus();
  }
  if (status.textContent !== label) status.textContent = label;
}
function count() {
  const total = rows.querySelectorAll("article").length;
  el("count").textContent = String(total);
  rows.querySelector<HTMLElement>(".empty")!.hidden = total > 0;
}

const preference = el<HTMLSelectElement>("default-quality");
preference.replaceChildren(...Array.from(quality.options, (option) => option.cloneNode(true)));
const savedQuality =
  localStorage.getItem("katch.quality") ?? localStorage.getItem("doxn.quality");
if (Array.from(preference.options).some((option) => option.value === savedQuality))
  preference.value = quality.value = savedQuality!;
preference.onchange = () => {
  localStorage.setItem("katch.quality", preference.value);
  quality.value = preference.value;
};

function mode() {
  const selected = new FormData(form).get("mode");
  const formats =
    selected === "audio"
      ? ["m4a", "mp3"]
      : selected === "custom"
        ? ["mp4", "mkv", "m4a", "mp3"]
        : ["mp4"];
  format.replaceChildren(...formats.map((value) => new Option(value.toUpperCase(), value)));
  format.disabled = formats.length === 1;
  quality.disabled = selected === "audio";
}
form
  .querySelectorAll<HTMLInputElement>("input[type=radio]")
  .forEach((input) => input.addEventListener("change", mode));
format.onchange = () => {
  quality.disabled = ["m4a", "mp3"].includes(format.value);
};
mode();

function urls(): string[] {
  return urlsInput.value
    .split(/\r?\n/)
    .map((value) => value.trim())
    .filter(Boolean);
}
function platformFor(value: string): string {
  try {
    const host = new URL(value).hostname.toLowerCase().replace(/^www\./, "");
    if (host.includes("youtube") || host === "youtu.be") return "youtube";
    if (host.includes("tiktok")) return "tiktok";
    if (host === "x.com" || host.endsWith(".x.com") || host.includes("twitter.com"))
      return "twitter";
  } catch {
    /* Invalid links remain in the queue so the downloader can report them. */
  }
  return "unknown";
}
function readHistory(): HistoryRecord[] {
  try {
    const raw = JSON.parse(
      localStorage.getItem("katch.history") ??
        localStorage.getItem("doxn.history") ??
        "[]",
    ) as unknown;
    if (!Array.isArray(raw)) return [];
    return raw.flatMap((item): HistoryRecord[] => {
      if (typeof item === "string") {
        const extension = item.split(/[\\/]/).pop()?.split(".").pop()?.toLowerCase();
        const legacyFormat = ["mp4", "mkv", "m4a", "mp3"].includes(extension ?? "")
          ? extension
          : undefined;
        return item
          ? [{ title: item, path: item, ...(legacyFormat ? { format: legacyFormat } : {}) }]
          : [];
      }
      if (
        item &&
        typeof item === "object" &&
        "title" in item &&
        typeof item.title === "string"
      ) {
        const record = item as Partial<HistoryRecord>;
        return [
          {
            title: item.title,
            ...(typeof record.path === "string" ? { path: record.path } : {}),
            ...(typeof record.platform === "string" ? { platform: record.platform } : {}),
            ...(typeof record.format === "string" ? { format: record.format } : {}),
          },
        ];
      }
      return [];
    });
  } catch {
    return [];
  }
}
function platformLabel(platform?: string) {
  return (
    {
      youtube: "YouTube",
      tiktok: "TikTok",
      twitter: "Twitter/X",
    }[platform ?? ""] ?? "Plataforma desconhecida"
  );
}
function renderHistory() {
  const search = el<HTMLInputElement>("history-search").value.trim().toLocaleLowerCase();
  const platform = el<HTMLSelectElement>("history-platform").value;
  const selectedFormat = el<HTMLSelectElement>("history-format").value;
  const matches = readHistory().filter((record) => {
    return (
      record.title.toLocaleLowerCase().includes(search) &&
      (!platform || !record.platform || record.platform === platform) &&
      (!selectedFormat || !record.format || record.format === selectedFormat)
    );
  });
  const records = el("records");
  if (!matches.length) {
    const empty = document.createElement("p");
    empty.className = "empty";
    empty.textContent = readHistory().length
      ? "Nenhum download corresponde aos filtros."
      : "Nenhum download concluído.";
    records.replaceChildren(empty);
    return;
  }
  records.replaceChildren(
    ...matches.map((record) => {
      const item = document.createElement("article");
      item.className = "history-item";
      const details = document.createElement("div");
      const title = document.createElement("strong");
      title.textContent = record.title;
      const metadata = document.createElement("span");
      metadata.textContent = [platformLabel(record.platform), record.format?.toUpperCase()]
        .filter(Boolean)
        .join(" · ");
      details.append(title, metadata);
      item.append(details);
      if (record.path) {
        const open = document.createElement("button");
        open.type = "button";
        open.textContent = "Mostrar na pasta";
        open.onclick = () => {
          void invoke("open_download", { path: record.path }).catch((error) => {
            status.textContent = String(error);
          });
        };
        item.append(open);
      }
      return item;
    }),
  );
}
for (const id of ["history-search", "history-platform", "history-format"]) {
  el<HTMLInputElement | HTMLSelectElement>(id).addEventListener("input", renderHistory);
  el<HTMLInputElement | HTMLSelectElement>(id).addEventListener("change", renderHistory);
}

document.querySelectorAll<HTMLButtonElement>("[data-page]").forEach((button) => {
  button.onclick = () => {
    document
      .querySelectorAll<HTMLElement>(".page")
      .forEach((page) => (page.hidden = page.id !== button.dataset.page));
    document.querySelector("nav [aria-current]")?.removeAttribute("aria-current");
    button.setAttribute("aria-current", "page");
    renderHistory();
  };
});
if (isTauri()) {
  const win = getCurrentWindow();
  document.querySelector<HTMLElement>(".titlebar")!.onmousedown = (event) => {
    if (event.button || (event.target as Element).closest("button")) return;
    if (event.detail === 2) void win.toggleMaximize();
    else void win.startDragging();
  };
  document.querySelectorAll<HTMLButtonElement>("[data-window]").forEach((button) => {
    button.onclick = () =>
      win[button.dataset.window as "close" | "minimize" | "toggleMaximize"]();
  });
} else {
  document.querySelector<HTMLElement>(".window-actions")!.hidden = true;
}

async function control(action: Action) {
  try {
    await invoke("control", { action });
  } catch (error) {
    status.textContent = String(error);
  }
}

function updatePreviewTargets() {
  const values = urls();
  const select = el<HTMLSelectElement>("preview-target");
  const previous = Number(select.value);
  select.replaceChildren(
    ...values.map((value, index) => {
      let label = value;
      try {
        label = new URL(value).hostname;
      } catch {
        /* Preserve malformed URLs so preview failure remains non-blocking. */
      }
      return new Option(`${index + 1}. ${label}`, String(index));
    }),
  );
  if (previous >= 0 && previous < values.length) select.value = String(previous);
  el("preview-target-label").hidden = values.length < 2;
  previewRequest += 1;
  el("preview-card").hidden = true;
}
urlsInput.addEventListener("input", updatePreviewTargets);
el<HTMLSelectElement>("preview-target").addEventListener("change", () => {
  previewRequest += 1;
  el("preview-card").hidden = true;
});

function safeThumbnail(value?: string) {
  if (!value) return undefined;
  try {
    const image = new URL(value);
    const host = image.hostname.toLowerCase();
    if (
      image.protocol === "https:" &&
      (host === "i.ytimg.com" ||
        host === "pbs.twimg.com" ||
        host === "tiktokcdn.com" ||
        host.endsWith(".tiktokcdn.com"))
    ) {
      return image.href;
    }
  } catch {
    /* Do not display malformed metadata URLs. */
  }
  return undefined;
}
function durationLabel(seconds?: number) {
  if (typeof seconds !== "number" || !Number.isFinite(seconds) || seconds < 0)
    return "";
  const whole = Math.floor(seconds);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}
el<HTMLButtonElement>("preview-button").onclick = async () => {
  const values = urls();
  const selected = Number(el<HTMLSelectElement>("preview-target").value || "0");
  const requestedUrl = values[selected];
  if (!requestedUrl) {
    status.textContent = "Cole um link para consultar a prévia.";
    return;
  }
  if (!isTauri()) {
    status.textContent = "A prévia está disponível no Katch desktop.";
    return;
  }
  const request = ++previewRequest;
  const card = el("preview-card");
  const title = el("preview-title");
  const image = el<HTMLImageElement>("preview-thumb");
  const duration = el("preview-duration");
  card.hidden = false;
  title.textContent = "Buscando prévia…";
  image.hidden = true;
  image.removeAttribute("src");
  duration.textContent = "";
  try {
    const data = await invoke<Preview>("preview", { url: requestedUrl });
    if (request !== previewRequest || urls()[Number(el<HTMLSelectElement>("preview-target").value || "0")] !== requestedUrl)
      return;
    title.textContent = data.title || requestedUrl;
    duration.textContent = durationLabel(data.duration);
    const thumbnail = safeThumbnail(data.thumbnail);
    if (thumbnail) {
      image.onload = () => {
        image.hidden = false;
      };
      image.onerror = () => {
        image.hidden = true;
      };
      image.src = thumbnail;
    }
    status.textContent = "Prévia pronta. Você pode adicionar o link à fila.";
  } catch {
    if (request !== previewRequest) return;
    title.textContent = "Prévia indisponível";
    duration.textContent = "O download ainda pode continuar.";
    status.textContent = "Não consegui carregar a prévia; o download continua disponível.";
  }
};

function updateDirectory(info: DirectoryInfo) {
  destination = info;
  el("download-directory").textContent = info.path;
  el("download-directory-warning").hidden = info.available;
  el("download-directory-warning").textContent = info.available
    ? ""
    : "Esta pasta não está disponível ou não permite gravação. Escolha outra para continuar.";
  el("reset-directory").hidden = info.is_default;
  const name = info.is_default
    ? "Downloads"
    : info.path.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || info.path;
  el("footer-destination").textContent = `▱  Salvar em: ${name}`;
}
async function refreshDirectory() {
  if (!isTauri()) {
    el("download-directory").textContent = "Abra o Katch desktop para configurar esta pasta.";
    return undefined;
  }
  try {
    const info = await invoke<DirectoryInfo>("get_download_dir");
    updateDirectory(info);
    return info;
  } catch (error) {
    status.textContent = String(error);
    return undefined;
  }
}
async function saveDirectory(path: string | null) {
  try {
    const info = await invoke<DirectoryInfo>("set_download_dir", { path });
    updateDirectory(info);
    status.textContent = info.is_default
      ? "Destino restaurado para Downloads."
      : "Pasta de downloads atualizada.";
    void runQueue();
  } catch (error) {
    status.textContent = String(error);
  }
}
el<HTMLButtonElement>("choose-directory").onclick = async () => {
  if (!isTauri()) return;
  try {
    const selected = await invoke<string | null>("choose_download_dir");
    if (selected) await saveDirectory(selected);
  } catch (error) {
    status.textContent = String(error);
  }
};
el<HTMLButtonElement>("reset-directory").onclick = () => void saveDirectory(null);

function writeHistory(record: HistoryRecord) {
  try {
    localStorage.setItem("katch.history", JSON.stringify([record, ...readHistory()].slice(0, 100)));
    renderHistory();
  } catch {
    /* Storage can be full; the file is already saved. */
  }
}
function addQueueItem(value: string, selectedQuality: string, selectedFormat: string) {
  let item: QueueItem;
  const row = new DownloadRow(
    value,
    selectedFormat,
    control,
    () => {
      const index = pending.findIndex((queued) => queued === item);
      if (index >= 0) pending.splice(index, 1);
      count();
    },
    () => {
      row.clearError();
      stage(row, "queued");
      pending.unshift(item);
      void runQueue();
    },
    (path) => {
      void invoke("open_download", { path }).catch((error) => {
        status.textContent = String(error);
      });
    },
  );
  item = { url: value, quality: selectedQuality, format: selectedFormat, row };
  pending.push(item);
  rows.append(row.el);
  stage(row, "queued");
  count();
}
async function runQueue() {
  if (processingQueue || !pending.length) return;
  processingQueue = true;
  try {
    while (pending.length) {
      const item = pending.shift()!;
      if (!rows.contains(item.row.el)) continue;
      current = item;
      stage(item.row, "analysis");
      let destinationBlocked = false;
      const events = new Channel<string>((line) => {
        if (current !== item) return;
        const [prefix, ...payload] = line.split(" ");
        if (prefix === "ANALYZE") stage(item.row, "analysis");
        if (prefix === "PAUSED") stage(item.row, "paused");
        if (prefix === "PROCESS") stage(item.row, "processing");
        if (["META", "FILE", "DATA"].includes(prefix)) {
          try {
            const data = JSON.parse(payload.join(" "));
            if (prefix === "META") item.row.metadata(data);
            if (prefix === "FILE") item.row.filename(data);
            if (prefix === "DATA") {
              if (item.row.stage !== "transfer") stage(item.row, "transfer");
              item.row.progress(data);
            }
          } catch {
            /* Ignore malformed progress metadata without stopping the download. */
          }
        }
      });
      try {
        await invoke("download", {
          url: item.url,
          quality: item.quality,
          format: item.format,
          events,
        });
        stage(item.row, "done");
        writeHistory({
          title: item.row.title,
          path: item.row.filePath,
          platform: platformFor(item.url),
          format: item.format,
        });
      } catch (error) {
        const message = String(error);
        stage(item.row, message.includes("Download cancelado.") ? "canceled" : "failed");
        if (item.row.stage === "failed") item.row.error(message);
        if (/pasta selecionada|gravar na pasta|pasta downloads/i.test(message)) {
          destinationBlocked = true;
          status.textContent = "Fila pausada: escolha uma pasta disponível em Configurações.";
          document.querySelector<HTMLButtonElement>('[data-page="settings"]')?.click();
          el<HTMLButtonElement>("choose-directory").focus();
        }
      } finally {
        current = undefined;
      }
      if (destinationBlocked) break;
    }
  } finally {
    processingQueue = false;
  }
}

form.onsubmit = async (event) => {
  event.preventDefault();
  if (!form.reportValidity()) return;
  if (!isTauri()) {
    status.textContent = "Abra o Katch desktop para baixar.";
    return;
  }
  const values = urls();
  if (!values.length) return;
  const info = destination ?? (await refreshDirectory());
  if (!info?.available) {
    status.textContent = "Escolha uma pasta de downloads disponível em Configurações.";
    document.querySelector<HTMLButtonElement>('[data-page="settings"]')?.click();
    el<HTMLButtonElement>("choose-directory").focus();
    return;
  }
  const selectedQuality = quality.value;
  const selectedFormat = format.value;
  values.forEach((value) => addQueueItem(value, selectedQuality, selectedFormat));
  status.textContent = `${values.length} ${values.length === 1 ? "link adicionado" : "links adicionados"} à fila.`;
  void runQueue();
};

function showWhatsNew(previewOnly = false) {
  if (
    releaseNotes.version !== __KATCH_VERSION__ ||
    !Array.isArray(releaseNotes.items) ||
    releaseNotes.items.length === 0 ||
    releaseNotes.items.some((item) => typeof item !== "string" || !item.trim())
  ) {
    return;
  }
  const key = "katch.whatsNew.version";
  const previousVersion = localStorage.getItem(key);
  const hasPreviousProfile = [
    "katch.quality",
    "katch.history",
    "doxn.quality",
    "doxn.history",
  ].some((name) => localStorage.getItem(name) !== null);
  if (!previewOnly && previousVersion === __KATCH_VERSION__) return;
  if (!previewOnly && previousVersion === null && !hasPreviousProfile) {
    localStorage.setItem(key, __KATCH_VERSION__);
    return;
  }
  el("version").textContent = `v${__KATCH_VERSION__}`;
  el<HTMLUListElement>("whats-new-items").replaceChildren(
    ...releaseNotes.items.map((text) => {
      const item = document.createElement("li");
      item.textContent = text;
      return item;
    }),
  );
  const dialog = el<HTMLDialogElement>("whats-new");
  if (!previewOnly) {
    dialog.addEventListener(
      "close",
      () => localStorage.setItem(key, __KATCH_VERSION__),
      { once: true },
    );
  }
  el<HTMLButtonElement>("whats-new-close").onclick = () => dialog.close();
  try {
    dialog.showModal();
  } catch {
    /* Unsupported or unavailable dialog UI must not block startup. */
  }
}

if (import.meta.env.DEV) {
  const previewButton = document.createElement("button");
  previewButton.type = "button";
  previewButton.className = "whats-new-preview";
  previewButton.textContent = "Visualizar tela de novidades (teste)";
  previewButton.onclick = () => showWhatsNew(true);
  el("settings").append(previewButton);
}

el("version").textContent = `v${__KATCH_VERSION__}`;
void refreshDirectory();
updatePreviewTargets();
showWhatsNew();
