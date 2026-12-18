//! A imagem de fundo do launcher, escolhida pela própria pessoa.
//!
//! O launcher não traz imagem nenhuma de jogo: sem escolha, o fundo é um pôr do sol desfocado
//! desenhado em CSS. A imagem escolhida é copiada para `%LOCALAPPDATA%\kowalski\fundo` (a
//! original fica onde estava) e a tela a mostra desfocada e escurecida.
use std::{fs, path::PathBuf};

use crate::config;

/// O maior arquivo aceito: o fundo é lido inteiro para a memória da tela.
const MOST_BYTES: u64 = 24 * 1024 * 1024;

fn dir() -> PathBuf {
    config::base_dir().join("fundo")
}

/// O tipo da imagem pelos primeiros bytes (a extensão não prova nada).
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// A imagem guardada, se houver uma.
fn stored() -> Option<PathBuf> {
    fs::read_dir(dir())
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.file_stem().is_some_and(|s| s == "fundo"))
}

/// Os bytes da imagem guardada; vazio se não há (ou se deixou de ser uma imagem).
pub fn get() -> Vec<u8> {
    stored()
        .and_then(|p| fs::read(p).ok())
        .filter(|b| sniff(b).is_some())
        .unwrap_or_default()
}

/// Guarda a imagem em `source` como o fundo, no lugar da anterior.
pub fn set_from(source: &std::path::Path) -> Result<(), String> {
    let meta = fs::metadata(source)
        .map_err(|e| t!("Abrindo {}: {e}", "Opening {}: {e}", source.display()))?;
    if meta.len() > MOST_BYTES {
        return Err(t!(
            "A imagem passa de {} MB; escolha uma menor.",
            "The image is over {} MB; pick a smaller one.",
            MOST_BYTES / (1024 * 1024)
        ));
    }
    let bytes = fs::read(source)
        .map_err(|e| t!("Lendo {}: {e}", "Reading {}: {e}", source.display()))?;
    let kind = sniff(&bytes).ok_or_else(|| {
        t!(
            "Esse arquivo não é uma imagem PNG, JPG ou WebP.",
            "That file is not a PNG, JPG or WebP image."
        )
    })?;
    clear()?;
    config::write_atomic(&dir().join(format!("fundo.{kind}")), &bytes)
}

pub fn clear() -> Result<(), String> {
    if let Ok(entries) = fs::read_dir(dir()) {
        for entry in entries.filter_map(Result::ok) {
            fs::remove_file(entry.path())
                .map_err(|e| t!("Removendo o fundo: {e}", "Removing the background: {e}"))?;
        }
    }
    Ok(())
}

/// Abre o seletor de arquivos e guarda a imagem escolhida; `false` se a pessoa cancelou.
pub fn choose() -> Result<bool, String> {
    let picked = crate::dialog::pick_files(
        &t!("Escolha a imagem de fundo", "Choose the background image"),
        (
            &t!("Imagens", "Images"),
            "*.png;*.jpg;*.jpeg;*.webp",
        ),
    );
    match picked.first() {
        Some(path) => set_from(std::path::Path::new(path)).map(|()| true),
        None => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_comes_from_the_first_bytes_not_the_name() {
        assert_eq!(sniff(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0]), Some("png"));
        assert_eq!(sniff(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpg"));
        assert_eq!(sniff(b"RIFF\x10\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(sniff(b"MZ\x90\0 not an image"), None);
        assert_eq!(sniff(b"RIFF\x10\0\0\0WAVEfmt "), None);
        assert_eq!(sniff(&[]), None);
    }

    #[test]
    fn a_file_that_is_not_an_image_is_refused_even_with_an_image_name() {
        let dir = std::env::temp_dir().join(format!("kowalski-bg-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("foto.png");
        fs::write(&fake, b"MZ this is an executable").unwrap();
        assert!(set_from(&fake).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
