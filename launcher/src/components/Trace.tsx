import type { Sample } from "../api";
import { useStore } from "../app/store";
import { number } from "../i18n";

/**
 * O traço de uma sessão: fps (linha) e fila de pipelines (área) ao longo do tempo,
 * com as janelas "no mundo" marcadas. Cada ponto é uma linha `host:` do log (~5 s).
 */
export function Trace({ samples, height = 180, compact = false }: { samples: Sample[]; height?: number; compact?: boolean }) {
  const { t, lang } = useStore();
  if (samples.length < 2) {
    return <div className="trace trace--empty" style={{ height }}>{t("Sem leituras de desempenho nesta sessão.", "No performance readings in this session.")}</div>;
  }
  const W = 1000;
  const H = 300;
  const end = samples[samples.length - 1].t || 1;
  const fpsTop = Math.max(60, Math.ceil(Math.max(...samples.map((s) => s.fps)) / 10) * 10);
  const queueTop = Math.max(1, ...samples.map((s) => s.queue));
  const x = (t: number) => (t / end) * W;
  const yFps = (f: number) => H - (f / fpsTop) * (H - 12);
  const yQueue = (q: number) => H - (q / queueTop) * (H * 0.62);

  const fpsPath = samples.map((s, i) => `${i ? "L" : "M"}${x(s.t).toFixed(1)},${yFps(s.fps).toFixed(1)}`).join("");
  const queuePath =
    `M0,${H}` + samples.map((s) => `L${x(s.t).toFixed(1)},${yQueue(s.queue).toFixed(1)}`).join("") + `L${W},${H}Z`;

  // Trechos contínuos "no mundo".
  const bands: { from: number; to: number }[] = [];
  samples.forEach((s, i) => {
    if (!s.world) return;
    const prev = bands[bands.length - 1];
    const t0 = i > 0 ? (samples[i - 1].t + s.t) / 2 : s.t;
    const t1 = i + 1 < samples.length ? (s.t + samples[i + 1].t) / 2 : s.t;
    if (prev && samples[i - 1]?.world) prev.to = t1;
    else bands.push({ from: t0, to: t1 });
  });
  const thirty = yFps(30);

  return (
    <figure className={`trace${compact ? " trace--compact" : ""}`}>
      <div className="trace__plot" style={{ height }}>
        <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none" role="img" aria-label={t("Fps e fila de pipelines ao longo da sessão", "Fps and pipeline queue over the session")}>
          {bands.map((b) => (
            <rect key={b.from} className="trace__world" x={x(b.from)} y={0} width={Math.max(2, x(b.to) - x(b.from))} height={H} />
          ))}
          <line className="trace__guide" x1={0} x2={W} y1={thirty} y2={thirty} vectorEffect="non-scaling-stroke" />
          <path className="trace__queue" d={queuePath} />
          <path className="trace__fps" d={fpsPath} vectorEffect="non-scaling-stroke" />
        </svg>
        <span className="trace__tick trace__tick--thirty" style={{ top: `${(thirty / H) * 100}%` }}>30 fps</span>
      </div>
      <figcaption className="trace__legend">
        <span><i className="swatch swatch--fps" />{t(`fps do motor (máx. da escala ${fpsTop})`, `engine fps (scale max ${fpsTop})`)}</span>
        <span><i className="swatch swatch--queue" />{t(`fila de pipelines (pico ${number(lang, queueTop)})`, `pipeline queue (peak ${number(lang, queueTop)})`)}</span>
        {bands.length > 0 && <span><i className="swatch swatch--world" />{t("no mundo", "in the world")}</span>}
        <span className="trace__span">{formatClock(end)}</span>
      </figcaption>
    </figure>
  );
}

function formatClock(seconds: number): string {
  const s = Math.round(seconds);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return h > 0 ? `${h}h${String(m).padStart(2, "0")}` : `${m}:${String(s % 60).padStart(2, "0")}`;
}
