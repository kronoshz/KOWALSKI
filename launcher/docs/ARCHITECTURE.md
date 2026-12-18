# Arquitetura do launcher

## Princípios

- O launcher é um aplicativo independente do motor.
- A interface React apresenta o estado recebido da camada nativa e envia ações tipadas.
- A camada Tauri/Rust é o limite para acesso a processos, arquivos locais, hardware e rede.
- As permissões do WebView ficam explícitas em `src-tauri/capabilities/` e crescem conforme recursos reais forem implementados.
- Nenhuma opção do motor é apresentada como funcional sem confirmação no motor.
- As atualizações do launcher e do motor têm canais e operações separados.

## Camadas

1. **Interface (`src/`)** — navegação, páginas e componentes visuais. Não acessa diretamente o sistema de arquivos nem inicia processos.
2. **Ponte desktop** — comandos Tauri tipados para operações específicas; não oferece execução de shell arbitrária.
3. **Serviços Rust (`src-tauri/src/`)** — jogo e processo (`engine.rs`), configurações do jogo (`title_settings.rs`, `game_ini.rs`, `presets.rs`), hardware e VRAM (`hardware.rs`, `vram_users.rs`), sessões e diagnóstico (`sessions.rs`), mods (`mods.rs`), dependências (`deps.rs`), fundo (`background.rs`).
4. **Adaptador do motor** — o contrato isolado em `ENGINE-CONTRACT.md`.

## Dados e atualizações

As preferências, logs e versões gerenciadas deverão ficar em uma área de dados do usuário separada da pasta original do jogo. Uma atualização do motor será baixada para staging, validada por hash e por arquivos essenciais, e ativada somente com o jogo fechado. A versão anterior será mantida para rollback. Nenhum dado pessoal ou diagnóstico será enviado automaticamente.

O canal do launcher usará artefatos assinados. O canal do motor consultará releases independentes, verificará SHA-256 e só então instalará os arquivos numa área gerenciada. O repositório oficial e os formatos de release ainda precisam ser definidos.

## Estado

As seis páginas (Jogar, Configurações, Mods, Dependências, Diagnóstico, Atualizações) usam comandos Tauri tipados, listados em `src-tauri/src/lib.rs`
(`generate_handler!`). O contrato com o motor está em `ENGINE-CONTRACT.md`. As atualizações só avisam; a instalação automática não existe.
