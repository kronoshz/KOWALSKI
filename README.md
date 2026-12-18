# KOWALSKI

**Camada de compatibilidade para rodar a versão Xbox Series de um jogo no Windows, com foco em placas AMD Radeon.**
Escrita em Rust sobre Direct3D 12, com launcher próprio (Tauri 2 + React).

> **English summary.** KOWALSKI is a compatibility layer that runs the Xbox Series X|S build of a game natively on Windows
> x64. It loads the console's x86-64 executable inside its own process, re-implements the console's system API, and translates
> the console's GPU command streams and shaders to Direct3D 12. It targets AMD Radeon GPUs (tested on an RX 7600 8 GB), supports
> hardware ray tracing, Intel XeSS and AMD FSR upscaling and frame generation, and ships with a launcher and a Windows
> installer. It is a GPL-3.0 fork of VIctory Bogdy V2.4.0 (itself descended from VODKA and larp). **It contains no game files:
> you need your own copy of the game.** Status: usable but not stable. See [Estado atual](#estado-atual-leia-antes-de-instalar).

---

## Sumário

- [O que é](#o-que-é)
- [Estado atual (leia antes de instalar)](#estado-atual-leia-antes-de-instalar)
- [Instalação](#instalação)
- [Requisitos](#requisitos)
- [Como usar](#como-usar)
- [O launcher](#o-launcher)
- [Idiomas](#idiomas)
- [Como funciona por dentro](#como-funciona-por-dentro)
- [O que o KOWALSKI 1.0.0 muda em relação ao VIctory Bogdy V2.4.0](#o-que-o-kowalski-100-muda-em-relação-ao-victory-bogdy-v240)
- [Opções avançadas (variáveis de ambiente)](#opções-avançadas-variáveis-de-ambiente)
- [Diagnóstico e relato de problemas](#diagnóstico-e-relato-de-problemas)
- [Compilar a partir do código-fonte](#compilar-a-partir-do-código-fonte)
- [Estrutura do repositório](#estrutura-do-repositório)
- [Licença, créditos e aviso legal](#licença-créditos-e-aviso-legal)

---

## O que é

Um console Xbox Series X|S roda executáveis x86-64 compilados para a CPU Zen 2, e usa uma API de sistema e uma API gráfica
próprias (a variante D3D12.X). O KOWALSKI roda esse mesmo executável **nativamente, dentro do processo no Windows**, sem emular a
CPU, e troca por baixo dele o que muda de plataforma:

- a **API de sistema do console** (memória, arquivos, threads, áudio, rede, entrada...) é reimplementada em Rust;
- os **comandos de GPU** que o jogo grava (D3D12.X) são traduzidos e executados em Direct3D 12 do Windows;
- os **shaders** do console (DXBC/DXIL com código GFX10 do console) são convertidos para shaders que a sua placa entende;
- os **dados** do jogo (texturas em layout do console, áudio, containers) são convertidos na **sua** máquina, a partir dos **seus**
  arquivos, para um cache local. Nada disso é distribuído pelo projeto.

O alvo é a **AMD Radeon** (prioridade para RDNA 3 e para a RX 7600). Há um caminho NVIDIA, mas é experimental e não é o foco.

### Recursos

| Área | O que existe |
| --- | --- |
| Upscaling | Intel **XeSS** e AMD **FSR**, com resolução interna e de saída separadas |
| Geração de quadros | XeSS Frame Generation e FSR Frame Generation (via proxy de swap chain) |
| Ray tracing | Ray tracing por hardware (DXR): as estruturas de aceleração do console são traduzidas e reconstruídas no host |
| Shaders | Tradução automática + shaders de substituição ajustados à AMD (`shaders/replace-amd`) |
| Cache de pipelines | Pipelines compilados ficam em cache; **Preparar** compila os já usados sem abrir o jogo |
| Memória de vídeo | Pool de alias de heaps, paginação de streaming e proteção de VRAM (limites de uso antes de estourar) |
| Carregamento | Emulação do armazenamento do console (DirectStorage, descompressão BCPack, deflate) |
| Telas | Ultrawide e resolução livre (VI-Ultrawide), HDR, FOV, escala do painel |
| Diagnóstico | Relatório de travamento da GPU (DRED), log de memória, análise de logs no launcher |
| Menu no jogo | Bogdy Menu (F10) |

---

## Estado atual (leia antes de instalar)

O KOWALSKI 1.0.3 **roda o jogo, mas não está estável**. O que se sabe, com a evidência de cada ponto:

1. **Travamentos de GPU (`DXGI_ERROR_DEVICE_HUNG`).** O jogo pode fechar a qualquer momento com a placa removida pelo driver.
   Esta versão traz uma **mitigação** para um programa de vértices específico (hash `81749e9de9a48b7b`): um teto no número de
   instâncias dos draws indiretos dele, calculado na GPU. Em testes, ela foi acionada em todas as sessões e **não houve travamento em
   quatro sessões de cerca de 10, 9, 2,5 e 5 minutos**. Isso **não prova** a correção: faltam várias sessões longas. Desligue com
   `BOGDY_GUARD_DRAW=0` se suspeitar dela. Não trate o travamento como resolvido.
2. **Queda forte de FPS com 8 GB de VRAM.** Em locais pesados, o uso de VRAM passa do orçamento em 700 a 1200 MB e o FPS cai para
   cerca de 8 a 11 (GPU em 18 a 57 ms por quadro). Numa sessão boa de uma hora, com cerca de 5800 a 6000 draws por quadro, o jogo ficou
   em cerca de **22,8 FPS nativos**. A causa mais provável é o **excesso de VRAM + a cena**, e não a mitigação acima (a queda também
   aparece sem ela). Não há correção ainda; as medições estão em andamento.
3. **A meta de 30 FPS nativos na cidade não foi atingida.** Em condições boas o motor fica em torno de 20 a 23 FPS nativos, no
   modo Series S, a 1080p. O FPS "gerado" pela geração de quadros **é um número separado** e não deve ser confundido com o nativo.
4. **O ray tracing é o principal consumidor de memória, e não pode ser desligado de verdade.** Escolher `ray tracing = off` nas
   configurações só muda o preset do jogo; o motor continua construindo as estruturas por hardware. Forçar `BOGDY_RT=off` deixa
   a luz do jogo vazar (todo raio dá "miss") e, em algumas placas AMD, trava a GPU. Um motor de luz alternativo foi estudado
   ([`docs/MOTOR-DE-LUZ-DEBATE.md`](docs/MOTOR-DE-LUZ-DEBATE.md)), mas **não está implementado**.
5. **Testado em um único computador:** Ryzen 5 5500, 16 GB de RAM, RX 7600 de 8 GB, Windows 11. Outras placas e outros drivers
   podem se comportar de forma diferente. NVIDIA é experimental.
6. **O instalador não é assinado.** O Windows SmartScreen vai avisar; confira o SHA-256 na página da release.

Se você quer **estabilidade para jogar sessões longas**, hoje este projeto não a garante.

---

## Instalação

1. Instale o [PowerShell 7](https://aka.ms/powershell-release?tag=stable) (`winget install --id Microsoft.PowerShell`) e o
   [Visual C++ Redistributable x64](https://aka.ms/vs/17/release/vc_redist.x64.exe).
2. Baixe o `KOWALSKI_1.0.3_x64-setup.exe` na [página de releases](https://github.com/kronoshz/KOWALSKI/releases) e confira o SHA-256
   com o `SHA256SUMS.txt` da mesma página.
3. Execute o instalador (pede administrador). Ele mostra as licenças de cada componente e instala em `C:\Program Files\KOWALSKI`.
4. O **jogo não vem junto**: você precisa ter a sua própria cópia da versão Xbox Series.

Dados, cache e logs ficam em `%LOCALAPPDATA%\kowalski`, e o desinstalador **não** os apaga.

## Requisitos

- Windows 11 x64 (o único testado; o 10 deve servir, mas não foi verificado), com CPU que tenha **AVX2, BMI2 e FMA** (todo Ryzen; Intel desde a Haswell).
- GPU AMD Radeon com driver atual. **Só a RX 7600 (RDNA 3) de 8 GB foi medida**; há relatos de travamento em RDNA 2 nos comentários do código. Menos de 8 GB de VRAM não foi testado.
- 16 GB de RAM (medido). SSD recomendado: o cache de shaders e pipelines é grande.
- PowerShell 7 e Visual C++ Redistributable x64.
- A sua cópia do jogo (a pasta que contém `game_scarlett_master.exe`).

## Como usar

1. Abra o **KOWALSKI** pelo menu Iniciar.
2. Na tela **Jogar**, escolha a pasta do jogo.
3. Escolha o console (Series S é o modo medido) e um preset gráfico; o launcher sugere um para a sua placa.
4. Clique em **Preparar** uma vez (traduz shaders e compila pipelines sem abrir o jogo) e depois em **Jogar**. A primeira abertura
   é lenta: é o cache sendo construído.

---

## O launcher

O launcher (Tauri 2 + React) vem no instalador; o código-fonte dele **não está neste repositório**. Ele tem seis páginas:

- **Jogar:** confere o pacote e o jogo, abre o motor, mostra o estado e deixa parar a sessão.
- **Configurações:** as opções do `settings.ini` do jogo (resolução, qualidade, upscaling, geração de quadros, ray tracing, HDR, FOV...)
  e presets Ultra, Alto, Médio e Baixo. O preset segura as opções que mais gastam VRAM em placas com pouca memória.
- **Mods:** liga e desliga os mods do pacote e adiciona os seus.
- **Dependências:** instala FSR, XeSS e DLSS direto das páginas dos fabricantes, com SHA-256 conferido, numa pasta do usuário.
- **Diagnóstico:** lê os logs de cada sessão (FPS no mundo, fila de pipelines, desenhos descartados, causa provável do fechamento),
  mostra o hardware e quanta VRAM os outros programas usam.
- **Atualizações:** avisa de uma release nova (API pública do GitHub, no máximo a cada 6 horas) e, se você pedir, baixa o instalador, confere o SHA-256 e o abre.

O launcher conversa com o motor só pelos scripts `scripts\PLAY_AMD.ps1` e `PREPARE_AMD.ps1`, pelas chaves de `scripts/engine-switches.txt` e pelo `BOGDY-BUILD-ID` gravado no executável.

---

## Idiomas

Há **duas coisas diferentes** com "idioma" no projeto, e elas não dependem uma da outra:

| O quê | Onde fica | Idiomas | Como trocar |
| --- | --- | --- | --- |
| **O launcher** (as telas do programa `KOWALSKI.exe`) | dentro do launcher | Português (Brasil) e inglês | Configurações → Geral → Idioma do launcher. Vale na hora. |
| **Os textos do motor dentro do jogo** (menu F10, painel de desempenho F9, tela de carregamento, avisos do motor) | `locales/*.json` | Inglês, espanhol e português (Brasil) | Configurações do launcher → "Idioma do jogo (menus do motor)", ou a mesma opção no menu F10, ou a variável `BOGDY_LANGUAGE`. |

Os **textos do próprio jogo** (legendas, menus do Xbox, diálogos) vêm dos arquivos do jogo e **não** passam por aqui.

O padrão do idioma do motor é `auto`: segue o idioma do Windows e, se não houver catálogo para ele, usa o inglês. Para o português,
`pt-BR`, `pt_BR.UTF-8`, `pt` e `pt-PT` apontam para o mesmo catálogo.

Cada idioma é um arquivo em [`locales/`](locales/) (`en.json`, `es.json`, `pt-BR.json`). O inglês é a base e é obrigatório. Um idioma novo
entra só de soltar o arquivo ali: o `build.rs` do `bogdy-core` o descobre na compilação e **recusa** o build se a tag ou o nome
faltar, se a tag repetir, se uma chave for inválida ou não existir no inglês. O teste
`every_catalog_is_sorted_unique_complete_and_keeps_english_placeholders` (`cargo test -p bogdy-core`) confere o resto: chaves em ordem, nenhuma
chave do inglês sem tradução e os mesmos marcadores (`{0}`, `{1}`...) do inglês. O texto de protocolo e os valores
salvos das opções continuam em inglês em todos os idiomas, para o `settings.ini` não mudar conforme o idioma.

Para traduzir, copie `locales/en.json`, troque `tag`, `name` e `aliases`, traduza só o texto à direita de cada chave e mantenha as chaves
em ordem alfabética. Se acrescentar o idioma à lista de escolhas, edite também a linha `language` de `crates/bogdy-game/src/settings.rs` (o launcher mantém uma cópia dessa tabela, fora deste repositório, e precisa da mesma escolha).

---

## Como funciona por dentro

O motor é um workspace Rust (`crates/`, `apps/bogdy`). O fluxo, do executável do console até a tela:

| Crate | Função |
| --- | --- |
| `bogdy-pe` | Análise somente-leitura de imagens PE32+ e bibliotecas de importação COFF |
| `bogdy-loader` | Carrega o executável x86-64 do console **como um módulo real do Windows**, sem rodar o ponto de entrada nem resolver importações; o código roda nativo |
| `bogdy-hle` | Implementação da superfície da API de sistema do Xbox (`xgameruntime`, `xmem`, `d3d12_xs`...), por módulo |
| `bogdy-gpu` | D3D12.X sobre D3D12 do host: dispositivo, recursos, filas, listas, descritores, assinaturas de comando, pipelines, ray tracing, indireto, memória |
| `bogdy-shader` | Shaders Xbox (contêiner DXBC/DXIL com código GFX10 do console) para shaders do host |
| `bogdy-formats` | Formatos de dados da plataforma: layouts de textura (tiled), texturas comprimidas, codecs de áudio |
| `bogdy-pipeline` | Conversão offline dos dados do usuário para formatos do host, com cache endereçado por conteúdo |
| `bogdy-game` | O que é específico do jogo: contêineres, identidades de build, ganchos e patches |
| `bogdy-core` | Caminhos, a trava que impede dados do jogo na árvore de código, registro de eventos |
| `bogdy-ultrawide`, `bogdy-opus`, `bogdy-deflate`, `bogdy-tracy` | Ultrawide, decodificador Opus, descompressão deflate e instrumentação de profiler |

Pontos de projeto que importam para quem for mexer:

- **Endereços de GPU são endereços de CPU.** A memória do console é unificada; `bogdy-gpu` mantém os limites de gravação das listas
  em zero para que cada comando chegue como chamada e possa ser executado no D3D12 do host.
- **Identidade do cache de pipelines.** Toda variável `BOGDY_*` que não esteja em `RUNTIME_ONLY`
  (`crates/bogdy-gpu/src/pipeline/manifest.rs`) entra na identidade do *warm manifest*; mudar uma delas invalida o cache. O Preparar e o
  Jogar põem o mesmo ambiente por esse motivo.
- **Lista de chaves.** Os scripts de início só repassam ao motor as variáveis listadas em `scripts/engine-switches.txt`; uma chave
  fora da lista é descartada **em silêncio**. `scripts/CHECK_SWITCHES.ps1` confere e `-Update` regenera a lista.
- **Nenhum dado do jogo no repositório.** `bogdy-core` tem uma trava para isso, e o `.gitignore` bloqueia os formatos conhecidos.

---

## Novidades da 1.0.3

- **Correção em Atualizações:** depois de atualizar o launcher, a página não mostra mais uma consulta antiga (como "v1.0.1 disponível" estando na 1.0.2). O launcher refaz a conta contra a versão instalada e consulta de novo ao abrir. Quem está na 1.0.2 atualiza pelo próprio launcher.
- O motor continua o mesmo da 1.0.1.

## Novidades da 1.0.2

- **Atualizar por dentro do launcher.** Em Atualizações, o botão **Baixar e instalar** baixa o instalador da release, confere o SHA-256 contra o `SHA256SUMS.txt` da mesma release e o abre (o Windows pede administrador; o launcher reabre no fim). Não atualiza com o jogo aberto. Quem está na 1.0.1 ou antes precisa instalar a 1.0.2 manualmente uma vez; as próximas saem pelo launcher.
- O motor é o mesmo da 1.0.1.

## Novidades da 1.0.1

- **Português (Brasil)** nos textos do motor dentro do jogo (menu F10, painel F9, tela de carregamento), ao lado de inglês e espanhol. Veja [Idiomas](#idiomas).
- **Interface própria**: o F10, o F9 e a tela de carregamento ganharam a marca KOWALSKI (monograma "K" e etiqueta ENGINE) e uma paleta nova, azul-gelo e laranja. O texto "BY BOGDY" saiu de tudo o que o jogador vê, inclusive do título da janela e do ícone.
- O separador de milhar da tela de carregamento acompanha o idioma (`12.340` em espanhol e português).

Nada nas correções de GPU mudou: o estado descrito em "Estado atual" continua valendo.

---

## O que o KOWALSKI 1.0.0 muda em relação ao VIctory Bogdy V2.4.0

O ponto de partida é o **VIctory Bogdy V2.4.0, importado sem mudanças** (commit `Importa o VIctory Bogdy V2.4.0`). Tudo o que veio depois
está no histórico do git e em [`NOTICE.md`](NOTICE.md), com data e arquivo:

- **XeSS Frame Generation reserva VRAM** no orçamento do motor, e o log de memória passa a mostrar a memória do processo fora dos
  pools e a memória compartilhada (`cardmem.rs`).
- **Relatório de travamento da GPU (DRED) mostra os argumentos dos draws indiretos** em voo e onde eles moram.
- **Trava de instâncias nos draws indiretos** do programa `81749e9de9a48b7b` (mitigação sob teste; ver [Estado atual](#estado-atual-leia-antes-de-instalar)).
- **Alias de texturas escritas** (`BOGDY_ALIAS_WRITTEN_APART`): com o limite de overlap desligado, texturas escritas de formatos
  diferentes ficam separadas no pool de alias, evitando blocos coloridos. Reduziu o pool de 1478 para 1221 MB num teste, **sem resolver**
  o estouro de VRAM.
- **Lista de chaves** (`scripts/engine-switches.txt`) com as duas chaves novas.
- **Launcher próprio**, nome e identidade KOWALSKI, e o instalador (publicados na página de releases).

---

## Opções avançadas (variáveis de ambiente)

Só valem as chaves listadas em `scripts/engine-switches.txt`. A lista completa e comentada (em espanhol, herdada do VIctory Bogdy) está em
[`docs/environment-variables.md`](docs/environment-variables.md). As que o KOWALSKI 1.0.0 acrescentou ou passou a usar nos testes:

| Variável | Efeito |
| --- | --- |
| `BOGDY_GUARD_DRAW` | Trava de instâncias nos draws indiretos. Sem valor ou `1`: só o programa listado. `all`: todos. `0`: desligada |
| `BOGDY_ALIAS_OVERLAP_LIMIT` | `0` liga a "economia de VRAM" do pool de alias (menos memória, mais risco gráfico). Padrão: ligado |
| `BOGDY_ALIAS_WRITTEN_APART` | `0` desliga a separação de texturas escritas de formatos diferentes (só atua com o limite de overlap desligado) |
| `BOGDY_MEM_LOG` | `1` escreve a cada 10 s no log o uso de memória de vídeo por nome de alocação |
| `BOGDY_RT_POSITIONS_MB` | Tamanho do pool de posições do ray tracing (MiB, de 1 a 4095; padrão 512; reservado e mapeado sob demanda) |

---

## Diagnóstico e relato de problemas

Os logs ficam em `%LOCALAPPDATA%\kowalski\logs` (um conjunto por sessão: `*runtime.log`, `*.stdout.log`, `*.exit.json`). A página
**Diagnóstico** do launcher resume cada sessão. Ao abrir uma issue, inclua:

- o **id da build** (aparece na barra lateral do launcher; é o `BOGDY-BUILD-ID` gravado no executável), a sua GPU e a versão do driver;
- o **FPS nativo** e, se usar geração de quadros, o FPS gerado **separadamente**;
- o `*runtime.log` e o `*.exit.json` da sessão, **depois de conferir que não têm dados pessoais** (caminhos com o seu usuário do Windows, por exemplo).

Para travamentos de GPU, rode com `BOGDY_D3D12_DRED=1` e anexe o relatório.

---

## Compilar a partir do código-fonte

Requisitos: Windows x64, Rust (o `rust-toolchain.toml` fixa a versão e o alvo `x86_64-pc-windows-msvc`), Microsoft C++ Build Tools.

```powershell
# testes do motor (o mesmo que roda no CI)
cargo test --workspace --locked

# motor com o perfil de publicação (LTO fat, um único módulo de código)
pwsh -File scripts\BUILD_AMD.ps1            # saída em build\artifacts\<commit>-<cpu>-<hora>\
```

O build do motor com LTO fat leva dezenas de minutos. A trava do `bogdy-core` impede commitar dados do jogo.

## Estrutura do repositório

```
apps/bogdy/         o executável (victory-amd.exe)
crates/             as bibliotecas do motor (tabela acima)
locales/            os textos do motor dentro do jogo: en, es e pt-BR (veja "Idiomas")
shaders/            shaders de substituição em HLSL (replace/ geral, replace-amd/ para AMD)
scripts/            PLAY_AMD, PREPARE_AMD, BUILD_AMD, CHECK_SWITCHES, lista de chaves
packaging/          arquivos de empacotamento e as licenças de terceiros
third-party/        código de terceiros compilado junto
linux/              scripts experimentais de arranque via Proton (sem teste)
docs/               documentação
```

---

## Licença, créditos e aviso legal

- O KOWALSKI é distribuído sob a **GNU GPL v3.0** ([`LICENSE`](LICENSE)). O código-fonte correspondente a cada release é a árvore da
  etiqueta dela neste repositório.
- É um **fork do VIctory Bogdy V2.4.0**, que é uma versão modificada de **VODKA**, **vodka-rdna**, **larp** e **larp-amd**, todos GPL-3.0,
  e carrega trabalho de vários outros autores. **A lista completa, com a procedência de cada parte portada, está em
  [`NOTICE.md`](NOTICE.md)** e deve ser mantida em qualquer redistribuição. A mitigação de alias de texturas escritas foi adaptada do
  Sherex AMD 2.1.28 (GPL-3.0).
- O instalador leva, **como vieram dos fabricantes**: Direct3D 12 Agility SDK (Microsoft, `D3D12Core.dll`), AMD FidelityFX (MIT),
  Intel XeSS (Intel Simplified Software License), SDL3 (zlib), Bogdy Menu e ViceHook (MIT). As licenças aparecem no instalador e ficam em
  `licenses\`.
- **Nenhum arquivo do jogo é distribuído**, nem código, nem dados, nem assets. Você precisa da sua própria cópia, obtida por meios legítimos.
  O projeto **não** contorna proteções de conteúdo.
- O projeto **não é afiliado** à editora do jogo, à Microsoft, à AMD, à Intel nem aos autores dos projetos de origem. Todas as marcas
  pertencem aos seus donos.
