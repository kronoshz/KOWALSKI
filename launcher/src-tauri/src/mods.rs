//! Os mods do jogo: os `.dll` e `.asi` que o motor carrega antes do jogo
//! começar (`apps/bogdy/src/mods.rs` do motor).
//!
//! A pasta dos mods do jogador é `%LOCALAPPDATA%\kowalski\mods`, que o motor
//! recebe em `BOGDY_MODS_DIR` quando os mods estão ligados. A `mods\` ao lado
//! do `victory-amd.exe` também é lida pelo motor, mas fica no pacote (em Arquivos de
//! Programas, depois do setup): o launcher só a mostra. Um nome de arquivo
//! que aparece nas duas vale o da pasta do jogador (o motor pula o repetido).
//!
//! Desligar um mod é renomeá-lo para `<nome>.off`, a convenção do launcher do
//! mothercore (GPL-3.0): o motor só carrega `.dll` e `.asi`, e o arquivo fica
//! onde estava, inteiro. Nada aqui apaga arquivo.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

/// `%LOCALAPPDATA%\kowalski\mods`.
pub fn dir() -> PathBuf {
    crate::config::base_dir().join("mods")
}

/// Extensões que podem ser copiadas para a pasta: os mods e os arquivos de
/// configuração que costumam vir com eles.
const ACCEPTED: &[&str] = &["dll", "asi", "ini", "json", "toml", "txt", "cfg", "xml"];

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModFile {
    /// O nome sem o `.off`.
    pub name: String,
    /// O nome do arquivo como está na pasta.
    pub file: String,
    /// `user` (a pasta do jogador) ou `package` (a `mods\` do pacote).
    pub place: &'static str,
    /// `dll`, `asi` ou `other` (configuração, texto: o motor não carrega).
    pub kind: &'static str,
    pub on: bool,
    pub size: u64,
    /// Um arquivo de mesmo nome numa pasta lida antes ganha deste.
    pub shadowed: bool,
}

/// O nome sem `.off`, o tipo e se está ligado.
fn classify(file: &str) -> (String, &'static str, bool) {
    let lower = file.to_ascii_lowercase();
    let (name, on) = match lower.strip_suffix(".off") {
        Some(_) => (file[..file.len() - 4].to_owned(), false),
        None => (file.to_owned(), true),
    };
    let ext = Path::new(&name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let kind = match ext.as_str() {
        "dll" => "dll",
        "asi" => "asi",
        _ => "other",
    };
    (name, kind, on)
}

fn read(folder: &Path, place: &'static str, seen: &mut HashSet<String>) -> Vec<ModFile> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<ModFile> = entries
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok().filter(|m| m.is_file())?;
            let file = e.file_name().to_string_lossy().into_owned();
            let (name, kind, on) = classify(&file);
            Some(ModFile { name, file, place, kind, on, size: meta.len(), shadowed: false })
        })
        .collect();
    files.sort_by_key(|f| f.name.to_ascii_lowercase());
    // Como o motor: o mesmo nome de arquivo numa pasta lida depois é pulado.
    for f in files.iter_mut().filter(|f| f.on && f.kind != "other") {
        if !seen.insert(f.name.to_ascii_lowercase()) {
            f.shadowed = true;
        }
    }
    files
}

fn list_in(user: &Path, package: Option<&Path>) -> Vec<ModFile> {
    let mut seen = HashSet::new();
    let mut all = read(user, "user", &mut seen);
    if let Some(package) = package.filter(|p| *p != user) {
        all.extend(read(package, "package", &mut seen));
    }
    all
}

/// Os arquivos da pasta do jogador e, se houver, os da `mods\` do pacote.
pub fn list(package_root: Option<&Path>) -> Vec<ModFile> {
    let package = package_root.map(|r| r.join("mods"));
    list_in(&dir(), package.as_deref())
}

/// Um nome de arquivo simples, sem pasta.
fn plain(file: &str) -> Result<(), String> {
    if file.is_empty() || file.contains(['/', '\\', ':']) || file == "." || file == ".." {
        return Err(t!("Nome de arquivo inválido: {}", "Invalid file name: {}", file));
    }
    Ok(())
}

fn add_in(folder: &Path, paths: &[String]) -> Result<Vec<String>, String> {
    let mut added = Vec::new();
    let mut refused = Vec::new();
    for path in paths {
        let source = Path::new(path);
        let Some(file) = source.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            refused.push(path.clone());
            continue;
        };
        let ext = source
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if !source.is_file() || !ACCEPTED.contains(&ext.as_str()) {
            refused.push(t!("{} (tipo não aceito)", "{} (type not accepted)", file));
            continue;
        }
        let target = folder.join(&file);
        if target.exists() || folder.join(format!("{file}.off")).exists() {
            refused.push(t!("{} (já existe na pasta)", "{} (already in the folder)", file));
            continue;
        }
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        fs::copy(source, &target).map_err(|e| format!("{file}: {e}"))?;
        added.push(file);
    }
    if added.is_empty() && !refused.is_empty() {
        return Err(t!("Nenhum arquivo copiado: {}", "No file copied: {}", refused.join(", ")));
    }
    Ok(added)
}

/// Copia `paths` para a pasta do jogador. Não sobrescreve: um nome que já
/// existe (ligado ou desligado) é recusado.
pub fn add(paths: &[String]) -> Result<Vec<String>, String> {
    add_in(&dir(), paths)
}

fn set_on_in(folder: &Path, file: &str, on: bool) -> Result<String, String> {
    plain(file)?;
    let (name, kind, now) = classify(file);
    if kind == "other" {
        return Err(t!(
            "{} não é um mod que o motor carrega (só .dll e .asi).",
            "{} is not a mod the engine loads (only .dll and .asi).",
            file
        ));
    }
    if now == on {
        return Ok(file.to_owned());
    }
    let to = if on { name } else { format!("{file}.off") };
    let (from_path, to_path) = (folder.join(file), folder.join(&to));
    if !from_path.is_file() {
        return Err(t!("{} não está na pasta de mods.", "{} is not in the mods folder.", file));
    }
    if to_path.exists() {
        return Err(t!("Já existe {} na pasta.", "{} already exists in the folder.", to));
    }
    fs::rename(&from_path, &to_path).map_err(|e| e.to_string())?;
    Ok(to)
}

/// Liga (`on`) ou desliga um mod da pasta do jogador, pelo nome do arquivo.
pub fn set_on(file: &str, on: bool) -> Result<String, String> {
    set_on_in(&dir(), file, on)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("kowalski-mods-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_kinds_and_the_off_suffix() {
        assert_eq!(classify("ViceHook.dll"), ("ViceHook.dll".into(), "dll", true));
        assert_eq!(classify("fps.ASI.off"), ("fps.ASI".into(), "asi", false));
        assert_eq!(classify("fps.ini"), ("fps.ini".into(), "other", true));
    }

    #[test]
    fn adding_copies_without_overwriting_and_toggling_renames() {
        let src = scratch("src");
        let dst = scratch("dst");
        fs::write(src.join("a.asi"), b"x").unwrap();
        fs::write(src.join("b.exe"), b"x").unwrap();
        let added = add_in(&dst, &[src.join("a.asi").display().to_string(), src.join("b.exe").display().to_string()]).unwrap();
        assert_eq!(added, vec!["a.asi".to_string()]);
        assert!(add_in(&dst, &[src.join("a.asi").display().to_string()]).is_err(), "no overwrite");
        assert_eq!(set_on_in(&dst, "a.asi", false).unwrap(), "a.asi.off");
        assert!(dst.join("a.asi.off").is_file() && !dst.join("a.asi").exists());
        assert!(add_in(&dst, &[src.join("a.asi").display().to_string()]).is_err(), "no copy over an off mod");
        assert_eq!(set_on_in(&dst, "a.asi.off", true).unwrap(), "a.asi");
        assert!(set_on_in(&dst, "..\\x.dll", true).is_err());
        let _ = fs::remove_dir_all(&src);
        let _ = fs::remove_dir_all(&dst);
    }

    #[test]
    fn a_name_in_the_users_folder_shadows_the_packages() {
        let user = scratch("user");
        let package = scratch("package");
        fs::write(user.join("m.dll"), b"1").unwrap();
        fs::write(package.join("M.dll"), b"22").unwrap();
        fs::write(package.join("n.dll.off"), b"3").unwrap();
        let all = list_in(&user, Some(&package));
        assert_eq!(all.len(), 3);
        assert!(!all[0].shadowed && all[0].place == "user");
        assert!(all[1].shadowed && all[1].place == "package");
        assert!(!all[2].on && !all[2].shadowed);
        let _ = fs::remove_dir_all(&user);
        let _ = fs::remove_dir_all(&package);
    }
}
