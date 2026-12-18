import { useState } from "react";
import { Navigation } from "./app/Navigation";
import { StoreProvider, useStore } from "./app/store";
import { PlayPage } from "./features/overview/OverviewPage";
import { SettingsPage } from "./features/settings/SettingsPage";
import { ModsPage } from "./features/mods/ModsPage";
import { DependenciesPage } from "./features/dependencies/DependenciesPage";
import { Background } from "./features/appearance/Background";
import { UpdatesPage } from "./features/updates/UpdatesPage";
import { DiagnosticsPage } from "./features/diagnostics/DiagnosticsPage";
import type { PageId } from "./types";

function Notices() {
  const { notices, dismiss, t } = useStore();
  return (
    <div className="notices" aria-live="polite">
      {notices.map((n) => (
        <div key={n.id} className={`notice notice--${n.tone}`} role={n.tone === "fault" ? "alert" : "status"}>
          <p>{n.text}</p>
          <button type="button" onClick={() => dismiss(n.id)} aria-label={t("Fechar aviso", "Dismiss notice")}>{t("Fechar", "Dismiss")}</button>
        </div>
      ))}
    </div>
  );
}

function Shell() {
  const [page, setPage] = useState<PageId>("overview");
  const navigate = (next: PageId) => {
    setPage(next);
    document.querySelector(".main-area")?.scrollTo({ top: 0 });
  };
  return (
    <>
    <Background />
    <div className="app-shell">
      <Navigation activePage={page} onNavigate={navigate} />
      <main className="main-area">
        <div className={`page page--${page}`} key={page}>
          {page === "overview" && <PlayPage onNavigate={navigate} />}
          {page === "settings" && <SettingsPage />}
          {page === "mods" && <ModsPage />}
          {page === "dependencies" && <DependenciesPage />}
          {page === "diagnostics" && <DiagnosticsPage />}
          {page === "updates" && <UpdatesPage />}
        </div>
      </main>
      <Notices />
    </div>
    </>
  );
}

export default function App() {
  return (
    <StoreProvider>
      <Shell />
    </StoreProvider>
  );
}
