import type { T } from "../../i18n";

/** As seções da aba Configurações, na ordem dos botões. */
export type SectionId =
  | "launch"
  | "output"
  | "rt"
  | "light"
  | "textures"
  | "geometry"
  | "water"
  | "effects"
  | "camera"
  | "city"
  | "system"
  | "controller"
  | "other"
  | "general";

export const sectionNames = (t: T): Record<SectionId, string> => ({
  launch: t("Lançamento", "Launch"),
  output: t("Imagem e quadros", "Picture and frames"),
  rt: "Ray tracing",
  light: t("Sombras e luz", "Shadows and light"),
  textures: t("Texturas", "Textures"),
  geometry: t("Geometria e distância", "Geometry and distance"),
  water: t("Água e reflexos", "Water and reflections"),
  effects: t("Efeitos de tela", "Screen effects"),
  camera: t("Câmera", "Camera"),
  city: t("Cidade", "City"),
  system: t("Sistema", "System"),
  controller: t("Controle", "Controller"),
  other: t("Outras", "Other"),
  general: t("Geral", "General"),
});

/** As seções que levam opções do jogo (as do settings.ini, as mesmas do F10). */
export const GAME_SECTIONS: SectionId[] = ["output", "rt", "light", "textures", "geometry", "water", "effects", "camera", "city", "system", "controller", "other"];

const exact: Record<string, SectionId> = {
  picture_mode: "output",
  resolution: "output",
  ultrawide: "output",
  display_mode: "output",
  hdr: "output",
  vsync: "output",
  frame_rate: "output",
  scaling_mode: "output",
  antilag2: "output",
  antilag2_max_fps: "output",
  ray_tracing: "rt",
  anisotropy: "textures",
  exposure: "effects",
  bvh_quality: "rt",
  global_illumination_quality: "light",
  lighting_quality: "light",
  ssro_sample_count: "light",
  timecycle_quality: "light",
  lens_flares_screen_res_div_exponent: "light",
  reflection_quality: "water",
  mirror_quality: "water",
  depth_of_field: "effects",
  vignette: "effects",
  aim_vignette: "effects",
  dark_edges: "effects",
  heat_haze: "effects",
  gamma: "effects",
  first_person: "camera",
  first_person_fov: "camera",
  fps_mode: "city",
  weather_fix: "city",
  crowd_density: "city",
  traffic_density: "city",
  damage_models_enabled: "city",
  async_compute_enabled: "system",
  transfer_queues_enabled: "system",
  vrs_enabled: "system",
  map_msaa: "system",
};

const prefixes: [string, SectionId][] = [
  ["upscaler", "output"],
  ["frame_gen", "output"],
  ["fsr_", "output"],
  ["ds_", "controller"],
  ["pad_", "controller"],
  ["rt_", "rt"],
  ["shadow_", "light"],
  ["directional_", "light"],
  ["local_shadow", "light"],
  ["world_height_shadow", "light"],
  ["volumetrics", "light"],
  ["water_", "water"],
  ["motion_blur", "effects"],
  ["tex", "textures"],
  ["max_tex", "textures"],
  ["manual_mip", "textures"],
];

const geometryWords = ["lod", "tree", "imposter", "vehicle", "decal", "decoration", "pom_", "tessellation", "fur_", "hair_", "deepsurface", "alpha_", "subsurface", "particle", "grass", "cull", "draw_scale"];

/** A seção de uma opção do jogo, pelo nome dela no settings.ini. */
export function sectionOf(key: string): SectionId {
  if (exact[key]) return exact[key];
  for (const [prefix, section] of prefixes) if (key.startsWith(prefix)) return section;
  if (key.includes("texture")) return "textures";
  if (geometryWords.some((w) => key.includes(w))) return "geometry";
  return "other";
}
