[CmdletBinding()]
param([string]$OutputDir = (Join-Path $PSScriptRoot '..\dist'))
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $OutputDir)) { New-Item -ItemType Directory -Path $OutputDir | Out-Null }
$output = Join-Path $OutputDir 'Maille-Arsiv.exe'
& $compiler /nologo /codepage:65001 /target:winexe /platform:x64 /optimize+ /reference:System.Windows.Forms.dll /reference:System.Drawing.dll "/win32icon:$root\assets\windows\maille.ico" "/out:$output" "$root\windows\ArchiveReader.cs"
if ($LASTEXITCODE -ne 0) { throw "Archive reader compilation failed ($LASTEXITCODE)" }
Get-Item -LiteralPath $output
