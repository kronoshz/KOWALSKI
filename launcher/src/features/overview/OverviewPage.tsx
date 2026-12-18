import { useCallback, useEffect, useState } from "react";
import { api, duration, errorText, type Check, type GameSettings, type Hardware, type PresetsInfo, type Report, type TierId, type VramReport } from "../../api";
import { useStore } from "../../app/store";
import { Row, Segmented, Select } from "../../components/Controls";
import { Trace } from "../../components/Trace";
import { choiceFor } from "../../gameText";
import { number, type T } from "../../i18n";
import { consoleName } from "../../labels";
import type { PageId } from "../../types";

const DEFAULT = "default";

/** A sequência que o launcher confere antes de abrir o jogo. */
function Readiness({ checks }: { checks: Check[] }) {
  const { config, saveConfig, t } = useStore();
  const pick = async (id: string) => {
    if (!config) return;
    const isGame = id === "game" || id === "rpf";
    const chosen = await api.pickFolder(
      isGame
        ? t("Pasta do jogo (a que tem o game_scarlett_master.exe)", "Game folder (the one with game_scarlett_master.exe)")
        : t("Pasta do pacote KOWALSKI (a que tem o victory-amd.exe)", "KOWALSKI package folder (the one with victory-amd.exe)"),
      isGame ? config.gameDir : config.engineDir,
    );
    if (chosen) await saveConfig(isGame ? { ...config, gameDir: chosen } : { ...config, engineDir: chosen });
  };
  return (
    <ol className="readiness">
      {checks.map((c) => (
        <li key={c.id} className={c.ok ? "is-ok" : c.required ? "is-missing" : "is-optional"}>
          <span className="readiness__mark" aria-hidden="true" />
          <div className="readiness__text">
            <span className="readiness__label">
              {c.label}
              <span className="visually-hidden">
                {c.ok ? t(": pronto", ": ready") : c.required ? t(": falta", ": missing") : t(": opcional, não encontrado", ": optional, not found")}
              </span>
            </span>
            <span className="readiness__detail" title={c.detail}>{c.detail}</span>
          </div>
          {(c.id === "engine" || c.id === "game" || (c.id === "rpf" && !c.ok)) && (
            <button type="button" className="link-button" onClick={() => void pick(c.id)}>
              {c.ok ? t("Trocar", "Change") : t("Escolher pasta", "Choose folder")}
            </button>
          )}
        </li>
      ))}
    </ol>
  );
}

/** O título da tela: o estado do motor numa frase. */
function Headline() {
  const { pkg, status, t } = useStore();
  const running = status?.running ?? false;
  const playing = running && status?.kind === "play";
  const preparing = running && status?.kind === "prepare";
  const missing = pkg?.checks.filter((c) => c.required && !c.ok).length ?? 0;
  const elapsed = duration(status?.seconds ?? 0);
  const title = playing
    ? t("Em jogo", "Playing")
    : preparing
      ? t("Preparando shaders", "Preparing shaders")
      : status?.elsewhere
        ? t("Motor aberto fora daqui", "Engine open elsewhere")
        : pkg?.ready
          ? t("Pronto para jogar", "Ready to play")
          : t("Falta configurar", "Setup needed");
  let lede = "";
  if (playing) lede = t(`Sessão aberta há ${elapsed}. F10 abre o menu do motor, F9 o painel de desempenho.`, `Session open for ${elapsed}. F10 opens the engine menu, F9 the performance panel.`);
  else if (preparing) lede = t("O motor traduz os shaders e compila os pipelines sem abrir o jogo. Pode deixar rodando.", "The engine translates the shaders and compiles the pipelines without opening the game. You can leave it running.");
  else if (status?.elsewhere) lede = t("Há um victory-amd.exe aberto pelo JOGAR-KOWALSKI.cmd ou por outro lançador. Feche-o antes de jogar por aqui.", "A victory-amd.exe is open from JOGAR-KOWALSKI.cmd or another launcher. Close it before playing from here.");
  else if (pkg && !pkg.ready) lede = missing === 1 ? t("Falta 1 item na lista abaixo.", "1 item in the list below is missing.") : t(`Faltam ${missing} itens na lista abaixo.`, `${missing} items in the list below are missing.`);
  return (
    <header className="play__head">
      <h1 className={`play__title${playing ? " is-live" : ""}`}>{title}</h1>
      {lede && <p className="play__lede">{lede}</p>}
    </header>
  );
}

/** Os ajustes de todo dia, gravados na hora: perfil, resolução, upscaler, geração de quadros e fps. */
function QuickSettings({ game, setGame, locked, vramMb }: { game: GameSettings | null; setGame: (g: GameSettings) => void; locked: boolean; vramMb: number | null }) {
  const { info, config, saveConfig, notify, t, lang } = useStore();
  if (!config || !info) return null;

  const value = (key: string) => game?.values[key] ?? DEFAULT;
  const choices = (key: string) => game?.definitions.find((d) => d.key === key)?.choices ?? [];
  const setValue = async (key: string, v: string) => {
    if (!game) return;
    try {
      const values = await api.saveGameSettings({ [key]: v });
      setGame({ ...game, values });
    } catch (e) {
      notify("fault", errorText(e));
    }
  };
  const standard = { value: DEFAULT, text: t("Padrão", "Default") };
  // DLSS não roda nas Radeon: some da lista, a não ser que já esteja escolhido.
  const noDlss = (key: string) => choices(key).filter((c) => c !== "dlss" || value(key) === "dlss");
  const xOnSmallCard = config.console === "series-x" && vramMb != null && vramMb < 10 * 1024;
  const nativeOnS = config.console === "series-s" && value("upscaler_mode") === "native";
  const disabled = locked || !game;

  return (
    <section className="quick" aria-labelledby="quick-title">
      <h2 id="quick-title" className="section-title">{t("Configurações rápidas", "Quick settings")}</h2>
      <Row
        label={t("Perfil do console", "Console profile")}
        about={t("O console que o jogo enxerga: muda a resolução interna e o que o jogo carrega.", "The console the game sees: it changes the internal resolution and what the game loads.")}
        warn={xOnSmallCard ? t("O Series X pede mais VRAM do que esta placa tem. Espere travadas e texturas recarregando.", "Series X asks for more VRAM than this card has. Expect stutter and textures reloading.") : undefined}
      >
        <Segmented label={t("Perfil do console", "Console profile")} value={config.console} disabled={locked} onChange={(v) => void saveConfig({ ...config, console: v })} options={info.consoles.map((c) => ({ value: c, text: consoleName[c] ?? c }))} />
      </Row>
      <Row label={t("Resolução", "Resolution")} about={t("O tamanho da imagem final. A interna é a do perfil.", "The size of the final picture. The internal one is the profile's.")}>
        <Select
          label={t("Resolução", "Resolution")}
          value={value("resolution")}
          disabled={disabled}
          onChange={(v) => void setValue("resolution", v)}
          options={[{ value: DEFAULT, text: t("A do monitor", "The monitor's") }, ...choices("resolution").map((r) => ({ value: r, text: r.replace("x", " × ") }))]}
        />
      </Row>
      <Row
        label={t("Upscaling", "Upscaling")}
        about={t("Do jogo é o upscaler dele mesmo. FSR e XeSS rodam em qualquer Radeon.", "Game is its own upscaler. FSR and XeSS run on any Radeon.")}
        warn={nativeOnS ? t("No Series S, o modo Nativo fecha o jogo. Use Qualidade ou Desempenho.", "On Series S, Native mode crashes the game. Use Quality or Performance.") : undefined}
      >
        <div className="pair">
          <Segmented
            label={t("Upscaler", "Upscaler")}
            value={value("upscaler")}
            disabled={disabled}
            onChange={(v) => void setValue("upscaler", v)}
            options={[standard, ...noDlss("upscaler").map((c) => ({ value: c, text: c === "off" ? t("Do jogo", "Game") : choiceFor(c, lang) }))]}
          />
          <Select
            label={t("Qualidade do upscaler", "Upscaler quality")}
            value={value("upscaler_mode")}
            disabled={disabled}
            onChange={(v) => void setValue("upscaler_mode", v)}
            options={[standard, ...choices("upscaler_mode").map((c) => ({ value: c, text: choiceFor(c, lang) }))]}
          />
        </div>
      </Row>
      <Row label={t("Geração de quadros", "Frame generation")} about={t("Quadros extras entre os do jogo. Não conta como fps bruto.", "Extra frames between the game's. It does not count as raw fps.")}>
        <div className="pair">
          <Segmented
            label={t("Geração de quadros", "Frame generation")}
            value={value("frame_generation")}
            disabled={disabled}
            onChange={(v) => void setValue("frame_generation", v)}
            options={[standard, ...choices("frame_generation").map((c) => ({ value: c, text: c === "off" ? t("Desligada", "Off") : c.replace("x", "×") }))]}
          />
          <Select
            label={t("Gerador de quadros", "Frame generator")}
            value={value("frame_generator")}
            disabled={disabled}
            onChange={(v) => void setValue("frame_generator", v)}
            options={[standard, ...noDlss("frame_generator").map((c) => ({ value: c, text: choiceFor(c, lang) }))]}
          />
        </div>
      </Row>
      <Row
        label={t("Filtro anisotrópico", "Anisotropic filtering")}
        about={t(
          "Deixa o chão e as paredes nítidos quando vistos de lado ou de longe. Custa pouco, mas o custo neste PC ainda não foi medido.",
          "Keeps the ground and walls sharp when seen at an angle or from afar. It costs little, but the cost on this PC has not been measured yet.",
        )}
      >
        <Segmented
          label={t("Filtro anisotrópico", "Anisotropic filtering")}
          value={value("anisotropy")}
          disabled={disabled}
          onChange={(v) => void setValue("anisotropy", v)}
          options={[standard, ...choices("anisotropy").map((c) => ({ value: c, text: c.replace("x", "×") }))]}
        />
      </Row>
      <Row label={t("Limite de fps", "Frame-rate cap")}>
        <Segmented
          label={t("Limite de fps", "Frame-rate cap")}
          value={value("frame_rate")}
          disabled={disabled}
          onChange={(v) => void setValue("frame_rate", v)}
          options={[standard, ...choices("frame_rate").map((c) => ({ value: c, text: c }))]}
        />
      </Row>
    </section>
  );
}

function LastSession({ onNavigate }: { onNavigate: (p: PageId) => void }) {
  const { sessionsVersion, t, lang } = useStore();
  const [report, setReport] = useState<Report | null | undefined>(undefined);
  useEffect(() => {
    let alive = true;
    api
      .analyzeSession()
      .then((r) => alive && setReport(r))
      .catch(() => alive && setReport(null));
    return () => {
      alive = false;
    };
    // O idioma entra aqui porque as conclusões vêm prontas do backend, já traduzidas.
  }, [sessionsVersion, lang]);

  if (report === undefined)
    return (
      <section className="session">
        <p className="muted">{t("Lendo a última sessão", "Reading the last session")}</p>
      </section>
    );
  if (report === null)
    return (
      <section className="session">
        <h2 className="section-title">{t("Última sessão", "Last session")}</h2>
        <p className="muted">
          {t("Nenhuma sessão registrada ainda. Depois de jogar, o desempenho e os problemas encontrados aparecem aqui.", "No session recorded yet. After you play, the performance and any problems found show up here.")}
        </p>
      </section>
    );
  const top = report.findings.find((f) => f.tone !== "ok") ?? report.findings[0];
  const fps = (v: number | null) => (v != null ? number(lang, v, 1) : "—");
  return (
    <section className="session" aria-labelledby="session-title">
      <div className="session__head">
        <h2 id="session-title" className="section-title">{t("Última sessão", "Last session")}</h2>
        <span className="session__meta">
          {report.build ?? t("build desconhecido", "unknown build")}, {duration(report.durationS)}
        </span>
      </div>
      <Trace samples={report.samples} height={150} />
      <dl className="readouts">
        <div><dt>{t("Mediana no mundo", "Median in world")}</dt><dd>{fps(report.fpsMedian)}<small>{t("fps bruto", "raw fps")}</small></dd></div>
        <div><dt>{t("Pior janela", "Worst window")}</dt><dd>{fps(report.fpsWorst)}<small>fps</small></dd></div>
        <div><dt>{t("Fila no fim", "Queue at the end")}</dt><dd>{number(lang, report.queueEnd)}<small>pipelines</small></dd></div>
        <div><dt>{t("Carregamento", "Loading")}</dt><dd>{report.loadS != null ? duration(report.loadS) : "—"}</dd></div>
      </dl>
      {top && <p className={`finding finding--${top.tone}`}>{top.text}</p>}
      <button type="button" className="link-button" onClick={() => onNavigate("diagnostics")}>
        {t("Ver o diagnóstico completo", "See the full diagnostics")}
      </button>
    </section>
  );
}

export function tierName(t: T, id: string): string {
  return ({ ultra: "Ultra", alto: t("Alto", "High"), medio: t("Médio", "Medium"), baixo: t("Baixo", "Low") } as Record<string, string>)[id] ?? id;
}

/** O que cada preset faz, numa linha. */
function tierLine(t: T, id: TierId): string {
  switch (id) {
    case "ultra":
      return t("Tudo no máximo que a VRAM aguenta.", "Everything as high as the VRAM allows.");
    case "alto":
      return t("Leves no alto, pesadas no médio.", "Light ones high, heavy ones medium.");
    case "medio":
      return t("Leves no alto; RT, GI, água e tesselação no baixo.", "Light ones high; RT, GI, water and tessellation low.");
    case "baixo":
      return t("Tudo no mais leve, para chegar aos 30 fps.", "Everything at its lightest, to reach 30 fps.");
  }
}

/** Ultra, Alto, Médio e Baixo, abaixo da última sessão. O launcher sugere; quem aplica é você. */
function Presets({ game, setGame, locked }: { game: GameSettings | null; setGame: (g: GameSettings) => void; locked: boolean }) {
  const { reloadConfig, notify, t } = useStore();
  const [presets, setPresets] = useState<PresetsInfo | null>(null);
  const [asking, setAsking] = useState<TierId | null>(null);
  const [busy, setBusy] = useState(false);
  const load = useCallback(() => {
    api.presetsInfo().then(setPresets).catch((e) => notify("fault", errorText(e)));
  }, [notify]);
  useEffect(load, [load]);
  if (!presets) return null;

  const values = game?.values ?? {};
  const matches = (id: string) => {
    const tier = presets.tiers.find((x) => x.id === id);
    return !!tier && Object.entries(tier.values).every(([k, v]) => values[k] === v);
  };
  const active = presets.tiers.find((x) => matches(x.id))?.id ?? null;
  const edited = !active && presets.current !== "";
  const apply = async (id: TierId) => {
    setAsking(null);
    setBusy(true);
    try {
      const saved = await api.applyPreset(id);
      if (game) setGame({ ...game, values: saved });
      await reloadConfig();
      load();
      notify("ok", t(`Preset ${tierName(t, id)} aplicado. Vale na próxima vez que o jogo abrir.`, `${tierName(t, id)} preset applied. It takes effect the next time the game opens.`));
    } catch (e) {
      notify("fault", errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const heavy = presets.options.filter((o) => o.cost === "heavy" || o.cost === "veryHeavy").length;

  return (
    <section className="presets" aria-labelledby="presets-title">
      <div className="presets__head">
        <h2 id="presets-title" className="section-title">{t("Preset gráfico", "Graphics preset")}</h2>
        <span className="presets__hint">
          {t("Sugerido para esta placa:", "Suggested for this card:")} <strong>{tierName(t, presets.recommended.tier)}</strong>. {presets.recommended.reason}
        </span>
      </div>
      {!presets.recommended.amd && (
        <p className="finding finding--warn">
          {t("Os presets foram pensados para Radeon (RDNA). Em outra placa, os custos podem ser bem diferentes.", "The presets were designed for Radeon (RDNA). On another card, the costs can be quite different.")}
        </p>
      )}
      <div className="tiers" role="radiogroup" aria-label={t("Preset gráfico", "Graphics preset")}>
        {presets.tiers.map((tier) => (
          <button
            key={tier.id}
            type="button"
            role="radio"
            aria-checked={active === tier.id}
            className={`tier${active === tier.id ? " is-on" : ""}`}
            disabled={locked || busy}
            onClick={() => setAsking(tier.id)}
          >
            <span className="tier__name">{tierName(t, tier.id)}</span>
            <span className="tier__line">{tierLine(t, tier.id)}</span>
            {presets.recommended.tier === tier.id && <span className="tier__tag">{t("sugerido", "suggested")}</span>}
          </button>
        ))}
      </div>
      {asking && (
        <div className="confirm">
          <span>
            {t(
              `Aplicar o ${tierName(t, asking)}? Muda ${presets.options.length} opções do settings.ini. Upscaler, geração de quadros, resolução e orçamento de texturas ficam como estão.`,
              `Apply ${tierName(t, asking)}? It changes ${presets.options.length} options in settings.ini. Upscaler, frame generation, resolution and texture budget stay as they are.`,
            )}
          </span>
          <button type="button" className="button button--primary" onClick={() => void apply(asking)}>{t(`Aplicar ${tierName(t, asking)}`, `Apply ${tierName(t, asking)}`)}</button>
          <button type="button" className="button button--quiet" onClick={() => setAsking(null)}>{t("Cancelar", "Cancel")}</button>
        </div>
      )}
      <p className="presets__note">
        {edited && t(`Você mudou opções depois do ${tierName(t, presets.current)}: agora é personalizado. `, `You changed options after ${tierName(t, presets.current)}: it is custom now. `)}
        {presets.rtMinimum && t("O ray tracing está no mínimo (Configurações) e os presets respeitam isso. ", "Ray tracing is at minimum (Settings) and the presets respect that. ")}
        {t(
          `Os custos de cada opção são estimativas, não medições, menos o trio RT, tesselação e água (11 → 18 fps na RX 7600). Fora do Ultra, as ${heavy} opções pesadas ficam mais baixas que as leves.`,
          `Each option's cost is an estimate, not a measurement, except RT, tessellation and water (11 → 18 fps on the RX 7600). Outside Ultra, the ${heavy} heavy options sit lower than the light ones.`,
        )}
      </p>
      <details className="advanced">
        <summary>{t(`Fora dos presets (${presets.excluded.length})`, `Left out of the presets (${presets.excluded.length})`)}</summary>
        <ul className="excluded">
          {presets.excluded.map((x) => (
            <li key={x.key}><code>{x.key}</code><span>{x.reason}</span></li>
          ))}
        </ul>
      </details>
    </section>
  );
}

/** Outros programas ocupando a memória de vídeo: o que sobra para o jogo é o total menos isso. */
function VramWarning({ playing }: { playing: boolean }) {
  const { t, lang } = useStore();
  const [report, setReport] = useState<VramReport | null>(null);
  const [checking, setChecking] = useState(false);
  const check = useCallback(() => {
    setChecking(true);
    api
      .vramUsers()
      .then(setReport)
      .catch(() => setReport(null))
      .finally(() => setChecking(false));
  }, []);
  useEffect(check, [check]);
  if (playing || !report?.available || !report.warn) return null;
  const closable = report.users.filter((u) => u.kind !== "system" && u.kind !== "game");
  const hint = (kind: VramReport["users"][number]["kind"]) =>
    ({
      wallpaper: t("papel de parede animado: saia pelo ícone perto do relógio", "animated wallpaper: quit from the icon near the clock"),
      capture: t("gravação ou sobreposição: desligue no programa (no Adrenalin, Gravação e Replay Instantâneo)", "recording or overlay: turn it off in the program (in Adrenalin, Recording and Instant Replay)"),
      browser: t("navegador", "browser"),
      app: t("programa aberto", "open program"),
      system: "",
      game: "",
    })[kind];
  return (
    <section className="vram-warn" aria-labelledby="vram-warn-title">
      <h2 id="vram-warn-title" className="section-title">{t("Memória de vídeo ocupada por outros programas", "Video memory taken by other programs")}</h2>
      <p className="finding finding--warn">
        {t(
          `${number(lang, report.closableMb)} MB da placa estão com programas que dá para fechar. O Windows dá ao jogo só o que sobra; quando o jogo passa disso, o excesso vai para a RAM e o fps despenca (nos testes da RX 7600: de 25–30 para 10–21 fps).`,
          `${number(lang, report.closableMb)} MB of the card are held by programs you can close. Windows gives the game only what is left; when the game goes past it, the rest moves to RAM and the frame rate drops (in the RX 7600 tests: from 25–30 to 10–21 fps).`,
        )}
      </p>
      <ul className="vram-warn__list">
        {closable.map((u) => (
          <li key={u.name}>
            <span className="vram-warn__name">{u.name}{u.count > 1 ? ` ×${u.count}` : ""}</span>
            <span className="vram-warn__mb">{number(lang, u.mb)} MB</span>
            <span className="vram-warn__hint">{hint(u.kind)}</span>
          </li>
        ))}
      </ul>
      <p className="muted">
        {t(
          `O Windows e o driver usam mais ${number(lang, report.systemMb)} MB, que não dá para liberar daqui.`,
          `Windows and the driver use another ${number(lang, report.systemMb)} MB, which cannot be freed from here.`,
        )}{" "}
        <button type="button" className="link-button" disabled={checking} onClick={check}>
          {checking ? t("Conferindo", "Checking") : t("Conferir de novo", "Check again")}
        </button>
      </p>
    </section>
  );
}

/** A barra de baixo: placa, jogo e pacote à esquerda, preparar e Jogar à direita. */
function Dock({ hw }: { hw: Hardware | null }) {
  const { config, pkg, status, progress, notify, refreshStatus, t, lang } = useStore();
  const [busy, setBusy] = useState(false);
  const [confirmStop, setConfirmStop] = useState(false);
  const running = status?.running ?? false;
  const playing = running && status?.kind === "play";
  const preparing = running && status?.kind === "prepare";
  const blocked = !pkg?.ready || status?.elsewhere;
  const percent = progress && progress.total > 0 ? Math.min(100, (progress.done / progress.total) * 100) : null;

  const run = async (action: () => Promise<string>, done: string) => {
    setBusy(true);
    try {
      await action();
      notify("ok", done);
      await refreshStatus();
    } catch (e) {
      notify("fault", errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const stop = async () => {
    setConfirmStop(false);
    try {
      await api.stop();
      await refreshStatus();
    } catch (e) {
      notify("fault", errorText(e));
    }
  };
  const game = pkg?.checks.find((c) => c.id === "game");
  const gameFolder = config?.gameDir ? config.gameDir.split(/[\\/]/).filter(Boolean).pop() : null;

  return (
    <footer className="dock">
      <dl className="dock__facts">
        <div>
          <dt>{t("Placa", "Card")}</dt>
          <dd className={hw && hw.gpu && hw.gpuVendor !== "AMD" ? "is-warn" : undefined}>{hw?.gpu ?? "—"}</dd>
        </div>
        <div>
          <dt>{t("Jogo", "Game")}</dt>
          <dd className={game && !game.ok ? "is-warn" : undefined} title={config?.gameDir}>{gameFolder ?? t("não escolhido", "not chosen")}</dd>
        </div>
        <div>
          <dt>{t("Pacote", "Package")}</dt>
          <dd className={pkg && !pkg.ready ? "is-warn" : undefined}>{pkg?.ready ? (pkg.buildId ?? t("pronto", "ready")) : t("incompleto", "incomplete")}</dd>
        </div>
      </dl>
      {preparing && (
        <div className="dock__prep">
          <div className="prep__bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent ?? undefined} aria-label={t("Progresso da preparação", "Preparation progress")}>
            <span style={{ width: `${percent ?? 4}%` }} className={percent == null ? "is-unknown" : undefined} />
          </div>
          <span className="prep__text">
            {progress
              ? `${progress.stage === "pipelines" ? "Pipelines" : "Shaders"}: ${number(lang, progress.done)} / ${number(lang, progress.total)}`
              : t("Lendo os arquivos do jogo", "Reading the game files")}
          </span>
        </div>
      )}
      <div className="dock__actions">
        {preparing && (
          <button type="button" className="button button--quiet" onClick={() => void stop()}>{t("Parar a preparação", "Stop preparing")}</button>
        )}
        {!running && (
          <button
            type="button"
            className="button button--quiet"
            disabled={busy || !!blocked}
            onClick={() => void run(api.prepare, t("Preparação iniciada.", "Preparation started."))}
          >
            {t("Preparar shaders", "Prepare shaders")}
          </button>
        )}
        {playing ? (
          confirmStop ? (
            <>
              <button type="button" className="button button--fault" onClick={() => void stop()}>{t("Fechar o jogo agora", "Close the game now")}</button>
              <button type="button" className="button button--quiet" onClick={() => setConfirmStop(false)}>{t("Continuar jogando", "Keep playing")}</button>
            </>
          ) : (
            <button type="button" className="play is-live" onClick={() => setConfirmStop(true)}>{t("Fechar o jogo", "Close the game")}</button>
          )
        ) : (
          <button
            type="button"
            className="play"
            disabled={busy || running || !!blocked}
            onClick={() => void run(api.play, t("Jogo iniciado. O log da sessão está sendo gravado.", "Game started. The session log is being written."))}
          >
            {t("Jogar", "Play")}
          </button>
        )}
      </div>
    </footer>
  );
}

export function PlayPage({ onNavigate }: { onNavigate: (page: PageId) => void }) {
  const { pkg, status, notify, t } = useStore();
  const [game, setGame] = useState<GameSettings | null>(null);
  const [hw, setHw] = useState<Hardware | null>(null);
  useEffect(() => {
    api.gameSettings().then(setGame).catch((e) => notify("fault", errorText(e)));
    api.hardware().then(setHw).catch(() => setHw(null));
  }, [notify]);
  // Com o jogo aberto o settings.ini é dele: as opções esperam ele fechar.
  const locked = !!status?.running || !!status?.elsewhere;

  return (
    <div className="play-page">
      <div className="play-page__body">
        <Headline />
        {pkg && !pkg.ready && <Readiness checks={pkg.checks} />}
        <VramWarning playing={!!status?.running && status?.kind === "play"} />
        <QuickSettings game={game} setGame={setGame} locked={locked} vramMb={hw?.vramMb ?? null} />
        <LastSession onNavigate={onNavigate} />
        <Presets game={game} setGame={setGame} locked={locked} />
        {pkg?.ready && (
          <details className="advanced">
            <summary>{t(`Conferência do pacote (${pkg.checks.length} itens)`, `Package check (${pkg.checks.length} items)`)}</summary>
            <Readiness checks={pkg.checks} />
          </details>
        )}
      </div>
      <Dock hw={hw} />
    </div>
  );
}
