@echo off
setlocal
set "WR_SIDEBAR_SELF=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -Command "$f=$env:WR_SIDEBAR_SELF; $src=[IO.File]::ReadAllText($f); $m=[regex]::Match($src,'(?ms)^:WR_PS_BEGIN\r?$\n(.*?)^:WR_PAYLOAD_BEGIN\r?$\n'); if(-not $m.Success){throw 'Installer is incomplete'}; & ([ScriptBlock]::Create($m.Groups[1].Value)) $f"
if errorlevel 1 echo Installation failed. No restart will be forced.
pause
exit /b
:WR_PS_BEGIN
param([string]$self)
$ErrorActionPreference = 'Stop'
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process -FilePath $self -Verb RunAs
    return
}
$dir = Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'rust-explorer'
$installed = Join-Path $dir 'rust-explorer.exe'
$backup = Join-Path $dir 'rust-explorer.original-sidebar-v0.9.1.exe'
if (-not (Test-Path -LiteralPath $installed -PathType Leaf)) {
    throw 'Install WinRust v0.9.1 and its Rust Explorer component first.'
}
Write-Host 'WinRust v0.9.1 - customizable Explorer sidebar'
Write-Host 'Only rust-explorer.exe is changed. No settings, registry or other components are replaced.'
Write-Host '[1] Install / update   [2] Restore backup   [Enter] Cancel'
$choice = Read-Host 'Choose'
if ($choice -notin @('1','2')) { return }
if ($choice -eq '2' -and -not (Test-Path -LiteralPath $backup -PathType Leaf)) {
    throw 'No original backup found.'
}
$stamp = [Guid]::NewGuid().ToString('N')
$stage = Join-Path $dir ('rust-explorer.sidebar-stage.' + $stamp + '.exe')
$previous = Join-Path $dir ('rust-explorer.sidebar-previous.' + $stamp + '.exe')
$renamed = $false
try {
    if ($choice -eq '1') {
        $raw = [IO.File]::ReadAllText($self)
        $payload = [regex]::Match($raw,'(?ms)^:WR_PAYLOAD_BEGIN\r?$\n(.+)\z')
        if (-not $payload.Success) { throw 'Embedded executable is missing.' }
        $bytes = [Convert]::FromBase64String($payload.Groups[1].Value)
        $inputStream = [IO.MemoryStream]::new($bytes)
        $gz = [IO.Compression.GZipStream]::new($inputStream,[IO.Compression.CompressionMode]::Decompress)
        $output = [IO.File]::Open($stage,[IO.FileMode]::CreateNew)
        try { $gz.CopyTo($output) } finally { $output.Dispose(); $gz.Dispose(); $inputStream.Dispose() }
        if ((Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash -ne '__SHA256__') { throw 'Embedded executable checksum mismatch.' }
    } else {
        Copy-Item -LiteralPath $backup -Destination $stage
        if ((Get-FileHash -LiteralPath $stage).Hash -ne (Get-FileHash -LiteralPath $backup).Hash) { throw 'Backup checksum mismatch.' }
    }
    if ((Get-FileHash -LiteralPath $stage).Hash -eq (Get-FileHash -LiteralPath $installed).Hash) {
        Write-Host 'Already installed. Restart Windows if still running the old process.'
        return
    }
    if ($choice -eq '1' -and -not (Test-Path -LiteralPath $backup)) {
        Copy-Item -LiteralPath $installed -Destination $backup
        if ((Get-FileHash -LiteralPath $backup).Hash -ne (Get-FileHash -LiteralPath $installed).Hash) {
            Remove-Item -LiteralPath $backup -Force
            throw 'Backup verification failed.'
        }
    }
    Move-Item -LiteralPath $installed -Destination $previous
    $renamed = $true
    Move-Item -LiteralPath $stage -Destination $installed
    Write-Host 'Success. Restart Windows to load the new Explorer. Your topbar and music player are unchanged.'
    Write-Host 'To undo, run this installer again and choose 2.'
} catch {
    if ($renamed -and -not (Test-Path -LiteralPath $installed) -and (Test-Path -LiteralPath $previous)) {
        Move-Item -LiteralPath $previous -Destination $installed
    }
    throw
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Force }
}
:WR_PAYLOAD_BEGIN
