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
function Get-AnnualFiles([string] $Root) {
    foreach ($folder in [IO.Directory]::EnumerateDirectories($Root)) {
        $year = [IO.Path]::GetFileName($folder)
        if ($year -notmatch '^\d{4}$') { continue }
        if ([IO.File]::GetAttributes($folder) -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected year link.' }
        foreach ($name in @('archive.json','messages.db')) {
            $item = [IO.Path]::Combine($folder,$name)
            if (![IO.File]::Exists($item)) { throw "Incomplete year $year" }
            [IO.Path]::Combine($year,$name)
        }
        $files = [IO.Path]::Combine($folder,'attachments')
        if (![IO.Directory]::Exists($files)) {continue}
        if ([IO.File]::GetAttributes($files) -band [IO.FileAttributes]::ReparsePoint) {throw 'Unexpected attachment link.'}
        foreach ($month in [IO.Directory]::EnumerateDirectories($files)) {
            if ([IO.File]::GetAttributes($month) -band [IO.FileAttributes]::ReparsePoint) {throw 'Unexpected month link.'}
            foreach ($file in [IO.Directory]::EnumerateFiles($month,'*.mime.zst')) {
                [IO.Path]::Combine($year,'attachments',[IO.Path]::GetFileName($month),[IO.Path]::GetFileName($file))
            }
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
        Get-AnnualFiles $origin | ForEach-Object {
            $compared++
            $sourceFile = [IO.Path]::Combine($origin,$_)
            $copyFile = [IO.Path]::Combine($target,$_)
            if (![IO.File]::Exists($copyFile)) {
                $stats.Missing++
                Write-Warning "Missing: $_"
            } else {
                foreach ($testFile in @($sourceFile,$copyFile)) {
                    $cursor = $testFile
                    while ($cursor -and $cursor -ne $origin -and $cursor -ne $target) {
                        if ([IO.File]::GetAttributes($cursor) -band [IO.FileAttributes]::ReparsePoint) {throw 'Unexpected archive link.'}
                        $cursor = [IO.Path]::GetDirectoryName($cursor)
                    }
                }
                if ((Get-FileHash -Algorithm SHA256 -LiteralPath $sourceFile).Hash -eq (Get-FileHash -Algorithm SHA256 -LiteralPath $copyFile).Hash) {
                    $stats.Verified++
                    $stats.Bytes += (Get-Item -LiteralPath $sourceFile).Length
                } else {
                    $stats.Damaged++
                    Write-Warning "Different: $_"
                }
            }
        }
        if (!$compared) { throw 'No annual archives or monthly EML files in reference.' }
    } elseif (Get-AnnualFiles $target | Select-Object -First 1) {
        throw 'Annual archive comparison requires -Reference to point to the source.'
    }
} finally { $sha.Dispose() }
[pscustomobject]$stats
if (!$stats.Verified -or $stats.Damaged -or $stats.Missing -or $stats.Unexpected) {
    throw 'Archive verification incomplete.'
}
