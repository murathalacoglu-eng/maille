# Read-only, one account per invocation. Only relative names are reported.
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position=0)] [string] $Path,
    [string] $Reference
)
$ErrorActionPreference = 'Stop'
function Get-ArchiveFiles([string] $Root) {
    foreach ($month in [IO.Directory]::EnumerateDirectories($Root)) {
        if ([IO.Path]::GetFileName($month) -notmatch '^(?:\d{4}-(?:0[1-9]|1[0-2])|Tarihsiz)$') { continue }
        if ([IO.File]::GetAttributes($month) -band [IO.FileAttributes]::ReparsePoint) {
            throw 'Unexpected link in the monthly folders.'
        }
        foreach ($file in [IO.Directory]::EnumerateFiles($month, '*.eml')) {
            [IO.Path]::Combine([IO.Path]::GetFileName($month), [IO.Path]::GetFileName($file))
        }
    }
}
$target = (Get-Item -LiteralPath $Path).FullName
if (![IO.Directory]::Exists($target)) { throw 'Expected an account archive directory.' }
$stats = [ordered]@{Verified=0; Missing=0; Damaged=0; Unexpected=0; Bytes=[long]0}
$sha = [Security.Cryptography.SHA256]::Create()
try {
    Get-ArchiveFiles $target | ForEach-Object {
        $relative = $_
        $file = [IO.Path]::Combine($target, $relative)
        if ($relative -notmatch '^(\d{4}-\d{2}|Tarihsiz)[\\/](\d{4}-\d{2})-\d{2}_\d{2}-\d{2}-\d{2}_([a-f0-9]{64})\.eml$' -or
            ($Matches[1] -ne $Matches[2] -and !($Matches[1] -eq 'Tarihsiz' -and $Matches[2] -eq '0000-00')) -or
            ([IO.File]::GetAttributes($file) -band [IO.FileAttributes]::ReparsePoint)) {
            $stats.Unexpected++
            Write-Warning "Unexpected EML: $relative"
        } else {
            $expected = $Matches[3]
            $inputFile = [IO.File]::OpenRead($file)
            try {
                $actual = [BitConverter]::ToString($sha.ComputeHash($inputFile)).Replace('-', '')
                if ($actual -ne $expected) {
                    $stats.Damaged++
                    Write-Warning "Damaged: $relative"
                } else {
                    $stats.Verified++
                    $stats.Bytes += $inputFile.Length
                }
            } finally { $inputFile.Dispose() }
        }
    }
    if ($Reference) {
        $origin = (Get-Item -LiteralPath $Reference).FullName
        $compared = 0
        Get-ArchiveFiles $origin | ForEach-Object {
            $compared++
            if (![IO.File]::Exists([IO.Path]::Combine($target, $_))) {
                $stats.Missing++
                Write-Warning "Missing: $_"
            }
        }
        if (!$compared) { throw 'No monthly EML files in reference.' }
    }
} finally { $sha.Dispose() }
[pscustomobject]$stats
if (!$stats.Verified -or $stats.Damaged -or $stats.Missing -or $stats.Unexpected) {
    throw 'Archive verification incomplete.'
}
