# Replace only the installed desktop binary. No installer, registry edits or profile changes.
# Run after cargo build --release --bin maille and a normal exit from Maille.
[CmdletBinding(SupportsShouldProcess)]
param(
    [string] $InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\Maille')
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
if (Get-Process -Name maille -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $current.FullName }) {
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
    [System.IO.File]::Replace($stage, $current.FullName, $backup)
    if ((Get-FileHash -LiteralPath $current.FullName -Algorithm SHA256).Hash -ne $expected) {
        [System.IO.File]::Replace($backup, $current.FullName, $null)
        throw 'EXE failed verification. Restored the previous version.'
    }
    [pscustomobject]@{ Path = $current.FullName; Version = $source.VersionInfo.ProductVersion.Trim()
        SHA256 = $expected; Backup = $backup; BackupVerified = ((Get-FileHash -LiteralPath $backup -Algorithm SHA256).Hash -eq $old) }
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage }
}
