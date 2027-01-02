# Package a Windows x64 release using Inno Setup 6.
[CmdletBinding()]
param(
    [string] $SourceDir = (Join-Path $PSScriptRoot '..\target\release'),
    [string] $Compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    [string] $WebViewLoader
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$SourceDir = (Resolve-Path -LiteralPath $SourceDir).Path
foreach ($file in @($Compiler, "$SourceDir\maille.exe", "$SourceDir\maille-mcp.exe")) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing file: $file" }
}
$manifest = Get-Content -LiteralPath "$root\Cargo.toml" -Raw
if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"') { throw 'Missing version in Cargo.toml' }
$version = $Matches[1]

function Assert-MicrosoftSignature([string] $File) {
    $signature = Get-AuthenticodeSignature -LiteralPath $File
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch '^CN=Microsoft Corporation,') {
        throw "Cannot verify Microsoft signature: $File"
    }
}

$bootstrap = Join-Path $SourceDir 'MicrosoftEdgeWebview2Setup.exe'
if (-not (Test-Path -LiteralPath $bootstrap)) {
    Invoke-WebRequest -UseBasicParsing -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $bootstrap
}
Assert-MicrosoftSignature $bootstrap
$options = @('/Qp', "/DAppVersion=$version", "/DSourceDir=$SourceDir")
if ($WebViewLoader) {
    $loader = (Resolve-Path -LiteralPath $WebViewLoader).Path
    Assert-MicrosoftSignature $loader
    $dest = Join-Path $SourceDir 'WebView2Loader.dll'
    if ($loader -ne $dest) { Copy-Item -LiteralPath $loader -Destination $dest -Force }
    $options += '/DDynamicWebView'
}
& "$PSScriptRoot\build-archive-reader.ps1" -OutputDir $SourceDir | Out-Null
& $Compiler @options "$root\windows\installer.iss"
if ($LASTEXITCODE -ne 0) { throw "ISCC failed ($LASTEXITCODE)" }
Copy-Item -LiteralPath "$SourceDir\Maille-Arsiv.exe" -Destination "$root\dist\Maille-Arsiv.exe" -Force
Get-Item -LiteralPath "$root\dist\Maille-Setup-$version.exe"
