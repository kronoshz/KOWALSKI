<#
  Monta a pasta do KOWALSKI que o launcher e o instalador usam: o motor compilado aqui
  (um artefato do scripts\BUILD_AMD.ps1 do motor) com os arquivos de execução da release
  VIctory Bogdy V2.4 (D3D12, fsr, xess, SDL3.dll, scripts, mods e licenças).

    pwsh -ExecutionPolicy Bypass -File scripts\montar-pacote.ps1 -Release <pasta da V2.4> -Artefato <pasta do build> -Motor <repositório do motor> [-Saida <pasta>]

  - Só lê a release e o artefato. Não sobrescreve: se a pasta de saída existir, para.
  - Da release leva só o que veio no ZIP: arquivos com a data do victory-amd.exe dela.
    Fica de fora o que o jogo escreveu depois (logs, game-folder.txt, estado dos mods),
    os .cmd (usam a área do VIctory Bogdy original) e a pasta linux.
  - O victory-amd.exe, o build-info.json e os shaders vêm do artefato. O SHA-256 do exe
    tem que bater com o build-info.json dele.
  - Os scripts\, o NOTICE.md e o LICENSE vêm do repositório do motor (-Motor), no commit que gerou o artefato, e não da release:
    a release V2.4 não tem as chaves de scripts\engine-switches.txt que o motor atual lê. O script para se o repositório
    do motor não estiver nesse commit ou tiver alterações não salvas.
  - Não leva nenhum arquivo do jogo, nem cache, save ou configuração.
  - As DLLs de terceiros (D3D12Core, FSR, XeSS, SDL3) saem como vieram dos fabricantes, com as licenças em licenses\. Elas
    permitem redistribuir com o aviso de cada uma; o instalador mostra todas antes de instalar.
#>
param(
  [Parameter(Mandatory)][string]$Release,
  [Parameter(Mandatory)][string]$Artefato,
  [Parameter(Mandatory)][string]$Motor,
  [string]$Saida = (Join-Path $PSScriptRoot "..\pacote\KOWALSKI")
)
$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$Release = (Get-Item -LiteralPath $Release).FullName
$Artefato = (Get-Item -LiteralPath $Artefato).FullName
$Saida = [IO.Path]::GetFullPath($Saida)
$Motor = (Get-Item -LiteralPath $Motor).FullName
if (Test-Path -LiteralPath $Saida) { throw "A pasta de saída já existe: $Saida (apague-a você mesmo para refazer)" }

$exe = Join-Path $Artefato "victory-amd.exe"
$info = Join-Path $Artefato "build-info.json"
foreach ($f in $exe, $info) { if (-not (Test-Path -LiteralPath $f -PathType Leaf)) { throw "Falta no artefato: $f" } }
$build = Get-Content -LiteralPath $info -Raw | ConvertFrom-Json
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
if ($build.sha256 -ne $sha) { throw "O victory-amd.exe do artefato não bate com o build-info.json dele" }

# O motor tem de estar exatamente no commit do artefato, sem alterações não salvas.
$commitMotor = (& git -C $Motor rev-parse --short=8 HEAD).Trim()
if ($build.commit -ne $commitMotor) { throw "O artefato é do commit $($build.commit), mas o motor está em $commitMotor" }
if (@(& git -C $Motor status --porcelain --untracked-files=no).Count) { throw "O repositório do motor tem alterações não salvas: $Motor" }
if ($build.dirty) { throw "O artefato foi compilado com alterações não salvas (dirty): não serve para uma release" }

$releaseExe = Get-Item -LiteralPath (Join-Path $Release "victory-amd.exe")
$limite = $releaseExe.LastWriteTime.AddMinutes(1)
$doArtefato = @("victory-amd.exe", "build-info.json", "shader-replace", "shader-replace-amd")
# Lista branca: só estas entradas da release vão para o pacote. A pasta da release acumula dados de quem joga por ela
# (dados\, cache, saves, logs), e uma lista negra deixaria passar qualquer pasta nova.
$daRelease = @("D3D12", "fsr", "xess", "licenses", "mods", "SDL3.dll", "SDL3-LICENSE.txt", "bindings.ini")

$copiados = 0
foreach ($entrada in $daRelease) { if (-not (Test-Path -LiteralPath (Join-Path $Release $entrada))) { throw "Falta na release: $entrada" } }
$arquivos = foreach ($entrada in $daRelease) {
  $caminho = Join-Path $Release $entrada
  if ((Get-Item -LiteralPath $caminho).PSIsContainer) { Get-ChildItem -LiteralPath $caminho -Recurse -File -Force } else { Get-Item -LiteralPath $caminho }
}
$arquivos | ForEach-Object {
  $rel = $_.FullName.Substring($Release.Length).TrimStart('\')
  if ($_.Extension -eq ".log") { return }
  if ($rel -notlike "*\*" -and $_.Extension -eq ".cmd") { return }
  if ($_.LastWriteTime -gt $limite) { Write-Host "fora (escrito depois do ZIP): $rel"; return }
  $destino = Join-Path $Saida $rel
  New-Item -ItemType Directory -Force (Split-Path -Parent $destino) | Out-Null
  Copy-Item -LiteralPath $_.FullName -Destination $destino
  $script:copiados++
}

New-Item -ItemType Directory -Force $Saida | Out-Null
Copy-Item -LiteralPath $exe, $info -Destination $Saida
foreach ($set in "shader-replace", "shader-replace-amd") {
  Copy-Item -LiteralPath (Join-Path $Artefato $set) -Destination (Join-Path $Saida $set) -Recurse
}
# scripts, NOTICE e LICENSE do motor, no commit do artefato (sobrepõem os da release).
Copy-Item -Recurse -Force -LiteralPath (Join-Path $Motor "scripts") -Destination $Saida
foreach ($f in "NOTICE.md", "LICENSE") { Copy-Item -Force -LiteralPath (Join-Path $Motor $f) -Destination $Saida }

$id = [regex]::Match([IO.File]::ReadAllText($exe, [Text.Encoding]::ASCII), "BOGDY-BUILD-ID:[A-Za-z0-9._-]+").Value
Write-Host "Pacote em $Saida"
Write-Host "da release: $copiados arquivos; motor: $id (sha256 $sha)"
