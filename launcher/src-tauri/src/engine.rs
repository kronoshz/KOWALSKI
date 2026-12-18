//! O motor: conferir o pacote e iniciar o `victory-amd.exe` pelos scripts do pacote.
//!
//! O jogo abre pelo `scripts\PLAY_AMD.ps1` e o preparo pelo `scripts\PREPARE_AMD.ps1`, os
//! mesmos do VIctory Bogdy V2.4: eles montam o ambiente `BOGDY_*` (que faz parte da
//! identidade do cache de pipelines) e leem o `settings.ini`. O launcher só passa as
//! pastas do KOWALSKI (`%LOCALAPPDATA%\kowalski`), para nunca usar as da V2.4 original.

use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::{Instant, SystemTime},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::config::{self, Config, ENGINE_EXE};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Sem janela de console para o PowerShell: a saída vai para o log do launcher.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// As mesmas chaves que o `START_PACKAGE.cmd` passa ao jogar e ao preparar. Fazem parte da
/// identidade do cache de pipelines: jogar e preparar têm que ver as mesmas.
const LAUNCHER_SWITCHES: &str = "REVERB_BYPASS=1";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    id: &'static str,
    label: String,
    ok: bool,
    /// Sem isso o jogo não abre.
    required: bool,
    detail: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageState {
    engine_root: Option<String>,
    build_id: Option<String>,
    checks: Vec<Check>,
    ready: bool,
}

fn check(
    id: &'static str,
    label: impl Into<String>,
    ok: bool,
    required: bool,
    detail: impl Into<String>,
) -> Check {
    Check {
        id,
        label: label.into(),
        ok,
        required,
        detail: detail.into(),
    }
}

/// O build id gravado no motor (`BOGDY-BUILD-ID:kowalski-24f5e61;`), sem o prefixo.
fn build_id_in(bytes: &[u8]) -> Option<String> {
    const TAG: &[u8] = b"BOGDY-BUILD-ID:";
    let at = bytes.windows(TAG.len()).position(|w| w == TAG)? + TAG.len();
    let id: Vec<u8> = bytes[at..]
        .iter()
        .take(64)
        .take_while(|b| b.is_ascii_alphanumeric() || **b == b'-' || **b == b'_' || **b == b'.')
        .copied()
        .collect();
    (!id.is_empty()).then(|| String::from_utf8_lossy(&id).into_owned())
}

/// O build id do `victory-amd.exe` do pacote. Lido uma vez por arquivo (caminho, tamanho e
/// data): o motor tem uns 30 MB.
pub fn build_id(root: &Path) -> Option<String> {
    static SEEN: Mutex<Option<(PathBuf, u64, SystemTime, Option<String>)>> = Mutex::new(None);
    let exe = root.join(ENGINE_EXE);
    let meta = fs::metadata(&exe).ok()?;
    let modified = meta.modified().ok()?;
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((path, len, when, id)) = seen.as_ref() {
        if *path == exe && *len == meta.len() && *when == modified {
            return id.clone();
        }
    }
    let id = fs::read(&exe).ok().and_then(|bytes| build_id_in(&bytes));
    *seen = Some((exe, meta.len(), modified, id.clone()));
    id
}

/// O `pwsh.exe` (PowerShell 7), que os scripts do pacote pedem.
fn pwsh() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("pwsh.exe"))
        .find(|p| p.is_file())
}

pub fn package_state(config: &Config) -> PackageState {
    let root = config.engine_root();
    let mut checks = Vec::new();
    match &root {
        Some(root) => {
            checks.push(check(
                "engine",
                t!("Motor ({ENGINE_EXE})", "Engine ({ENGINE_EXE})"),
                true,
                true,
                root.join(ENGINE_EXE).display().to_string(),
            ));
            let script = root.join("scripts").join("PLAY_AMD.ps1");
            checks.push(check(
                "script",
                t!("Script de início (PLAY_AMD.ps1)", "Start script (PLAY_AMD.ps1)"),
                script.is_file(),
                true,
                script.display().to_string(),
            ));
            let shaders = root.join("shader-replace-amd");
            checks.push(check(
                "shaders",
                t!("Shaders AMD", "AMD shaders"),
                shaders.is_dir(),
                true,
                shaders.display().to_string(),
            ));
            let d3d = root.join("D3D12").join("D3D12Core.dll");
            checks.push(check(
                "d3d12",
                "Direct3D 12 Agility SDK",
                d3d.is_file(),
                true,
                d3d.display().to_string(),
            ));
            // O START_PACKAGE.cmd do pacote também exige o carregador do FSR.
            let fsr = root.join("fsr").join("amd_fidelityfx_loader_dx12.dll");
            checks.push(check("fsr", "AMD FSR", fsr.is_file(), true, fsr.display().to_string()));
            let xess = root.join("xess");
            checks.push(check(
                "xess",
                "Intel XeSS",
                xess.is_dir(),
                false,
                xess.display().to_string(),
            ));
        }
        None => checks.push(check(
            "engine",
            t!("Motor ({ENGINE_EXE})", "Engine ({ENGINE_EXE})"),
            false,
            true,
            t!(
                "Escolha a pasta do pacote KOWALSKI, a que tem o {ENGINE_EXE}.",
                "Choose the KOWALSKI package folder, the one with {ENGINE_EXE}."
            ),
        )),
    }

    let shell = pwsh();
    checks.push(check(
        "pwsh",
        "PowerShell 7 (pwsh)",
        shell.is_some(),
        true,
        shell.map_or_else(
            || {
                t!(
                    "Instale com: winget install --id Microsoft.PowerShell",
                    "Install it with: winget install --id Microsoft.PowerShell"
                )
            },
            |p| p.display().to_string(),
        ),
    ));

    let game = PathBuf::from(&config.game_dir);
    let game_exe = game.join("game_scarlett_master.exe");
    checks.push(check(
        "game",
        t!(
            "Jogo (game_scarlett_master.exe)",
            "Game (game_scarlett_master.exe)"
        ),
        !config.game_dir.is_empty() && game_exe.is_file(),
        true,
        if config.game_dir.is_empty() {
            t!("Escolha a pasta do jogo.", "Choose the game folder.")
        } else {
            game_exe.display().to_string()
        },
    ));
    if game_exe.is_file() {
        let rpf = game.join("appdata0.rpf");
        checks.push(check(
            "rpf",
            t!(
                "Arquivos do jogo (appdata0.rpf)",
                "Game files (appdata0.rpf)"
            ),
            rpf.is_file(),
            true,
            if rpf.is_file() {
                rpf.display().to_string()
            } else {
                t!(
                    "O game_scarlett_master.exe tem que estar na mesma pasta dos arquivos .rpf.",
                    "game_scarlett_master.exe has to be in the same folder as the .rpf files."
                )
            },
        ));
    }
    let data = config::data_dir().join("7952987A");
    checks.push(check(
        "data",
        t!("Área de dados do KOWALSKI", "KOWALSKI data folder"),
        data.is_dir(),
        false,
        t!(
            "{} (criada ao jogar, se faltar)",
            "{} (created on play if missing)",
            data.display()
        ),
    ));

    let ready = checks.iter().all(|c| c.ok || !c.required);
    PackageState {
        build_id: root.as_deref().and_then(build_id),
        engine_root: root.map(|r| r.display().to_string()),
        checks,
        ready,
    }
}

/// As variáveis que o launcher dá aos scripts. O resto do ambiente do motor é o do
/// `ENV_AMD.ps1` do pacote.
fn environment(config: &Config) -> Vec<(String, String)> {
    let mut env = vec![
        ("VICTORY_LAUNCHER_SWITCHES".to_owned(), LAUNCHER_SWITCHES.to_owned()),
        // Sem downloads escondidos: faltando um arquivo, o script só avisa.
        ("VICTORY_NO_AUTO_DEPS".to_owned(), "1".to_owned()),
    ];
    // Os mods da pasta mods\ do pacote carregam sempre, como na V2.4. Ligados, o motor lê
    // também a pasta do jogador.
    if config.mods {
        env.push((
            "BOGDY_MODS_DIR".to_owned(),
            crate::mods::dir().display().to_string(),
        ));
    }
    env
}

/// Os argumentos do `PLAY_AMD.ps1`: as pastas do KOWALSKI e o console.
fn play_args(config: &Config, root: &Path) -> Vec<String> {
    let p = |path: PathBuf| path.display().to_string();
    vec![
        "-NoProfile".into(),
        "-ExecutionPolicy".into(),
        "Bypass".into(),
        "-File".into(),
        p(root.join("scripts").join("PLAY_AMD.ps1")),
        "-GameDirectory".into(),
        config.game_dir.clone(),
        "-DataDirectory".into(),
        p(config::data_dir()),
        "-CacheDirectory".into(),
        p(config::cache_dir()),
        "-LogDirectory".into(),
        p(config::logs_dir()),
        "-Console".into(),
        config.console.clone(),
    ]
}

fn prepare_args(config: &Config, root: &Path) -> Vec<String> {
    let p = |path: PathBuf| path.display().to_string();
    vec![
        "-NoProfile".into(),
        "-ExecutionPolicy".into(),
        "Bypass".into(),
        "-File".into(),
        p(root.join("scripts").join("PREPARE_AMD.ps1")),
        "-GameDirectory".into(),
        config.game_dir.clone(),
        "-DataDirectory".into(),
        p(config::data_dir()),
        "-CacheDirectory".into(),
        p(config::cache_dir()),
        "-LogDirectory".into(),
        p(config::logs_dir()),
    ]
}

/// Um `Command` do `pwsh.exe` sem `BOGDY_*` nem `VICTORY_*` herdados: o script mantém os do
/// chamador, e um valor esquecido no Windows mudaria o motor sem aparecer no launcher.
fn command(
    config: &Config,
    root: &Path,
    args: &[String],
) -> Result<(Command, Vec<(String, String)>), String> {
    let shell = pwsh().ok_or_else(|| {
        t!(
            "Falta o PowerShell 7 (pwsh). Instale com: winget install --id Microsoft.PowerShell",
            "PowerShell 7 (pwsh) is missing. Install it with: winget install --id Microsoft.PowerShell"
        )
    })?;
    let mut cmd = Command::new(shell);
    cmd.current_dir(root).args(args);
    for (key, _) in std::env::vars_os() {
        let upper = key.to_string_lossy().to_ascii_uppercase();
        if upper.starts_with("BOGDY_") || upper.starts_with("VICTORY_") {
            cmd.env_remove(&key);
        }
    }
    let env = environment(config);
    for (k, v) in &env {
        cmd.env(k, v);
    }
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    Ok((cmd, env))
}

/// `20261212-201849`, na hora local.
fn stamp() -> String {
    #[cfg(windows)]
    {
        // SAFETY: GetLocalTime só preenche a estrutura devolvida.
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
        )
    }
    #[cfg(not(windows))]
    {
        format!(
            "{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs())
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Play,
    Prepare,
}

struct Running {
    child: Child,
    kind: Kind,
    log: PathBuf,
    started: Instant,
}

#[derive(Default)]
struct Finished {
    kind: Option<Kind>,
    code: Option<i32>,
    log: Option<PathBuf>,
    seconds: u64,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
static LAST: Mutex<Option<Finished>> = Mutex::new(None);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    running: bool,
    kind: Option<Kind>,
    seconds: u64,
    log: Option<String>,
    /// Da última vez que terminou.
    last_kind: Option<Kind>,
    last_code: Option<i32>,
    last_log: Option<String>,
    last_seconds: u64,
    /// Um `victory-amd.exe` aberto fora do launcher (pelo `PLAY.cmd`, por exemplo).
    elsewhere: bool,
}

/// Um jogo aberto por este launcher ou um `victory-amd.exe` aberto por fora.
pub fn game_open() -> bool {
    let s = status();
    (s.running && s.kind == Some(Kind::Play)) || s.elsewhere
}

pub fn status() -> Status {
    let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = running.as_mut() {
        if let Ok(Some(exit)) = r.child.try_wait() {
            let done = running.take().expect("checked above");
            *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(Finished {
                kind: Some(done.kind),
                code: exit.code(),
                log: Some(done.log),
                seconds: done.started.elapsed().as_secs(),
            });
        }
    }
    let last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let last = last.as_ref();
    Status {
        running: running.is_some(),
        kind: running.as_ref().map(|r| r.kind),
        seconds: running
            .as_ref()
            .map_or(0, |r| r.started.elapsed().as_secs()),
        log: running.as_ref().map(|r| r.log.display().to_string()),
        last_kind: last.and_then(|l| l.kind),
        last_code: last.and_then(|l| l.code),
        last_log: last
            .and_then(|l| l.log.as_ref())
            .map(|p| p.display().to_string()),
        last_seconds: last.map_or(0, |l| l.seconds),
        elsewhere: running.is_none() && engine_open_elsewhere(),
    }
}

/// Um `victory-amd.exe` aberto por outro caminho: dois ao mesmo tempo disputariam o jogo.
fn engine_open_elsewhere() -> bool {
    let mut cmd = Command::new("tasklist");
    cmd.args([
        "/FI",
        &format!("IMAGENAME eq {ENGINE_EXE}"),
        "/NH",
        "/FO",
        "CSV",
    ]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .to_ascii_lowercase()
                .contains(&format!("\"{ENGINE_EXE}\""))
        })
        .unwrap_or(false)
}

/// O log do launcher (`logs\launcher`): o cabeçalho e a saída do script. O log do motor
/// (`*-runtime.log`) é o script que cria, em `logs`.
fn open_log(
    root: &Path,
    env: &[(String, String)],
    args: &[String],
    what: &str,
) -> Result<(PathBuf, File), String> {
    let logs = config::logs_dir().join("launcher");
    fs::create_dir_all(&logs)
        .map_err(|e| t!("Criando {}: {e}", "Creating {}: {e}", logs.display()))?;
    let path = logs.join(format!("kowalski-{}-{what}.log", stamp()));
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| t!("Abrindo {}: {e}", "Opening {}: {e}", path.display()))?;
    let build = build_id(root).unwrap_or_else(|| "desconhecido".into());
    let mut header = format!(
        "KOWALSKI launcher {} ({what})\r\nmotor: {build}\r\npacote=\"{}\"\r\n",
        env!("CARGO_PKG_VERSION"),
        root.display(),
    );
    for (k, v) in env {
        header.push_str(&format!("{k}={v}\r\n"));
    }
    header.push_str(&format!("pwsh {}\r\n", args.join(" ")));
    header.push_str("---- saida do script ----\r\n");
    file.write_all(header.as_bytes())
        .map_err(|e| e.to_string())?;
    Ok((path, file))
}

fn prepare_data_dir() -> Result<(), String> {
    let data = config::data_dir().join("7952987A");
    fs::create_dir_all(&data).map_err(|e| t!("Criando {}: {e}", "Creating {}: {e}", data.display()))
}

fn ensure_idle() -> Result<(), String> {
    if RUNNING.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return Err(t!(
            "O motor já está aberto pelo launcher.",
            "The engine is already open from the launcher."
        ));
    }
    if engine_open_elsewhere() {
        return Err(t!(
            "Já há um {ENGINE_EXE} aberto (por um .cmd?). Feche-o antes de abrir outro.",
            "A {ENGINE_EXE} is already open (from a .cmd?). Close it before opening another."
        ));
    }
    Ok(())
}

pub fn play(config: &Config) -> Result<String, String> {
    ensure_idle()?;
    let state = package_state(config);
    if let Some(missing) = state.checks.iter().find(|c| c.required && !c.ok) {
        return Err(t!(
            "Falta: {} — {}",
            "Missing: {} — {}",
            missing.label,
            missing.detail
        ));
    }
    let root = config.engine_root().ok_or_else(|| {
        t!(
            "Pacote do motor não encontrado.",
            "Engine package not found."
        )
    })?;
    prepare_data_dir()?;
    let args = play_args(config, &root);
    let (mut cmd, env) = command(config, &root, &args)?;
    let (log, file) = open_log(&root, &env, &args, "jogo")?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(file).stderr(err);
    let child = cmd
        .spawn()
        .map_err(|e| t!("Iniciando o PowerShell: {e}", "Starting PowerShell: {e}"))?;
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Running {
        child,
        kind: Kind::Play,
        log: log.clone(),
        started: Instant::now(),
    });
    Ok(log.display().to_string())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// `shaders`, `pipelines` ou `info`.
    stage: &'static str,
    done: u64,
    total: u64,
    line: String,
}

/// `PREPARE_AMD.ps1`: traduz os shaders e compila os pipelines que o jogo já usou, sem o
/// jogo aberto. O script não mostra a contagem: a interface recebe as linhas dele.
pub fn prepare(app: AppHandle, config: &Config) -> Result<String, String> {
    ensure_idle()?;
    let root = config.engine_root().ok_or_else(|| {
        t!(
            "Pacote do motor não encontrado.",
            "Engine package not found."
        )
    })?;
    if config.game_dir.is_empty()
        || !Path::new(&config.game_dir)
            .join("game_scarlett_master.exe")
            .is_file()
    {
        return Err(t!(
            "Escolha a pasta do jogo antes de preparar os shaders.",
            "Choose the game folder before preparing the shaders."
        ));
    }
    prepare_data_dir()?;
    let args = prepare_args(config, &root);
    let (mut cmd, env) = command(config, &root, &args)?;
    let (log, file) = open_log(&root, &env, &args, "preparo")?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(err);
    let mut child = cmd
        .spawn()
        .map_err(|e| t!("Iniciando o PowerShell: {e}", "Starting PowerShell: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| t!("sem saída do script", "no output from the script"))?;
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Running {
        child,
        kind: Kind::Prepare,
        log: log.clone(),
        started: Instant::now(),
    });

    std::thread::spawn(move || {
        let mut file = file;
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = writeln!(file, "{line}");
            if !line.trim().is_empty() {
                let _ = app.emit(
                    "prepare-progress",
                    Progress {
                        stage: "info",
                        done: 0,
                        total: 0,
                        line,
                    },
                );
            }
        }
    });
    Ok(log.display().to_string())
}

/// Fecha o que o launcher abriu: o script e o motor que ele iniciou.
pub fn stop() -> Result<(), String> {
    let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(r) = running.as_mut() else {
        return Err(t!(
            "O motor não está aberto pelo launcher.",
            "The engine is not open from the launcher."
        ));
    };
    // /T fecha a árvore inteira: o pwsh e o victory-amd.exe que ele abriu.
    let mut kill = Command::new("taskkill");
    kill.args(["/PID", &r.child.id().to_string(), "/T", "/F"]);
    #[cfg(windows)]
    kill.creation_flags(CREATE_NO_WINDOW);
    if kill.status().is_ok_and(|s| s.success()) {
        Ok(())
    } else {
        r.child
            .kill()
            .map_err(|e| t!("Fechando o motor: {e}", "Closing the engine: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config {
            game_dir: r"D:\jogo".into(),
            ..Config::default()
        }
    }

    fn after<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1).map(String::as_str)
    }

    #[test]
    fn play_uses_the_package_script_and_our_folders() {
        let args = play_args(&config(), Path::new(r"C:\KOWALSKI"));
        assert!(after(&args, "-File").is_some_and(|f| f.ends_with(r"scripts\PLAY_AMD.ps1")));
        assert_eq!(after(&args, "-GameDirectory"), Some(r"D:\jogo"));
        assert_eq!(after(&args, "-Console"), Some("series-s"));
        for flag in ["-DataDirectory", "-CacheDirectory", "-LogDirectory"] {
            let dir = after(&args, flag).unwrap_or_default().to_ascii_lowercase();
            assert!(dir.contains("kowalski"), "{flag} = {dir}");
            assert!(!dir.contains("victorybogdy"), "{flag} = {dir}");
        }
        assert!(after(&args, "-CacheDirectory").is_some_and(|d| d.ends_with("bogdy-cache")));
    }

    #[test]
    fn play_and_prepare_see_the_same_switches_and_cache() {
        let c = config();
        let root = Path::new(r"C:\KOWALSKI");
        let (play, prep) = (play_args(&c, root), prepare_args(&c, root));
        for flag in ["-DataDirectory", "-CacheDirectory", "-GameDirectory"] {
            assert_eq!(after(&play, flag), after(&prep, flag), "{flag}");
        }
        let env = environment(&c);
        assert!(env.contains(&("VICTORY_LAUNCHER_SWITCHES".into(), LAUNCHER_SWITCHES.into())));
        assert!(env.contains(&("VICTORY_NO_AUTO_DEPS".into(), "1".into())));
        assert!(!env.iter().any(|(k, _)| k == "BOGDY_MODS_DIR"));
    }

    #[test]
    fn mods_on_points_the_engine_at_the_players_folder() {
        let c = Config {
            mods: true,
            ..config()
        };
        let env = environment(&c);
        assert!(env
            .iter()
            .any(|(k, v)| k == "BOGDY_MODS_DIR" && v.ends_with("mods")));
        assert!(!env.iter().any(|(k, _)| k == "BOGDY_NO_MODS"));
    }

    #[test]
    fn reads_the_build_id_in_the_engine() {
        let bytes = b"\0\0BOGDY-BUILD-ID:kowalski-24f5e61;\0rest";
        assert_eq!(build_id_in(bytes).as_deref(), Some("kowalski-24f5e61"));
        assert_eq!(build_id_in(b"nothing here"), None);
    }
}
