import { BrandMark } from "../components/BrandMark";
import { Icon, type IconName } from "../components/Icon";
import { duration } from "../api";
import type { T } from "../i18n";
import type { PageId } from "../types";
import { useStore } from "./store";

const items = (t: T): { id: PageId; label: string; icon: IconName }[] => [
  { id: "overview", label: t("Jogar", "Play"), icon: "gamepad" },
  { id: "settings", label: t("Configurações", "Settings"), icon: "settings" },
  { id: "mods", label: "Mods", icon: "puzzle" },
  { id: "dependencies", label: t("Dependências", "Dependencies"), icon: "download" },
  { id: "diagnostics", label: t("Diagnóstico", "Diagnostics"), icon: "diagnostics" },
  { id: "updates", label: t("Atualizações", "Updates"), icon: "updates" },
];

function EngineState() {
  const { status, pkg, progress, t } = useStore();
  let tone = "idle";
  let text = t("Motor parado", "Engine stopped");
  if (status?.running && status.kind === "play") {
    tone = "live";
    text = t(`Em jogo há ${duration(status.seconds)}`, `Playing for ${duration(status.seconds)}`);
  } else if (status?.running) {
    tone = "busy";
    text =
      progress && progress.total > 0
        ? t(`Preparando ${Math.floor((progress.done / progress.total) * 100)}%`, `Preparing ${Math.floor((progress.done / progress.total) * 100)}%`)
        : t("Preparando shaders", "Preparing shaders");
  } else if (status?.elsewhere) {
    tone = "busy";
    text = t("Motor aberto fora do launcher", "Engine open outside the launcher");
  } else if (pkg && !pkg.ready) {
    tone = "warn";
    text = t("Falta configurar", "Setup needed");
  }
  return (
    <div className={`rail__engine rail__engine--${tone}`}>
      <i aria-hidden="true" />
      <div>
        <strong>{text}</strong>
        <span>{pkg?.buildId ?? t("build desconhecido", "unknown build")}</span>
      </div>
    </div>
  );
}

export function Navigation({ activePage, onNavigate }: { activePage: PageId; onNavigate: (page: PageId) => void }) {
  const { updates, info, t } = useStore();
  return (
    <aside className="rail">
      <div className="rail__brand">
        <BrandMark />
        <div>
          <span className="rail__name">KOWALSKI</span>
          <span className="rail__caption">{t("para placas AMD Radeon", "for AMD Radeon cards")}</span>
        </div>
      </div>
      <nav className="rail__nav" aria-label={t("Navegação principal", "Main navigation")}>
        {items(t).map((item) => (
          <button
            key={item.id}
            type="button"
            className={`rail__item${activePage === item.id ? " is-current" : ""}`}
            aria-current={activePage === item.id ? "page" : undefined}
            onClick={() => onNavigate(item.id)}
          >
            <Icon name={item.icon} size={19} />
            <span>{item.label}</span>
            {item.id === "updates" && updates?.newer && <em className="rail__badge">{t("nova", "new")}</em>}
          </button>
        ))}
      </nav>
      <EngineState />
      <span className="rail__version">Launcher {info?.version ?? ""}</span>
    </aside>
  );
}
