import { useEffect, useState } from "react";
import { api, duration, errorText, type Hardware, type Report, type SessionEntry } from "../../api";
import { PageHeader } from "../../app/PageHeader";
import { useStore } from "../../app/store";
import { Trace } from "../../components/Trace";
import { gigabytes, number } from "../../i18n";

function HardwarePanel({ hw }: { hw: Hardware }) {
  const { t, lang } = useStore();
  const amd = hw.gpuVendor === "AMD";
  const lowRam = hw.ramTotalMb > 0 && hw.ramTotalMb < 16 * 1024 - 512;
  const gb = (mb: number | null, digits = 1) => gigabytes(lang, mb, digits);
  return (
    <section className="hw" aria-labelledby="hw-title">
      <h2 id="hw-title" className="section-title">{t("Este PC", "This PC")}</h2>
      <dl className="spec">
        <div><dt>{t("Placa de vídeo", "Graphics card")}</dt><dd>{hw.gpu ?? t("não detectada", "not detected")}{hw.gpuId && <small>{hw.gpuId}</small>}</dd></div>
        <div>
          <dt>{t("Memória de vídeo", "Video memory")}</dt>
          <dd>{gb(hw.vramMb)}<small>{t(`mais ${gb(hw.sharedMb)} compartilhados`, `plus ${gb(hw.sharedMb)} shared`)}</small></dd>
        </div>
        <div><dt>AMD Software</dt><dd>{hw.adrenalin ?? "—"}</dd></div>
        <div><dt>Driver</dt><dd>{hw.driver ?? "—"}</dd></div>
        <div><dt>{t("Processador", "Processor")}</dt><dd>{hw.cpu ?? "—"}<small>{hw.logicalCores} threads</small></dd></div>
        <div>
          <dt>RAM</dt>
          <dd>{t(`${gb(hw.ramFreeMb)} livres`, `${gb(hw.ramFreeMb)} free`)}<small>{t(`de ${gb(hw.ramTotalMb, 0)}`, `of ${gb(hw.ramTotalMb, 0)}`)}</small></dd>
        </div>
        <div>
          <dt>{t("Memória confirmada", "Committed memory")}</dt>
          <dd>
            {t(`${gb(hw.commitFreeMb)} livres`, `${gb(hw.commitFreeMb)} free`)}
            <small>{t(`limite de ${gb(hw.commitLimitMb, 0)}, com o arquivo de paginação`, `limit of ${gb(hw.commitLimitMb, 0)}, with the paging file`)}</small>
          </dd>
        </div>
        <div><dt>{t("Sistema", "System")}</dt><dd>{hw.os}</dd></div>
      </dl>
      {!amd && hw.gpu && (
        <p className="finding finding--warn">
          {t(
            "Esta placa não é AMD. O KOWALSKI é ajustado para Radeon; em outras placas os resultados não foram testados.",
            "This card is not AMD. KOWALSKI is tuned for Radeon; results on other cards have not been tested.",
          )}
        </p>
      )}
      {lowRam && (
        <p className="finding finding--warn">
          {t(
            "Com menos de 16 GB de RAM, o jogo depende mais do arquivo de paginação e pode travar ao carregar áreas novas.",
            "With less than 16 GB of RAM, the game leans more on the paging file and may stutter when loading new areas.",
          )}
        </p>
      )}
      {hw.disks.length > 0 && (
        <ul className="disks">
          {hw.disks.map((d) => {
            const used = d.totalMb > 0 ? 1 - d.freeMb / d.totalMb : 0;
            return (
              <li key={d.path}>
                <span className="disks__path">{d.path}</span>
                <span className="disks__bar" aria-hidden="true">
                  <span style={{ width: `${used * 100}%` }} className={d.freeMb < 20 * 1024 ? "is-low" : undefined} />
                </span>
                <span className="disks__free">{t(`${gb(d.freeMb, 0)} livres`, `${gb(d.freeMb, 0)} free`)}</span>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}

function ReportView({ report }: { report: Report }) {
  const { t, lang } = useStore();
  const fps = (v: number | null) => (v != null ? number(lang, v, 1) : "—");
  const console = report.console ?? t("console ?", "console ?");
  return (
    <div className="report">
      <div className="report__head">
        <h3>{report.preparation ? t("Preparação de shaders", "Shader preparation") : t("Sessão de jogo", "Game session")}</h3>
        <span className="session__meta">
          {report.build ?? t("build desconhecido", "unknown build")}, {console}, {duration(report.durationS)}
        </span>
      </div>
      <Trace samples={report.samples} height={220} />
      <dl className="readouts readouts--wide">
        <div><dt>{t("Mediana no mundo", "Median in world")}</dt><dd>{fps(report.fpsMedian)}<small>fps</small></dd></div>
        <div><dt>{t("Pior janela de 5 s", "Worst 5 s window")}</dt><dd>{fps(report.fpsWorst)}<small>fps</small></dd></div>
        <div><dt>{t("Carregamento", "Loading")}</dt><dd>{report.loadS != null ? duration(report.loadS) : "—"}</dd></div>
        <div>
          <dt>{t("Fila de pipelines", "Pipeline queue")}</dt>
          <dd>
            {number(lang, report.queueMax)}
            <small>{t(`no pico, ${number(lang, report.queueEnd)} no fim`, `at peak, ${number(lang, report.queueEnd)} at the end`)}</small>
          </dd>
        </div>
        <div>
          <dt>{t("Desenhos descartados", "Dropped draws")}</dt>
          <dd>{number(lang, Math.round(report.droppedMax))}<small>{t("por quadro, no pior momento", "a frame, at the worst moment")}</small></dd>
        </div>
        <div><dt>{t("Pipelines feitos", "Pipelines made")}</dt><dd>{report.pipelinesMade != null ? number(lang, report.pipelinesMade) : "—"}</dd></div>
        <div>
          <dt>{t("Avisos e erros", "Warnings and errors")}</dt>
          <dd>{report.warnings}<small>{t(`avisos, ${report.errors} erros`, `warnings, ${report.errors} errors`)}</small></dd>
        </div>
        <div><dt>{t("Travadas de 20 s", "20 s stalls")}</dt><dd>{report.stalls}</dd></div>
      </dl>
      <ul className="findings">
        {report.findings.map((f, i) => (
          <li key={i} className={`finding finding--${f.tone}`}>{f.text}</li>
        ))}
      </ul>
    </div>
  );
}

export function DiagnosticsPage() {
  const { notify, sessionsVersion, t, lang } = useStore();
  const [hw, setHw] = useState<Hardware | null>(null);
  const [list, setList] = useState<SessionEntry[] | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [report, setReport] = useState<Report | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    api.hardware().then(setHw).catch((e) => notify("fault", errorText(e)));
  }, [notify]);
  useEffect(() => {
    api
      .sessions()
      .then((s) => {
        setList(s);
        setSelected((current) => current ?? s[0]?.path ?? null);
      })
      .catch((e) => notify("fault", errorText(e)));
  }, [notify, sessionsVersion]);
  useEffect(() => {
    if (!selected) return;
    let alive = true;
    setLoading(true);
    api
      .analyzeSession(selected)
      .then((r) => {
        if (alive) setReport(r);
      })
      .catch((e) => {
        if (alive) notify("fault", errorText(e));
      })
      .finally(() => {
        if (alive) setLoading(false);
      });
    return () => {
      alive = false;
    };
    // As conclusões vêm do backend já no idioma escolhido: trocar o idioma lê de novo.
  }, [selected, notify, lang]);

  const open = (which: "logs" | "data") => api.openFolder(which).catch((e) => notify("fault", errorText(e)));

  return (
    <div className="diagnostics">
      <PageHeader
        title={t("Diagnóstico", "Diagnostics")}
        description={t("Lido dos logs que o motor grava em cada sessão. Nada sai deste PC.", "Read from the logs the engine writes each session. Nothing leaves this PC.")}
        aside={
          <>
            <button type="button" className="button button--quiet" onClick={() => void open("logs")}>{t("Abrir a pasta de logs", "Open the logs folder")}</button>
            <button type="button" className="button button--quiet" onClick={() => void open("data")}>{t("Abrir a pasta de dados", "Open the data folder")}</button>
          </>
        }
      />
      <div className="diagnostics__grid">
        <section className="sessions" aria-labelledby="sessions-title">
          <h2 id="sessions-title" className="section-title">{t("Sessões", "Sessions")}</h2>
          {list === null && <p className="muted">{t("Lendo os logs", "Reading the logs")}</p>}
          {list?.length === 0 && (
            <p className="muted">{t("Nenhum log ainda. Jogue uma vez para ter o primeiro.", "No logs yet. Play once to get the first one.")}</p>
          )}
          <ul className="sessions__list">
            {list?.map((s) => (
              <li key={s.path}>
                <button
                  type="button"
                  className={s.path === selected ? "is-current" : undefined}
                  aria-current={s.path === selected ? "true" : undefined}
                  onClick={() => setSelected(s.path)}
                >
                  <span className="sessions__when">{s.when}</span>
                  <span className="sessions__size">{number(lang, s.sizeKb)} KB</span>
                </button>
              </li>
            ))}
          </ul>
        </section>
        <section className={`report-wrap${loading ? " is-loading" : ""}`} aria-label={t("Relatório da sessão", "Session report")} aria-busy={loading}>
          {report ? <ReportView report={report} /> : !loading && list && list.length > 0 && <p className="muted">{t("Escolha uma sessão.", "Pick a session.")}</p>}
        </section>
      </div>
      {hw && <HardwarePanel hw={hw} />}
    </div>
  );
}
