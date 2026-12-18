//! O idioma das mensagens que o backend manda para a tela (português do Brasil ou inglês).
//!
//! Fica num valor global porque quase toda mensagem nasce longe da configuração; ele é
//! atualizado toda vez que a configuração é lida ou gravada (`Config::load`/`save`).

use std::sync::atomic::{AtomicBool, Ordering};

pub const LANGUAGES: &[&str] = &["pt-BR", "en"];

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set(language: &str) {
    ENGLISH.store(language == "en", Ordering::Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// O idioma da interface do Windows: português vira `pt-BR`, o resto `en`.
pub fn detect() -> &'static str {
    #[cfg(windows)]
    {
        // LANGID: os 10 bits de baixo são o idioma principal; 0x16 é o português.
        let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        if id & 0x3ff == 0x16 {
            return "pt-BR";
        }
    }
    "en"
}

/// `t!("Falta: {x}", "Missing: {x}")`: a frase no idioma escolhido.
#[macro_export]
macro_rules! t {
    ($pt:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::lang::english() { format!($en $(, $arg)*) } else { format!($pt $(, $arg)*) }
    };
}

/// 44509 → "44.509" (pt-BR) ou "44,509" (en).
pub fn thousands(n: u64) -> String {
    let sep = if english() { ',' } else { '.' };
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// 27.46 → "27,5" (pt-BR) ou "27.5" (en).
pub fn decimal(x: f32) -> String {
    let text = format!("{x:.1}");
    if english() {
        text
    } else {
        text.replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Um teste só: o idioma é global e os testes rodam em paralelo.
    #[test]
    fn numbers_follow_the_language() {
        set("pt-BR");
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(314), "314");
        assert_eq!(thousands(44509), "44.509");
        assert_eq!(thousands(1234567), "1.234.567");
        assert_eq!(decimal(27.46), "27,5");
        assert_eq!(t!("Falta {}", "Missing {}", 1), "Falta 1");
        set("en");
        assert_eq!(thousands(44509), "44,509");
        assert_eq!(decimal(27.46), "27.5");
        assert_eq!(t!("Falta {}", "Missing {}", 1), "Missing 1");
        set("pt-BR");
    }
}
