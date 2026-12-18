# KOWALSKI Launcher

Launcher desktop do KOWALSKI, o motor de compatibilidade para placas AMD Radeon. Feito com Tauri 2 (Rust) e React.
O motor está no mesmo repositório, na raiz; o launcher fica em `launcher/`.

## O que ele faz (1.0.0)

- **Jogar:** confere o pacote do motor e a pasta do jogo, escolhe o console (Series S ou X) e um preset gráfico sugerido para a sua placa,
  abre o motor com `scripts\PLAY_AMD.ps1` e acompanha a sessão (tempo de jogo, estado do motor, parar). **Preparar** traduz shaders e compila
  pipelines sem abrir o jogo.
- **Configurações:** as opções do `settings.ini` do jogo (resolução, qualidade, upscaling, geração de quadros, ray tracing, HDR, FOV, painel,
  efeitos de tela...), com presets Ultra, Alto, Médio e Baixo. O preset limita as opções que mais gastam VRAM quando a placa tem pouca.
- **Mods:** liga e desliga os mods do pacote e adiciona os seus (copia, nunca sobrescreve).
- **Dependências:** instala AMD FSR, Intel XeSS e NVIDIA DLSS direto das páginas oficiais dos fabricantes, com SHA-256 conferido, numa pasta
  do usuário (`%LOCALAPPDATA%\kowalski\runtimes`). Nunca mexe nos arquivos do pacote.
- **Diagnóstico:** lê os logs de cada sessão (FPS no mundo, fila de pipelines, desenhos descartados, causa provável do fechamento), mostra o
  hardware detectado e quanta VRAM os outros programas estão usando.
- **Atualizações:** consulta as releases do repositório pela API pública do GitHub (no máximo a cada 6 h). Só avisa e abre a página; não
  instala sozinho.

Dados, cache e logs ficam em `%LOCALAPPDATA%\kowalski`. O launcher nunca escreve nos arquivos do jogo. O contrato com o motor está em
[docs/ENGINE-CONTRACT.md](docs/ENGINE-CONTRACT.md) e a arquitetura em [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Requisitos

Windows 10/11 x64, WebView2 Runtime (já vem no Windows 11), [PowerShell 7](https://aka.ms/powershell-release?tag=stable) e o jogo.
Para desenvolver: Node.js, Rust (stable) e as Microsoft C++ Build Tools.

## Desenvolver

```powershell
npm install
npm run tauri:dev
```

Verificações: `npm run typecheck` e `cargo test --manifest-path src-tauri/Cargo.toml`.

## Montar a pasta do pacote e o instalador

1. Compile o motor no commit da release (no repositório do motor, `scripts\BUILD_AMD.ps1`).
2. Monte a pasta do pacote (fora do git); o script não sobrescreve uma pasta existente:

```powershell
pwsh -ExecutionPolicy Bypass -File scripts\montar-pacote.ps1 `
  -Release <pasta da release V2.4 do VIctory Bogdy> `
  -Artefato <pasta build\artifacts\... do motor> `
  -Motor <repositório do motor> `
  -Saida pacote-release\KOWALSKI
```

3. Compile e gere o instalador:

```powershell
npm run tauri:release
```

Sai `src-tauri\target\release\bundle\nsis\KOWALSKI_<versão>_x64-setup.exe`. Ele instala em `C:\Program Files\KOWALSKI` (pede administrador),
mostra as licenças de cada componente (`src-tauri\installer\LICENCAS.txt`) e leva o motor e os arquivos de terceiros listados em
`bundle.resources` do `src-tauri/tauri.release.conf.json` (só o `tauri:release` usa esse arquivo, então `tauri:dev`, `typecheck` e `cargo test` não exigem a pasta do pacote). O instalador não é assinado.

`src-tauri/src/title_settings.rs` é uma cópia de `crates/bogdy-game/src/settings.rs` do motor e precisa ser mantida igual a ele.

## Licença

GPL-3.0. Os componentes de terceiros do instalador têm as licenças próprias listadas em `src-tauri/installer/LICENCAS.txt`.
