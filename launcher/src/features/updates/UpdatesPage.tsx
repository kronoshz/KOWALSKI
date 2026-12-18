import { api, errorText } from "../../api";
import { PageHeader } from "../../app/PageHeader";
import { useStore } from "../../app/store";
import { dateTime, number } from "../../i18n";

export function UpdatesPage() {
  const { info, pkg, updates, checking, checkUpdates, notify, config, t, lang } = useStore();
  const open = (path: string) => api.openRepositoryPage(path).catch((e) => notify("fault", errorText(e)));
  const release = updates?.release ?? null;
  const repository = info?.repository ?? "";

  let headline = t("Ainda não verificado", "Not checked yet");
  if (updates && !release) headline = t("Nenhuma versão publicada ainda", "No version published yet");
  else if (updates?.newer) headline = t(`A versão ${release?.tag} está disponível`, `Version ${release?.tag} is available`);
  else if (updates) headline = t("Você está na versão mais nova", "You are on the newest version");

  return (
    <div className="updates">
      <PageHeader
        title={t("Atualizações", "Updates")}
        description={t(
          `As versões saem pelo repositório github.com/${repository}. A consulta não envia nada sobre este PC.`,
          `Versions are published on the github.com/${repository} repository. The check sends nothing about this PC.`,
        )}
      />

      <section className={`release${updates?.newer ? " is-newer" : ""}`} aria-labelledby="release-title">
        <h2 id="release-title" className="release__headline">{headline}</h2>
        <dl className="release__versions">
          <div><dt>{t("Launcher instalado", "Installed launcher")}</dt><dd>{info?.version ?? "—"}</dd></div>
          <div><dt>{t("Motor instalado", "Installed engine")}</dt><dd>{pkg?.buildId ?? t("não encontrado", "not found")}</dd></div>
          <div><dt>{t("Última no GitHub", "Latest on GitHub")}</dt><dd>{release ? release.tag : updates ? t("nenhuma", "none") : "—"}</dd></div>
        </dl>
        <div className="release__actions">
          <button type="button" className="button button--primary" disabled={checking || !info} onClick={() => void checkUpdates()}>
            {checking ? t("Procurando", "Checking") : t("Procurar agora", "Check now")}
          </button>
          {release && (
            <button type="button" className="button button--quiet" onClick={() => void open(`releases/tag/${release.tag}`)}>
              {t("Abrir a página da versão", "Open the release page")}
            </button>
          )}
          <span className="release__checked">
            {updates
              ? t(`Última consulta: ${dateTime(lang, updates.checkedAt)}`, `Last check: ${dateTime(lang, updates.checkedAt)}`)
              : t("Nenhuma consulta feita", "No check made yet")}
            {config && !config.checkUpdates && t(". A consulta automática está desligada nos ajustes", ". The automatic check is turned off in settings")}
          </span>
        </div>
        {release?.notes && (
          <div className="release__notes">
            <h3>{t(`O que mudou em ${release.name}`, `What changed in ${release.name}`)}</h3>
            <pre>{release.notes}</pre>
          </div>
        )}
        {release && release.assets.length > 0 && (
          <ul className="release__assets">
            {release.assets.map((a) => (
              <li key={a.name}>
                <span>{a.name}</span>
                <span>{number(lang, a.size / 1024 / 1024, 1)} MB</span>
              </li>
            ))}
          </ul>
        )}
        <p className="settings__note">
          {t(
            "Por enquanto o launcher avisa e abre a página da versão. A instalação automática, com conferência de hash e volta para a versão anterior, vem depois.",
            "For now the launcher tells you and opens the release page. Automatic install, with hash checks and rollback to the previous version, comes later.",
          )}
        </p>
      </section>

      {updates && updates.commits.length > 0 && (
        <section className="commits" aria-labelledby="commits-title">
          <h2 id="commits-title" className="section-title">{t("Mudanças recentes no código", "Recent code changes")}</h2>
          <ol>
            {updates.commits.map((c) => (
              <li key={c.sha}>
                <button type="button" className="commits__item" onClick={() => void open(`commit/${c.sha}`)}>
                  <span className="commits__sha">{c.sha}</span>
                  <span className="commits__msg">{c.message}</span>
                  <span className="commits__date">{dateTime(lang, c.date)}</span>
                </button>
              </li>
            ))}
          </ol>
        </section>
      )}
    </div>
  );
}
