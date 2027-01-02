# Replace only the installed desktop binary. No installer, registry edits or profile changes.
# Run after cargo build --release --bin maille. With -NextLaunch the current
# process may finish normally using its original file, renamed to a backup.
[CmdletBinding(SupportsShouldProcess)]
param(
    [string] $InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\Maille'),
    [switch] $NextLaunch
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$source = Get-Item -LiteralPath (Join-Path $root 'target\release\maille.exe')
$current = Get-Item -LiteralPath (Join-Path $InstallDir 'maille.exe')
if ($current.FullName -eq $source.FullName) { throw 'Choose the installed copy of Maille.' }
foreach ($file in @($source, $current)) {
    if ($file.VersionInfo.ProductName.Trim() -ne 'Maille') { throw "Not Maille: $file" }
}
$manifest = Get-Content -Raw -LiteralPath (Join-Path $root 'Cargo.toml')
if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"' -or
    $Matches[1] -ne $source.VersionInfo.ProductVersion.Trim()) {
    throw 'Build the current release first.'
}

$expected = (Get-FileHash -LiteralPath $source.FullName -Algorithm SHA256).Hash
$old = (Get-FileHash -LiteralPath $current.FullName -Algorithm SHA256).Hash
if ($expected -eq $old) { Write-Output 'Maille is already up to date.'; return }
if (-not $PSCmdlet.ShouldProcess($current.FullName, "Update to Maille $($Matches[1])")) { return }
$running = Get-Process -Name maille -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $current.FullName }
if ($running -and -not $NextLaunch) {
    throw 'Exit Maille normally before replacing the installed EXE.'
}

# Stage on the destination volume. ReplaceFile keeps the original in a sibling backup.
$stage = Join-Path $current.DirectoryName ("maille-" + [guid]::NewGuid().ToString('N') + '.tmp')
$backup = Join-Path $current.DirectoryName 'maille.previous.bak'
try {
    Copy-Item -LiteralPath $source.FullName -Destination $stage
    if ((Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash -ne $expected) {
        throw 'Staged EXE failed verification.'
    }
    if ($running) {
        # An in-use Windows image cannot be overwritten. Never modify its
        # bytes, terminate the process, or remove a previous rollback file.
        $backup = Join-Path $current.DirectoryName ("maille-" + $old.Substring(0,16) + ".bak")
        if (Test-Path -LiteralPath $backup) { throw 'Backup name already in use.' }
        [System.IO.File]::Move($current.FullName, $backup)
        try {
            [System.IO.File]::Move($stage, $current.FullName)
        } catch {
            if (-not (Test-Path -LiteralPath $current.FullName)) {
                [System.IO.File]::Move($backup, $current.FullName)
            }
            throw
        }
    } else {
        [System.IO.File]::Replace($stage, $current.FullName, $backup)
    }
    if ((Get-FileHash -LiteralPath $current.FullName -Algorithm SHA256).Hash -ne $expected) {
        [System.IO.File]::Replace($backup, $current.FullName, $null)
        throw 'EXE failed verification. Restored the previous version.'
    }
    [pscustomobject]@{ Path = $current.FullName; Version = $source.VersionInfo.ProductVersion.Trim()
        SHA256 = $expected; Backup = $backup; BackupVerified = ((Get-FileHash -LiteralPath $backup -Algorithm SHA256).Hash -eq $old)
        RestartPending = [bool]$running }
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage }
}
