import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { api, errorText, type AppInfo, type Config, type PackageState, type Progress, type Status } from "../api";
import { makeT, systemLang, type Lang, type T } from "../i18n";
import { autoCheckDue, checkForUpdates, lastCheck, type UpdateCheck } from "../updates";

export type Notice = { id: number; tone: "ok" | "warn" | "fault"; text: string };

type Store = {
  lang: Lang;
  t: T;
  /** Troca o idioma na hora e grava (sem mexer nos outros ajustes ainda não salvos). */
  setLanguage: (lang: Lang) => Promise<void>;
  info: AppInfo | null;
  config: Config | null;
  pkg: PackageState | null;
  status: Status | null;
  progress: Progress | null;
  updates: UpdateCheck | null;
  checking: boolean;
  notices: Notice[];
  /** Grava a configuração do launcher e atualiza o estado do pacote. */
  saveConfig: (next: Config) => Promise<boolean>;
  refreshPackage: () => Promise<void>;
  /** Relê a configuração gravada (depois de um preset ou do RT mínimo). */
  reloadConfig: () => Promise<void>;
  refreshStatus: () => Promise<void>;
  checkUpdates: () => Promise<void>;
  notify: (tone: Notice["tone"], text: string) => void;
  dismiss: (id: number) => void;
  /** Muda a cada vez que uma sessão termina: as telas que leem logs recarregam. */
  sessionsVersion: number;
};

const StoreContext = createContext<Store | null>(null);

export function useStore(): Store {
  const store = useContext(StoreContext);
  if (!store) throw new Error("useStore fora do StoreProvider");
  return store;
}

export function StoreProvider({ children }: { children: ReactNode }) {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [config, setConfig] = useState<Config | null>(null);
  const [pkg, setPkg] = useState<PackageState | null>(null);
  const [status, setStatus] = useState<Status | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [updates, setUpdates] = useState<UpdateCheck | null>(lastCheck());
  const [checking, setChecking] = useState(false);
  const [notices, setNotices] = useState<Notice[]>([]);
  const [sessionsVersion, setSessionsVersion] = useState(0);
  const nextId = useRef(1);
  const wasRunning = useRef(false);
  const lang: Lang = config?.language ?? systemLang();
  const t = makeT(lang);
  // Os avisos nascem dentro de callbacks: leem o idioma atual por aqui.
  const tRef = useRef(t);
  tRef.current = t;

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const notify = useCallback((tone: Notice["tone"], text: string) => {
    const id = nextId.current++;
    setNotices((list) => [...list.slice(-3), { id, tone, text }]);
    if (tone === "ok") window.setTimeout(() => setNotices((list) => list.filter((n) => n.id !== id)), 5000);
  }, []);
  const dismiss = useCallback((id: number) => setNotices((list) => list.filter((n) => n.id !== id)), []);

  const refreshPackage = useCallback(async () => {
    try {
      setPkg(await api.packageState());
    } catch (e) {
      notify("fault", errorText(e));
    }
  }, [notify]);

  const refreshStatus = useCallback(async () => {
    try {
      const s = await api.status();
      setStatus(s);
      if (wasRunning.current && !s.running) {
        setSessionsVersion((v) => v + 1);
        setProgress(null);
        if (s.lastKind === "prepare") {
          const tr = tRef.current;
          notify(
            s.lastCode === 0 ? "ok" : "warn",
            s.lastCode === 0
              ? tr("Shaders e pipelines preparados.", "Shaders and pipelines prepared.")
              : tr(
                  `A preparação terminou com o código ${s.lastCode ?? "desconhecido"}. Veja o diagnóstico.`,
                  `Preparation ended with code ${s.lastCode ?? "unknown"}. See the diagnostics.`,
                ),
          );
        } else if (s.lastCode !== 0 && s.lastCode !== null) {
          notify(
            "warn",
            tRef.current(
              `O jogo fechou com o código ${s.lastCode}. O diagnóstico da sessão mostra a causa provável.`,
              `The game closed with code ${s.lastCode}. The session diagnostics show the likely cause.`,
            ),
          );
        }
      }
      wasRunning.current = s.running;
    } catch (e) {
      notify("fault", errorText(e));
    }
  }, [notify]);

  const saveConfig = useCallback(
    async (next: Config) => {
      try {
        setConfig(await api.saveConfig(next));
        await refreshPackage();
        return true;
      } catch (e) {
        notify("fault", errorText(e));
        return false;
      }
    },
    [notify, refreshPackage],
  );

  const reloadConfig = useCallback(async () => {
    try {
      setConfig(await api.getConfig());
    } catch (e) {
      notify("fault", errorText(e));
    }
  }, [notify]);

  const checkUpdates = useCallback(async () => {
    if (!info) return;
    setChecking(true);
    try {
      setUpdates(await checkForUpdates(info.repository, info.version, tRef.current));
    } catch (e) {
      notify("warn", errorText(e));
    } finally {
      setChecking(false);
    }
  }, [info, notify]);

  const setLanguage = useCallback(
    async (next: Lang) => {
      try {
        const saved = await api.getConfig();
        setConfig(await api.saveConfig({ ...saved, language: next }));
        await refreshPackage();
      } catch (e) {
        notify("fault", errorText(e));
      }
    },
    [notify, refreshPackage],
  );

  useEffect(() => {
    (async () => {
      try {
        const [i, c] = await Promise.all([api.appInfo(), api.getConfig()]);
        setInfo(i);
        setConfig(c);
      } catch (e) {
        notify("fault", errorText(e));
      }
      await Promise.all([refreshPackage(), refreshStatus()]);
    })();
  }, [notify, refreshPackage, refreshStatus]);

  // Verificação automática ao abrir, se ligada e se a última tiver mais de 6 h.
  useEffect(() => {
    if (info && config?.checkUpdates && autoCheckDue()) void checkUpdates();
    // Só ao carregar: uma mudança na configuração não dispara outra consulta.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [info]);

  // Mais frequente com o motor aberto; devagar parado (para notar um victory-amd.exe aberto pelo .cmd).
  useEffect(() => {
    const ms = status?.running ? 2000 : 6000;
    const timer = window.setInterval(() => void refreshStatus(), ms);
    return () => window.clearInterval(timer);
  }, [status?.running, refreshStatus]);

  useEffect(() => {
    const off = api.onPrepareProgress((p) => {
      if (p.stage !== "info") setProgress(p);
    });
    return () => {
      void off.then((f) => f());
    };
  }, []);

  return (
    <StoreContext.Provider
      value={{ lang, t, setLanguage, info, config, pkg, status, progress, updates, checking, notices, saveConfig, refreshPackage, reloadConfig, refreshStatus, checkUpdates, notify, dismiss, sessionsVersion }}
    >
      {children}
    </StoreContext.Provider>
  );
}
