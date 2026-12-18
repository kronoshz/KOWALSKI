#[macro_use]
mod lang;
mod background;
mod config;
mod deps;
mod dialog;
mod engine;
mod game_ini;
mod hardware;
mod mods;
mod vram_users;
mod presets;
mod sessions;
mod title_settings;

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::AppHandle;

use config::Config;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: &'static str,
    repository: &'static str,
    base_dir: String,
    logs_dir: String,
    data_dir: String,
    consoles: &'static [&'static str],
}

/// O repositório do projeto, onde as releases são procuradas.
/// Ainda sem repositório público: a procura de atualizações começa desligada (config.rs).
const REPOSITORY: &str = "kronoshz/KOWALSKI";

#[tauri::command]
fn deps_list() -> Vec<deps::DepState> {
    let config = Config::load();
    deps::list(config.engine_root().as_deref())
}

#[tauri::command]
fn deps_install(id: String) -> Result<(), String> {
    deps::install(&id)
}

#[tauri::command]
fn deps_verify(id: String) -> Result<(), String> {
    let config = Config::load();
    deps::verify(&id, config.engine_root().as_deref())
}

#[tauri::command]
fn deps_cancel(id: String) -> Result<(), String> {
    deps::cancel(&id)
}

#[tauri::command]
fn deps_open_licence(id: String) -> Result<(), String> {
    let url = deps::licence_page(&id)?;
    std::process::Command::new("explorer.exe")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Os bytes da imagem de fundo (vazio: nenhuma escolhida).
#[tauri::command]
fn background_get() -> tauri::ipc::Response {
    tauri::ipc::Response::new(background::get())
}

/// Abre o seletor de imagens; `false` se a pessoa cancelou.
#[tauri::command]
fn background_choose() -> Result<bool, String> {
    background::choose()
}

#[tauri::command]
fn background_clear() -> Result<(), String> {
    background::clear()
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        repository: REPOSITORY,
        base_dir: config::base_dir().display().to_string(),
        logs_dir: config::logs_dir().display().to_string(),
        data_dir: config::data_dir().display().to_string(),
        consoles: config::CONSOLES,
    }
}

#[tauri::command]
fn get_config() -> Config {
    Config::load()
}

#[tauri::command]
fn save_config(mut config: Config) -> Result<Config, String> {
    // O preset e o RT mínimo são gravados só pelos comandos deles, junto com o settings.ini:
    // uma tela com a configuração antiga não os desfaz.
    let disk = Config::load();
    config.preset = disk.preset;
    config.rt_minimum = disk.rt_minimum;
    config.save()?;
    Ok(config)
}

#[tauri::command]
fn package_state() -> engine::PackageState {
    engine::package_state(&Config::load())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HardwareReport {
    #[serde(flatten)]
    hardware: hardware::Hardware,
    disks: Vec<hardware::Disk>,
}

#[tauri::command]
async fn hardware() -> HardwareReport {
    let config = Config::load();
    let mut paths: Vec<PathBuf> = vec![config::base_dir()];
    if let Some(root) = config.engine_root() {
        paths.push(root);
    }
    if !config.game_dir.is_empty() {
        paths.push(PathBuf::from(&config.game_dir));
    }
    let refs: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
    HardwareReport {
        hardware: hardware::detect(),
        disks: hardware::disks(&refs),
    }
}

#[tauri::command]
async fn pick_folder(title: String, start: Option<String>) -> Option<String> {
    dialog::pick_folder(&title, start.as_deref())
}

/// Os mods da pasta do jogador e os da `mods\` do pacote.
#[tauri::command]
fn mods_list() -> Vec<mods::ModFile> {
    mods::list(Config::load().engine_root().as_deref())
}

/// Escolhe arquivos e os copia para a pasta de mods; devolve os nomes copiados
/// (vazio se a pessoa cancelar).
#[tauri::command]
async fn mods_add() -> Result<Vec<String>, String> {
    let picked = dialog::pick_files(
        &t!("Arquivos do mod", "Mod files"),
        ("Mods (.dll, .asi, .ini)", "*.dll;*.asi;*.ini;*.json;*.toml;*.txt;*.cfg;*.xml"),
    );
    if picked.is_empty() {
        return Ok(Vec::new());
    }
    mods::add(&picked)
}

/// Liga ou desliga um mod da pasta do jogador (renomeia para ou de `.off`).
#[tauri::command]
fn mods_set_on(file: String, on: bool) -> Result<String, String> {
    mods::set_on(&file, on)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GameSettings {
    path: String,
    definitions: Vec<game_ini::Definition>,
    values: game_ini::Values,
}

#[tauri::command]
fn game_settings() -> Result<GameSettings, String> {
    let data = config::data_dir();
    Ok(GameSettings {
        path: game_ini::path(&data).display().to_string(),
        definitions: game_ini::definitions(),
        values: game_ini::load(&data)?,
    })
}

#[tauri::command]
fn save_game_settings(changes: game_ini::Values) -> Result<game_ini::Values, String> {
    game_ini::save(&config::data_dir(), &changes)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetOption {
    key: &'static str,
    cost: presets::Cost,
    vram: bool,
    measured: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Excluded {
    key: &'static str,
    reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TierValues {
    id: &'static str,
    values: game_ini::Values,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetsInfo {
    recommended: presets::Recommendation,
    /// O preset aplicado por último, se algum.
    current: String,
    rt_minimum: bool,
    /// Os valores de cada preset para esta placa (para saber se o arquivo ainda bate).
    tiers: Vec<TierValues>,
    options: Vec<PresetOption>,
    excluded: Vec<Excluded>,
    rt_keys: Vec<&'static str>,
}

/// O jogo aberto, por aqui ou por fora: o `settings.ini` é dele enquanto roda.
fn game_open() -> bool {
    engine::game_open()
}

#[tauri::command]
async fn presets_info() -> PresetsInfo {
    let config = Config::load();
    let hw = hardware::detect();
    let vram = hw.vram_mb.unwrap_or(0);
    PresetsInfo {
        recommended: presets::recommend(&hw),
        current: config.preset.clone(),
        rt_minimum: config.rt_minimum,
        tiers: presets::TIERS
            .iter()
            .map(|t| TierValues {
                id: t.id(),
                values: presets::values(*t, vram, config.rt_minimum),
            })
            .collect(),
        options: presets::OPTIONS
            .iter()
            .map(|o| PresetOption {
                key: o.key,
                cost: o.cost,
                vram: o.vram,
                measured: o.measured,
            })
            .collect(),
        excluded: presets::EXCLUDED
            .iter()
            .map(|(key, pt, en)| Excluded {
                key,
                reason: if lang::english() { (*en).into() } else { (*pt).into() },
            })
            .collect(),
        rt_keys: presets::RT_MINIMUM.iter().map(|(k, _)| *k).collect(),
    }
}

/// Grava no `settings.ini` os valores de um preset para esta placa.
#[tauri::command]
async fn apply_preset(tier: String) -> Result<game_ini::Values, String> {
    if game_open() {
        return Err(t!(
            "Com o jogo aberto, o settings.ini é dele. Feche o jogo ou mude pelo F10.",
            "With the game open, settings.ini belongs to it. Close the game or change it in F10."
        ));
    }
    let tier = presets::Tier::from_id(&tier)
        .ok_or_else(|| t!("Preset desconhecido: {tier}", "Unknown preset: {tier}"))?;
    let mut config = Config::load();
    let vram = hardware::detect().vram_mb.unwrap_or(0);
    let values = presets::values(tier, vram, config.rt_minimum);
    let saved = game_ini::save(&config::data_dir(), &values)?;
    config.preset = tier.id().into();
    config.save()?;
    Ok(saved)
}

/// Liga ou desliga o "RT no mínimo". Desligar volta as opções de RT ao preset aplicado,
/// ou ao padrão do motor se nenhum preset foi aplicado.
#[tauri::command]
async fn set_rt_minimum(on: bool) -> Result<game_ini::Values, String> {
    if game_open() {
        return Err(t!(
            "Com o jogo aberto, o settings.ini é dele. Feche o jogo ou mude pelo F10.",
            "With the game open, settings.ini belongs to it. Close the game or change it in F10."
        ));
    }
    let mut config = Config::load();
    let changes: game_ini::Values = if on {
        presets::RT_MINIMUM
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    } else if let Some(tier) = presets::Tier::from_id(&config.preset) {
        let vram = hardware::detect().vram_mb.unwrap_or(0);
        let all = presets::values(tier, vram, false);
        presets::RT_MINIMUM
            .iter()
            .map(|(k, _)| ((*k).to_owned(), all[*k].clone()))
            .collect()
    } else {
        presets::RT_MINIMUM
            .iter()
            .map(|(k, _)| ((*k).to_owned(), game_ini::DEFAULT.to_owned()))
            .collect()
    };
    let saved = game_ini::save(&config::data_dir(), &changes)?;
    config.rt_minimum = on;
    config.save()?;
    Ok(saved)
}

/// Os outros programas que ocupam a memória de vídeo agora.
#[tauri::command]
async fn vram_users() -> vram_users::VramReport {
    vram_users::detect()
}

#[tauri::command]
fn play() -> Result<String, String> {
    engine::play(&Config::load())
}

#[tauri::command]
fn prepare(app: AppHandle) -> Result<String, String> {
    engine::prepare(app, &Config::load())
}

#[tauri::command]
fn stop() -> Result<(), String> {
    engine::stop()
}

#[tauri::command]
async fn status() -> engine::Status {
    engine::status()
}

#[tauri::command]
fn sessions() -> Vec<sessions::SessionEntry> {
    sessions::list()
}

#[tauri::command]
async fn analyze_session(path: Option<String>) -> Result<Option<sessions::Report>, String> {
    let path = match path {
        Some(p) => PathBuf::from(p),
        None => match sessions::latest_path() {
            Some(p) => p,
            None => return Ok(None),
        },
    };
    sessions::analyze(&path).map(Some)
}

/// Abre no Explorer uma das pastas do KOWALSKI (nada além delas).
#[tauri::command]
fn open_folder(which: String) -> Result<(), String> {
    let config = Config::load();
    let path = match which.as_str() {
        "logs" => config::logs_dir(),
        "data" => config::data_dir(),
        "base" => config::base_dir(),
        "mods" => {
            let dir = mods::dir();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            dir
        }
        "engine" => config.engine_root().ok_or_else(|| {
            t!(
                "Pacote do motor não encontrado.",
                "Engine package not found."
            )
        })?,
        "game" if !config.game_dir.is_empty() => PathBuf::from(&config.game_dir),
        _ => return Err(t!("Pasta desconhecida.", "Unknown folder.")),
    };
    if !path.is_dir() {
        return Err(t!(
            "A pasta {} não existe ainda.",
            "The folder {} does not exist yet.",
            path.display()
        ));
    }
    std::process::Command::new("explorer.exe")
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Abre no navegador uma página do repositório do projeto (só ela).
#[tauri::command]
fn open_repository_page(path: String) -> Result<(), String> {
    let path = path.trim_start_matches('/');
    if path.contains("..")
        || path
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '&' || c == '|' || c == '^')
    {
        return Err(t!("Endereço inválido.", "Invalid address."));
    }
    let url = format!("https://github.com/{REPOSITORY}/{path}");
    std::process::Command::new("explorer.exe")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Carregar a configuração já define o idioma das mensagens.
    let _ = Config::load();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_info,
            get_config,
            save_config,
            package_state,
            hardware,
            pick_folder,
            game_settings,
            save_game_settings,
            presets_info,
            apply_preset,
            set_rt_minimum,
            play,
            prepare,
            stop,
            status,
            sessions,
            analyze_session,
            open_folder,
            open_repository_page,
            mods_list,
            mods_add,
            mods_set_on,
            vram_users,
            deps_list,
            deps_install,
            deps_verify,
            deps_cancel,
            deps_open_licence,
            background_get,
            background_choose,
            background_clear
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o launcher KOWALSKI");
}
