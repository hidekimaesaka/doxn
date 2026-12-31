export type Stage =
  | "queued"
  | "analysis"
  | "transfer"
  | "paused"
  | "processing"
  | "done"
  | "failed"
  | "canceled";
export type Action = "pause" | "resume" | "cancel";
const labels: Record<Stage, string> = {
  queued: "Na fila",
  analysis: "Analisando URL",
  transfer: "Baixando",
  paused: "Pausado",
  processing: "Preparando arquivo",
  done: "Concluído",
  failed: "Falhou",
  canceled: "Cancelado",
};

export class DownloadRow {
  readonly el = document
    .querySelector<HTMLTemplateElement>("#row")!
    .content.firstElementChild!.cloneNode(true) as HTMLElement;
  private get<T extends HTMLElement>(selector: string) {
    return this.el.querySelector<T>(selector)!;
  }
  stage: Stage = "analysis";
  title: string;
  private path?: string;
  get filePath() {
    return this.path;
  }
  constructor(
    url: string,
    private format: string,
    action: (a: Action) => Promise<void>,
    removed: () => void,
    retry: () => void,
    open: (path: string) => void,
  ) {
    this.title = url;
    this.get(".name").textContent = url;
    this.get(".thumb span").textContent = format.toUpperCase();
    this.get(".meta").textContent = format.toUpperCase();
    this.get(".pause").onclick = () =>
      action(this.stage === "paused" ? "resume" : "pause");
    this.get(".cancel").onclick = () => action("cancel");
    this.get(".retry").onclick = retry;
    this.get(".open").onclick = () => {
      if (this.path) open(this.path);
    };
    this.get(".remove").onclick = () => {
      this.el.classList.add("leaving");
      setTimeout(() => {
        this.el.remove();
        removed();
      }, 150);
    };
  }
  setStage(stage: Stage) {
    this.stage = stage;
    this.get(".state").textContent = labels[stage];
    const pause = this.get<HTMLButtonElement>(".pause");
    pause.hidden = stage !== "transfer" && stage !== "paused";
    pause.textContent = stage === "paused" ? "▷" : "Ⅱ";
    pause.title = stage === "paused" ? "Retomar" : "Pausar";
    pause.setAttribute("aria-label", pause.title);
    this.get(".cancel").hidden = !["analysis", "transfer", "paused"].includes(
      stage,
    );
    this.get(".remove").hidden = !["queued", "done", "failed", "canceled"].includes(
      stage,
    );
    this.get(".retry").hidden = stage !== "failed";
    this.get(".open").hidden = stage !== "done" || !this.path;
    if (stage !== "transfer") this.get(".metrics").textContent = "";
    const bar = this.get<HTMLProgressElement>("progress");
    bar.hidden = !["transfer", "paused", "done"].includes(stage);
    if (stage === "done") bar.value = 100;
    this.el.classList.toggle("done", stage === "done");
    return labels[stage];
  }
  metadata(data: {
    title?: string;
    thumb?: string;
    height?: number;
    duration?: number;
  }) {
    this.get(".meta").classList.add("appeared");
    if (data.title) this.title = data.title;
    this.get(".name").textContent = this.title;
    this.get(".meta").textContent = [
      this.format.toUpperCase(),
      Number(data.height) > 0 ? `${data.height}p` : "",
      typeof data.duration === "number" && Number.isFinite(data.duration)
        ? `${Math.floor(data.duration / 60)}:${String(Math.floor(data.duration % 60)).padStart(2, "0")}`
        : "",
    ]
      .filter(Boolean)
      .join(" · ");
    const thumb = this.get<HTMLImageElement>(".thumb img");
    if (
      typeof data.thumb === "string" &&
      (() => {
        try {
          const image = new URL(data.thumb);
          const host = image.hostname.toLowerCase();
          return (
            image.protocol === "https:" &&
            (host === "i.ytimg.com" ||
              host === "pbs.twimg.com" ||
              host === "tiktokcdn.com" ||
              host.endsWith(".tiktokcdn.com"))
          );
        } catch {
          return false;
        }
      })()
    ) {
      thumb.onload = () => {
        thumb.hidden = false;
      };
      thumb.onerror = () => {
        thumb.hidden = true;
      };
      thumb.src = data.thumb;
    }
  }
  progress(data: {
    total?: number;
    estimate?: number;
    bytes?: number;
    speed?: number;
    eta?: number;
    track?: string;
  }) {
    const total = Number(data.total) || Number(data.estimate);
    const pct =
      total > 0 && Number.isFinite(Number(data.bytes))
        ? Math.min(100, (100 * Number(data.bytes)) / total)
        : undefined;
    const bar = this.get<HTMLProgressElement>("progress");
    if (pct !== undefined) bar.value = pct;
    else bar.removeAttribute("value");
    const parts = [];
    if (pct !== undefined) parts.push(`${pct.toFixed(1)}%`);
    if (Number(data.speed) > 0)
      parts.push(`${(Number(data.speed) / 1048576).toFixed(1)} MiB/s`);
    if (typeof data.eta === "number" && data.eta >= 0)
      parts.push(
        `ETA ${Math.floor(data.eta / 60)}:${String(Math.floor(data.eta % 60)).padStart(2, "0")}`,
      );
    this.get(".metrics").textContent = parts.join(" · ");
    if (data.track)
      this.get(".state").textContent = `Baixando · faixa ${data.track}`;
  }
  filename(path: string) {
    this.path = path;
    this.title = path.split(/[\\/]/).pop() || this.title;
    this.get(".name").textContent = this.title;
  }
  error(message: string) {
    const [summary, details] = message.split("\n\n---DETAILS---\n");
    this.get(".meta").textContent = summary;
    if (details) {
      this.get("details").hidden = false;
      this.get("pre").textContent = details;
    }
  }
  clearError() {
    this.get(".meta").textContent = this.format.toUpperCase();
    this.get("details").hidden = true;
    this.get("pre").textContent = "";
  }
}
