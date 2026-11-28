# Starts the local status page on 127.0.0.1.
# Does not create a logon task. Does not start or stop Galion One.

$ErrorActionPreference = "Stop"
$Here = (Resolve-Path -LiteralPath (Split-Path -Parent $MyInvocation.MyCommand.Path)).Path
$Config = Join-Path $Here "services.toml"
if (-not (Test-Path -LiteralPath $Config)) {
    Write-Error "missing $Config"
}

if (-not $env:GALION_STATUS_PORT) {
    $env:GALION_STATUS_PORT = "7790"
}
if ($env:GALION_STATUS_PORT -notmatch '^\d+$') {
    Write-Error "GALION_STATUS_PORT must be digits"
}
if ($env:GALION_STATUS_PORT -eq "7881") {
    Write-Error "galion-status will not bind 7881"
}

$Win = Join-Path $Here "target\release\galion-status.exe"
if (Test-Path -LiteralPath $Win) {
    & $Win serve --config $Config --listen $env:GALION_STATUS_PORT
    exit $LASTEXITCODE
}

function To-WslPath([string]$Path) {
    if ($Path -match '^([A-Za-z]):\\(.*)$') {
        $drive = $Matches[1].ToLower()
        $rest = $Matches[2] -replace '\\', '/'
        return "/mnt/$drive/$rest"
    }
    Write-Error "could not map $Path into WSL"
}

$WslBin = To-WslPath (Join-Path $Here "target\release\galion-status")
$WslConfig = To-WslPath $Config
if ($WslBin -match "'" -or $WslConfig -match "'") {
    Write-Error "The repo path contains a quote. Run the binary by hand."
}
$Port = $env:GALION_STATUS_PORT
& wsl.exe -d Galion-Ubuntu -- bash -lc "test -x '$WslBin'"
if ($LASTEXITCODE -ne 0) {
    Write-Error "No binary yet. Build it in WSL, then run this script again. Expected $WslBin"
}
& wsl.exe -d Galion-Ubuntu -- bash -lc "export GALION_STATUS_PORT='$Port'; exec '$WslBin' serve --config '$WslConfig' --listen '$Port'"
exit $LASTEXITCODE
