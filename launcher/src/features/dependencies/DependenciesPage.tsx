import { useCallback, useEffect, useRef, useState } from "react";
import { api, errorText, type Dep } from "../../api";
import { PageHeader } from "../../app/PageHeader";
import { useStore } from "../../app/store";
import { Icon } from "../../components/Icon";

const ACTIVE = ["downloading", "verifying", "extracting"];

const mb = (bytes: number) => Math.round(bytes / 1_000_000).toLocaleString();

function host(url: string): string {
  try {
    const u = new URL(url);
    return u.host + u.pathname.split("/").slice(0, 3).join("/");
  } catch {
    return url;
  }
}

export function DependenciesPage() {
  const { t, notify, refreshPackage } = useStore();
  const [deps, setDeps] = useState<Dep[] | null>(null);
  const [vendor, setVendor] = useState<string | null>(null);
  const [asking, setAsking] = useState<string | null>(null);
  // A última fase vista de cada tarefa: só o que muda depois de aberta a tela vira aviso.
  const seen = useRef<Record<string, string>>({});

  const load = useCallback(async () => {
    try {
      const next = await api.depsList();
      setDeps(next);
      for (const d of next) {
        const phase = d.job?.phase ?? "none";
        const before = seen.current[d.id];
        seen.current[d.id] = phase;
        if (before === undefined || before === phase || !d.job) continue;
        if (d.job.phase === "done") {
          notify(
            "ok",
            d.job.outcome === "verified"
              ? t(`${d.title}: arquivos conferidos, tudo certo.`, `${d.title}: files checked, all good.`)
              : t(`${d.title} instalado.`, `${d.title} installed.`),
          );
          void refreshPackage();
        } else if (d.job.phase === "failed") {
          notify("fault", `${d.title}: ${d.job.error ?? t("falhou.", "failed.")}`);
        }
      }
    } catch (e) {
      notify("fault", errorText(e));
    }
  }, [notify, refreshPackage, t]);

  useEffect(() => {
    void load();
    api.hardware().then((h) => setVendor(h.gpuVendor)).catch(() => undefined);
  }, [load]);

  const busy = deps?.some((d) => d.job && ACTIVE.includes(d.job.phase)) ?? false;
  useEffect(() => {
    if (!busy) return;
    const id = window.setInterval(() => void load(), 600);
    return () => window.clearInterval(id);
  }, [busy, load]);

  const run = async (action: () => Promise<void>) => {
    try {
      await action();
      await load();
    } catch (e) {
      notify("fault", errorText(e));
    }
  };

  const about = (id: string) =>
    ({
      fsr: t(
        "Upscaling e geração de quadros da AMD: FSR 4 nas Radeon que o aceitam, FSR 3.1 nas outras.",
        "AMD upscaling and frame generation: FSR 4 on the Radeon cards that support it, FSR 3.1 on the others.",
      ),
      xess: t("Upscaling e geração de quadros da Intel.", "Intel upscaling and frame generation."),
      dlss: t(
        "Upscaling, Ray Reconstruction e geração de quadros da NVIDIA, pelo Streamline. Só funciona em placas GeForce RTX.",
        "NVIDIA upscaling, Ray Reconstruction and frame generation, through Streamline. It only works on GeForce RTX cards.",
      ),
    })[id] ?? "";

  const chip = (state: Dep["state"]) =>
    ({
      bundled: t("No pacote", "In the package"),
      installed: t("Instalado", "Installed"),
      partial: t("Incompleto", "Incomplete"),
      missing: t("Não instalado", "Not installed"),
    })[state];

  return (
    <div className="deps">
      <PageHeader
        title={t("Dependências", "Dependencies")}
        description={t(
          "Os upscalers e geradores de quadros que o motor usa. O launcher baixa só dos repositórios oficiais da AMD, da Intel e da NVIDIA, e confere cada arquivo antes de usar.",
          "The upscalers and frame generators the engine uses. The launcher downloads only from AMD's, Intel's and NVIDIA's official repositories, and checks every file before using it.",
        )}
      />
      {!deps && <p className="muted">{t("Lendo as pastas…", "Reading the folders…")}</p>}
      <ul className="deps__list">
        {deps?.map((d) => {
          const job = d.job;
          const running = job !== null && ACTIVE.includes(job.phase);
          const needsInstall = d.state === "missing" || d.state === "partial";
          const wrongCard = d.nvidiaOnly && vendor !== null && !/nvidia/i.test(vendor);
          const percent = job && job.total > 0 ? Math.min(100, Math.floor((job.done / job.total) * 100)) : 0;
          return (
            <li key={d.id} className={`dep dep--${d.state}`}>
              <div className="dep__head">
                <div>
                  <h2 className="dep__name">{d.title}</h2>
                  <span className="dep__version">
                    {d.vendor} · {d.version}
                  </span>
                </div>
                <span className={`dep__chip dep__chip--${d.state}`}>{chip(d.state)}</span>
              </div>
              <p className="dep__about">{about(d.id)}</p>

              {wrongCard && needsInstall && (
                <p className="dep__warn">
                  {t(
                    `A sua placa não é NVIDIA (${vendor}): o DLSS não roda nela. Instale só se for jogar com uma GeForce RTX.`,
                    `Your card is not NVIDIA (${vendor}): DLSS does not run on it. Install it only if you will play on a GeForce RTX.`,
                  )}
                </p>
              )}
              {d.state === "partial" && (
                <p className="dep__warn">
                  {t(
                    `Faltam arquivos: ${d.filesPresent} de ${d.filesTotal} no lugar. Instale de novo para completar.`,
                    `Files are missing: ${d.filesPresent} of ${d.filesTotal} in place. Install again to complete it.`,
                  )}
                </p>
              )}

              {running && job && (
                <div className="dep__progress" role="status">
                  <div className="prep__bar">
                    <span style={{ width: `${job.phase === "downloading" ? percent : 100}%` }} className={job.phase === "downloading" ? undefined : "is-unknown"} />
                  </div>
                  <span className="prep__text">
                    {job.phase === "downloading" &&
                      t(`Baixando ${mb(job.done)} de ${mb(job.total)} MB (${percent}%)`, `Downloading ${mb(job.done)} of ${mb(job.total)} MB (${percent}%)`)}
                    {job.phase === "verifying" && t("Conferindo os arquivos…", "Checking the files…")}
                    {job.phase === "extracting" && t("Extraindo…", "Extracting…")}
                  </span>
                </div>
              )}
              {!running && job?.phase === "failed" && (
                <p className="dep__warn">{job.error ?? t("Não deu certo.", "That did not work.")}</p>
              )}

              <div className="dep__foot">
                <div className="dep__facts">
                  {d.path ? <span title={d.path}>{d.path}</span> : <span>{t("Fonte: ", "Source: ")}{host(d.sourceUrl)}</span>}
                </div>
                <div className="pair">
                  <button type="button" className="link-button" onClick={() => void run(() => api.depsOpenLicence(d.id))}>
                    {t("Licença", "Licence")}
                  </button>
                  {running && (
                    <button type="button" className="button button--quiet" onClick={() => void run(() => api.depsCancel(d.id))}>
                      {t("Cancelar", "Cancel")}
                    </button>
                  )}
                  {!running && needsInstall && asking !== d.id && (
                    <button
                      type="button"
                      className="button button--primary"
                      onClick={() => {
                        if (wrongCard) setAsking(d.id);
                        else void run(() => api.depsInstall(d.id));
                      }}
                    >
                      <Icon name="download" size={16} style={{ marginRight: 8, verticalAlign: "-3px" }} />
                      {t(`Instalar · ${d.downloadMb} MB`, `Install · ${d.downloadMb} MB`)}
                    </button>
                  )}
                  {!running && needsInstall && asking === d.id && (
                    <>
                      <button type="button" className="button button--quiet" onClick={() => setAsking(null)}>
                        {t("Agora não", "Not now")}
                      </button>
                      <button
                        type="button"
                        className="button button--primary"
                        onClick={() => {
                          setAsking(null);
                          void run(() => api.depsInstall(d.id));
                        }}
                      >
                        {t(`Baixar mesmo assim (${d.downloadMb} MB)`, `Download anyway (${d.downloadMb} MB)`)}
                      </button>
                    </>
                  )}
                  {!running && !needsInstall && (
                    <button type="button" className="button button--quiet" onClick={() => void run(() => api.depsVerify(d.id))}>
                      <Icon name="shield" size={16} style={{ marginRight: 8, verticalAlign: "-3px" }} />
                      {t("Conferir arquivos", "Check files")}
                    </button>
                  )}
                </div>
              </div>
            </li>
          );
        })}
      </ul>
      <p className="settings__note">
        {t(
          "Os arquivos instalados ficam em %LOCALAPPDATA%\\kowalski\\runtimes. O pacote nunca é alterado: se ele já traz a dependência completa, é a do pacote que vale. Cada download é conferido pelo SHA-256 fixado no launcher; um arquivo que não bate é descartado.",
          "Installed files go to %LOCALAPPDATA%\\kowalski\\runtimes. The package is never changed: if it already has the dependency in full, the package's copy is used. Every download is checked against the SHA-256 pinned in the launcher; a file that does not match is discarded.",
        )}
      </p>
    </div>
  );
}
