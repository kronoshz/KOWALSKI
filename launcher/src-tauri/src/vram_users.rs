//! Os outros programas que ocupam a memória de vídeo (VRAM) antes do jogo abrir.
//!
//! O Windows dá ao jogo um orçamento de VRAM que é o total da placa menos o que
//! os outros programas já usam. Nos logs de 14/12 (RX 7600, 8 GB), as sessões
//! em que o motor ficou abaixo desse orçamento rodaram a 25–30 fps; a que passou
//! dele em 0,2 a 0,7 GB caiu para 10–21 fps, porque o excesso foi para a RAM.
//! Com o jogo fechado, o Wallpaper Engine, a gravação do Adrenalin e outros
//! somavam centenas de MB. Aqui o launcher lê o contador do Windows
//! `\GPU Process Memory(*)\Dedicated Usage` (o mesmo do Gerenciador de Tarefas)
//! e separa o que dá para fechar do que é do próprio Windows.

use serde::Serialize;

/// Que tipo de programa é: decide se o launcher sugere fechar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// Papel de parede animado.
    Wallpaper,
    /// Gravação, transmissão ou sobreposição.
    Capture,
    /// Navegador.
    Browser,
    /// Outro programa que dá para fechar.
    App,
    /// Do Windows ou do driver: não dá para fechar.
    System,
    /// O próprio jogo ou o motor (fica de fora da soma).
    Game,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VramUser {
    /// Nome do executável, sem `.exe`.
    pub name: String,
    pub kind: Kind,
    /// Memória de vídeo dedicada, somada entre as instâncias com esse nome.
    pub mb: u64,
    /// Quantos processos com esse nome.
    pub count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VramReport {
    /// O contador do Windows respondeu.
    pub available: bool,
    /// Do maior para o menor, só os que passam de [`SHOWN_MB`].
    pub users: Vec<VramUser>,
    /// O que dá para fechar (tudo menos [`Kind::System`] e [`Kind::Game`]).
    pub closable_mb: u64,
    /// O que é do Windows e do driver.
    pub system_mb: u64,
    /// O launcher avisa: [`closable_mb`](Self::closable_mb) passa de [`WARN_MB`].
    pub warn: bool,
}

/// Programas abaixo disto não entram na lista.
pub const SHOWN_MB: u64 = 40;
/// A partir daqui o launcher avisa. Nos logs, passar do orçamento por 0,2 GB já
/// coincidiu com fps mais baixo; liberar essa quantia antes de jogar é o que
/// devolve a folga.
pub const WARN_MB: u64 = 200;

/// O tipo de um programa pelo nome do executável (sem `.exe`, qualquer caixa).
pub fn classify(name: &str) -> Kind {
    let n = name.to_ascii_lowercase();
    let n = n.trim_end_matches(".exe");
    match n {
        "victory-amd" | "bogdy" | "vodka" | "game_scarlett_master" => Kind::Game,
        "wallpaper32" | "wallpaper64" | "wallpaperengine" | "webwallpaper32" | "lively" | "livelywpf" => Kind::Wallpaper,
        "obs64" | "obs32" | "obs" | "amdrssrcext" | "streamlabs obs" | "xboxgamebar" | "gamebar" | "gamebarftserver"
        | "nvcontainer" | "nvidia share" | "medal" | "overwolf" | "rtss" | "msiafterburner" => Kind::Capture,
        "chrome" | "msedge" | "firefox" | "opera" | "opera_gx" | "brave" | "vivaldi" => Kind::Browser,
        "dwm" | "csrss" | "explorer" | "system" | "registry" | "startmenuexperiencehost" | "shellexperiencehost"
        | "searchhost" | "textinputhost" | "lockapp" | "amdrsserv" | "radeonsoftware" | "atieclxx" | "atiesrxx"
        | "applicationframehost" | "widgets" | "msedgewebview2" => Kind::System,
        _ => Kind::App,
    }
}

/// Junta as linhas (nome, MB) por nome e faz o relatório.
pub fn report(per_process: &[(String, u64)]) -> VramReport {
    let mut users: Vec<VramUser> = Vec::new();
    for (name, mb) in per_process {
        match users.iter_mut().find(|u| u.name.eq_ignore_ascii_case(name)) {
            Some(u) => {
                u.mb += mb;
                u.count += 1;
            }
            None => users.push(VramUser { name: name.clone(), kind: classify(name), mb: *mb, count: 1 }),
        }
    }
    let closable_mb = users.iter().filter(|u| !matches!(u.kind, Kind::System | Kind::Game)).map(|u| u.mb).sum();
    let system_mb = users.iter().filter(|u| u.kind == Kind::System).map(|u| u.mb).sum();
    users.retain(|u| u.mb >= SHOWN_MB && u.kind != Kind::Game);
    users.sort_by(|a, b| b.mb.cmp(&a.mb));
    VramReport { available: true, users, closable_mb, system_mb, warn: closable_mb >= WARN_MB }
}

/// Lê o contador do Windows agora.
#[cfg(windows)]
pub fn detect() -> VramReport {
    match read() {
        Some(rows) => report(&rows),
        None => VramReport { available: false, users: Vec::new(), closable_mb: 0, system_mb: 0, warn: false },
    }
}

#[cfg(not(windows))]
pub fn detect() -> VramReport {
    VramReport { available: false, users: Vec::new(), closable_mb: 0, system_mb: 0, warn: false }
}

/// (nome do executável sem `.exe`, MB) para cada instância do contador.
#[cfg(windows)]
fn read() -> Option<Vec<(String, u64)>> {
    use std::collections::HashMap;
    use windows::core::{w, PCWSTR};
    use windows::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
        PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    };

    let names = process_names();
    let mut query = PDH_HQUERY::default();
    // SAFETY: chamadas da PDH com ponteiros para variáveis locais; a consulta é
    // fechada em todos os caminhos depois de aberta.
    unsafe {
        if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
            return None;
        }
        let rows = (|| {
            let mut counter = PDH_HCOUNTER::default();
            if PdhAddEnglishCounterW(query, w!("\\GPU Process Memory(*)\\Dedicated Usage"), 0, &mut counter) != 0 {
                return None;
            }
            if PdhCollectQueryData(query) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &mut bytes, &mut count, None) != PDH_MORE_DATA {
                return None;
            }
            // Alinhado a 8 bytes: os itens têm um i64.
            let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)];
            let items = buffer.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &mut bytes, &mut count, Some(items)) != 0 {
                return None;
            }
            let mut by_pid: HashMap<u32, i64> = HashMap::new();
            for item in std::slice::from_raw_parts(items, count as usize) {
                if item.FmtValue.CStatus != PDH_CSTATUS_VALID_DATA {
                    continue;
                }
                let Ok(instance) = item.szName.to_string() else { continue };
                let Some(pid) = instance_pid(&instance) else { continue };
                *by_pid.entry(pid).or_default() += item.FmtValue.Anonymous.largeValue.max(0);
            }
            Some(
                by_pid
                    .into_iter()
                    .filter(|(pid, _)| *pid != std::process::id())
                    .map(|(pid, bytes)| {
                        let name = names.get(&pid).cloned().unwrap_or_else(|| format!("pid {pid}"));
                        (name, (bytes as u64) >> 20)
                    })
                    .collect(),
            )
        })();
        PdhCloseQuery(query);
        rows
    }
}

/// O pid no nome da instância do contador: `pid_1234_luid_0x…_phys_0`.
pub fn instance_pid(instance: &str) -> Option<u32> {
    instance.strip_prefix("pid_")?.split('_').next()?.parse().ok()
}

/// pid → nome do executável sem `.exe`.
#[cfg(windows)]
fn process_names() -> std::collections::HashMap<u32, String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};

    let mut names = std::collections::HashMap::new();
    // SAFETY: a foto dos processos é fechada no fim; a entrada é local.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return names };
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snapshot, &mut entry).is_ok();
        while ok {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            let exe = String::from_utf16_lossy(&entry.szExeFile[..len]);
            let name = exe.strip_suffix(".exe").or_else(|| exe.strip_suffix(".EXE")).unwrap_or(&exe).to_owned();
            names.insert(entry.th32ProcessID, name);
            ok = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counters_instance_names_give_the_pid() {
        assert_eq!(instance_pid("pid_1234_luid_0x00000000_0x0000D1A8_phys_0"), Some(1234));
        assert_eq!(instance_pid("_total"), None);
        assert_eq!(instance_pid("pid_x_luid"), None);
    }

    #[test]
    fn closable_programs_are_summed_and_the_system_is_kept_apart() {
        let rows = [
            ("dwm".to_owned(), 941),
            ("wallpaper64".to_owned(), 256),
            ("AMDRSSrcExt".to_owned(), 151),
            ("explorer".to_owned(), 136),
            ("claude".to_owned(), 60),
            ("claude".to_owned(), 35),
            ("vodka".to_owned(), 5000),
            ("tiny".to_owned(), 10),
        ];
        let r = report(&rows);
        assert_eq!(r.closable_mb, 256 + 151 + 95 + 10);
        assert_eq!(r.system_mb, 941 + 136);
        assert!(r.warn);
        // O jogo e os pequenos ficam fora da lista; os repetidos somam.
        let names: Vec<&str> = r.users.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(names, ["dwm", "wallpaper64", "AMDRSSrcExt", "explorer", "claude"]);
        assert_eq!(r.users.iter().find(|u| u.name == "claude").map(|u| (u.mb, u.count)), Some((95, 2)));
    }

    /// Lê o contador de verdade (só no Windows, com placa): `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn reads_this_pcs_counter() {
        let r = detect();
        println!("{r:#?}");
        assert!(r.available);
    }

    #[test]
    fn a_quiet_desktop_does_not_warn() {
        let r = report(&[("dwm".to_owned(), 900), ("discord".to_owned(), 120)]);
        assert!(!r.warn);
        assert_eq!(classify("Wallpaper64.EXE"), Kind::Wallpaper);
        assert_eq!(classify("obs64"), Kind::Capture);
        assert_eq!(classify("msedge"), Kind::Browser);
        assert_eq!(classify("discord"), Kind::App);
    }
}
