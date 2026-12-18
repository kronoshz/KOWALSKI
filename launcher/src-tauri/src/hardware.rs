//! Leitura do hardware, só leitura: placa (DXGI), driver, processador, memória e discos.

use std::path::Path;

use serde::Serialize;

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub gpu: Option<String>,
    pub gpu_vendor: Option<String>,
    /// `vendor:device` em hexadecimal, como nos logs do motor (`0x1002`/`0x7480`).
    pub gpu_id: Option<String>,
    pub vram_mb: Option<u64>,
    pub shared_mb: Option<u64>,
    pub driver: Option<String>,
    /// Versão do AMD Software (Adrenalin), quando o driver diz.
    pub adrenalin: Option<String>,
    pub cpu: Option<String>,
    pub logical_cores: usize,
    pub ram_total_mb: u64,
    pub ram_free_mb: u64,
    /// Limite de memória comprometida (RAM + arquivo de paginação).
    pub commit_limit_mb: u64,
    pub commit_free_mb: u64,
    pub os: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub path: String,
    pub free_mb: u64,
    pub total_mb: u64,
}

const MB: u64 = 1024 * 1024;

#[cfg(windows)]
pub fn detect() -> Hardware {
    use windows::{
        core::Interface,
        Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1, IDXGIFactory6,
            DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
        },
        Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    };

    let mut hw = Hardware {
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        ..Hardware::default()
    };

    // SAFETY: chamadas DXGI numa fábrica viva e nos adaptadores que ela devolve.
    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let preferred = factory.cast::<IDXGIFactory6>().ok();
            for index in 0..16u32 {
                let adapter: Option<IDXGIAdapter1> = match &preferred {
                    Some(f) => f
                        .EnumAdapterByGpuPreference(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
                        .ok(),
                    None => factory.EnumAdapters1(index).ok(),
                };
                let Some(adapter) = adapter else { break };
                let Ok(desc) = adapter.GetDesc1() else {
                    continue;
                };
                if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                    continue;
                }
                hw.gpu = Some(
                    String::from_utf16_lossy(&desc.Description)
                        .trim_end_matches('\0')
                        .trim()
                        .to_owned(),
                );
                hw.gpu_vendor = Some(
                    match desc.VendorId {
                        0x1002 => "AMD",
                        0x10de => "NVIDIA",
                        0x8086 => "Intel",
                        _ => "outro",
                    }
                    .to_owned(),
                );
                hw.gpu_id = Some(format!("{:#06x}:{:#06x}", desc.VendorId, desc.DeviceId));
                hw.vram_mb = Some(desc.DedicatedVideoMemory as u64 / MB);
                hw.shared_mb = Some(desc.SharedSystemMemory as u64 / MB);
                if let Ok(v) = adapter.CheckInterfaceSupport(&IDXGIDevice::IID) {
                    let v = v as u64;
                    hw.driver = Some(format!(
                        "{}.{}.{}.{}",
                        v >> 48,
                        (v >> 32) & 0xFFFF,
                        (v >> 16) & 0xFFFF,
                        v & 0xFFFF
                    ));
                }
                break;
            }
        }

        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            hw.ram_total_mb = mem.ullTotalPhys / MB;
            hw.ram_free_mb = mem.ullAvailPhys / MB;
            hw.commit_limit_mb = mem.ullTotalPageFile / MB;
            hw.commit_free_mb = mem.ullAvailPageFile / MB;
        }
    }

    hw.cpu = registry_string(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    );
    if hw.gpu_vendor.as_deref() == Some("AMD") {
        hw.adrenalin = amd_software_version();
    }
    hw.os = windows_name();
    hw
}

#[cfg(not(windows))]
pub fn detect() -> Hardware {
    Hardware {
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        os: std::env::consts::OS.to_owned(),
        ..Hardware::default()
    }
}

/// Um valor de texto de `HKEY_LOCAL_MACHINE`.
#[cfg(windows)]
fn registry_string(subkey: &str, value: &str) -> Option<String> {
    use windows::{
        core::HSTRING,
        Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ},
    };
    let (subkey, value) = (HSTRING::from(subkey), HSTRING::from(value));
    let mut buf = [0u16; 512];
    let mut len = (buf.len() * 2) as u32;
    // SAFETY: o buffer e seu tamanho em bytes são válidos durante a chamada.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &subkey,
            &value,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
    };
    if status.is_err() {
        return None;
    }
    let chars = (len as usize / 2).min(buf.len());
    let text = String::from_utf16_lossy(&buf[..chars])
        .trim_end_matches('\0')
        .trim()
        .to_owned();
    (!text.is_empty()).then_some(text)
}

/// A versão do AMD Software que o driver de vídeo anota no registro (`RadeonSoftwareVersion`).
#[cfg(windows)]
fn amd_software_version() -> Option<String> {
    const CLASS: &str =
        r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    (0..8).find_map(|i| {
        let key = format!(r"{CLASS}\{i:04}");
        let desc = registry_string(&key, "DriverDesc")?;
        if !desc.contains("Radeon") {
            return None;
        }
        registry_string(&key, "RadeonSoftwareVersion")
    })
}

#[cfg(windows)]
fn windows_name() -> String {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = registry_string(KEY, "CurrentBuild").unwrap_or_default();
    let display = registry_string(KEY, "DisplayVersion").unwrap_or_default();
    // O ProductName ainda diz "Windows 10" no Windows 11: decide pelo build.
    let name = if build.parse::<u32>().is_ok_and(|b| b >= 22000) {
        "Windows 11"
    } else {
        "Windows 10"
    };
    match (display.is_empty(), build.is_empty()) {
        (false, false) => format!("{name} {display} (build {build})"),
        (true, false) => format!("{name} (build {build})"),
        _ => "Windows".into(),
    }
}

/// Espaço livre no disco de cada pasta (as do jogo, do pacote e dos caches).
#[cfg(windows)]
pub fn disks(paths: &[&Path]) -> Vec<Disk> {
    use windows::{core::HSTRING, Win32::Storage::FileSystem::GetDiskFreeSpaceExW};
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for path in paths {
        let Some(root) = path.components().next().map(|c| {
            let mut s = c.as_os_str().to_string_lossy().into_owned();
            if !s.ends_with('\\') {
                s.push('\\');
            }
            s
        }) else {
            continue;
        };
        if seen.contains(&root) {
            continue;
        }
        let (mut free, mut total) = (0u64, 0u64);
        // SAFETY: ponteiros para u64 locais.
        if unsafe {
            GetDiskFreeSpaceExW(
                &HSTRING::from(root.as_str()),
                Some(&mut free),
                Some(&mut total),
                None,
            )
        }
        .is_ok()
        {
            out.push(Disk {
                path: root.clone(),
                free_mb: free / MB,
                total_mb: total / MB,
            });
        }
        seen.push(root);
    }
    out
}

#[cfg(not(windows))]
pub fn disks(_: &[&Path]) -> Vec<Disk> {
    Vec::new()
}
