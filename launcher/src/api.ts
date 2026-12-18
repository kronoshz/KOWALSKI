import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type AppInfo = {
  version: string;
  repository: string;
  baseDir: string;
  logsDir: string;
  dataDir: string;
  consoles: string[];
};

export type Config = {
  engineDir: string;
  gameDir: string;
  console: string;
  checkUpdates: boolean;
  language: "pt-BR" | "en";
  /** O último preset aplicado: ultra, alto, medio, baixo; vazio, nenhum. */
  preset: string;
  /** Ray tracing no mínimo que o jogo oferece (o motor não desliga o RT nas AMD). */
  rtMinimum: boolean;
  /** Carregar os mods da pasta de mods ao abrir o jogo. */
  mods: boolean;
};

/** Um arquivo da pasta de mods do jogador ou da mods\\ do pacote. */
export type ModFile = {
  name: string;
  file: string;
  place: "user" | "package";
  kind: "dll" | "asi" | "other";
  on: boolean;
  size: number;
  shadowed: boolean;
};

/** Um programa que ocupa memória de vídeo fora do jogo. */
export type VramUser = { name: string; kind: "wallpaper" | "capture" | "browser" | "app" | "system" | "game"; mb: number; count: number };
export type VramReport = { available: boolean; users: VramUser[]; closableMb: number; systemMb: number; warn: boolean };

export type Check = { id: string; label: string; ok: boolean; required: boolean; detail: string };
export type PackageState = { engineRoot: string | null; buildId: string | null; checks: Check[]; ready: boolean };

export type Disk = { path: string; freeMb: number; totalMb: number };
export type Hardware = {
  gpu: string | null;
  gpuVendor: string | null;
  gpuId: string | null;
  vramMb: number | null;
  sharedMb: number | null;
  driver: string | null;
  adrenalin: string | null;
  cpu: string | null;
  logicalCores: number;
  ramTotalMb: number;
  ramFreeMb: number;
  commitLimitMb: number;
  commitFreeMb: number;
  os: string;
  disks: Disk[];
};

export type Definition = {
  key: string;
  label: string;
  about: string;
  choices: string[];
  defaultDetail: string | null;
  untested: boolean;
  needsRestart: boolean;
};
export type GameSettings = { path: string; definitions: Definition[]; values: Record<string, string> };

export type Kind = "play" | "prepare";
export type Status = {
  running: boolean;
  kind: Kind | null;
  seconds: number;
  log: string | null;
  lastKind: Kind | null;
  lastCode: number | null;
  lastLog: string | null;
  lastSeconds: number;
  elsewhere: boolean;
};

export type SessionEntry = { file: string; path: string; when: string; variant: string; mode: string; sizeKb: number };
export type Sample = { t: number; fps: number; draws: number; dropped: number; queue: number; world: boolean };
export type Finding = { tone: "ok" | "warn" | "fault"; text: string };
export type Report = {
  file: string;
  build: string | null;
  variant: string | null;
  mode: string | null;
  budget: string | null;
  console: string | null;
  preparation: boolean;
  durationS: number;
  loadS: number | null;
  pipelinesMade: number | null;
  manifestSkipped: number | null;
  worldWindows: number;
  fpsMedian: number | null;
  fpsWorst: number | null;
  queueMax: number;
  queueEnd: number;
  droppedMax: number;
  stalls: number;
  warnings: number;
  errors: number;
  deviceRemoved: boolean;
  crashCause: string | null;
  samples: Sample[];
  findings: Finding[];
};

export type TierId = "ultra" | "alto" | "medio" | "baixo";
export type Cost = "light" | "moderate" | "heavy" | "veryHeavy";
export type PresetsInfo = {
  recommended: { tier: TierId; reason: string; amd: boolean };
  current: string;
  rtMinimum: boolean;
  tiers: { id: TierId; values: Record<string, string> }[];
  options: { key: string; cost: Cost; vram: boolean; measured: string | null }[];
  excluded: { key: string; reason: string }[];
  rtKeys: string[];
};

export type Progress = { stage: "shaders" | "pipelines" | "info"; done: number; total: number; line: string };

/** Uma dependência de upscaling (FSR, XeSS, DLSS) e o que o launcher sabe dela. */
export type DepJob = {
  phase: "downloading" | "verifying" | "extracting" | "done" | "failed";
  done: number;
  total: number;
  outcome: "installed" | "verified" | null;
  error: string | null;
};
export type Dep = {
  id: string;
  title: string;
  vendor: string;
  version: string;
  /** bundled: no pacote; installed: instalada pelo launcher; partial: faltam arquivos. */
  state: "bundled" | "installed" | "partial" | "missing";
  path: string | null;
  filesPresent: number;
  filesTotal: number;
  downloadMb: number;
  sourceUrl: string;
  licenceUrl: string;
  nvidiaOnly: boolean;
  job: DepJob | null;
};
export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  getConfig: () => invoke<Config>("get_config"),
  saveConfig: (config: Config) => invoke<Config>("save_config", { config }),
  packageState: () => invoke<PackageState>("package_state"),
  hardware: () => invoke<Hardware>("hardware"),
  pickFolder: (title: string, start?: string) => invoke<string | null>("pick_folder", { title, start: start || null }),
  gameSettings: () => invoke<GameSettings>("game_settings"),
  saveGameSettings: (changes: Record<string, string>) => invoke<Record<string, string>>("save_game_settings", { changes }),
  presetsInfo: () => invoke<PresetsInfo>("presets_info"),
  applyPreset: (tier: TierId) => invoke<Record<string, string>>("apply_preset", { tier }),
  setRtMinimum: (on: boolean) => invoke<Record<string, string>>("set_rt_minimum", { on }),
  play: () => invoke<string>("play"),
  prepare: () => invoke<string>("prepare"),
  stop: () => invoke<void>("stop"),
  status: () => invoke<Status>("status"),
  sessions: () => invoke<SessionEntry[]>("sessions"),
  analyzeSession: (path?: string) => invoke<Report | null>("analyze_session", { path: path ?? null }),
  openFolder: (which: "logs" | "data" | "base" | "engine" | "game" | "mods") => invoke<void>("open_folder", { which }),
  modsList: () => invoke<ModFile[]>("mods_list"),
  modsAdd: () => invoke<string[]>("mods_add"),
  modsSetOn: (file: string, on: boolean) => invoke<string>("mods_set_on", { file, on }),
  vramUsers: () => invoke<VramReport>("vram_users"),
  depsList: () => invoke<Dep[]>("deps_list"),
  depsInstall: (id: string) => invoke<void>("deps_install", { id }),
  depsVerify: (id: string) => invoke<void>("deps_verify", { id }),
  depsCancel: (id: string) => invoke<void>("deps_cancel", { id }),
  depsOpenLicence: (id: string) => invoke<void>("deps_open_licence", { id }),
  backgroundGet: () => invoke<ArrayBuffer>("background_get"),
  backgroundChoose: () => invoke<boolean>("background_choose"),
  backgroundClear: () => invoke<void>("background_clear"),
  openRepositoryPage: (path: string) => invoke<void>("open_repository_page", { path }),
  onPrepareProgress: (handler: (p: Progress) => void): Promise<UnlistenFn> =>
    listen<Progress>("prepare-progress", (event) => handler(event.payload)),
};

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}

/** 3725 → "1 h 02 min", 95 → "1 min 35 s". */
export function duration(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  if (h > 0) return `${h} h ${String(m).padStart(2, "0")} min`;
  if (m > 0) return `${m} min ${String(s % 60).padStart(2, "0")} s`;
  return `${s} s`;
}
