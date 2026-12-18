//! Onde o KOWALSKI guarda as coisas e a configuração do launcher.
//!
//! Tudo fica em `%LOCALAPPDATA%\kowalski` (dados e saves, cache, logs, `jogo.txt`).
//! Nunca lê nem escreve na área do VIctory Bogdy original (`%LOCALAPPDATA%\VIctoryBogdy`)
//! nem na de outros projetos da mesma linhagem.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// `%LOCALAPPDATA%\kowalski`.
pub fn base_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("kowalski")
}

/// Saves e o `settings.ini` do menu F10 (`-DataDirectory` do `PLAY_AMD.ps1`).
pub fn data_dir() -> PathBuf {
    base_dir().join("data")
}

/// Os logs do motor (`-LogDirectory`). Os do próprio launcher ficam em `logs\launcher`.
pub fn logs_dir() -> PathBuf {
    base_dir().join("logs")
}

/// O cache de shaders e pipelines (`-CacheDirectory`). O script só aceita uma pasta
/// chamada `bogdy-cache`.
pub fn cache_dir() -> PathBuf {
    base_dir().join("bogdy-cache")
}

/// A pasta do jogo que o launcher lembra.
fn game_file() -> PathBuf {
    base_dir().join("jogo.txt")
}

fn config_file() -> PathBuf {
    base_dir().join("launcher.json")
}

/// O que o jogador escolhe no launcher. O resto das opções fica no `settings.ini` do jogo.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    /// Pasta do pacote, a que tem o `victory-amd.exe`. Vazia: a do launcher.
    pub engine_dir: String,
    /// Pasta do jogo (com `game_scarlett_master.exe`). Espelhada em `jogo.txt`.
    pub game_dir: String,
    /// `series-s` ou `series-x` (`-Console`). O modo de imagem do F10, quando escolhido,
    /// vale mais: o `PLAY_AMD.ps1` troca o console pelo dele.
    pub console: String,
    /// Procurar atualizações no GitHub ao abrir.
    pub check_updates: bool,
    /// Idioma da interface: `pt-BR` ou `en`. Sem valor, o do Windows.
    pub language: String,
    /// O último preset gráfico aplicado (`ultra`, `alto`, `medio`, `baixo`); vazio: nenhum.
    pub preset: String,
    /// Ray tracing no mínimo do jogo (o launcher não desliga o RT nas placas AMD).
    pub rt_minimum: bool,
    /// Carregar os mods (`.dll`/`.asi`) da pasta de mods ao abrir o jogo.
    pub mods: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            engine_dir: String::new(),
            game_dir: String::new(),
            console: "series-s".into(),
            // Ainda não há repositório público do KOWALSKI.
            check_updates: false,
            language: crate::lang::detect().into(),
            preset: String::new(),
            rt_minimum: false,
            mods: false,
        }
    }
}

pub const CONSOLES: &[&str] = &["series-s", "series-x"];

/// O motor do pacote.
pub const ENGINE_EXE: &str = "victory-amd.exe";

impl Config {
    pub fn load() -> Self {
        let mut config: Config = fs::read(config_file())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        if config.game_dir.is_empty() {
            if let Ok(text) = fs::read_to_string(game_file()) {
                config.game_dir = text.trim().trim_matches('"').to_owned();
            }
        }
        config.sanitize();
        crate::lang::set(&config.language);
        config
    }

    /// Valores fora das listas voltam ao padrão: um arquivo editado à mão não vira
    /// um argumento que o script não espera.
    fn sanitize(&mut self) {
        let default = Config::default();
        if !CONSOLES.contains(&self.console.as_str()) {
            self.console = default.console;
        }
        if !self.preset.is_empty() && crate::presets::Tier::from_id(&self.preset).is_none() {
            self.preset.clear();
        }
        if !crate::lang::LANGUAGES.contains(&self.language.as_str()) {
            self.language = default.language;
        }
    }

    pub fn save(&mut self) -> Result<(), String> {
        self.sanitize();
        crate::lang::set(&self.language);
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        write_atomic(&config_file(), &bytes)?;
        if !self.game_dir.is_empty() {
            write_atomic(&game_file(), self.game_dir.as_bytes())?;
        }
        Ok(())
    }

    /// A pasta do pacote em uso: a escolhida, senão a do launcher.
    pub fn engine_root(&self) -> Option<PathBuf> {
        let chosen = (!self.engine_dir.is_empty()).then(|| PathBuf::from(&self.engine_dir));
        let beside = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_owned));
        [chosen, beside]
            .into_iter()
            .flatten()
            .find(|dir| dir.join(ENGINE_EXE).is_file())
    }
}

/// Grava num arquivo temporário ao lado e renomeia: nunca deixa um arquivo pela metade.
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| t!("caminho sem pasta", "path without a folder"))?;
    fs::create_dir_all(parent)
        .map_err(|e| t!("Criando {}: {e}", "Creating {}: {e}", parent.display()))?;
    let tmp = path.with_extension("tmp-kowalski");
    fs::write(&tmp, data).map_err(|e| t!("Gravando {}: {e}", "Writing {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        t!("Substituindo {}: {e}", "Replacing {}: {e}", path.display())
    })
}
