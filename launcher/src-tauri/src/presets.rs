//! Presets gráficos (Ultra, Alto, Médio, Baixo) e a escolha automática pelo hardware.
//!
//! Cada opção do jogo que pesa no desempenho tem aqui um custo de GPU e se gasta VRAM.
//! Um preset não põe tudo no mesmo nível: quanto mais pesada a opção, mais baixo ela fica
//! num preset que não é o Ultra. Numa placa com pouca VRAM, as opções que gastam VRAM
//! ganham um teto.
//!
//! ESTIMATIVAS. Os custos abaixo vêm do nome e da descrição de cada opção, não de
//! medições, com uma exceção: na sessão de 12/12 (RX 7600, Series S), baixar sombras RT,
//! tesselação e água de médio para baixo, juntas, levou o jogo de 11 para 18 fps.
//! Cada opção medida diz isso em `measured`. Troque a estimativa pela medição quando houver.
//!
//! Ficam de fora dos presets, de propósito: orçamento de texturas, upscaler, geração de
//! quadros e resolução (pedido do projeto), as opções de gosto pessoal e as que o motor
//! ainda não sabe o que fazem. A lista `EXCLUDED` diz o motivo de cada uma.

use serde::Serialize;

use crate::game_ini::Values;
use crate::hardware::Hardware;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Ultra,
    Alto,
    Medio,
    Baixo,
}

pub const TIERS: [Tier; 4] = [Tier::Ultra, Tier::Alto, Tier::Medio, Tier::Baixo];

impl Tier {
    pub fn id(self) -> &'static str {
        match self {
            Tier::Ultra => "ultra",
            Tier::Alto => "alto",
            Tier::Medio => "medio",
            Tier::Baixo => "baixo",
        }
    }

    pub fn from_id(id: &str) -> Option<Tier> {
        TIERS.into_iter().find(|t| t.id() == id)
    }

    /// Quanto da faixa de cada opção o preset usa, antes do custo.
    fn reach(self) -> f64 {
        match self {
            Tier::Ultra => 1.0,
            Tier::Alto => 0.75,
            Tier::Medio => 0.55,
            Tier::Baixo => 0.15,
        }
    }
}

/// Custo de GPU estimado de subir a opção do mínimo ao máximo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Cost {
    Light,
    Moderate,
    Heavy,
    VeryHeavy,
}

impl Cost {
    /// O que o custo tira do alcance do preset. O Ultra não paga: é o melhor que a placa tem.
    fn penalty(self) -> f64 {
        match self {
            Cost::Light => 0.0,
            Cost::Moderate => 0.15,
            Cost::Heavy => 0.30,
            Cost::VeryHeavy => 0.50,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opt {
    pub key: &'static str,
    /// Os valores que os presets usam, do mais leve ao mais bonito. Nas escalas
    /// (distâncias, LOD) só os vizinhos do valor do meio, o neutro do jogo.
    pub levels: &'static [&'static str],
    pub cost: Cost,
    /// Gasta memória de vídeo ao subir.
    pub vram: bool,
    /// Medição real, quando houver.
    pub measured: Option<&'static str>,
}

const Q: &[&str] = &["low", "medium", "high", "ultra"];
const SW: &[&str] = &["off", "on"];
const MEASURED_1212: &str = "12/12, RX 7600, Series S: com sombras RT, tesselação e água de médio para baixo, juntas, 11 → 18 fps";

const fn o(key: &'static str, levels: &'static [&'static str], cost: Cost, vram: bool) -> Opt {
    Opt { key, levels, cost, vram, measured: None }
}

const fn m(key: &'static str, levels: &'static [&'static str], cost: Cost, vram: bool) -> Opt {
    Opt { key, levels, cost, vram, measured: Some(MEASURED_1212) }
}

use Cost::{Heavy, Light, Moderate, VeryHeavy};

/// Todas as opções que os presets mexem. ESTIMATIVAS, salvo as `m(...)`.
pub const OPTIONS: &[Opt] = &[
    // Imagem (menu F10)
    o("texture_detail", &["2 levels down", "1 level down", "full"], Light, true),
    o("draw_scale", &["60%", "80%", "100%", "125%"], Heavy, true),
    o("crowd_density", &["50%", "75%", "100%"], Moderate, false),
    o("traffic_density", &["50%", "75%", "100%"], Moderate, false),
    o("heat_haze", SW, Light, false),
    // Qualidade
    o("directional_shadow_quality", Q, Heavy, true),
    o("global_illumination_quality", Q, VeryHeavy, false),
    o("lighting_quality", Q, Moderate, false),
    o("local_shadow_quality", Q, Heavy, true),
    o("mirror_quality", Q, Moderate, false),
    o("particle_quality", Q, Moderate, false),
    o("reflection_quality", Q, Heavy, false),
    o("subsurface_scatter_quality", Q, Light, false),
    m("tessellation", Q, VeryHeavy, false),
    o("volumetrics_quality", Q, Heavy, false),
    m("water_quality", Q, VeryHeavy, false),
    o("alpha_transmission", Q, Light, false),
    o("decal_quality", Q, Light, true),
    o("decoration_resolution_shift", &["3", "2", "1", "0"], Light, true),
    o("deepsurface_quality", Q, Moderate, false),
    o("directional_screen_space_shadow_quality", &["0", "1", "2", "3"], Moderate, false),
    o("fur_display_quality", Q, Light, false),
    o("hair_gpu_memory_budget", Q, Light, true),
    o("hair_simulation_quality", Q, Light, false),
    o("pom_quality", Q, Moderate, false),
    o("tree_quality", Q, Moderate, false),
    o("tree_tessellation_enabled", SW, Moderate, false),
    o("imposter_quality", Q, Light, false),
    o("timecycle_quality", Q, Light, false),
    // Distâncias e LOD
    o("lod_scale", &["0.75", "1", "1.5"], Heavy, true),
    o("grass_lod", &["0.75", "1", "1.5"], Moderate, false),
    o("small_cull_threshold", &["2", "1", "0.5"], Moderate, false),
    o("vehicle_hd_count", &["1", "2", "3", "4"], Moderate, true),
    // Texturas
    o("texture_streaming_quality", Q, Moderate, true),
    o("ped_max_texture_quality", Q, Light, true),
    o("ped_prop_max_texture_quality", Q, Light, true),
    o("vehicle_max_texture_quality", Q, Light, true),
    o("weapon_max_texture_quality", Q, Light, true),
    o("tex_lod_scale_global", &["0.75", "1", "1.5"], Light, true),
    o("tex_lod_scale_mat_high", &["0.1875", "0.25", "0.375"], Light, true),
    o("tex_lod_scale_mat_med", &["0.375", "0.5", "0.75"], Light, true),
    o("tex_lod_scale_mat_low", &["0.75", "1", "1.5"], Light, true),
    o("tex_lod_scale_buildings", &["0.75", "1", "1.5"], Light, true),
    o("tex_lod_scale_objects", &["0.75", "1", "1.5"], Light, true),
    o("tex_lod_scale_hd", &["0.75", "1", "1.5"], Light, true),
    o("tex_lod_scale_orphan_hd", &["0.75", "1", "1.5"], Light, true),
    o("tex_lod_scale_lod", &["1.5", "2", "3"], Light, true),
    o("tex_lod_scale_slod1", &["3", "4", "6"], Light, true),
    o("tex_lod_scale_slod2", &["6", "8", "12"], Light, true),
    o("tex_lod_scale_slod3", &["12", "16", "24"], Light, true),
    o("tex_lod_scale_slod4", &["24", "32", "48"], Light, true),
    o("lens_flares_screen_res_div_exponent", &["3", "2", "1", "0"], Light, false),
    // Ray tracing
    m("rt_directional_shadows", Q, VeryHeavy, true),
    m("rt_local_shadows", Q, VeryHeavy, true),
    o("rt_lod_light_shadows", SW, Heavy, false),
    o("rt_dynamic_shadows", SW, Heavy, false),
    o("bvh_quality", Q, Heavy, true),
    // Sombras
    o("shadow_alpha_shadow_quality", Q, Light, false),
    o("shadow_alpha_tinted_shadows", SW, Light, false),
    o("shadow_grass_shadows", Q, Moderate, false),
    o("shadow_long_shadows", SW, Moderate, false),
    o("shadow_particle_shadows", SW, Light, false),
    o("shadow_soft_shadows", Q, Moderate, false),
    o("world_height_shadow_quality", &["0", "1", "2", "3"], Light, false),
    o("ssro_sample_count", &["1", "2", "4", "8"], Heavy, false),
    // Volumétricos e água
    o("volumetrics_lighting_quality", Q, Heavy, false),
    o("volumetrics_raymarch_resolution_unclamped", SW, Heavy, false),
    o("water_lighting_quality", Q, Moderate, false),
    o("water_reflection_res_x", &["256", "512", "1024", "2048"], Moderate, true),
    o("water_reflection_res_y", &["128", "256", "512", "1024"], Moderate, true),
    o("water_reflection_ssr", SW, Moderate, false),
    o("water_simulation_quality", Q, Moderate, false),
    o("water_surface_wave_sim_quality", Q, Moderate, false),
    o("water_tessellation_quality", Q, Heavy, false),
];

/// As opções que os presets não tocam, e por quê (pt-BR, en).
pub const EXCLUDED: &[(&str, &str, &str)] = &[
    // Opções do VIctory Bogdy V2.4.
    ("picture_mode", "fica com você: console e imagem", "yours to pick: console and picture"),
    ("resolution", "fica com você: resolução de saída", "yours to pick: output resolution"),
    ("ultrawide", "gosto pessoal: tela ultrawide", "personal taste: ultrawide screen"),
    ("vsync", "gosto pessoal: sincronia vertical", "personal taste: vertical sync"),
    ("antilag2", "fica com você: latência (AMD Anti-Lag 2)", "yours to pick: latency (AMD Anti-Lag 2)"),
    ("antilag2_max_fps", "fica com você: latência (AMD Anti-Lag 2)", "yours to pick: latency (AMD Anti-Lag 2)"),
    ("fsr_version", "fica com você: upscaler", "yours to pick: upscaler"),
    ("fsr_hudless", "fica com você: geração de quadros", "yours to pick: frame generation"),
    ("exposure", "gosto pessoal: brilho", "personal taste: brightness"),
    ("fps_mode", "muda a cidade (menos pessoas e carros), não a imagem", "changes the city (fewer people and cars), not the picture"),
    ("first_person_fov", "gosto pessoal: câmera", "personal taste: camera"),
    ("weather_fix", "muda o jogo, não a imagem", "changes the game, not the picture"),
    ("anisotropy", "gosto pessoal: nitidez do chão de longe (custo baixo, não medido)", "personal taste: ground sharpness at a distance (low cost, not measured)"),
    ("ray_tracing", "sobrepõe as opções rt_* do jogo (use o RT mínimo)", "overrides the game's rt_* options (use RT minimum)"),
    ("language", "não é imagem", "not a picture option"),
    ("discord_presence", "não é imagem", "not a picture option"),
    ("skip_intro", "não é imagem", "not a picture option"),
    ("panel_scale", "não é imagem", "not a picture option"),
    ("ds_triggers", "controle DualSense", "DualSense controller"),
    ("ds_haptics", "controle DualSense", "DualSense controller"),
    ("ds_lightbar", "controle DualSense", "DualSense controller"),
    ("ds_strength_left", "controle DualSense", "DualSense controller"),
    ("ds_strength_right", "controle DualSense", "DualSense controller"),
    ("pad_a", "botões do controle", "controller buttons"),
    ("pad_b", "botões do controle", "controller buttons"),
    ("pad_x", "botões do controle", "controller buttons"),
    ("pad_y", "botões do controle", "controller buttons"),
    ("pad_lb", "botões do controle", "controller buttons"),
    ("pad_rb", "botões do controle", "controller buttons"),
    ("pad_ls", "botões do controle", "controller buttons"),
    ("pad_rs", "botões do controle", "controller buttons"),
    ("pad_view", "botões do controle", "controller buttons"),
    ("pad_menu", "botões do controle", "controller buttons"),
    ("pad_up", "botões do controle", "controller buttons"),
    ("pad_down", "botões do controle", "controller buttons"),
    ("pad_left", "botões do controle", "controller buttons"),
    ("pad_right", "botões do controle", "controller buttons"),
    ("upscaler", "fica com você: upscaler", "yours to pick: upscaler"),
    ("upscaler_mode", "fica com você: upscaler", "yours to pick: upscaler"),
    ("upscaler_sharpening", "fica com você: upscaler", "yours to pick: upscaler"),
    ("frame_generation", "fica com você: geração de quadros", "yours to pick: frame generation"),
    ("frame_generator", "fica com você: geração de quadros", "yours to pick: frame generation"),
    ("display_mode", "gosto pessoal: janela", "personal taste: window"),
    ("hdr", "gosto pessoal: HDR", "personal taste: HDR"),
    ("frame_rate", "gosto pessoal: limite de fps", "personal taste: fps cap"),
    ("gamma", "gosto pessoal: brilho", "personal taste: brightness"),
    ("first_person", "gosto pessoal: câmera", "personal taste: camera"),
    ("vignette", "gosto pessoal: efeito de tela", "personal taste: screen effect"),
    ("aim_vignette", "gosto pessoal: efeito de tela", "personal taste: screen effect"),
    ("dark_edges", "gosto pessoal: efeito de tela", "personal taste: screen effect"),
    ("depth_of_field", "gosto pessoal: desfoque de profundidade", "personal taste: depth blur"),
    ("motion_blur", "gosto pessoal: desfoque de movimento", "personal taste: motion blur"),
    ("motion_blur_limit", "gosto pessoal: desfoque de movimento", "personal taste: motion blur"),
    ("motion_blur_scale", "gosto pessoal: desfoque de movimento", "personal taste: motion blur"),
    ("damage_models_enabled", "muda o jogo, não a imagem", "changes the game, not the picture"),
    ("scaling_mode", "escala de render: briga com o upscaler", "render scale: conflicts with the upscaler"),
    ("manual_mip_bias", "esconde problema de textura em vez de resolver", "hides texture problems instead of fixing them"),
    ("vehicle_lod_bias", "não se sabe para que lado o valor melhora", "unknown which way the value improves"),
    ("max_tex_upgrades_per_frame", "ritmo do streaming: em teste no motor", "streaming pace: under test in the engine"),
    ("async_compute_enabled", "quem decide a fila de computação é o motor (BOGDY_ASYNC_COMPUTE)", "the engine decides the compute queue (BOGDY_ASYNC_COMPUTE)"),
    ("transfer_queues_enabled", "fila de cópia do jogo: não verificada no PC", "the game's copy queue: not verified on PC"),
    ("map_msaa", "não verificada no PC", "not verified on PC"),
    ("vrs_enabled", "não verificada nas placas AMD", "not verified on AMD cards"),
];

/// As opções de ray tracing e o valor mínimo de cada uma. O motor não desliga o RT nas
/// placas AMD (`BOGDY_RT=off` trava a placa, DEVICE_HUNG): o "mínimo" é o mais baixo que o
/// jogo oferece, e desligado só nas que têm botão de liga e desliga.
pub const RT_MINIMUM: &[(&str, &str)] = &[
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("bvh_quality", "low"),
];

const GB: u64 = 1024;

/// O valor de uma opção num preset, para uma placa com `vram_mb` de memória de vídeo.
fn level(opt: &Opt, tier: Tier, vram_mb: u64) -> &'static str {
    let mut reach = if tier == Tier::Ultra {
        1.0
    } else {
        (tier.reach() - opt.cost.penalty()).max(0.0)
    };
    if opt.vram && tier != Tier::Baixo {
        // Teto pela VRAM: em 8 GB as opções que gastam memória param no médio.
        let cap = if vram_mb < 10 * GB {
            0.4
        } else if vram_mb < 14 * GB {
            0.7
        } else {
            1.0
        };
        reach = reach.min(cap);
    }
    let top = (opt.levels.len() - 1) as f64;
    opt.levels[(reach * top).round() as usize]
}

/// Os valores do `settings.ini` de um preset.
pub fn values(tier: Tier, vram_mb: u64, rt_minimum: bool) -> Values {
    let mut out: Values = OPTIONS
        .iter()
        .map(|opt| (opt.key.to_owned(), level(opt, tier, vram_mb).to_owned()))
        .collect();
    if rt_minimum {
        for (key, value) in RT_MINIMUM {
            out.insert((*key).to_owned(), (*value).to_owned());
        }
    }
    out
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub tier: Tier,
    /// Por que este preset, já no idioma da interface.
    pub reason: String,
    pub amd: bool,
}

/// O preset sugerido pela placa. Estimativa pelo modelo (RDNA 2, 3 e 4) e pela VRAM; o
/// único ponto medido é a RX 7600 de 8 GB, que fica perto de 20 fps no Médio sem RT pesado.
pub fn recommend(hw: &Hardware) -> Recommendation {
    let name = hw.gpu.clone().unwrap_or_default();
    let vram = hw.vram_mb.unwrap_or(0);
    let amd = hw.gpu_vendor.as_deref() == Some("AMD");
    let upper = name.to_ascii_uppercase();
    let model = model_number(&upper);
    let xt = upper.contains(" XT");
    let by_model = match model {
        Some(9070) if xt => Some(Tier::Ultra),
        Some(9070) => Some(Tier::Alto),
        Some(9060) => Some(if vram >= 16 * GB { Tier::Medio } else { Tier::Baixo }),
        Some(7900) if upper.contains("GRE") => Some(Tier::Alto),
        Some(7900) => Some(Tier::Ultra),
        Some(7800) => Some(Tier::Alto),
        Some(7700) => Some(Tier::Medio),
        Some(n) if (7000..7700).contains(&n) => Some(Tier::Baixo),
        Some(6950) | Some(6900) => Some(Tier::Alto),
        Some(6800) if xt => Some(Tier::Alto),
        Some(6800) | Some(6750) | Some(6700) => Some(Tier::Medio),
        Some(n) if (6000..6700).contains(&n) => Some(Tier::Baixo),
        _ => None,
    };
    let by_vram = if vram >= 16 * GB {
        Tier::Alto
    } else if vram >= 12 * GB {
        Tier::Medio
    } else {
        Tier::Baixo
    };
    let mut tier = if amd { by_model.unwrap_or(by_vram) } else { by_vram };
    // Menos de 10 GB nunca passa do Médio: as texturas e o RT não cabem.
    if vram > 0 && vram < 10 * GB && matches!(tier, Tier::Ultra | Tier::Alto) {
        tier = Tier::Medio;
    }
    let gb = vram as f64 / GB as f64;
    let reason = if name.is_empty() {
        t!("Placa não detectada: Baixo por segurança.", "Card not detected: Low to be safe.")
    } else if !amd {
        t!(
            "{name} não é AMD. O KOWALSKI é feito para Radeon; o preset vem só da VRAM ({gb:.0} GB).",
            "{name} is not AMD. KOWALSKI is made for Radeon; the preset comes from VRAM alone ({gb:.0} GB)."
        )
    } else if by_model.is_some() {
        t!(
            "{name}, {gb:.0} GB: estimativa pelo modelo da placa.",
            "{name}, {gb:.0} GB: estimate from the card model."
        )
    } else {
        t!(
            "{name}: modelo fora da tabela, estimativa pela VRAM ({gb:.0} GB).",
            "{name}: model not in the table, estimate from VRAM ({gb:.0} GB)."
        )
    };
    Recommendation { tier, reason, amd }
}

/// `AMD RADEON RX 7600 XT` → 7600.
fn model_number(upper: &str) -> Option<u32> {
    let after = upper.split("RX").nth(1)?;
    let digits: String = after
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (digits.len() == 4).then(|| digits.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_settings::SETTINGS;

    fn choices(key: &str) -> Vec<&'static str> {
        SETTINGS
            .iter()
            .find(|s| s.key == key)
            .unwrap_or_else(|| panic!("{key} não existe no motor"))
            .choices
            .iter()
            .map(|c| c.text)
            .collect()
    }

    #[test]
    fn every_preset_value_is_one_the_engine_accepts() {
        for opt in OPTIONS {
            let ok = choices(opt.key);
            for level in opt.levels {
                assert!(ok.contains(level), "{} = {level} não está em {ok:?}", opt.key);
            }
        }
        for (key, value) in RT_MINIMUM {
            assert!(choices(key).contains(value), "{key} = {value}");
        }
    }

    #[test]
    fn every_option_is_in_a_preset_or_says_why_not() {
        let keys = crate::game_ini::definitions_keys();
        let wrong: Vec<_> = keys
            .iter()
            .filter(|def| {
                let used = OPTIONS.iter().any(|o| o.key == **def);
                let excluded = EXCLUDED.iter().any(|(k, _, _)| k == *def);
                !(used ^ excluded)
            })
            .collect();
        assert!(wrong.is_empty(), "precisam estar em OPTIONS ou em EXCLUDED, só em um: {wrong:?}");
        // E nada sobra de opções que o motor já não tem.
        let stale: Vec<_> = OPTIONS
            .iter()
            .map(|o| o.key)
            .chain(EXCLUDED.iter().map(|(k, _, _)| *k))
            .filter(|k| !keys.iter().any(|d| d == k))
            .collect();
        assert!(stale.is_empty(), "não são mais opções do motor: {stale:?}");
    }

    #[test]
    fn heavy_options_stay_low_below_ultra() {
        let medio = values(Tier::Medio, 8 * GB, false);
        for key in ["rt_directional_shadows", "rt_local_shadows", "tessellation", "water_quality", "global_illumination_quality"] {
            assert_eq!(medio[key], "low", "{key} no Médio");
        }
        // Uma opção leve sobe no Médio.
        assert_eq!(medio["subsurface_scatter_quality"], "high");
        let alto = values(Tier::Alto, 16 * GB, false);
        assert_eq!(alto["tessellation"], "medium");
        assert_eq!(alto["lighting_quality"], "high");
    }

    #[test]
    fn ultra_is_the_best_only_with_room_in_vram() {
        let big = values(Tier::Ultra, 24 * GB, false);
        assert_eq!(big["rt_directional_shadows"], "ultra");
        assert_eq!(big["draw_scale"], "125%");
        let small = values(Tier::Ultra, 8 * GB, false);
        assert_eq!(small["rt_directional_shadows"], "medium");
        assert_eq!(small["texture_detail"], "1 level down");
        assert_eq!(small["global_illumination_quality"], "ultra");
    }

    #[test]
    fn baixo_is_the_lightest_and_rt_minimum_wins() {
        let low = values(Tier::Baixo, 8 * GB, false);
        assert_eq!(low["tessellation"], "low");
        assert_eq!(low["rt_lod_light_shadows"], "off");
        let ultra = values(Tier::Ultra, 24 * GB, true);
        for (key, value) in RT_MINIMUM {
            assert_eq!(ultra[*key], *value);
        }
    }

    fn card(name: &str, vendor: &str, vram_gb: u64) -> Hardware {
        Hardware {
            gpu: Some(name.into()),
            gpu_vendor: Some(vendor.into()),
            vram_mb: Some(vram_gb * GB),
            ..Hardware::default()
        }
    }

    #[test]
    fn picks_by_card() {
        let pick = |n, v, g| recommend(&card(n, v, g)).tier;
        assert_eq!(pick("AMD Radeon RX 7900 XTX", "AMD", 24), Tier::Ultra);
        assert_eq!(pick("AMD Radeon RX 7900 GRE", "AMD", 16), Tier::Alto);
        assert_eq!(pick("AMD Radeon RX 7800 XT", "AMD", 16), Tier::Alto);
        assert_eq!(pick("AMD Radeon RX 7700 XT", "AMD", 12), Tier::Medio);
        assert_eq!(pick("AMD Radeon RX 7600", "AMD", 8), Tier::Baixo);
        assert_eq!(pick("AMD Radeon RX 9070 XT", "AMD", 16), Tier::Ultra);
        assert_eq!(pick("AMD Radeon RX 9060 XT", "AMD", 8), Tier::Baixo);
        assert_eq!(pick("AMD Radeon RX 6700 XT", "AMD", 12), Tier::Medio);
        assert_eq!(pick("AMD Radeon(TM) Graphics", "AMD", 2), Tier::Baixo);
        let nvidia = recommend(&card("NVIDIA GeForce RTX 4090", "NVIDIA", 24));
        assert_eq!(nvidia.tier, Tier::Alto);
        assert!(!nvidia.amd);
    }
}
