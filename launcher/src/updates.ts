/** Releases e commits do repositório do projeto, pela API pública do GitHub (sem conta). */
import type { T } from "./i18n";

export type ReleaseAsset = { name: string; size: number };
export type Release = {
  tag: string;
  name: string;
  notes: string;
  published: string;
  prerelease: boolean;
  assets: ReleaseAsset[];
};
export type Commit = { sha: string; message: string; date: string };

export type UpdateCheck = {
  checkedAt: string;
  /** null: o repositório ainda não publicou nenhuma release. */
  release: Release | null;
  commits: Commit[];
  /** A release é mais nova que este launcher. */
  newer: boolean;
};

const API = "https://api.github.com/repos/";
const STORAGE = "kowalski.update-check";
/** Uma verificação automática a cada 6 h, no máximo: a API sem conta permite 60 por hora. */
const AUTO_INTERVAL_MS = 6 * 60 * 60 * 1000;

async function getJson(url: string): Promise<Response> {
  return fetch(url, { headers: { Accept: "application/vnd.github+json" } });
}

function describeFailure(response: Response, t: T): string {
  if (response.status === 403 || response.status === 429)
    return t("O GitHub limitou as consultas por agora. Tente de novo mais tarde.", "GitHub is rate-limiting requests right now. Try again later.");
  return t(`O GitHub respondeu ${response.status}.`, `GitHub answered ${response.status}.`);
}

/** "v0.3.0" ou "0.3.0" → [0, 3, 0]; outros formatos → null. */
function semver(text: string): number[] | null {
  const match = /^v?(\d+)\.(\d+)\.(\d+)/.exec(text.trim());
  return match ? match.slice(1, 4).map(Number) : null;
}

export function isNewer(tag: string, current: string): boolean {
  const a = semver(tag);
  const b = semver(current);
  if (!a || !b) return false;
  for (let i = 0; i < 3; i++) {
    if (a[i] !== b[i]) return a[i] > b[i];
  }
  return false;
}

export async function checkForUpdates(repository: string, currentVersion: string, t: T): Promise<UpdateCheck> {
  let response: Response;
  try {
    response = await getJson(`${API}${repository}/releases/latest`);
  } catch {
    throw new Error(t("Sem conexão com o GitHub. Confira a internet e tente de novo.", "Could not reach GitHub. Check the internet connection and try again."));
  }
  let release: Release | null = null;
  if (response.ok) {
    const r = await response.json();
    release = {
      tag: String(r.tag_name ?? ""),
      name: String(r.name || r.tag_name || ""),
      notes: String(r.body ?? ""),
      published: String(r.published_at ?? ""),
      prerelease: Boolean(r.prerelease),
      assets: Array.isArray(r.assets) ? r.assets.map((a: { name: string; size: number }) => ({ name: a.name, size: a.size })) : [],
    };
  } else if (response.status !== 404) {
    throw new Error(describeFailure(response, t));
  }

  let commits: Commit[] = [];
  try {
    const c = await getJson(`${API}${repository}/commits?per_page=6`);
    if (c.ok) {
      const list = await c.json();
      commits = (Array.isArray(list) ? list : []).map((item: { sha: string; commit: { message: string; author?: { date?: string } } }) => ({
        sha: item.sha.slice(0, 7),
        message: item.commit.message.split("\n")[0],
        date: item.commit.author?.date ?? "",
      }));
    }
  } catch {
    // Os commits são um extra: sem eles a verificação continua valendo.
  }

  const result: UpdateCheck = {
    checkedAt: new Date().toISOString(),
    release,
    commits,
    newer: release ? isNewer(release.tag, currentVersion) : false,
  };
  localStorage.setItem(STORAGE, JSON.stringify(result));
  return result;
}

export function lastCheck(): UpdateCheck | null {
  try {
    const text = localStorage.getItem(STORAGE);
    return text ? (JSON.parse(text) as UpdateCheck) : null;
  } catch {
    return null;
  }
}

export function autoCheckDue(): boolean {
  const last = lastCheck();
  return !last || Date.now() - Date.parse(last.checkedAt) > AUTO_INTERVAL_MS;
}
