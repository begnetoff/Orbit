[CmdletBinding()]
param(
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    [string]$ExePath = 'target/release/orbit.exe',
    [string]$OutputDirectory = 'dist',
    [string]$NsisPath = (Join-Path ${env:ProgramFiles(x86)} 'NSIS/makensis.exe')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$RepoRoot = (Resolve-Path -LiteralPath $RepoRoot).Path
function Resolve-SourcePath([string]$Path) {
    if ([IO.Path]::IsPathRooted($Path)) {
        return [IO.Path]::GetFullPath($Path)
    }
    return [IO.Path]::GetFullPath((Join-Path $RepoRoot $Path))
}

$exe = (Resolve-Path -LiteralPath (Resolve-SourcePath $ExePath)).Path
$dist = Resolve-SourcePath $OutputDirectory
$nsis = (Resolve-Path -LiteralPath $NsisPath).Path
$installerScript = Join-Path $RepoRoot 'packaging/orbit.nsi'
$license = Join-Path $RepoRoot 'LICENSE'
$readme = Join-Path $RepoRoot 'README.md'
$docs = Join-Path $RepoRoot 'docs'
foreach ($required in @($exe, $installerScript, $license, $readme, $docs)) {
    if (-not (Test-Path -LiteralPath $required)) {
        throw "Packaging input is missing: $required"
    }
}

$stage = Join-Path $dist 'Orbit'
$portable = Join-Path $dist 'Orbit-Portable-x64.zip'
$installer = Join-Path $dist 'Orbit-Setup-x64.exe'
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item -LiteralPath $exe, $license, $readme -Destination $stage -Force
Copy-Item -LiteralPath $docs -Destination $stage -Recurse -Force
$contents = @(Get-ChildItem -LiteralPath $stage | Select-Object -ExpandProperty FullName)
Compress-Archive -LiteralPath $contents -DestinationPath $portable -Force

# Each argument stays a single string even when the checkout/output path has spaces.
# Absolute paths avoid NSIS's platform-dependent current-directory handling.
$switch = if ($IsWindows) { '/' } else { '-' }
$nsisOutput = & $nsis "${switch}WX" "${switch}DSOURCE_ROOT=$RepoRoot" "${switch}DEXE=$exe" "${switch}DOUTPUT=$installer" $installerScript 2>&1
$nsisExitCode = $LASTEXITCODE
$nsisOutput | ForEach-Object { Write-Host $_ }
if ($nsisExitCode -ne 0) {
    $details = ($nsisOutput | Select-Object -Last 12) -join "`n"
    throw "NSIS packaging failed with exit code ${nsisExitCode}: $details"
}

foreach ($package in @($portable, $installer)) {
    if (-not (Test-Path -LiteralPath $package -PathType Leaf) -or (Get-Item -LiteralPath $package).Length -eq 0) {
        throw "Package was not generated: $package"
    }
}

$archive = [IO.Compression.ZipFile]::OpenRead($portable)
try {
    foreach ($name in @('orbit.exe', 'LICENSE', 'README.md', 'docs/validation.md')) {
        if ($null -eq $archive.GetEntry($name)) {
            throw "Portable package is missing $name"
        }
    }
} finally {
    $archive.Dispose()
}

Get-FileHash -LiteralPath $portable, $installer -Algorithm SHA256 | ForEach-Object {
    '{0}  {1}' -f $_.Hash.ToLowerInvariant(), [IO.Path]::GetFileName($_.Path)
} | Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Encoding utf8
Write-Host "Verified packages: $portable and $installer"
