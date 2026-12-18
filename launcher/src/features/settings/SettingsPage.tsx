import { BackgroundRow } from "../appearance/Background";
import { useEffect, useMemo, useState } from "react";
import { api, errorText, type Config, type Definition, type GameSettings } from "../../api";
import { PageHeader } from "../../app/PageHeader";
import { useStore } from "../../app/store";
import { Row, Segmented, Select, Toggle } from "../../components/Controls";
import { choiceFor, optionText } from "../../gameText";
import { type Lang } from "../../i18n";
import { consoleName } from "../../labels";
import { GAME_SECTIONS, sectionNames, sectionOf, type SectionId } from "./sections";

const DEFAULT = "default";

function GameOption({ def, value, onChange, disabled }: { def: Definition; value: string; onChange: (v: string) => void; disabled: boolean }) {
  const { t, lang } = useStore();
  const text = optionText(def.key, def.label, def.about, lang);
  const engineDefault = t("Padrão do motor", "Engine default");
  const options = [
    { value: DEFAULT, text: def.defaultDetail ? `${engineDefault} (${choiceFor(def.defaultDetail, lang)})` : engineDefault },
    ...def.choices.map((c) => ({ value: c, text: choiceFor(c, lang) })),
  ];
  return (
    <Row
      label={text.label}
      about={
        def.untested ? (
          <>
            {text.about} <em className="row__tag">{t("efeito no PC não verificado", "effect on PC not verified")}</em>
          </>
        ) : (
          text.about
        )
      }
      warn={def.needsRestart ? t("Vale a partir da próxima vez que o jogo abrir.", "Takes effect the next time the game opens.") : undefined}
    >
      <Select value={value} options={options} onChange={onChange} label={text.label} disabled={disabled} />
    </Row>
  );
}

export function SettingsPage() {
  const { info, config, saveConfig, reloadConfig, status, notify, t, lang, setLanguage } = useStore();
  const [draft, setDraft] = useState<Config | null>(config);
  const [game, setGame] = useState<GameSettings | null>(null);
  const [changes, setChanges] = useState<Record<string, string>>({});
  const [vramMb, setVramMb] = useState<number | null>(null);
  const [saving, setSaving] = useState(false);
  const [rtBusy, setRtBusy] = useState(false);
  const [section, setSection] = useState<SectionId>("launch");
  const playing = !!status?.running && status.kind === "play";
  const gameOpen = playing || !!status?.elsewhere;

  // O idioma é gravado na hora; o resto do rascunho (ainda não salvo) fica como está.
  useEffect(() => setDraft((d) => (d && config ? { ...d, language: config.language } : config)), [config]);
  useEffect(() => {
    api.gameSettings().then(setGame).catch((e) => notify("fault", errorText(e)));
    api.hardware().then((h) => setVramMb(h.vramMb)).catch(() => undefined);
  }, [notify]);

  const configDirty = useMemo(() => JSON.stringify(draft) !== JSON.stringify(config), [draft, config]);
  const gameDirty = Object.keys(changes).length > 0;

  if (!draft || !info) return <p className="muted">{t("Carregando os ajustes", "Loading settings")}</p>;
  const set = <K extends keyof Config>(key: K, value: Config[K]) => setDraft({ ...draft, [key]: value });
  const gameValue = (key: string) => changes[key] ?? game?.values[key] ?? DEFAULT;
  const setGameValue = (key: string, value: string) => {
    const saved = game?.values[key] ?? DEFAULT;
    const next = { ...changes };
    if (value === saved) delete next[key];
    else next[key] = value;
    setChanges(next);
  };

  const save = async () => {
    setSaving(true);
    try {
      if (configDirty && !(await saveConfig(draft))) return;
      if (gameDirty) {
        const values = await api.saveGameSettings(changes);
        setGame(game ? { ...game, values } : game);
        setChanges({});
      }
      notify(
        "ok",
        playing && configDirty
          ? t("Ajustes salvos. Os de lançamento valem na próxima vez que o jogo abrir.", "Settings saved. Launch settings take effect the next time the game opens.")
          : t("Ajustes salvos.", "Settings saved."),
      );
    } catch (e) {
      notify("fault", errorText(e));
    } finally {
      setSaving(false);
    }
  };
  const setRt = async (minimum: boolean) => {
    setRtBusy(true);
    try {
      const values = await api.setRtMinimum(minimum);
      setGame(game ? { ...game, values } : game);
      // As opções de RT acabaram de ser gravadas: um rascunho delas ficaria velho.
      setChanges((c) => Object.fromEntries(Object.entries(c).filter(([k]) => !k.startsWith("rt_") && k !== "bvh_quality")));
      await reloadConfig();
      notify(
        "ok",
        minimum
          ? t("Ray tracing no mínimo. Vale na próxima vez que o jogo abrir.", "Ray tracing at minimum. It takes effect the next time the game opens.")
          : t("Ray tracing de volta ao preset. Vale na próxima vez que o jogo abrir.", "Ray tracing back to the preset. It takes effect the next time the game opens."),
      );
    } catch (e) {
      notify("fault", errorText(e));
    } finally {
      setRtBusy(false);
    }
  };
  const discard = () => {
    setDraft(config);
    setChanges({});
  };
  const pick = async (which: "engineDir" | "gameDir") => {
    const chosen = await api.pickFolder(
      which === "gameDir"
        ? t("Pasta do jogo (a que tem o game_scarlett_master.exe)", "Game folder (the one with game_scarlett_master.exe)")
        : t("Pasta do pacote KOWALSKI (a que tem o victory-amd.exe)", "KOWALSKI package folder (the one with victory-amd.exe)"),
      draft[which],
    );
    if (chosen) set(which, chosen);
  };

  // As opções do jogo por tipo; dentro de cada seção, as verificadas primeiro.
  const bySection = new Map<SectionId, Definition[]>();
  for (const def of game?.definitions ?? []) {
    const id = sectionOf(def.key);
    bySection.set(id, [...(bySection.get(id) ?? []), def]);
  }
  for (const list of bySection.values()) list.sort((a, b) => Number(a.untested) - Number(b.untested));
  const names = sectionNames(t);
  const nav: SectionId[] = ["launch", ...GAME_SECTIONS.filter((id) => id === "rt" || (bySection.get(id)?.length ?? 0) > 0), "general"];
  const changedIn = (id: SectionId) => Object.keys(changes).filter((k) => sectionOf(k) === id).length;
  const gameOptions = (id: SectionId) =>
    (bySection.get(id) ?? []).map((def) => (
      <GameOption key={def.key} def={def} value={gameValue(def.key)} onChange={(v) => setGameValue(def.key, v)} disabled={playing} />
    ));
  const gameNote = (
    <p className="settings__note">
      {t("As mesmas opções do menu F10, gravadas no settings.ini do KOWALSKI.", "The same options as the F10 menu, saved in the KOWALSKI settings.ini.")}
      {playing && t(" Com o jogo aberto, mude pelo F10: o arquivo é dele enquanto o jogo roda.", " With the game open, change them in F10: the file belongs to it while the game runs.")}
    </p>
  );
  const nativeOnS = draft.console === "series-s" && gameValue("upscaler_mode") === "native";
  const xOnSmallCard = draft.console === "series-x" && vramMb != null && vramMb < 10 * 1024;
  const vramGb = Math.round((vramMb ?? 0) / 1024);
  const pendingGame = Object.keys(changes).length;
  const pending = [
    configDirty && t("ajustes de lançamento", "launch settings"),
    gameDirty && t(`${pendingGame} opção(ões) do jogo`, `${pendingGame} game option(s)`),
  ]
    .filter(Boolean)
    .join(t(" e ", " and "));

  return (
    <div className="settings">
      <PageHeader
        title={t("Configurações", "Settings")}
        description={t(
          "O que muda na próxima vez que o jogo abrir. O resto vem do pacote, como no VIctory Bogdy V2.4.",
          "What changes the next time the game opens. Everything else comes from the package, as in VIctory Bogdy V2.4.",
        )}
      />

      <div className="settings__layout">
        <nav className="settings__nav" aria-label={t("Seções das configurações", "Settings sections")}>
          {nav.map((id) => (
            <button key={id} type="button" className={`settings__tab${section === id ? " is-current" : ""}`} aria-current={section === id ? "true" : undefined} onClick={() => setSection(id)}>
              <span>{names[id]}</span>
              {changedIn(id) > 0 && <em className="settings__dot" aria-label={t("com mudanças não salvas", "with unsaved changes")} />}
              {GAME_SECTIONS.includes(id) && id !== "rt" && <small>{bySection.get(id)?.length ?? 0}</small>}
            </button>
          ))}
        </nav>
        <div className="settings__body">
          {section === "launch" && (
            <section className="settings__group" aria-labelledby="g-launch">
              <h2 id="g-launch" className="section-title">{t("Lançamento", "Launch")}</h2>
              <Row
                label={t("Console", "Console")}
                about={t(
                  "O perfil de console que o jogo enxerga. Muda resolução interna, texturas e efeitos que o próprio jogo escolhe. Um modo de imagem escolhido em Saída vale mais que este.",
                  "The console profile the game sees. It changes the internal resolution, textures and effects the game itself picks. A picture mode chosen under Output wins over this.",
                )}
                warn={
                  xOnSmallCard
                    ? t(
                        `O perfil Series X pede mais memória de vídeo do que os ${vramGb} GB desta placa. Espere mais travadas e texturas recarregando.`,
                        `The Series X profile asks for more video memory than this card's ${vramGb} GB. Expect more stutter and textures reloading.`,
                      )
                    : undefined
                }
              >
                <Segmented label={t("Console", "Console")} value={draft.console} onChange={(v) => set("console", v)} options={info.consoles.map((c) => ({ value: c, text: consoleName[c] ?? c }))} />
              </Row>
            </section>
          )}
          {section === "rt" && (
            <section className="settings__group" aria-labelledby="g-rt">
              <h2 id="g-rt" className="section-title">Ray tracing</h2>
              <Row
                label={t("Ray tracing", "Ray tracing")}
                about={t(
                  "Mínimo põe as sombras RT do sol e das luzes no mais baixo, desliga as sombras RT de luzes distantes e de objetos em movimento e baixa a estrutura de RT. Completo devolve o que o preset aplicado escolheu.",
                  "Minimum sets the sun and light RT shadows to their lowest, turns off the RT shadows of distant lights and moving objects and lowers the RT structure. Full gives back what the applied preset chose.",
                )}
                warn={t(
                  "Não dá para desligar o RT de vez: nas placas AMD o motor trava sem ele (DEVICE_HUNG). Quanto o Mínimo ganha de fps ainda não foi medido sozinho.",
                  "RT cannot be turned off entirely: on AMD cards the engine hangs without it (DEVICE_HUNG). How much fps Minimum gains has not been measured on its own yet.",
                )}
              >
                <Segmented
                  label="Ray tracing"
                  value={config?.rtMinimum ? "min" : "full"}
                  disabled={gameOpen || rtBusy}
                  onChange={(v) => void setRt(v === "min")}
                  options={[
                    { value: "full", text: t("Completo", "Full") },
                    { value: "min", text: t("Mínimo", "Minimum") },
                  ]}
                />
              </Row>
              {gameNote}
              {gameOptions("rt")}
            </section>
          )}
          {GAME_SECTIONS.filter((id) => id !== "rt").map(
            (id) =>
              section === id && (
                <section key={id} className="settings__group" aria-labelledby={`g-${id}`}>
                  <h2 id={`g-${id}`} className="section-title">{names[id]}</h2>
                  {gameNote}
                  {id === "output" && nativeOnS && (
                    <p className="finding finding--fault">
                      {t(
                        "O perfil Series S fecha o jogo com o upscaler em Nativo. Use Qualidade ou Desempenho, ou o perfil Series X.",
                        "The Series S profile crashes the game with the upscaler at Native. Use Quality or Performance, or the Series X profile.",
                      )}
                    </p>
                  )}
                  {gameOptions(id)}
                </section>
              ),
          )}
          {section === "general" && (
            <>
              <section className="settings__group" aria-labelledby="g-language">
                <h2 id="g-language" className="section-title">{t("Idioma", "Language")}</h2>
                <Row
                  label={t("Idioma do launcher", "Launcher language")}
                  about={t("Muda na hora. Não muda o idioma do jogo.", "Changes right away. It does not change the game's language.")}
                >
                  <Segmented<Lang>
                    label={t("Idioma do launcher", "Launcher language")}
                    value={lang}
                    onChange={(v) => void setLanguage(v)}
                    options={[
                      { value: "pt-BR", text: "Português (Brasil)" },
                      { value: "en", text: "English" },
                    ]}
                  />
                </Row>
              </section>
              <section className="settings__group" aria-labelledby="g-look">
                <h2 id="g-look" className="section-title">{t("Aparência", "Look")}</h2>
                <BackgroundRow />
              </section>
              <section className="settings__group" aria-labelledby="g-folders">
                <h2 id="g-folders" className="section-title">{t("Pastas", "Folders")}</h2>
                <Row
                  label={t("Pacote do KOWALSKI", "KOWALSKI package")}
                  about={draft.engineDir || t("Automático: a pasta do launcher ou C:\\KOWALSKI", "Automatic: the launcher's folder or C:\\KOWALSKI")}
                >
                  <button type="button" className="button button--quiet" onClick={() => void pick("engineDir")}>{t("Escolher pasta", "Choose folder")}</button>
                </Row>
                <Row label={t("Jogo", "Game")} about={draft.gameDir || t("Nenhuma pasta escolhida", "No folder chosen")}>
                  <button type="button" className="button button--quiet" onClick={() => void pick("gameDir")}>{t("Escolher pasta", "Choose folder")}</button>
                </Row>
                <Row
                  label={t("Dados, cache e logs", "Data, cache and logs")}
                  about={t(
                    `${info.baseDir}. Separados do Sherex: nada aqui toca na instalação original.`,
                    `${info.baseDir}. Kept apart from Sherex: nothing here touches the original install.`,
                  )}
                >
                  <button type="button" className="button button--quiet" onClick={() => api.openFolder("base").catch((e) => notify("fault", errorText(e)))}>
                    {t("Abrir pasta", "Open folder")}
                  </button>
                </Row>
                <Row
                  label={t("Procurar atualizações ao abrir", "Check for updates on start")}
                  about={t(
                    `Consulta as releases de github.com/${info.repository} no máximo a cada 6 horas.`,
                    `Checks the releases of github.com/${info.repository} at most every 6 hours.`,
                  )}
                >
                  <Toggle label={t("Procurar atualizações ao abrir", "Check for updates on start")} checked={draft.checkUpdates} onChange={(v) => set("checkUpdates", v)} />
                </Row>
              </section>
            </>
          )}
        </div>
      </div>

      {(configDirty || gameDirty) && (
        <div className="savebar" role="region" aria-label={t("Ajustes não salvos", "Unsaved settings")}>
          <span>{t(`${pending} não salvos`, `Unsaved ${pending}`)}</span>
          <button type="button" className="button button--quiet" onClick={discard} disabled={saving}>{t("Descartar", "Discard")}</button>
          <button type="button" className="button button--primary" onClick={() => void save()} disabled={saving}>{t("Salvar ajustes", "Save settings")}</button>
        </div>
      )}
    </div>
  );
}
