[CmdletBinding()]
param([string] $Path)

$ErrorActionPreference = 'Stop'
if (-not $Path) {
    Add-Type -AssemblyName System.Windows.Forms
    $picker = New-Object System.Windows.Forms.OpenFileDialog
    $picker.Title = 'Maille - Google OAuth Desktop JSON'
    $picker.Filter = 'Google OAuth (*.json)|*.json'
    if ($picker.ShowDialog() -ne 'OK') { return }
    $Path = $picker.FileName
}
try {
    $client = (Get-Content -LiteralPath $Path -Raw -Encoding UTF8 | ConvertFrom-Json).installed
} catch {
    throw 'Cannot read the selected JSON file.'
}
if ($client.client_id -isnot [string] -or
    $client.client_id -cnotmatch '^[A-Za-z0-9_-]+\.apps\.googleusercontent\.com$' -or
    $client.client_secret -isnot [string] -or
    [string]::IsNullOrWhiteSpace($client.client_secret)) {
    throw 'Choose the JSON of an OAuth client of type Desktop app.'
}
# Keep just the OAuth client pair. Redirects and token endpoints are defined in Maille.
$data = @{installed = @{client_id = $client.client_id; client_secret = $client.client_secret}} | ConvertTo-Json
$directory = Join-Path $HOME '.config\maille'
$null = New-Item -ItemType Directory -Force -Path $directory
$target = Join-Path $directory 'google-oauth.json'
if (Test-Path -LiteralPath $target) {
    throw "A client already exists in $target. Move it aside before switching clients."
}
$stream = [IO.File]::Open($target, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
try {
    $bytes = [Text.Encoding]::UTF8.GetBytes($data)
    $stream.Write($bytes, 0, $bytes.Length)
} finally {
    $stream.Dispose()
}
Write-Output 'Maille OAuth configured. Restart Maille, then select Google in Add account.'
