# Contrato de integração do motor

O que o launcher exige do pacote do motor e como o executa. Cada item abaixo vem do código de `src-tauri/src/engine.rs`
e `src-tauri/src/lib.rs`; se um deles mudar, este documento muda junto.

## Pacote

A pasta do pacote (a do `KOWALSKI.exe` instalado, ou outra escolhida na tela Jogar) precisa ter:

| Item | Obrigatório | Para quê |
| --- | --- | --- |
| `victory-amd.exe` | sim | o motor |
| `scripts\PLAY_AMD.ps1` | sim | abre o jogo com o ambiente do motor |
| `scripts\PREPARE_AMD.ps1` | para Preparar | traduz shaders e compila pipelines sem abrir o jogo |
| `shader-replace-amd\` | sim | shaders de substituição para placas AMD |
| `D3D12\D3D12Core.dll` | sim | Direct3D 12 Agility SDK |
| `fsr\amd_fidelityfx_loader_dx12.dll` | sim | AMD FSR |
| `xess\` | não | Intel XeSS |
| `build-info.json` | não | commit e SHA-256 do motor, para quem confere a build; o launcher não o lê (ele mostra o id `BOGDY-BUILD-ID:` gravado no próprio exe) |

Também é preciso o PowerShell 7 (`pwsh.exe`) instalado no sistema: os scripts do pacote o pedem. O launcher avisa quando falta.

## Execução

- Jogar: `pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\PLAY_AMD.ps1 -GameDirectory <jogo> -DataDirectory <dados> -CacheDirectory <cache> -LogDirectory <logs> -Console <console>`.
- Preparar: o mesmo com `scripts\PREPARE_AMD.ps1`, sem `-Console`.
- Diretório de trabalho: a raiz do pacote.
- Janela do `pwsh` escondida (`CREATE_NO_WINDOW`); a saída vai para `logs\launcher`.
- Variáveis: o launcher remove do ambiente herdado toda variável `BOGDY_*` e `VICTORY_*` e põe só as que as opções da tela pedem.
  Os scripts do pacote, por sua vez, só deixam passar as chaves de `scripts\engine-switches.txt`; uma chave que não está nessa lista é
  descartada em silêncio, então toda chave nova do motor precisa entrar nela (`scripts\CHECK_SWITCHES.ps1` confere).
- Parar: `taskkill /T`, que fecha o `pwsh` e o `victory-amd.exe` que ele abriu.

## Dados

Tudo fica em `%LOCALAPPDATA%\kowalski`: `data` (saves e `settings.ini`), `cache` (shaders e pipelines), `logs` (um conjunto por sessão: `*runtime.log`,
`*.stdout.log`, `*.exit.json`) e `logs\launcher`. O launcher nunca escreve na pasta do jogo.

## Atualizações

O launcher consulta `https://api.github.com/repos/kronoshz/KOWALSKI/releases/latest` (API pública, sem conta, no máximo uma vez a cada 6 horas) e
compara a etiqueta (`vX.Y.Z`) com a própria versão. Só avisa e abre a página; não baixa nem instala nada sozinho. Isso exige que o repositório
seja público.
