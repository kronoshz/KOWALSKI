/**
 * Nome e descrição em português de cada opção do settings.ini do jogo, pela chave.
 * O texto original (em inglês) fica na tabela do motor, src-tauri/src/title_settings.rs, que é
 * uma cópia exata de crates/bogdy-game/src/settings.rs do motor. Se o motor ganhar uma opção nova que não
 * esteja aqui, a interface mostra o texto em inglês até a tradução ser adicionada.
 */
import type { Lang } from "./i18n";

export const gameText: Record<string, { label: string; about: string }> = {
  // Opções do VIctory Bogdy V2.4 (crates/bogdy-game/src/settings.rs).
  language: {
    label: "Idioma do jogo (menus do motor)",
    about: "Idioma destes menus e do painel (F9, tela de carregamento): automático segue o Windows; inglês, espanhol ou português do Brasil. Não é o idioma do launcher.",
  },
  picture_mode: {
    label: "Modo de imagem",
    about: "Xbox Series S ou Series X com a imagem dele: escolhe console, resolução, upscaler e tamanho de render juntos. Series S + FSR é o mais rápido; 1440p nativo é o mais nítido. Personalizado: cada opção como estiver. Vale mais que o console escolhido no launcher.",
  },
  ultrawide: {
    label: "Ultrawide",
    about: "Imagem, HUD e menus no formato da tela. Automático: só em telas mais largas que 16:9. Uma resolução escolhida por você é usada como está.",
  },
  vsync: {
    label: "Sincronia vertical (V-Sync)",
    about: "Mostra os quadros no ritmo do monitor: sem tearing, limitado à taxa de atualização. Desligado (padrão): mostra na hora, com tearing onde o monitor deixa.",
  },
  antilag2: {
    label: "AMD Anti-Lag 2",
    about: "O driver começa cada quadro o mais tarde que a placa aguenta, para o comando aparecer antes na tela. Placas AMD. Na versão 1.4 do VIctory ele custou fps.",
  },
  antilag2_max_fps: {
    label: "Limite de fps do Anti-Lag 2",
    about: "Limite de quadros do driver AMD enquanto o Anti-Lag 2 está ligado (desligado: nenhum). Sem efeito com o Anti-Lag 2 desligado.",
  },
  fsr_version: {
    label: "Versão do FSR",
    about: "O upscaler FSR usado: o mais novo disponível (padrão), o 4 (só RDNA 4) ou o 3.1 (qualquer placa).",
  },
  fsr_hudless: {
    label: "Geração de quadros do FSR sem HUD",
    about: "A geração de quadros do FSR recebe a imagem antes do HUD, para o HUD não deixar rastro. Placas AMD; opção de teste.",
  },
  exposure: {
    label: "Exposição (EV)",
    about: "Ajuste de brilho da imagem pronta, de -2,0 a +2,0 EV. Muda na hora. 0,0 (padrão) deixa a imagem como o jogo faz.",
  },
  fps_mode: {
    label: "Modo FPS",
    about: "Ligado: 60% das pessoas e carros, sombras locais, reflexos e espelhos mais baratos e objetos pequenos cortados. Máximo: cerca de 40%. Desligado (padrão): o jogo como está.",
  },
  first_person_fov: {
    label: "Campo de visão em primeira pessoa",
    about: "O campo de visão horizontal base, em 16:9. O zoom continua funcionando.",
  },
  weather_fix: {
    label: "Correção do clima dinâmico",
    about: "Experimental. Ligado: o clima volta a mudar com o tempo e as estações, em vez de ficar parado. Desligado (padrão): o jogo como está.",
  },
  discord_presence: {
    label: "Status no Discord",
    about: "Mostra no seu perfil do Discord que você está jogando. Só local: fala com o app do Discord deste PC (precisa do PowerShell 7), sem outra rede.",
  },
  skip_intro: {
    label: "Pular vídeos de abertura",
    about: "Os vídeos de abertura terminam na hora e o jogo segue direto. Vídeos dentro do jogo (TV, celular, cenas) sempre tocam.",
  },
  panel_scale: {
    label: "Tamanho do painel de desempenho",
    about: "Muda o tamanho do painel do F9 e do texto dele. Tamanhos grandes encolhem para caber na tela.",
  },
  anisotropy: {
    label: "Filtro anisotrópico",
    about: "O mínimo de anisotropia dos samplers anisotrópicos do jogo: chão e ruas mais nítidos vistos de lado ou de longe. Padrão: o do próprio jogo. O custo neste PC ainda não foi medido.",
  },
  ray_tracing: {
    label: "Ray tracing (predefinição)",
    about: "Desligado: as sombras RT do jogo no mais baixo (o RT continua rodando). Leve: sombras do sol no médio, o resto no baixo. Nos dois, objetos em movimento são atualizados a cada dois quadros. Completo: o do próprio jogo (padrão). Sobrepõe as opções rt_* a cada vez que o jogo aplica.",
  },
  ds_triggers: {
    label: "Gatilhos do DualSense",
    about: "Efeitos de gatilho adaptativo num DualSense: ligados (padrão), desligados ou automático (os do jogo).",
  },
  ds_haptics: {
    label: "Vibração háptica do DualSense",
    about: "Resposta háptica a partir da vibração do jogo num DualSense: automático (padrão), ligado ou desligado.",
  },
  ds_lightbar: {
    label: "Luz do DualSense",
    about: "Cor da barra de luz de um DualSense. Padrão: a do jogo.",
  },
  ds_strength_left: {
    label: "Força do gatilho esquerdo",
    about: "Força dos efeitos do gatilho esquerdo num DualSense: forte (padrão), média, fraca ou desligado.",
  },
  ds_strength_right: {
    label: "Força do gatilho direito",
    about: "Força dos efeitos do gatilho direito num DualSense: média (padrão), forte, fraca ou desligado.",
  },
  pad_a: {
    label: "Botão A do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_b: {
    label: "Botão B do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_x: {
    label: "Botão X do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_y: {
    label: "Botão Y do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_lb: {
    label: "Botão LB do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_rb: {
    label: "Botão RB do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_ls: {
    label: "Botão LS (analógico esquerdo) do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_rs: {
    label: "Botão RS (analógico direito) do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_view: {
    label: "Botão View do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_menu: {
    label: "Botão Menu do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_up: {
    label: "Botão direcional para cima do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_down: {
    label: "Botão direcional para baixo do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_left: {
    label: "Botão direcional para a esquerda do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  pad_right: {
    label: "Botão direcional para a direita do controle",
    about: "O que este botão do controle manda para o jogo. Padrão: ele mesmo. Muda na hora.",
  },
  display_mode: {
    label: "Modo de tela",
    about: "Sem bordas: ocupa o monitor inteiro com Direct Flip e Alt+Tab instantâneo (padrão). Em janela: janela comum, com moldura, que dá para mover. Alt+Enter alterna durante o jogo.",
  },
  hdr: {
    label: "HDR10",
    about: "Saída HDR10 (BT.2020 PQ). Precisa do HDR do Windows ligado para o monitor; sem ele, volta para SDR sem problemas.",
  },
  frame_rate: {
    label: "Limite de quadros",
    about: "Quantos quadros por segundo o jogo tenta fazer: o intervalo entre quadros que ele pede e o menor passo do relógio do jogo.",
  },
  upscaler: {
    label: "Upscaler",
    about: "O que aumenta a imagem: NVIDIA DLSS ou AMD FSR (FSR 4 nas placas AMD que têm, senão FSR 3.1), no lugar do upscaler do próprio jogo, que renderiza a dois terços do tamanho de saída (Desligado).",
  },
  upscaler_mode: {
    label: "Qualidade do upscaler",
    about: "Tamanho de renderização enquanto o DLSS ou o FSR aumenta a imagem, cada lado como fração da saída: nativo 1,0 (DLAA no DLSS, Native AA no FSR; só no Series X, usa mais VRAM), ultra qualidade 0,77, qualidade 0,667, equilibrado 0,58, desempenho 0,5, ultra desempenho 0,333, arredondado para o múltiplo de 16 pixels mais próximo.",
  },
  upscaler_sharpening: {
    label: "Nitidez do upscaler",
    about: "Força da nitidez na imagem aumentada (de desligado a 1,0): usa o AMD RCAS ou CAS com o DLSS, o RCAS do próprio FSR com o FSR, e nenhum com o upscaler do jogo.",
  },
  upscaler_sharpener: {
    label: "Filtro de nitidez do DLSS",
    about: "O filtro de nitidez usado com o DLSS: AMD RCAS (evita halos e reduz ruído, padrão) ou AMD CAS (realça o microcontraste conforme o contraste local). Muda na hora.",
  },
  ray_reconstruction: {
    label: "Ray Reconstruction",
    about: "Usa o DLSS para tirar o ruído dos reflexos e sombras com ray tracing. Precisa do nvngx_dlssd.dll. Os filtros espaciais do jogo são configurados ao abrir.",
  },
  frame_generation: {
    label: "Geração de quadros",
    about: "Imagens geradas entre os quadros do jogo: uma, duas ou três para cada (2x a 4x; o FSR faz 2x, 3x e 4x com quadros que a camada cria a partir dos vetores de movimento; o XeSS faz 2x em NVIDIA/AMD e até 4x na Intel Arc). Precisa de DLSS, FSR ou XeSS ligado.",
  },
  frame_generator: {
    label: "Gerador de quadros",
    about: "Quem gera as imagens entre os quadros do jogo: geração de quadros do NVIDIA DLSS (Streamline; RTX 40/50 ou MFG-Unlocker), AMD FSR (2x em qualquer placa; 3x e 4x com quadros que a camada cria) ou Intel XeSS (2x em NVIDIA/AMD, 2x a 4x na Intel Arc; libxess_fg.dll e libxell.dll na pasta xess\\ ao lado do victory-amd.exe; vale depois de reabrir o jogo).",
  },
  reflex: {
    label: "NVIDIA Reflex",
    about: "O driver começa a lógica de cada quadro o mais tarde que a placa aguenta, então o que você faz no controle aparece antes. O Boost também mantém a placa no clock máximo. Só placas NVIDIA.",
  },
  texture_detail: {
    label: "Detalhe das texturas",
    about: "Texturas em streaming um ou dois níveis mais grossas do que o jogo pede, em qualquer distância: cada nível abaixo tira cerca de três quartos da memória das texturas mais próximas na placa. Para placas com a memória cheia (a linha VRAM do painel, F9).",
  },
  depth_of_field: {
    label: "Profundidade de campo",
    about: "Experimental. Desligado: sem o desfoque de profundidade de campo, tudo fica em foco.",
  },
  first_person: {
    label: "Primeira pessoa",
    about: "Muda para a visão do personagem a pé e dirigindo. O F7 também alterna. Só na versão 1.0.2.1 do jogo.",
  },
  vignette: {
    label: "Vinheta",
    about: "Experimental. Desligado: os cantos da imagem não escurecem (a passada final fica um pouco mais lenta).",
  },
  aim_vignette: {
    label: "Vinheta ao mirar e correr",
    about: "Experimental, só na versão 1.0.2.1 do jogo. Desligado: sem a vinheta escura ao mirar ou andar rápido; a exposição também fica como está.",
  },
  dark_edges: {
    label: "Bordas escuras da tela",
    about: "Experimental e parcial: se aparecerem blocos quadrados, ligue de novo. Desligado: o topo, a base e as laterais não escurecem.",
  },
  heat_haze: {
    label: "Distorção do calor",
    about: "Experimental. Desligado: tira a ondulação do calor e mantém o céu e a atmosfera intactos.",
  },
  draw_scale: {
    label: "Distância de desenho",
    about: "Escala as distâncias de detalhe de objetos e grama e, abaixo de 100%, descarta mais objetos pequenos, para cortar chamadas de desenho da CPU na hora.",
  },
  crowd_density: {
    label: "Densidade de pedestres",
    about: "Escala na hora a quantidade de pedestres e cenas do ambiente (0% a 150%), para cortar IA e desenho na CPU (1.0.2.1).",
  },
  traffic_density: {
    label: "Densidade do trânsito",
    about: "Escala na hora a quantidade de veículos na rua e estacionados (0% a 150%), para cortar simulação e desenho na CPU (1.0.2.1).",
  },
  scaling_mode: {
    label: "Escala de renderização do jogo",
    about: "O tamanho de renderização do próprio jogo como fração da saída; quando o DLSS ou o FSR aumenta a imagem, vale o tamanho deles.",
  },
  taa: {
    label: "Anti-aliasing temporal",
    about: "O anti-aliasing temporal do jogo: 0 desliga, acima de 0 liga (1 é o padrão do jogo).",
  },
  motion_blur: { label: "Desfoque de movimento", about: "O desfoque de movimento do jogo." },
  motion_blur_limit: {
    label: "Limite do desfoque de movimento",
    about: "O desfoque mais longo, o limite do comprimento do desfoque de movimento (o padrão do jogo é 16).",
  },
  motion_blur_scale: {
    label: "Intensidade do desfoque de movimento",
    about: "Força do desfoque de movimento, um fator sobre o comprimento dele (o padrão do jogo é 1).",
  },
  gamma: {
    label: "Gama",
    about: "O gama da imagem: 2,4 no padrão do jogo, que é 15 (gama × 0,0533 + 1,6).",
  },
  sync_interval: {
    label: "Intervalo de sincronização",
    about: "Atualizações do monitor por quadro; só define a taxa de quadros quando o limite de quadros é 0.",
  },
  desired_fps: {
    label: "Taxa de quadros desejada",
    about: "Uma taxa de quadros que o jogo guarda ao lado do limite; não foi achado nada que a leia.",
  },
  directional_shadow_quality: { label: "Qualidade das sombras do sol", about: "Qualidade das sombras do sol." },
  global_illumination_quality: { label: "Qualidade da iluminação global", about: "Qualidade da iluminação global." },
  graphics_quality_preset: {
    label: "Predefinição gráfica",
    about: "O número da predefinição gráfica do jogo; não foi achado nada que o leia.",
  },
  lighting_quality: { label: "Qualidade da iluminação", about: "Qualidade da iluminação." },
  local_shadow_quality: { label: "Qualidade das sombras locais", about: "Qualidade das sombras das luzes locais." },
  mirror_quality: { label: "Qualidade dos espelhos", about: "Qualidade dos reflexos em espelhos." },
  particle_quality: { label: "Qualidade das partículas", about: "Qualidade das partículas." },
  reflection_quality: { label: "Qualidade dos reflexos", about: "Qualidade dos reflexos." },
  subsurface_scatter_quality: {
    label: "Dispersão subsuperficial",
    about: "Qualidade da dispersão subsuperficial (pele e materiais parecidos).",
  },
  tessellation: { label: "Tesselação", about: "Nível de tesselação." },
  texture_quality: {
    label: "Qualidade das texturas",
    about: "Qualidade das texturas; não foi achado nada que a leia.",
  },
  volumetrics_quality: {
    label: "Qualidade dos efeitos volumétricos",
    about: "Qualidade dos efeitos volumétricos (neblina, feixes de luz).",
  },
  water_quality: { label: "Qualidade da água", about: "Qualidade da água." },
  async_compute_enabled: {
    label: "Computação assíncrona",
    about: "Deixa o jogo usar a fila de computação assíncrona.",
  },
  alpha_transmission: {
    label: "Luz através de superfícies finas",
    about: "Qualidade da luz que atravessa superfícies finas (folhas, tecido).",
  },
  bvh_quality: {
    label: "Qualidade da estrutura de ray tracing",
    about: "Qualidade das estruturas de ray tracing.",
  },
  damage_models_enabled: { label: "Modelos de dano", about: "Modelos de dano de veículos e objetos." },
  decal_quality: { label: "Qualidade dos decalques", about: "Qualidade dos decalques." },
  decoration_resolution_shift: {
    label: "Redução das texturas de decoração",
    about: "Resolução das texturas de decoração, como uma redução em potências de dois.",
  },
  deepsurface_quality: {
    label: "Qualidade das superfícies profundas",
    about: "Qualidade das superfícies que se deformam (neve, lama, areia).",
  },
  directional_screen_space_shadow_quality: {
    label: "Sombras do sol em espaço de tela",
    about: "Qualidade das sombras do sol em espaço de tela.",
  },
  fur_display_quality: { label: "Qualidade dos pelos", about: "Qualidade dos pelos." },
  grass_lod: { label: "Distância de detalhe da grama", about: "Escala da distância de detalhe da grama." },
  hair_gpu_memory_budget: { label: "Memória dos cabelos", about: "Orçamento de memória dos cabelos na placa." },
  hair_simulation_quality: { label: "Simulação dos cabelos", about: "Qualidade da simulação dos cabelos." },
  lod_scale: { label: "Distância de detalhe dos objetos", about: "Escala da distância de detalhe dos objetos." },
  tex_lod_scale_global: {
    label: "Distância das texturas: todas",
    about: "Escala da distância de detalhe das texturas, todas as texturas.",
  },
  tex_lod_scale_mat_high: {
    label: "Distância das texturas: materiais de alto detalhe",
    about: "Escala da distância de detalhe das texturas, materiais de alto detalhe.",
  },
  tex_lod_scale_mat_med: {
    label: "Distância das texturas: materiais de detalhe médio",
    about: "Escala da distância de detalhe das texturas, materiais de detalhe médio.",
  },
  tex_lod_scale_mat_low: {
    label: "Distância das texturas: materiais de baixo detalhe",
    about: "Escala da distância de detalhe das texturas, materiais de baixo detalhe.",
  },
  tex_lod_scale_buildings: {
    label: "Distância das texturas: prédios",
    about: "Escala da distância de detalhe das texturas, prédios.",
  },
  tex_lod_scale_objects: {
    label: "Distância das texturas: objetos",
    about: "Escala da distância de detalhe das texturas, objetos.",
  },
  tex_lod_scale_hd: {
    label: "Distância das texturas: modelos HD",
    about: "Escala da distância de detalhe das texturas, modelos de alto detalhe.",
  },
  tex_lod_scale_orphan_hd: {
    label: "Distância das texturas: modelos HD avulsos",
    about: "Escala da distância de detalhe das texturas, modelos de alto detalhe sem modelo pai.",
  },
  tex_lod_scale_lod: {
    label: "Distância das texturas: modelos distantes",
    about: "Escala da distância de detalhe das texturas, modelos distantes.",
  },
  tex_lod_scale_slod1: {
    label: "Distância das texturas: longe, nível 1",
    about: "Escala da distância de detalhe das texturas, modelos bem distantes, nível 1.",
  },
  tex_lod_scale_slod2: {
    label: "Distância das texturas: longe, nível 2",
    about: "Escala da distância de detalhe das texturas, modelos bem distantes, nível 2.",
  },
  tex_lod_scale_slod3: {
    label: "Distância das texturas: longe, nível 3",
    about: "Escala da distância de detalhe das texturas, modelos bem distantes, nível 3.",
  },
  tex_lod_scale_slod4: {
    label: "Distância das texturas: longe, nível 4",
    about: "Escala da distância de detalhe das texturas, modelos bem distantes, nível 4.",
  },
  small_cull_threshold: {
    label: "Tamanho mínimo dos objetos",
    about: "Tamanho abaixo do qual objetos pequenos não são desenhados.",
  },
  max_tex_upgrades_per_frame: {
    label: "Melhorias de textura por quadro",
    about: "No máximo quantas texturas o streaming melhora a cada quadro.",
  },
  texture_streaming_quality: {
    label: "Qualidade do streaming de texturas",
    about: "Qualidade do streaming de texturas.",
  },
  lens_flares_screen_res_div_exponent: {
    label: "Redução dos reflexos de lente",
    about: "Resolução dos reflexos de lente, como uma divisão da tela em potências de dois.",
  },
  ped_max_texture_quality: { label: "Limite das texturas das pessoas", about: "Qualidade máxima das texturas das pessoas." },
  ped_prop_max_texture_quality: {
    label: "Limite das texturas dos acessórios das pessoas",
    about: "Qualidade máxima das texturas dos acessórios das pessoas.",
  },
  pom_quality: { label: "Qualidade do parallax occlusion", about: "Qualidade do parallax occlusion mapping." },
  rt_directional_shadows: { label: "Sombras do sol com ray tracing", about: "Sombras do sol com ray tracing." },
  rt_local_shadows: { label: "Sombras locais com ray tracing", about: "Sombras das luzes locais com ray tracing." },
  rt_lod_light_shadows: { label: "Luzes distantes com ray tracing", about: "Sombras das luzes distantes com ray tracing." },
  rt_dynamic_shadows: {
    label: "Sombras em movimento com ray tracing",
    about: "Sombras de objetos em movimento com ray tracing.",
  },
  shadow_alpha_shadow_quality: {
    label: "Sombras de superfícies transparentes",
    about: "Qualidade das sombras de superfícies transparentes.",
  },
  shadow_alpha_tinted_shadows: {
    label: "Sombras coloridas de transparentes",
    about: "Sombras coloridas de superfícies transparentes.",
  },
  shadow_grass_shadows: { label: "Sombras da grama", about: "Qualidade das sombras da grama." },
  shadow_long_shadows: { label: "Sombras longas", about: "Sombras longas." },
  shadow_particle_shadows: { label: "Sombras das partículas", about: "Sombras das partículas." },
  shadow_soft_shadows: { label: "Sombras suaves", about: "Sombras suaves." },
  sharpen_intensity: {
    label: "Nitidez (avançada)",
    about: "Uma segunda força de nitidez, da parte avançada; não foi achado nada que a leia.",
  },
  ssro_sample_count: {
    label: "Amostras em espaço de tela",
    about: "Amostras dos reflexos e da oclusão em espaço de tela.",
  },
  transfer_queues_enabled: { label: "Filas de transferência", about: "Deixa o jogo usar as filas de transferência." },
  tree_quality: { label: "Qualidade das árvores", about: "Qualidade das árvores." },
  tree_tessellation_enabled: { label: "Tesselação das árvores", about: "Tesselação das árvores." },
  imposter_quality: {
    label: "Qualidade dos impostores",
    about: "Qualidade dos impostores (imagens planas no lugar de objetos distantes).",
  },
  vehicle_lod_bias: { label: "Ajuste de detalhe dos veículos", about: "Ajuste do nível de detalhe dos veículos." },
  vehicle_max_texture_quality: { label: "Limite das texturas dos veículos", about: "Qualidade máxima das texturas dos veículos." },
  vehicle_hd_count: { label: "Veículos em alto detalhe", about: "Quantos veículos ficam em alto detalhe ao mesmo tempo." },
  volumetrics_lighting_quality: {
    label: "Iluminação dos efeitos volumétricos",
    about: "Qualidade da iluminação dos efeitos volumétricos.",
  },
  volumetrics_raymarch_resolution_unclamped: {
    label: "Volumétricos em resolução total",
    about: "Ray marching dos efeitos volumétricos sem limite de resolução.",
  },
  water_lighting_quality: { label: "Iluminação da água", about: "Qualidade da iluminação da água." },
  water_reflection_res_x: { label: "Largura do reflexo da água", about: "Largura do reflexo da água." },
  water_reflection_res_y: { label: "Altura do reflexo da água", about: "Altura do reflexo da água." },
  water_reflection_ssr: {
    label: "Reflexo em espaço de tela na água",
    about: "Reflexos em espaço de tela na água.",
  },
  water_simulation_quality: { label: "Simulação da água", about: "Qualidade da simulação da água." },
  water_surface_wave_sim_quality: {
    label: "Simulação das ondas",
    about: "Qualidade da simulação das ondas na superfície da água.",
  },
  water_tessellation_quality: { label: "Tesselação da água", about: "Tesselação da água." },
  weapon_max_texture_quality: { label: "Limite das texturas das armas", about: "Qualidade máxima das texturas das armas." },
  world_height_shadow_quality: {
    label: "Sombras do mapa de altura",
    about: "Qualidade das sombras do mapa de altura do mundo.",
  },
  map_msaa: { label: "Multiamostragem do mapa", about: "Multiamostragem (MSAA) do mapa." },
  vrs_enabled: { label: "Sombreamento de taxa variável", about: "Sombreamento de taxa variável (VRS)." },
  timecycle_quality: { label: "Qualidade do ciclo do dia", about: "Qualidade dos efeitos da hora do dia." },
  manual_mip_bias: {
    label: "Ajuste do nível das texturas",
    about: "Ajuste manual do nível das texturas (abaixo de 0 mais nítido, acima de 0 mais borrado).",
  },
};

const choicePt: Record<string, string> = {
  off: "Desligado",
  on: "Ligado",
  borderless: "Sem bordas",
  windowed: "Em janela",
  boost: "Boost",
  full: "Completo",
  "1 level down": "1 nível abaixo",
  "2 levels down": "2 níveis abaixo",
  native: "Nativo",
  "ultra quality": "Ultra qualidade",
  quality: "Qualidade",
  balanced: "Equilibrado",
  performance: "Desempenho",
  "ultra performance": "Ultra desempenho",
  low: "Baixo",
  medium: "Médio",
  high: "Alto",
  ultra: "Ultra",
  "DLSS where the card has it, else FSR": "DLSS se a placa tiver, senão FSR",
};

const acronyms: Record<string, string> = { dlss: "DLSS", fsr: "FSR", xess: "XeSS", rcas: "RCAS", cas: "CAS" };

/** O valor como aparece na tela: "0.25" vira "0,25" em português; "off" vira "Desligado" ou "Off". */
export function choiceFor(choice: string, lang: Lang): string {
  if (acronyms[choice]) return acronyms[choice];
  if (lang === "en") return choice.charAt(0).toUpperCase() + choice.slice(1);
  if (/^-?\d+\.\d+%?$/.test(choice)) return choice.replace(".", ",");
  return choicePt[choice] ?? choice;
}

/** Nome e descrição de uma opção: em inglês, o texto original do motor. */
export function optionText(key: string, label: string, about: string, lang: Lang): { label: string; about: string } {
  return lang === "en" ? { label, about } : (gameText[key] ?? { label, about });
}
