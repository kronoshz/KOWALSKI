import { useCallback, useEffect, useState } from "react";
import { api, errorText, type ModFile } from "../../api";
import { PageHeader } from "../../app/PageHeader";
import { useStore } from "../../app/store";
import { Row, Toggle } from "../../components/Controls";

function size(bytes: number) {
  if (bytes >= 1 << 20) return `${(bytes / (1 << 20)).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

export function ModsPage() {
  const { config, saveConfig, status, notify, t } = useStore();
  const [files, setFiles] = useState<ModFile[] | null>(null);
  const [busy, setBusy] = useState(false);
  const playing = !!status?.running || !!status?.elsewhere;

  const reload = useCallback(() => {
    api.modsList().then(setFiles).catch((e) => notify("fault", errorText(e)));
  }, [notify]);
  useEffect(reload, [reload]);

  const setEnabled = async (on: boolean) => {
    if (!config) return;
    if (await saveConfig({ ...config, mods: on })) {
      notify(
        "ok",
        on
          ? t("Mods ligados. Valem na próxima vez que o jogo abrir.", "Mods on. They take effect the next time the game opens.")
          : t("Mods desligados. Vale na próxima vez que o jogo abrir.", "Mods off. It takes effect the next time the game opens."),
      );
    }
  };
  const add = async () => {
    setBusy(true);
    try {
      const added = await api.modsAdd();
      if (added.length > 0) notify("ok", t(`Copiado: ${added.join(", ")}`, `Copied: ${added.join(", ")}`));
      reload();
    } catch (e) {
      notify("fault", errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const toggle = async (file: ModFile) => {
    try {
      await api.modsSetOn(file.file, !file.on);
      reload();
    } catch (e) {
      notify("fault", errorText(e));
    }
  };

  const user = files?.filter((f) => f.place === "user") ?? [];
  const pkg = files?.filter((f) => f.place === "package") ?? [];
  const loadable = user.filter((f) => f.on && f.kind !== "other").length;

  const list = (items: ModFile[], editable: boolean) => (
    <ul className="mods__list">
      {items.map((f) => (
        <li key={`${f.place}/${f.file}`} className={`mods__item${f.on ? "" : " is-off"}`}>
          <span className={`mods__kind mods__kind--${f.kind}`}>{f.kind === "other" ? t("config", "config") : f.kind}</span>
          <span className="mods__name">
            <strong>{f.name}</strong>
            <span>
              {size(f.size)}
              {f.shadowed && t(" · ignorado: um arquivo de mesmo nome na sua pasta vale no lugar", " · ignored: a file of the same name in your folder wins")}
              {f.kind === "other" && t(" · lido pelo mod, não pelo motor", " · read by the mod, not by the engine")}
            </span>
          </span>
          {editable && f.kind !== "other" && (
            <Toggle label={t(`Ligar ${f.name}`, `Turn on ${f.name}`)} checked={f.on} onChange={() => void toggle(f)} />
          )}
        </li>
      ))}
    </ul>
  );

  return (
    <div className="mods">
      <PageHeader
        title="Mods"
        description={t(
          "Arquivos .dll e .asi que o motor carrega antes do jogo começar (ViceHook e os plugins dele, por exemplo). Ficam numa pasta só do KOWALSKI; nada é apagado daqui.",
          ".dll and .asi files the engine loads before the game starts (ViceHook and its plugins, for example). They live in a folder of KOWALSKI's own; nothing is deleted from here.",
        )}
      />

      <section className="settings__group" aria-labelledby="m-load">
        <h2 id="m-load" className="section-title">{t("Carregar mods", "Load mods")}</h2>
        <Row
          label={t("Carregar mods ao abrir o jogo", "Load mods when the game opens")}
          about={t(
            "Desligado é a configuração testada. Um mod pode travar o jogo ou mudar o desempenho: se algo der errado, desligue aqui antes de qualquer outro teste.",
            "Off is the tested setup. A mod can crash the game or change performance: if something goes wrong, turn this off before any other test.",
          )}
          warn={playing ? t("Vale na próxima vez que o jogo abrir.", "Takes effect the next time the game opens.") : undefined}
        >
          <Toggle label={t("Carregar mods", "Load mods")} checked={!!config?.mods} onChange={(v) => void setEnabled(v)} />
        </Row>
        {config?.mods && loadable === 0 && (
          <p className="finding finding--warn">{t("Os mods estão ligados, mas a sua pasta não tem nenhum .dll ou .asi ligado.", "Mods are on, but your folder has no .dll or .asi turned on.")}</p>
        )}
      </section>

      <section className="settings__group" aria-labelledby="m-files">
        <div className="mods__head">
          <h2 id="m-files" className="section-title">{t("Sua pasta de mods", "Your mods folder")}</h2>
          <div className="mods__actions">
            <button type="button" className="button button--primary" onClick={() => void add()} disabled={busy}>
              {t("Adicionar arquivos", "Add files")}
            </button>
            <button type="button" className="button button--quiet" onClick={() => api.openFolder("mods").then(reload).catch((e) => notify("fault", errorText(e)))}>
              {t("Abrir pasta", "Open folder")}
            </button>
          </div>
        </div>
        <p className="settings__note">
          {t(
            "Adicionar copia os arquivos para cá (não sobrescreve um de mesmo nome). Desligar renomeia para .off, e o motor deixa de carregar. Para remover um mod, apague-o pela pasta.",
            "Adding copies the files here (it does not overwrite one of the same name). Turning one off renames it to .off, and the engine stops loading it. To remove a mod, delete it from the folder.",
          )}
        </p>
        {files === null ? (
          <p className="muted">{t("Lendo a pasta", "Reading the folder")}</p>
        ) : user.length === 0 ? (
          <p className="mods__empty">{t("Nenhum arquivo ainda. Use Adicionar arquivos para escolher os .dll, .asi e .ini do mod.", "No files yet. Use Add files to pick the mod's .dll, .asi and .ini files.")}</p>
        ) : (
          list(user, true)
        )}
      </section>

      {pkg.length > 0 && (
        <section className="settings__group" aria-labelledby="m-package">
          <h2 id="m-package" className="section-title">{t("Mods do pacote", "Package mods")}</h2>
          <p className="settings__note">
            {t(
              "Na pasta mods ao lado do victory-amd.exe. O motor também os carrega quando os mods estão ligados; o launcher só os mostra.",
              "In the mods folder beside victory-amd.exe. The engine loads them too when mods are on; the launcher only shows them.",
            )}
          </p>
          {list(pkg, false)}
        </section>
      )}
    </div>
  );
}
