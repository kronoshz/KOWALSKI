//! Dependências de upscaling e de geração de quadros: AMD FSR, Intel XeSS e NVIDIA DLSS.
//!
//! O launcher só instala o que falta, e só a partir das páginas oficiais dos fabricantes
//! (GitHub da AMD, da Intel e da NVIDIA), numa pasta própria do usuário
//! (`%LOCALAPPDATA%\kowalski\runtimes\<pasta>`). Nunca mexe nos arquivos do pacote: se o pacote já
//! traz a dependência completa, é a do pacote que vale (`active_dir`).
//!
//! Cada download é conferido antes de valer: o SHA-256 do arquivo (ou do zip), fixado aqui no
//! código a partir do que o próprio fabricante publica ou do que foi comparado byte a byte com a
//! versão que o pacote já usa. Um arquivo que não bate é jogado fora. Os downloads usam o
//! `curl.exe` e o `tar.exe` que o Windows 10 e o 11 já trazem: nenhuma dependência nova.
//!
//! O DLSS (e o Streamline, de que a geração de quadros da NVIDIA depende) só funciona em placas
//! NVIDIA RTX. O KOWALSKI é para AMD: a entrada existe porque foi pedida, e a tela avisa.
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    time::Duration,
};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::config;

/// Um arquivo da dependência: o nome que vai para a pasta, onde ele está dentro do zip (vazio:
/// o mesmo nome), o tamanho esperado e, quando se sabe, o SHA-256.
struct Item {
    name: &'static str,
    zip_path: &'static str,
    size: u64,
    sha256: Option<&'static str>,
}

enum Source {
    /// Arquivos soltos num endereço fixo (`base` + nome).
    Files { base: &'static str },
    /// Um zip só; `sha256` é o do zip inteiro, como o GitHub o publica na release.
    Zip {
        url: &'static str,
        size: u64,
        sha256: &'static str,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gpu {
    /// Funciona em qualquer placa que o motor aceita.
    Any,
    /// Só em placas NVIDIA RTX.
    Nvidia,
}

struct Component {
    id: &'static str,
    title: &'static str,
    vendor: &'static str,
    version: &'static str,
    /// A pasta, dentro do pacote e dentro de `runtimes`.
    folder: &'static str,
    source: Source,
    items: &'static [Item],
    /// A página oficial da versão, para a pessoa ler a licença.
    page: &'static str,
    gpu: Gpu,
}

#[cfg(test)]
const FSR_COMMIT: &str = "7539ae8b6568ad29ed78a753404351daf3b5cca7";

static COMPONENTS: &[Component] = &[
    Component {
        id: "fsr",
        title: "AMD FSR",
        vendor: "AMD",
        version: "FidelityFX SDK 2.4.0",
        folder: "fsr",
        // Um commit fixo do repositório oficial: o endereço nunca passa a servir outro arquivo.
        source: Source::Files {
            base: "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/",
        },
        items: &[
            Item {
                name: "amd_fidelityfx_loader_dx12.dll",
                zip_path: "",
                size: 39_184,
                sha256: Some("e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb"),
            },
            Item {
                name: "amd_fidelityfx_upscaler_dx12.dll",
                zip_path: "",
                size: 57_664_272,
                sha256: Some("aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace"),
            },
            Item {
                name: "amd_fidelityfx_framegeneration_dx12.dll",
                zip_path: "",
                size: 29_679_376,
                sha256: Some("e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6"),
            },
        ],
        page: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/blob/7539ae8b6568ad29ed78a753404351daf3b5cca7/LICENSE.txt",
        gpu: Gpu::Any,
    },
    Component {
        id: "xess",
        title: "Intel XeSS",
        vendor: "Intel",
        version: "XeSS SDK 3.0.2",
        folder: "xess",
        source: Source::Zip {
            url: "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip",
            size: 76_839_749,
            sha256: "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990",
        },
        items: &[
            Item {
                name: "libxess.dll",
                zip_path: "bin/libxess.dll",
                size: 77_795_704,
                sha256: Some("251659dd84a3e84de67c886a4186e01f3eca49b00641906fe38bb6b807e5d5b7"),
            },
            Item {
                name: "libxess_fg.dll",
                zip_path: "bin/libxess_fg.dll",
                size: 22_957_432,
                sha256: Some("ec5e0c65e075570c6ede72618bb666d0be0c2e10b2ea9762c0fe8cb8e375ab27"),
            },
            Item {
                name: "libxell.dll",
                zip_path: "bin/libxell.dll",
                size: 415_368,
                sha256: Some("d2030dcd694fda8f2ec7e044b13e6db8f0b56d4ba9113a5efad334e3f3ded8c7"),
            },
            Item {
                name: "LICENSE.txt",
                zip_path: "LICENSE.txt",
                size: 4_194,
                sha256: Some("784be42c39a4a4d03cf85d88e15e59d75828fca773ce45b8dbfffbd7eaf208df"),
            },
        ],
        page: "https://github.com/intel/xess/blob/main/LICENSE.txt",
        gpu: Gpu::Any,
    },
    Component {
        id: "dlss",
        title: "NVIDIA DLSS",
        vendor: "NVIDIA",
        version: "Streamline SDK 2.14.16",
        folder: "dlss",
        source: Source::Zip {
            url: "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip",
            size: 276_016_170,
            sha256: "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b",
        },
        // O que o motor usa (`bogdy-gpu` `streamline.rs` e `dlss.rs`): o Streamline e os modelos
        // do DLSS, na versão de lançamento (`bin/x64`), nunca a de desenvolvimento.
        items: &[
            Item { name: "sl.interposer.dll", zip_path: "bin/x64/sl.interposer.dll", size: 652_928, sha256: None },
            Item { name: "sl.common.dll", zip_path: "bin/x64/sl.common.dll", size: 843_904, sha256: None },
            Item { name: "sl.dlss.dll", zip_path: "bin/x64/sl.dlss.dll", size: 422_016, sha256: None },
            Item { name: "sl.dlss_d.dll", zip_path: "bin/x64/sl.dlss_d.dll", size: 437_376, sha256: None },
            Item { name: "sl.dlss_g.dll", zip_path: "bin/x64/sl.dlss_g.dll", size: 637_056, sha256: None },
            Item { name: "sl.reflex.dll", zip_path: "bin/x64/sl.reflex.dll", size: 388_736, sha256: None },
            Item { name: "sl.pcl.dll", zip_path: "bin/x64/sl.pcl.dll", size: 360_064, sha256: None },
            Item { name: "nvngx_dlss.dll", zip_path: "bin/x64/nvngx_dlss.dll", size: 58_956_912, sha256: None },
            Item { name: "nvngx_dlssd.dll", zip_path: "bin/x64/nvngx_dlssd.dll", size: 48_343_664, sha256: None },
            Item { name: "nvngx_dlssg.dll", zip_path: "bin/x64/nvngx_dlssg.dll", size: 7_506_544, sha256: None },
            Item { name: "license.txt", zip_path: "license.txt", size: 1_591, sha256: None },
            Item { name: "nvngx_dlss.license.txt", zip_path: "bin/x64/nvngx_dlss.license.txt", size: 26_727, sha256: None },
        ],
        page: "https://github.com/NVIDIA-RTX/Streamline/blob/main/license.txt",
        gpu: Gpu::Nvidia,
    },
];

fn find(id: &str) -> Result<&'static Component, String> {
    COMPONENTS
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| t!("Dependência desconhecida: {id}", "Unknown dependency: {id}"))
}

// ---------- onde estão os arquivos ----------

/// `%LOCALAPPDATA%\kowalski\runtimes`.
fn runtimes_dir() -> PathBuf {
    config::base_dir().join("runtimes")
}

/// Todos os arquivos da dependência estão em `dir`, com o tamanho certo.
fn complete(c: &Component, dir: &Path) -> bool {
    c.items.iter().all(|i| {
        fs::metadata(dir.join(i.name))
            .map(|m| m.is_file() && m.len() == i.size)
            .unwrap_or(false)
    })
}

fn present_in(c: &Component, dir: &Path) -> usize {
    c.items
        .iter()
        .filter(|i| fs::metadata(dir.join(i.name)).map(|m| m.len() == i.size).unwrap_or(false))
        .count()
}

/// Onde o motor deve procurar a dependência: a pasta completa do pacote, senão a completa do
/// usuário; `None` se nenhuma está completa.
#[allow(dead_code)] // o motor do pacote procura as DLLs sozinho
pub fn active_dir(id: &str, root: &Path) -> Option<PathBuf> {
    let c = find(id).ok()?;
    resolve(c, Some(root), &runtimes_dir())
}

fn resolve(c: &Component, bundle_root: Option<&Path>, user_runtimes: &Path) -> Option<PathBuf> {
    let bundled = bundle_root.map(|r| r.join(c.folder));
    let user = user_runtimes.join(c.folder);
    bundled
        .filter(|d| complete(c, d))
        .or_else(|| complete(c, &user).then_some(user))
}

// ---------- o estado mostrado na tela ----------

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct JobView {
    /// "downloading", "verifying", "extracting", "done" ou "failed".
    phase: &'static str,
    done: u64,
    total: u64,
    /// "installed" ou "verified", quando terminou bem.
    outcome: Option<&'static str>,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepState {
    id: &'static str,
    title: &'static str,
    vendor: &'static str,
    version: &'static str,
    /// "bundled" (no pacote), "installed" (instalada pelo launcher), "partial" ou "missing".
    state: &'static str,
    path: Option<String>,
    files_present: usize,
    files_total: usize,
    download_mb: u64,
    /// De onde vem o download, para a pessoa ver.
    source_url: &'static str,
    licence_url: &'static str,
    nvidia_only: bool,
    job: Option<JobView>,
}

fn source_url(c: &Component) -> &'static str {
    match &c.source {
        Source::Files { base } => base,
        Source::Zip { url, .. } => url,
    }
}

fn download_bytes(c: &Component) -> u64 {
    match &c.source {
        Source::Files { .. } => c.items.iter().map(|i| i.size).sum(),
        Source::Zip { size, .. } => *size,
    }
}

fn state_of(c: &Component, bundle_root: Option<&Path>, user_runtimes: &Path) -> DepState {
    let bundled = bundle_root.map(|r| r.join(c.folder));
    let user = user_runtimes.join(c.folder);
    let (state, path, present) = if let Some(d) = bundled.as_ref().filter(|d| complete(c, d)) {
        ("bundled", Some(d.clone()), c.items.len())
    } else if complete(c, &user) {
        ("installed", Some(user), c.items.len())
    } else {
        let best = bundled
            .iter()
            .chain(std::iter::once(&user))
            .map(|d| (present_in(c, d), d.clone()))
            .max_by_key(|(n, _)| *n)
            .unwrap_or((0, user.clone()));
        if best.0 > 0 {
            ("partial", Some(best.1), best.0)
        } else {
            ("missing", None, 0)
        }
    };
    DepState {
        id: c.id,
        title: c.title,
        vendor: c.vendor,
        version: c.version,
        state,
        path: path.map(|p| p.display().to_string()),
        files_present: present,
        files_total: c.items.len(),
        download_mb: download_bytes(c).div_ceil(1_000_000),
        source_url: source_url(c),
        licence_url: c.page,
        nvidia_only: c.gpu == Gpu::Nvidia,
        job: jobs().lock().ok().and_then(|j| j.get(c.id).map(|job| job.view())),
    }
}

pub fn list(bundle_root: Option<&Path>) -> Vec<DepState> {
    let user = runtimes_dir();
    COMPONENTS.iter().map(|c| state_of(c, bundle_root, &user)).collect()
}

// ---------- tarefas em segundo plano ----------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Downloading,
    Verifying,
    Extracting,
    Done,
    Failed,
}

struct Job {
    phase: Phase,
    done: u64,
    total: u64,
    outcome: Option<&'static str>,
    error: Option<String>,
    cancel: Arc<AtomicBool>,
}

impl Job {
    fn new(total: u64) -> Self {
        Job {
            phase: Phase::Downloading,
            done: 0,
            total,
            outcome: None,
            error: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    fn active(&self) -> bool {
        !matches!(self.phase, Phase::Done | Phase::Failed)
    }

    fn view(&self) -> JobView {
        JobView {
            phase: match self.phase {
                Phase::Downloading => "downloading",
                Phase::Verifying => "verifying",
                Phase::Extracting => "extracting",
                Phase::Done => "done",
                Phase::Failed => "failed",
            },
            done: self.done,
            total: self.total,
            outcome: self.outcome,
            error: self.error.clone(),
        }
    }
}

fn jobs() -> &'static Mutex<HashMap<&'static str, Job>> {
    static JOBS: OnceLock<Mutex<HashMap<&'static str, Job>>> = OnceLock::new();
    JOBS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn update(id: &'static str, f: impl FnOnce(&mut Job)) {
    if let Ok(mut all) = jobs().lock() {
        if let Some(job) = all.get_mut(id) {
            f(job);
        }
    }
}

/// Começa a instalar `id` em segundo plano; a tela acompanha por `list`.
pub fn install(id: &str) -> Result<(), String> {
    let c = find(id)?;
    let cancel = start_job(c, download_bytes(c))?;
    std::thread::spawn(move || {
        let result = run_install(c, &cancel);
        finish(c, result, "installed");
    });
    Ok(())
}

/// A página da licença da dependência `id`: a única que a tela pode mandar abrir.
pub fn licence_page(id: &str) -> Result<&'static str, String> {
    find(id).map(|c| c.page)
}

/// Confere os arquivos que já estão no lugar (o tamanho e, onde se conhece, o SHA-256).
pub fn verify(id: &str, bundle_root: Option<&Path>) -> Result<(), String> {
    let c = find(id)?;
    let dir = resolve(c, bundle_root, &runtimes_dir()).ok_or_else(|| {
        t!(
            "{} não está instalada por completo.",
            "{} is not fully installed.",
            c.title
        )
    })?;
    let total: u64 = c.items.iter().map(|i| i.size).sum();
    let cancel = start_job(c, total)?;
    update(c.id, |j| j.phase = Phase::Verifying);
    std::thread::spawn(move || {
        let result = verify_dir(c, &dir, &cancel);
        finish(c, result, "verified");
    });
    Ok(())
}

pub fn cancel(id: &str) -> Result<(), String> {
    let c = find(id)?;
    update(c.id, |j| j.cancel.store(true, Ordering::Relaxed));
    Ok(())
}

fn start_job(c: &'static Component, total: u64) -> Result<Arc<AtomicBool>, String> {
    let mut all = jobs().lock().map_err(|_| "estado interno travado".to_owned())?;
    if all.get(c.id).is_some_and(Job::active) {
        return Err(t!("{} já está em andamento.", "{} is already running.", c.title));
    }
    let job = Job::new(total);
    let cancel = job.cancel.clone();
    all.insert(c.id, job);
    Ok(cancel)
}

fn finish(c: &'static Component, result: Result<(), String>, outcome: &'static str) {
    update(c.id, |j| match result {
        Ok(()) => {
            j.phase = Phase::Done;
            j.outcome = Some(outcome);
            j.done = j.total;
        }
        Err(e) => {
            j.phase = Phase::Failed;
            j.error = Some(e);
        }
    });
}

// ---------- download, conferência e instalação ----------

/// Só endereços oficiais, em HTTPS.
fn allowed_url(url: &str) -> bool {
    ["https://github.com/", "https://raw.githubusercontent.com/"]
        .iter()
        .any(|p| url.starts_with(p))
}

fn tool(name: &str) -> PathBuf {
    std::env::var_os("SystemRoot")
        .map(|r| PathBuf::from(r).join("System32").join(name))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(name))
}

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Baixa `url` para `dest`, contando os bytes em `done` enquanto o `curl` trabalha.
fn download(
    id: &'static str,
    url: &str,
    dest: &Path,
    before: u64,
    cancel: &AtomicBool,
) -> Result<(), String> {
    if !allowed_url(url) {
        return Err(t!("Endereço não permitido: {url}", "Address not allowed: {url}"));
    }
    let mut child = quiet(
        Command::new(tool("curl.exe"))
            .args(["--location", "--fail", "--silent", "--show-error"])
            .args(["--proto", "=https", "--proto-redir", "=https"])
            .args(["--retry", "3", "--connect-timeout", "20"])
            .arg("--output")
            .arg(dest)
            .arg(url)
            .stdout(Stdio::null())
            .stderr(Stdio::piped()),
    )
    .spawn()
    .map_err(|e| {
        t!(
            "Não consegui iniciar o curl do Windows: {e}",
            "Could not start Windows' curl: {e}"
        )
    })?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(dest);
            return Err(t!("Cancelado.", "Cancelled."));
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return Ok(());
                }
                let mut message = String::new();
                if let Some(mut err) = child.stderr.take() {
                    let _ = err.read_to_string(&mut message);
                }
                let _ = fs::remove_file(dest);
                return Err(t!(
                    "O download falhou: {}",
                    "The download failed: {}",
                    message.trim()
                ));
            }
            Ok(None) => {
                let got = fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
                update(id, |j| j.done = before + got);
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

fn sha256_of(path: &Path, cancel: &AtomicBool, mut progress: impl FnMut(u64)) -> Result<String, String> {
    let mut file = fs::File::open(path)
        .map_err(|e| t!("Abrindo {}: {e}", "Opening {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(t!("Cancelado.", "Cancelled."));
        }
        let n = file
            .read(&mut buf)
            .map_err(|e| t!("Lendo {}: {e}", "Reading {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        progress(n as u64);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn check_item(i: &Item, path: &Path, cancel: &AtomicBool, progress: impl FnMut(u64)) -> Result<(), String> {
    let size = fs::metadata(path)
        .map_err(|e| t!("{}: {e}", "{}: {e}", i.name))?
        .len();
    if size != i.size {
        return Err(t!(
            "{} tem {size} bytes; o esperado é {}.",
            "{} has {size} bytes; expected {}.",
            i.name,
            i.size
        ));
    }
    if let Some(expected) = i.sha256 {
        let got = sha256_of(path, cancel, progress)?;
        if got != expected {
            return Err(t!(
                "{} não bate com o SHA-256 oficial.",
                "{} does not match the official SHA-256.",
                i.name
            ));
        }
    }
    Ok(())
}

fn verify_dir(c: &'static Component, dir: &Path, cancel: &AtomicBool) -> Result<(), String> {
    let mut done = 0u64;
    for i in c.items {
        let base = done;
        check_item(i, &dir.join(i.name), cancel, |n| {
            done += n;
            update(c.id, |j| j.done = done.min(j.total));
        })?;
        done = base + i.size;
        update(c.id, |j| j.done = done.min(j.total));
    }
    Ok(())
}

fn run_install(c: &'static Component, cancel: &AtomicBool) -> Result<(), String> {
    let stage = config::base_dir().join("downloads").join(c.id);
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage)
        .map_err(|e| t!("Criando {}: {e}", "Creating {}: {e}", stage.display()))?;
    let result = install_into_stage(c, &stage, cancel);
    let _ = fs::remove_dir_all(&stage);
    result
}

/// Extrai só `entries` de `zip` para `out`, com o `tar` do Windows (que lê zip), mantendo as pastas.
fn extract(zip: &Path, out: &Path, entries: &[&str]) -> Result<(), String> {
    let mut tar = Command::new(tool("tar.exe"));
    tar.arg("-xf").arg(zip).arg("-C").arg(out);
    tar.args(entries);
    let output = quiet(&mut tar)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| {
            t!(
                "Não consegui iniciar o tar do Windows: {e}",
                "Could not start Windows' tar: {e}"
            )
        })?;
    if output.status.success() {
        return Ok(());
    }
    Err(t!(
        "Não consegui extrair o zip: {}",
        "Could not extract the zip: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    ))
}

fn install_into_stage(c: &'static Component, stage: &Path, cancel: &AtomicBool) -> Result<(), String> {
    // Onde os arquivos prontos ficam, antes de a pasta inteira trocar de lugar.
    let ready = stage.join("pronto");
    fs::create_dir_all(&ready).map_err(|e| e.to_string())?;
    match &c.source {
        Source::Files { base } => {
            let mut before = 0u64;
            for i in c.items {
                let part = stage.join(format!("{}.part", i.name));
                download(c.id, &format!("{base}{}", i.name), &part, before, cancel)?;
                before += i.size;
                update(c.id, |j| j.phase = Phase::Verifying);
                check_item(i, &part, cancel, |_| {})?;
                fs::rename(&part, ready.join(i.name)).map_err(|e| e.to_string())?;
                update(c.id, |j| j.phase = Phase::Downloading);
            }
        }
        Source::Zip { url, size, sha256 } => {
            let zip = stage.join("pacote.zip");
            download(c.id, url, &zip, 0, cancel)?;
            update(c.id, |j| j.phase = Phase::Verifying);
            let got = fs::metadata(&zip).map(|m| m.len()).unwrap_or(0);
            if got != *size {
                return Err(t!(
                    "O zip baixado tem {got} bytes; o esperado é {size}.",
                    "The downloaded zip has {got} bytes; expected {size}.",
                ));
            }
            if sha256_of(&zip, cancel, |_| {})? != *sha256 {
                return Err(t!(
                    "O zip baixado não bate com o SHA-256 que o fabricante publica.",
                    "The downloaded zip does not match the SHA-256 the vendor publishes."
                ));
            }
            update(c.id, |j| j.phase = Phase::Extracting);
            let out = stage.join("extraido");
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            let entries: Vec<&str> = c.items.iter().map(|i| i.zip_path).collect();
            extract(&zip, &out, &entries)?;
            for i in c.items {
                let from = out.join(i.zip_path);
                check_item(i, &from, cancel, |_| {})?;
                fs::rename(&from, ready.join(i.name)).map_err(|e| e.to_string())?;
            }
        }
    }
    let note = format!(
        "{} {}\r\nFonte: {}\r\nInstalado pelo launcher do KOWALSKI; conferido contra o SHA-256 fixado no código.\r\nLicença: {}\r\n",
        c.title,
        c.version,
        source_url(c),
        c.page
    );
    fs::write(ready.join("FONTE.txt"), note).map_err(|e| e.to_string())?;
    // A pasta inteira troca de lugar de uma vez: nunca fica uma instalação pela metade.
    let target = runtimes_dir().join(c.folder);
    fs::create_dir_all(runtimes_dir()).map_err(|e| e.to_string())?;
    if target.exists() {
        fs::remove_dir_all(&target)
            .map_err(|e| t!("Substituindo {}: {e}", "Replacing {}: {e}", target.display()))?;
    }
    fs::rename(&ready, &target)
        .map_err(|e| t!("Colocando {}: {e}", "Placing {}: {e}", target.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_download_comes_from_an_official_https_address() {
        for c in COMPONENTS {
            assert!(allowed_url(source_url(c)), "{}", c.id);
            assert!(allowed_url(c.page), "{}", c.id);
        }
        assert!(!allowed_url("http://github.com/x"));
        assert!(!allowed_url("https://github.com.evil.example/x"));
    }

    #[test]
    fn loose_files_are_pinned_to_a_hash_and_a_commit() {
        for c in COMPONENTS {
            let Source::Files { base } = &c.source else { continue };
            assert!(base.contains(FSR_COMMIT), "{}: o endereço tem de fixar o commit", c.id);
            for i in c.items {
                let hash = i.sha256.unwrap_or_else(|| panic!("{} sem SHA-256", i.name));
                assert_eq!(hash.len(), 64, "{}", i.name);
                assert!(hash.bytes().all(|b| b.is_ascii_hexdigit()), "{}", i.name);
            }
        }
    }

    #[test]
    fn zips_are_pinned_to_the_vendors_hash() {
        for c in COMPONENTS {
            if let Source::Zip { url, size, sha256 } = &c.source {
                assert_eq!(sha256.len(), 64, "{}", c.id);
                assert!(*size > 0 && url.ends_with(".zip"), "{}", c.id);
                assert!(c.items.iter().all(|i| !i.zip_path.is_empty()), "{}", c.id);
            }
        }
    }

    #[test]
    fn ids_folders_and_file_names_are_unique() {
        let mut ids: Vec<_> = COMPONENTS.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), COMPONENTS.len());
        let mut folders: Vec<_> = COMPONENTS.iter().map(|c| c.folder).collect();
        folders.sort_unstable();
        folders.dedup();
        assert_eq!(folders.len(), COMPONENTS.len());
        for c in COMPONENTS {
            let mut names: Vec<_> = c.items.iter().map(|i| i.name).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), c.items.len(), "{}", c.id);
        }
    }

    #[test]
    fn sha256_matches_the_standard_test_vector() {
        let dir = std::env::temp_dir().join("kowalski-deps-sha");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("abc.txt");
        fs::write(&file, b"abc").unwrap();
        let hash = sha256_of(&file, &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(hash, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let _ = fs::remove_dir_all(&dir);
    }

    static TINY: Component = Component {
        id: "tiny",
        title: "Tiny",
        vendor: "Test",
        version: "1",
        folder: "tiny",
        source: Source::Files { base: "https://github.com/x/" },
        items: &[
            Item { name: "a.dll", zip_path: "", size: 3, sha256: None },
            Item { name: "b.dll", zip_path: "", size: 2, sha256: None },
        ],
        page: "https://github.com/x/license",
        gpu: Gpu::Any,
    };

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kowalski-deps-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_bundle_wins_when_complete_and_the_users_folder_fills_in_when_not() {
        let root = scratch("root");
        let user = scratch("user");
        assert!(resolve(&TINY, Some(&root), &user).is_none());
        assert_eq!(state_of(&TINY, Some(&root), &user).state, "missing");

        // Só um arquivo do pacote: incompleto, não vale.
        fs::create_dir_all(root.join("tiny")).unwrap();
        fs::write(root.join("tiny/a.dll"), b"abc").unwrap();
        assert!(resolve(&TINY, Some(&root), &user).is_none());
        let s = state_of(&TINY, Some(&root), &user);
        assert_eq!((s.state, s.files_present), ("partial", 1));

        // Um arquivo do tamanho errado também não conta.
        fs::create_dir_all(user.join("tiny")).unwrap();
        fs::write(user.join("tiny/a.dll"), b"abc").unwrap();
        fs::write(user.join("tiny/b.dll"), b"xxx").unwrap();
        assert!(resolve(&TINY, Some(&root), &user).is_none());

        fs::write(user.join("tiny/b.dll"), b"xx").unwrap();
        assert_eq!(resolve(&TINY, Some(&root), &user), Some(user.join("tiny")));
        assert_eq!(state_of(&TINY, Some(&root), &user).state, "installed");

        // O pacote completo passa na frente da pasta do usuário.
        fs::write(root.join("tiny/b.dll"), b"xx").unwrap();
        assert_eq!(resolve(&TINY, Some(&root), &user), Some(root.join("tiny")));
        assert_eq!(state_of(&TINY, Some(&root), &user).state, "bundled");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&user);
    }

    /// Extrai de um zip feito na hora só os arquivos pedidos, nas pastas certas, e deixa o resto.
    #[test]
    #[cfg(windows)]
    fn extract_takes_only_the_named_entries_keeping_their_folders() {
        let src = scratch("zip-src");
        let out = scratch("zip-out");
        fs::create_dir_all(src.join("bin/x64")).unwrap();
        fs::write(src.join("bin/x64/keep.dll"), b"keep").unwrap();
        fs::write(src.join("bin/x64/skip.dll"), b"skip").unwrap();
        fs::write(src.join("license.txt"), b"mit").unwrap();
        let zip = src.join("pacote.zip");
        let made = Command::new(tool("tar.exe"))
            .args(["-a", "-c", "-f"])
            .arg(&zip)
            .arg("-C")
            .arg(&src)
            .args(["bin", "license.txt"])
            .output()
            .unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        extract(&zip, &out, &["bin/x64/keep.dll", "license.txt"]).unwrap();
        assert_eq!(fs::read(out.join("bin/x64/keep.dll")).unwrap(), b"keep");
        assert_eq!(fs::read(out.join("license.txt")).unwrap(), b"mit");
        assert!(!out.join("bin/x64/skip.dll").exists());
        assert!(extract(&zip, &out, &["bin/x64/missing.dll"]).is_err());
        let _ = fs::remove_dir_all(&src);
        let _ = fs::remove_dir_all(&out);
    }

    /// O caminho de download de verdade, com o menor arquivo oficial (39 KB): o endereço fixado no
    /// commit existe, o `curl` do Windows baixa e o SHA-256 fixado bate. Usa a rede.
    #[test]
    #[ignore]
    fn the_smallest_official_file_downloads_and_matches_its_hash() {
        let c = find("fsr").unwrap();
        let (Source::Files { base }, item) = (&c.source, &c.items[0]) else { panic!() };
        let dir = scratch("net");
        let dest = dir.join(item.name);
        download("fsr", &format!("{base}{}", item.name), &dest, 0, &AtomicBool::new(false)).unwrap();
        check_item(item, &dest, &AtomicBool::new(false), |_| {}).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    /// A pasta FSR e a do XeSS que o pacote traz hoje têm de passar pela mesma régua; roda onde há
    /// o pacote (`KOWALSKI_PACKAGE`), senão não faz nada.
    #[test]
    #[ignore]
    fn the_current_package_is_recognised_as_bundled() {
        let Some(root) = std::env::var_os("KOWALSKI_PACKAGE").map(PathBuf::from) else { return };
        for id in ["fsr", "xess"] {
            let c = find(id).unwrap();
            assert!(complete(c, &root.join(c.folder)), "{id}");
            verify_dir(c, &root.join(c.folder), &AtomicBool::new(false)).expect(id);
        }
    }
}
