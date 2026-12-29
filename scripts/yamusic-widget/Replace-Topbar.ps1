param([switch]$Restore)
$ErrorActionPreference = 'Stop'
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Right-click this CMD file and choose Run as administrator.'
}
$dir = Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'topbar'
$installed = Join-Path $dir 'topbar.exe'
$backup = Join-Path $dir 'topbar.original-v0.9.1.exe'
$incoming = Join-Path $PSScriptRoot 'topbar.exe'
if (-not (Test-Path -LiteralPath $installed -PathType Leaf)) {
    throw 'Install or update the official WinRust v0.9.1 topbar first.'
}
if ($Restore) {
    $source = $backup
} else {
    $source = $incoming
}
if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw 'Source executable is missing.' }
if ((Read-Host 'Confirm the currently installed WinRust is v0.9.1; type YES to swap topbar for the next reboot') -cne 'YES') {
    throw 'Cancelled. No files replaced.'
}
if ((Get-FileHash -LiteralPath $source).Hash -eq (Get-FileHash -LiteralPath $installed).Hash) {
    Write-Host 'Already installed. Restart Windows if you have not restarted since the swap.'
    exit 0
}
$stamp = [Guid]::NewGuid().ToString('N')
$stage = Join-Path $dir ('topbar.stage.' + $stamp + '.exe')
$previous = Join-Path $dir ('topbar.previous-v0.9.1.' + $stamp + '.exe')
$renamed = $false
try {
    Copy-Item -LiteralPath $source -Destination $stage
    if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $stage).Hash) {
        throw 'Copy verification failed.'
    }
    if (-not $Restore -and -not (Test-Path -LiteralPath $backup)) {
        Copy-Item -LiteralPath $installed -Destination $backup
        if ((Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash -LiteralPath $backup).Hash) {
            throw 'Backup verification failed. No files replaced.'
        }
    }
    # WinRust uses the same rename-first strategy for a running executable.
    # Do not stop or start the shell from this script; the existing startup entry
    # will load the replacement at the next sign-in/reboot.
    Move-Item -LiteralPath $installed -Destination $previous
    $renamed = $true
    Move-Item -LiteralPath $stage -Destination $installed
} catch {
    if ($renamed -and -not (Test-Path -LiteralPath $installed) -and (Test-Path -LiteralPath $previous)) {
        Move-Item -LiteralPath $previous -Destination $installed
    }
    throw
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Force }
}
Write-Host 'Topbar swapped. Restart Windows before installing the widget. Backup kept.'
