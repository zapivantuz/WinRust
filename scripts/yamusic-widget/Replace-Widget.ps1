param([switch]$Restore, [switch]$Previous)
$ErrorActionPreference = 'Stop'
$dir = Join-Path $env:LOCALAPPDATA 'WinRust\spotify-widget'
$installed = Join-Path $dir 'view-bar-spotify.exe'
$backup = Join-Path $dir 'view-bar-spotify.original-v0.9.1.exe'
$incoming = Join-Path $PSScriptRoot 'view-bar-spotify.exe'

if (-not (Test-Path -LiteralPath $installed -PathType Leaf)) {
    throw 'Install and enable the original View Bar Spotify in WinRust v0.9.1 first.'
}
if ($Restore -and $Previous) { throw 'Choose one restore mode.' }
if ($Previous) {
    $old = Get-ChildItem -LiteralPath $dir -Filter 'view-bar-spotify.previous-v0.9.1.*.exe' -File | Sort-Object Name -Descending | Select-Object -First 1
    if (-not $old) { throw 'No previous version backup found.' }
    $source = $old.FullName
} elseif ($Restore) {
    if (-not (Test-Path -LiteralPath $backup -PathType Leaf)) { throw 'No original backup found.' }
    $source = $backup
} else {
    if (-not (Test-Path -LiteralPath $incoming -PathType Leaf)) { throw 'Extract the entire archive first.' }
    if ((Read-Host 'Have you installed official WinRust v0.9.1 and restarted Windows? Type YES') -cne 'YES') { throw 'Cancelled. No files replaced.' }
    $source = $incoming
}
# Request shutdown of the existing widget, never stop Explorer or WinRust itself.
$session = (Get-Process -Id $PID).SessionId
function Running {
    @(Get-Process view-bar-spotify -ErrorAction SilentlyContinue |
        Where-Object { $_.SessionId -eq $session -and $_.Path -eq $installed })
}
Start-Process -FilePath $installed -ArgumentList '--close' -Wait
for ($i = 0; $i -lt 40 -and (Running); $i++) { Start-Sleep -Milliseconds 250 }
if (Running) { throw 'Close View Bar Spotify manually and try again. No files replaced.' }

if (-not $Restore -and -not $Previous -and -not (Test-Path -LiteralPath $backup)) {
    Copy-Item -LiteralPath $installed -Destination $backup
}
$stage = Join-Path $dir 'view-bar-spotify.new.exe'
$rollback = Join-Path $dir ('view-bar-spotify.previous-v0.9.1.' + (Get-Date -Format 'yyyyMMddHHmmssfff') + '.exe')
$replaced = $false
try {
    Copy-Item -LiteralPath $source -Destination $stage -Force
    if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $stage).Hash) {
        throw 'Copy verification failed.'
    }
    [System.IO.File]::Replace($stage, $installed, $rollback)
    $replaced = $true
} catch {
    if (-not $replaced -and (Test-Path -LiteralPath $installed -PathType Leaf)) {
        Start-Process -FilePath $installed -WorkingDirectory $dir
    }
    throw
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Force }
}
Start-Process -FilePath $installed -WorkingDirectory $dir
if ($Previous) { Write-Host 'Previous widget restored.' } elseif ($Restore) { Write-Host 'Original widget restored.' } else { Write-Host 'YaMusic widget installed. Enable WinRust control in YaMusic RS Plus.' }
