//! Os logs das sessões (`%LOCALAPPDATA%\kowalski\logs`) e o que dá para ler deles.
//!
//! O motor escreve a cada ~5 s uma linha `host: <fps> fps, <ms> ms/frame ... <draws> draws/frame;
//! dropped per frame: <n> without a host pipeline (<fila> being made)`. Dessas linhas sai o traço
//! da sessão: fps, a fila de pipelines e os desenhos descartados por falta de pipeline (as texturas
//! pretas). Janelas com mais de 1000 desenhos por quadro contam como "no mundo"; o resto é menu
//! ou tela de carregamento.

use std::{
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::config;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionEntry {
    file: String,
    path: String,
    /// `12/12 20:18`.
    when: String,
    variant: String,
    mode: String,
    size_kb: u64,
}

/// As sessões mais novas primeiro (o nome começa pela data).
pub fn list() -> Vec<SessionEntry> {
    let Ok(dir) = fs::read_dir(config::logs_dir()) else {
        return Vec::new();
    };
    let mut entries: Vec<_> = dir
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            // 20261216-152806-280-166018ca-runtime.log (o PLAY_AMD.ps1 dá o nome)
            let rest = name.strip_suffix("-runtime.log")?.to_owned();
            let mut parts = rest.splitn(3, '-');
            let (date, time) = (parts.next()?, parts.next()?);
            let time = time.get(..6)?;
            let (variant, mode) = (String::new(), String::new());
            if date.len() != 8 || time.len() != 6 {
                return None;
            }
            let when = format!(
                "{}/{} {}:{}",
                &date[6..8],
                &date[4..6],
                &time[0..2],
                &time[2..4]
            );
            Some(SessionEntry {
                path: e.path().display().to_string(),
                size_kb: e.metadata().map_or(0, |m| m.len() / 1024),
                file: name,
                when,
                variant,
                mode,
            })
        })
        .collect();
    entries.sort_by(|a, b| b.file.cmp(&a.file));
    entries.truncate(80);
    entries
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    /// Segundos desde o início da sessão.
    t: f32,
    fps: f32,
    draws: u32,
    dropped: f32,
    queue: u32,
    world: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// `ok`, `warn` ou `fault`.
    tone: &'static str,
    text: String,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    file: String,
    build: Option<String>,
    variant: Option<String>,
    mode: Option<String>,
    budget: Option<String>,
    console: Option<String>,
    preparation: bool,
    duration_s: u32,
    /// Do início até o jogo receber os controles (todos os pipelines da lista prontos).
    load_s: Option<u32>,
    pipelines_made: Option<u64>,
    manifest_skipped: Option<u64>,
    world_windows: u32,
    fps_median: Option<f32>,
    /// A pior janela de ~5 s no mundo (não é o 1% low: o motor só dá médias por janela).
    fps_worst: Option<f32>,
    queue_max: u32,
    queue_end: u32,
    dropped_max: f32,
    stalls: u32,
    warnings: u32,
    errors: u32,
    device_removed: bool,
    crash_cause: Option<String>,
    samples: Vec<Sample>,
    findings: Vec<Finding>,
}

fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `2026-12-12T23:01:35.423415Z` → segundos do dia.
fn time_of(line: &str) -> Option<f64> {
    let t = line.get(11..26)?;
    if line.as_bytes().get(10) != Some(&b'T') {
        return None;
    }
    let h: f64 = t.get(0..2)?.parse().ok()?;
    let m: f64 = t.get(3..5)?.parse().ok()?;
    let s: f64 = t
        .get(6..)?
        .trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()?;
    Some(h * 3600.0 + m * 60.0 + s)
}

fn number_after<T: std::str::FromStr>(line: &str, key: &str) -> Option<T> {
    let at = line.find(key)? + key.len();
    let digits: String = line[at..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    digits.parse().ok()
}

/// A linha de desempenho do host: `(fps, draws, dropped, fila)`.
fn host_sample(line: &str) -> Option<(f32, u32, f32, u32)> {
    let at = line.find("bogdy_gpu::host: ")? + "bogdy_gpu::host: ".len();
    let rest = &line[at..];
    let fps: f32 = rest.split_whitespace().next()?.parse().ok()?;
    if !rest.get(..40)?.contains(" fps,") {
        return None;
    }
    let draws_at = rest.find(" draws/frame")?;
    let draws: u32 = rest[..draws_at]
        .rsplit(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()?;
    let dropped: f32 = number_after(rest, "dropped per frame: ")?;
    let queue: u32 = number_after(rest, "without a host pipeline (")?;
    Some((fps, draws, dropped, queue))
}

/// As regras do diagnóstico de crash do `JOGAR-KOWALSKI.cmd` (as mesmas da release do Sherex AMD).
fn crash_cause(text: &str) -> Option<String> {
    let has = |any: &[&str]| any.iter().any(|p| text.contains(p));
    Some(if has(&["+0x19f4f58", "os error 1455", "paging file"]) {
        t!(
            "Faltou memória virtual do Windows (arquivo de paginação). Deixe o arquivo de paginação \"Gerenciado pelo sistema\" com 20 GB livres no disco e feche programas pesados.",
            "Windows ran out of virtual memory (paging file). Set the paging file to \"System managed\" with 20 GB free on the disk and close heavy programs."
        )
    } else if has(&["+0x2237178", "+0x2237320"]) {
        t!(
            "Falta ou está corrompido o appdata0.rpf: o game_scarlett_master.exe tem que estar na mesma pasta dos arquivos .rpf.",
            "appdata0.rpf is missing or corrupt: game_scarlett_master.exe has to be in the same folder as the .rpf files."
        )
    } else if has(&["+0x3e42541"]) {
        t!(
            "Falta o arquivo data\\ttdb\\graphics\\ttdb_graphics.ttpf na pasta do jogo.",
            "The file data\\ttdb\\graphics\\ttdb_graphics.ttpf is missing from the game folder."
        )
    } else if has(&["+0x1ce6e13", "+0x29defb1"]) {
        t!(
            "Um arquivo .rpf do jogo está corrompido ou incompleto: copie os arquivos do jogo de novo.",
            "A game .rpf file is corrupt or incomplete: copy the game files again."
        )
    } else if has(&["+0x2219650"]) {
        t!(
            "O perfil Series S não aceita o upscaler em Nativo/DLAA: use Qualidade ou Desempenho.",
            "The Series S profile does not accept the upscaler at Native/DLAA: use Quality or Performance."
        )
    } else if has(&["+0x2215c35", "+0x23cf683"]) {
        t!(
            "O jogo passou mais de 30 s compilando shaders na primeira vez: abra de novo (o que já compilou fica salvo).",
            "The game spent over 30 s compiling shaders the first time: open it again (what was compiled is kept)."
        )
    } else if has(&["enhanced barriers"]) {
        t!(
            "A placa ou o driver não têm as barreiras do DirectX 12 que o motor precisa: atualize o driver AMD.",
            "The card or driver lacks the DirectX 12 barriers the engine needs: update the AMD driver."
        )
    } else {
        return None;
    })
}

pub fn analyze(path: &Path) -> Result<Report, String> {
    // Só logs do KOWALSKI: nada fora da pasta de logs é lido.
    let logs = config::logs_dir();
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !logs
        .canonicalize()
        .is_ok_and(|dir| canonical.starts_with(dir))
    {
        return Err(t!(
            "Esse arquivo não é um log do KOWALSKI.",
            "That file is not a KOWALSKI log."
        ));
    }
    let file = fs::File::open(&canonical).map_err(|e| e.to_string())?;
    let mut r = Report {
        file: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ..Report::default()
    };

    let (mut first, mut last, mut day) = (None::<f64>, 0.0f64, 0.0f64);
    let mut tail: std::collections::VecDeque<String> =
        std::collections::VecDeque::with_capacity(400);
    let mut samples = Vec::new();
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let line = strip_ansi(&line);
        if r.build.is_none() {
            if let Some(at) = line.find("BOGDY-BUILD-ID:") {
                let id = &line[at + "BOGDY-BUILD-ID:".len()..];
                r.build = Some(id.split([';', '"', ' ']).next().unwrap_or("").to_owned());
            }
        }
        if r.variant.is_none() && line.starts_with("variante=") {
            for part in line.split_whitespace() {
                match part.split_once('=') {
                    Some(("variante", v)) => r.variant = Some(v.into()),
                    Some(("modo", v)) => r.mode = Some(v.into()),
                    Some(("stream-budget", v)) => r.budget = Some(v.into()),
                    _ => {}
                }
            }
        }
        if line.starts_with("lancador=") && line.contains("(preparo)") {
            r.preparation = true;
        }
        if r.console.is_none() {
            if let Some(rest) = line.strip_prefix("console ") {
                r.console = Some(rest.trim().to_owned());
            }
        }
        if let Some(t) = time_of(&line) {
            let mut t = t + day;
            if t + 3600.0 < last {
                day += 86400.0;
                t += 86400.0;
            }
            last = t;
            first.get_or_insert(t);
        }
        let since = first.map_or(0.0, |f| last - f);
        if line.contains(" WARN ") {
            r.warnings += 1;
        }
        if line.contains(" ERROR ") {
            r.errors += 1;
        }
        if line.contains("stall: no frame begun for") {
            r.stalls += 1;
        }
        let lower = line.to_ascii_lowercase();
        if lower.contains("device_removed")
            || lower.contains("device removed")
            || lower.contains("removed the device")
        {
            r.device_removed = true;
        }
        if line.contains("every queued one is made") {
            r.pipelines_made = number_after(&line, "made=");
            r.manifest_skipped = number_after(&line, "manifest_skipped=");
            r.load_s = Some(since as u32);
        }
        if let Some((fps, draws, dropped, queue)) = host_sample(&line) {
            samples.push(Sample {
                t: since as f32,
                fps,
                draws,
                dropped,
                queue,
                world: draws > 1000,
            });
        }
        if tail.len() == 400 {
            tail.pop_front();
        }
        tail.push_back(lower);
    }
    r.duration_s = first.map_or(0, |f| (last - f) as u32);
    let tail_text: String = tail
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    r.crash_cause = crash_cause(&tail_text);

    let world: Vec<&Sample> = samples.iter().filter(|s| s.world).collect();
    r.world_windows = world.len() as u32;
    if !world.is_empty() {
        let mut fps: Vec<f32> = world.iter().map(|s| s.fps).collect();
        fps.sort_by(f32::total_cmp);
        r.fps_median = Some(fps[fps.len() / 2]);
        r.fps_worst = fps.first().copied();
        r.queue_max = world.iter().map(|s| s.queue).max().unwrap_or(0);
        r.queue_end = world.last().map_or(0, |s| s.queue);
        r.dropped_max = world.iter().map(|s| s.dropped).fold(0.0, f32::max);
    } else if let Some(s) = samples.last() {
        r.queue_end = s.queue;
        r.queue_max = samples.iter().map(|s| s.queue).max().unwrap_or(0);
    }
    r.findings = findings(&r, &samples);
    r.samples = downsample(&samples, 320);
    Ok(r)
}

fn findings(r: &Report, samples: &[Sample]) -> Vec<Finding> {
    use crate::lang::{decimal, thousands};
    let mut out = Vec::new();
    let mut say = |tone, text: String| out.push(Finding { tone, text });
    if let Some(cause) = &r.crash_cause {
        say(
            "fault",
            t!(
                "Causa provável do fechamento: {cause}",
                "Likely cause of the crash: {cause}"
            ),
        );
    }
    if r.device_removed {
        say(
            "fault",
            t!(
                "O driver removeu o dispositivo (device removed): a placa parou de responder durante a sessão.",
                "The driver removed the device (device removed): the card stopped responding during the session."
            ),
        );
    }
    if r.world_windows == 0 {
        if let Some(s) = samples.last().filter(|s| s.queue > 1000) {
            let first = samples.iter().find(|s| s.queue > 0).copied().unwrap_or(*s);
            let rate = if s.t > first.t {
                (first.queue.saturating_sub(s.queue)) as f32 / (s.t - first.t)
            } else {
                0.0
            };
            let eta = if rate > 0.01 {
                let (rate, hours) = (decimal(rate), decimal(s.queue as f32 / rate / 3600.0));
                t!(
                    " No ritmo medido ({rate}/s), faltariam cerca de {hours} h.",
                    " At the measured rate ({rate}/s), about {hours} h would be left."
                )
            } else {
                String::new()
            };
            let queue = thousands(s.queue.into());
            say(
                "warn",
                t!(
                    "A sessão terminou sem chegar ao mundo, com {queue} pipelines ainda na fila de compilação.{eta} Preparar os shaders sem o jogo aberto faz isso com mais threads.",
                    "The session ended before reaching the world, with {queue} pipelines still queued for compilation.{eta} Preparing the shaders without the game open does this with more threads."
                ),
            );
        } else if !r.preparation {
            say(
                "warn",
                t!(
                    "A sessão não chegou ao mundo do jogo.",
                    "The session did not reach the game world."
                ),
            );
        }
    } else {
        if r.queue_end > 100 && r.queue_end + 20 >= r.queue_max {
            let (max, end) = (thousands(r.queue_max.into()), thousands(r.queue_end.into()));
            say(
                "fault",
                t!(
                    "No mundo, a fila de pipelines chegou a {max} e não esvaziou (terminou em {end}). Desenhos sem pipeline são descartados: é o que aparece como texturas pretas e mapa quebrado.",
                    "In the world, the pipeline queue reached {max} and did not drain (it ended at {end}). Draws without a pipeline are dropped: that is what shows as black textures and a broken map."
                ),
            );
        } else if r.dropped_max > 50.0 {
            let dropped = thousands(r.dropped_max.round() as u64);
            say(
                "warn",
                t!(
                    "Até {dropped} desenhos por quadro foram descartados enquanto pipelines compilavam; a fila esvaziou depois.",
                    "Up to {dropped} draws a frame were dropped while pipelines compiled; the queue drained afterwards."
                ),
            );
        } else {
            say(
                "ok",
                t!(
                    "Os pipelines acompanharam o jogo: a fila esvaziou no mundo.",
                    "The pipelines kept up with the game: the queue drained in the world."
                ),
            );
        }
        if let (Some(median), Some(worst)) = (r.fps_median, r.fps_worst) {
            let (m, w) = (decimal(median), decimal(worst));
            say(
                if median >= 28.0 { "ok" } else { "warn" },
                t!(
                    "No mundo: mediana de {m} fps, pior janela de 5 s com {w} fps (fps do motor, sem a geração de quadros).",
                    "In the world: median of {m} fps, worst 5 s window at {w} fps (engine fps, without frame generation)."
                ),
            );
        }
    }
    if r.stalls > 0 {
        let stalls = r.stalls;
        say(
            "warn",
            t!(
                "{stalls} travada(s) de 20 s ou mais sem quadro novo.",
                "{stalls} stall(s) of 20 s or more without a new frame."
            ),
        );
    }
    out
}

fn downsample(samples: &[Sample], max: usize) -> Vec<Sample> {
    if samples.len() <= max {
        return samples.to_vec();
    }
    let step = samples.len() as f32 / max as f32;
    (0..max)
        .map(|i| samples[(i as f32 * step) as usize])
        .collect()
}

pub fn latest_path() -> Option<PathBuf> {
    list().into_iter().next().map(|e| PathBuf::from(e.path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_host_line() {
        let line = "2026-12-12T23:20:45.1Z  INFO bogdy_gpu::host: 26.2 fps, 38.1 ms/frame (0.1 ms preparing: copies 0.0 ms 0.0 MB), 7967 draws/frame; dropped per frame: 481 without a host pipeline (314 being made), 456 indirect executions";
        let (fps, draws, dropped, queue) = host_sample(line).unwrap();
        assert_eq!((fps, draws, dropped, queue), (26.2, 7967, 481.0, 314));
    }

    #[test]
    fn strips_colour_codes_and_reads_time() {
        let line =
            strip_ansi("\u{1b}[2m2026-12-12T23:01:35.423415Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m x");
        assert!(line.starts_with("2026-12-12T23:01:35"));
        assert!((time_of(&line).unwrap() - (23.0 * 3600.0 + 60.0 + 35.423415)).abs() < 1e-3);
    }

    #[test]
    fn knows_the_paging_file_crash() {
        // Nos dois idiomas: outro teste troca o idioma global enquanto este roda.
        let cause = crash_cause("blah os error 1455 blah").unwrap();
        assert!(cause.contains("paginação") || cause.contains("paging file"));
        assert!(crash_cause("nothing here").is_none());
    }
}

#[cfg(test)]
mod real_logs {
    /// `cargo test -- --ignored --nocapture`: resume os logs reais desta máquina.
    #[test]
    #[ignore]
    fn summarize_real_logs() {
        for entry in super::list().into_iter().take(6) {
            let r = super::analyze(std::path::Path::new(&entry.path)).unwrap();
            println!(
                "{} build={:?} modo={:?} dur={}s load={:?} mundo={} fps={:?}/{:?} fila_max={} fila_fim={} descart={} stalls={} causa={:?}",
                entry.file, r.build, r.mode, r.duration_s, r.load_s, r.world_windows, r.fps_median, r.fps_worst,
                r.queue_max, r.queue_end, r.dropped_max, r.stalls, r.crash_cause
            );
            for f in &r.findings {
                println!("   [{}] {}", f.tone, f.text);
            }
        }
    }
}
