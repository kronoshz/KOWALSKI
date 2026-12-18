//! O `settings.ini` do jogo (`data\7952987A\settings.ini`), o mesmo que o menu F10 grava.
//!
//! Portado do launcher do Sherex AMD 1.15.28 (`launcher/src-tauri/src/settings.rs`):
//! só as chaves alteradas são reescritas; comentários, seções, chaves desconhecidas e
//! edições do F10 ficam como estão. Valores fora da lista do motor são recusados.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::title_settings::{Page, Setting, Vendor, SETTINGS};

pub type Values = BTreeMap<String, String>;
pub const DEFAULT: &str = "default";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Definition {
    key: &'static str,
    label: &'static str,
    about: &'static str,
    choices: Vec<&'static str>,
    /// O valor que o motor usa quando a chave não está no arquivo, se ele disser.
    default_detail: Option<&'static str>,
    /// Efeito não verificado no código do jogo (seção `[untested]`).
    untested: bool,
    /// Muda só ao abrir o jogo de novo.
    needs_restart: bool,
}

/// Opções que o launcher não mostra, mesmo estando no F10. `host_ray_tracing` desliga o
/// ray tracing do host: nas placas AMD traçar uma cena vazia já travou a placa
/// (DEVICE_HUNG), então o launcher nunca oferece esse botão.
pub const HIDDEN: &[&str] = &["host_ray_tracing"];

/// As opções que o launcher mostra: as do menu F10 numa placa AMD, sem as só de leitura
/// (valores que o script de início dá) e sem [`HIDDEN`].
fn shown(def: &Setting) -> bool {
    !def.read_only() && def.in_menu(Vendor::Amd) && !HIDDEN.contains(&def.key)
}

/// As opções do arquivo que o launcher mostra, na ordem do menu F10.
pub fn definitions() -> Vec<Definition> {
    SETTINGS
        .iter()
        .filter(|def| shown(def))
        .map(|def| Definition {
            key: def.key,
            label: def.label,
            about: def.about,
            // Numa placa AMD o menu do jogo não oferece DLSS nem geração 3x/4x.
            choices: (0..def.choices.len())
                .filter(|&i| def.offers(i, Vendor::Amd))
                .map(|i| def.choices[i].text)
                .collect(),
            default_detail: def.target.layer_default(),
            untested: def.page == Page::Untested,
            needs_restart: matches!(def.when, crate::title_settings::When::Start(_)),
        })
        .collect()
}

/// As chaves de `definitions()`, as que o arquivo aceita.
#[cfg(test)]
pub fn definitions_keys() -> Vec<&'static str> {
    SETTINGS
        .iter()
        .filter(|def| shown(def))
        .map(|def| def.key)
        .collect()
}

/// As resoluções de saída que o motor aceita (a chave `resolution` do arquivo).
#[cfg(test)]
pub fn resolution_choices() -> Vec<&'static str> {
    SETTINGS
        .iter()
        .find(|def| matches!(def.target, crate::title_settings::Target::OutputSize { .. }))
        .map(|def| def.choices.iter().map(|c| c.text).collect())
        .unwrap_or_default()
}

pub fn path(data_dir: &Path) -> PathBuf {
    data_dir.join("7952987A").join("settings.ini")
}

fn entry(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.starts_with([';', '#', '[']) {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    Some((key.trim(), value.split([';', '#']).next()?.trim()))
}

fn parse_value(def: &Setting, value: &str) -> Option<&'static str> {
    if value.eq_ignore_ascii_case(DEFAULT) {
        return Some(DEFAULT);
    }
    def.choices
        .iter()
        .find(|choice| choice.text.eq_ignore_ascii_case(value))
        .or_else(|| {
            let number = value.parse::<f64>().ok()?;
            def.choices
                .iter()
                .find(|choice| (choice.value - number).abs() < 1e-4)
        })
        .map(|choice| choice.text)
}

fn parse(text: &str) -> Values {
    let mut values = Values::new();
    for (key, value) in text
        .trim_start_matches('\u{feff}')
        .lines()
        .filter_map(entry)
    {
        let Some(def) = SETTINGS
            .iter()
            .find(|def| !def.read_only() && def.key == key)
        else {
            continue;
        };
        let Some(value) = parse_value(def, value) else {
            continue;
        };
        if value == DEFAULT {
            values.remove(key);
        } else {
            values.insert(key.into(), value.into());
        }
    }
    values
}

fn read_optional(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(t!("Lendo {}: {e}", "Reading {}: {e}", path.display())),
    }
}

pub fn load(data_dir: &Path) -> Result<Values, String> {
    Ok(parse(&read_optional(&path(data_dir))?))
}

fn comment_only(line: &str) -> Option<String> {
    let (_, value) = line.split_once('=')?;
    let i = value.find([';', '#'])?;
    let leading = &line[..line.len() - line.trim_start().len()];
    Some(format!("{leading}{}", &value[i..]))
}

fn rewrite(text: &str, changes: &Values) -> Result<String, String> {
    let defs: HashMap<_, _> = SETTINGS.iter().map(|def| (def.key, def)).collect();
    for (key, value) in changes {
        let def = defs
            .get(key.as_str())
            .ok_or_else(|| t!("Opção desconhecida: {key}", "Unknown option: {key}"))?;
        if def.read_only() {
            return Err(t!(
                "{key} só se lê: o script de início dá esse valor",
                "{key} is read-only: the start script gives that value"
            ));
        }
        if value != DEFAULT && !def.choices.iter().any(|choice| choice.text == value) {
            return Err(t!(
                "Valor inválido para {}: {value}",
                "Invalid value for {}: {value}",
                def.label
            ));
        }
    }

    let (bom, source) = text
        .strip_prefix('\u{feff}')
        .map_or(("", text), |s| ("\u{feff}", s));
    let newline = if source.contains("\r\n") || source.is_empty() {
        "\r\n"
    } else {
        "\n"
    };
    let lines: Vec<_> = source.lines().collect();
    let last: HashMap<_, _> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| entry(line).map(|(key, _)| (key, i)))
        .collect();
    let mut explicit_defaults = HashSet::new();
    for (key, value) in lines.iter().filter_map(|line| entry(line)) {
        if let Some(value) = defs.get(key).and_then(|def| parse_value(def, value)) {
            if value == DEFAULT {
                explicit_defaults.insert(key);
            } else {
                explicit_defaults.remove(key);
            }
        }
    }

    let mut written = HashSet::new();
    let mut out = Vec::with_capacity(lines.len() + changes.len());
    for (i, line) in lines.into_iter().enumerate() {
        let Some((key, value)) = entry(line) else {
            out.push(line.to_owned());
            continue;
        };
        if !defs.contains_key(key) {
            out.push(line.to_owned());
            continue;
        }
        if let Some(new) = changes.get(key) {
            if new != DEFAULT && last.get(key) == Some(&i) {
                let (prefix, value) = line.split_once('=').unwrap_or((line, ""));
                let after_indent = value.trim_start();
                let whitespace = &value[..value.len() - after_indent.len()];
                let suffix = after_indent.find([';', '#']).map_or("", |pos| {
                    let start = after_indent[..pos].trim_end().len();
                    &after_indent[start..]
                });
                let suffix = if suffix.starts_with([';', '#']) {
                    format!(" {suffix}")
                } else {
                    suffix.to_owned()
                };
                out.push(format!("{prefix}={whitespace}{new}{suffix}"));
                written.insert(key);
            } else if let Some(comment) = comment_only(line) {
                out.push(comment);
            }
        } else if explicit_defaults.contains(key)
            || value.eq_ignore_ascii_case(DEFAULT)
        {
            if let Some(comment) = comment_only(line) {
                out.push(comment);
            }
        } else {
            out.push(line.to_owned());
        }
    }

    // As seções do arquivo, as mesmas do motor (`bogdy_hle::settings::file::section`).
    for (page, section) in [
        (Page::Picture, "picture"),
        (Page::Untested, "untested"),
        (Page::Textures, "textures"),
        (Page::RayTracing, "ray_tracing"),
        (Page::Controller, "controller"),
    ] {
        let additions: Vec<_> = SETTINGS
            .iter()
            .filter_map(|def| {
                let value = changes.get(def.key)?;
                (def.page == page && value != DEFAULT && !written.contains(def.key))
                    .then(|| format!("{} = {value}", def.key))
            })
            .collect();
        if additions.is_empty() {
            continue;
        }
        let header = format!("[{section}]");
        if let Some(start) = out
            .iter()
            .rposition(|line| line.trim().eq_ignore_ascii_case(&header))
        {
            let end = out[start + 1..]
                .iter()
                .position(|line| line.trim_start().starts_with('['))
                .map_or(out.len(), |next| start + 1 + next);
            let after = (start + 1..end)
                .rev()
                .find(|i| entry(&out[*i]).is_some())
                .unwrap_or(start);
            out.splice(after + 1..after + 1, additions);
        } else {
            if out.last().is_some_and(|line| !line.is_empty()) {
                out.push(String::new());
            }
            out.push(header);
            out.extend(additions);
        }
    }

    if out.is_empty() {
        return Ok(bom.to_owned());
    }
    Ok(format!("{bom}{}{newline}", out.join(newline)))
}

/// Grava as mudanças (`default` tira a chave) e devolve o arquivo como ficou.
pub fn save(data_dir: &Path, changes: &Values) -> Result<Values, String> {
    let path = path(data_dir);
    let before = read_optional(&path)?;
    let after = rewrite(&before, changes)?;
    if before != after || !path.exists() {
        crate::config::write_atomic(&path, after.as_bytes())?;
    }
    Ok(parse(&after))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_comments_sections_and_unknown_keys() {
        let original = concat!(
            "\u{feff}; header\r\n[picture]\r\n",
            "frame_rate = 40 ; cap\r\n",
            "frame_rate = 60 # active\r\n",
            "resolution = 1280x720 ; launch only\r\n",
            "upscaler_mode = 0.5\r\n",
            "newer_key = setting\r\n",
            "[untested]\r\n",
            "water_quality = high\r\n",
        );
        assert_eq!(parse(original)["upscaler_mode"], "performance");
        let edits = Values::from([
            ("frame_rate".into(), "30".into()),
            ("motion_blur".into(), "off".into()),
        ]);
        let updated = rewrite(original, &edits).unwrap();
        assert!(updated.starts_with("\u{feff}; header\r\n[picture]"));
        for kept in ["; cap", "# active", "; launch only", "newer_key = setting"] {
            assert!(updated.contains(kept), "{kept}");
        }
        // A resolução agora fica no arquivo, como no menu F10 do motor.
        assert!(updated.contains("resolution = 1280x720"));
        let loaded = parse(&updated);
        assert_eq!(loaded["frame_rate"], "30");
        assert_eq!(loaded["motion_blur"], "off");
        assert_eq!(loaded["water_quality"], "high");
        assert_eq!(rewrite(&updated, &edits).unwrap(), updated);
    }

    #[test]
    fn refuses_values_the_engine_does_not_offer() {
        assert!(rewrite("", &Values::from([("frame_rate".into(), "999".into())])).is_err());
        assert!(rewrite(
            "",
            &Values::from([("vram_target".into(), "90%".into())])
        )
        .is_err());
        assert!(rewrite("", &Values::from([("resolution".into(), "1920x1080".into())])).is_ok());
    }

    #[test]
    fn default_removes_the_key() {
        let text = "[picture]\r\nframe_rate = 30\r\n";
        let out = rewrite(text, &Values::from([("frame_rate".into(), DEFAULT.into())])).unwrap();
        assert!(!parse(&out).contains_key("frame_rate"));
    }

    #[test]
    fn new_options_go_to_their_own_sections() {
        let out = rewrite("[picture]\r\nframe_rate = 30\r\n", &Values::from([("anisotropy".into(), "16x".into())])).unwrap();
        assert!(out.contains("[textures]\r\nanisotropy = 16x"), "{out}");
        assert_eq!(parse(&out)["anisotropy"], "16x");
    }

    #[test]
    fn amd_cards_are_not_offered_dlss() {
        let defs = definitions();
        let up = defs.iter().find(|d| d.key == "upscaler").expect("upscaler");
        assert!(!up.choices.contains(&"dlss"), "{:?}", up.choices);
        let fg = defs.iter().find(|d| d.key == "frame_generation").expect("frame_generation");
        assert!(!fg.choices.contains(&"3x") && !fg.choices.contains(&"4x"), "{:?}", fg.choices);
        let aniso = defs.iter().find(|d| d.key == "anisotropy").expect("anisotropy");
        assert!(aniso.choices.contains(&"16x"), "{:?}", aniso.choices);
    }

    #[test]
    fn the_launcher_never_offers_turning_host_ray_tracing_off() {
        let keys = definitions_keys();
        assert!(!keys.contains(&"host_ray_tracing"));
        assert!(keys.contains(&"anisotropy"));
        assert!(keys.contains(&"picture_mode"));
        // Linhas só de NVIDIA ficam de fora numa Radeon.
        assert!(!keys.contains(&"dlss_preset"));
    }

    #[test]
    fn resolution_list_comes_from_the_engine_table() {
        let choices = resolution_choices();
        assert!(choices.contains(&"1920x1080"));
        assert!(choices.contains(&"1280x720"));
    }
}
