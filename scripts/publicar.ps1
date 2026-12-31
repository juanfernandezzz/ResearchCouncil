# Publica como Release de este repo el instalador que publicar.yml dejó como artefacto en main. Usa el gh de quien lo corre.
#   -Corrida <id>   una corrida concreta de publicar.yml; sin esto, la última en verde de main
param([string]$Corrida)
$ErrorActionPreference = 'Stop'
$app = 'juanfernandezzz/ResearchCouncil'

if (-not $Corrida) {
    $Corrida = gh run list -R $app --workflow publicar --branch main --status success --limit 1 --json databaseId --jq '.[0].databaseId // empty'
    if (-not $Corrida) { Write-Host 'publicar: no hay una corrida en verde de publicar.yml en main'; exit 1 }
}
$run = gh run view $Corrida -R $app --json workflowName,headBranch,headSha,conclusion | ConvertFrom-Json
if ($run.workflowName -ne 'publicar' -or $run.headBranch -ne 'main' -or $run.conclusion -ne 'success') {
    Write-Host "publicar: la corrida $Corrida no es de publicar.yml en main y en verde"; exit 1
}

$carpeta = Join-Path $env:TEMP "researchcouncil-$Corrida-$(Get-Date -Format 'yyyyMMddHHmmss')"
gh run download $Corrida -R $app -n instalador -D $carpeta
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$instalador = Join-Path $carpeta 'ResearchCouncil-instalador.exe'
$version = [IO.File]::ReadAllText((Join-Path $carpeta 'version.txt'))
$sha = (Get-FileHash $instalador -Algorithm SHA256).Hash
if ($version -notmatch '^0\.3\.\d+$') { Write-Host "publicar: versión inesperada: $version"; exit 1 }
if ($sha -ne [IO.File]::ReadAllText((Join-Path $carpeta 'sha256.txt'))) { Write-Host 'publicar: el sha256 no coincide con el del CI'; exit 1 }

# sha256.txt va también: la app no abre un instalador que no coincida con él (PART-078).
# gh sube los archivos a un borrador y lo publica al final: nadie ve un Release a medias. --target deja el tag en el
# commit que se compiló, aunque main haya avanzado.
gh release create "v$version" $instalador (Join-Path $carpeta 'version.txt') (Join-Path $carpeta 'sha256.txt') -R $app --target $run.headSha --latest --title "ResearchCouncil $version" --notes "sha256 del instalador: $sha"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Lo que va a leer la app, por la misma dirección que usa la app.
$leida = curl.exe -sL "https://github.com/$app/releases/latest/download/version.txt"
if ($leida -ne $version) { Write-Host "publicar: la dirección de la app responde $leida y no $version"; exit 1 }
$huella = curl.exe -sL "https://github.com/$app/releases/download/v$version/sha256.txt"
if ($huella -ne $sha) { Write-Host "publicar: la huella que lee la app es $huella y no $sha"; exit 1 }
Write-Host "publicar: $version publicada; sha256 $sha"
