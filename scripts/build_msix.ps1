param(
    [string]$IdentityName = $env:MSSTORE_IDENTITY_NAME,
    [string]$Publisher = $env:MSSTORE_PUBLISHER_ID,
    [string]$PublisherDisplayName = $(if ($env:MSSTORE_PUBLISHER_DISPLAY_NAME) { $env:MSSTORE_PUBLISHER_DISPLAY_NAME } else { "Ruposhi Open Labs" }),
    [string]$Version = "1.1.0.0",
    [string]$BinDir = "",
    [string]$OutDir = "target\msix"
)

$ErrorActionPreference = "Stop"

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $Root

if ([string]::IsNullOrWhiteSpace($IdentityName)) {
    throw "IdentityName is required. Pass -IdentityName '<YourPartnerCenterIdentityName>' or set MSSTORE_IDENTITY_NAME."
}
if ([string]::IsNullOrWhiteSpace($Publisher)) {
    throw "Publisher is required (exact 'CN=...' string from Microsoft Partner Center Product Identity)."
}

if ([string]::IsNullOrWhiteSpace($BinDir)) {
    $BinDir = Join-Path $Root "target\x86_64-pc-windows-gnu\release"
}
$X86TsfDll = Join-Path $Root "target\i686-pc-windows-gnu\release\bornomala_tsf.dll"
if (-not (Test-Path $X86TsfDll)) {
    $AltX86 = Join-Path $BinDir "bornomala_tsf_x86.dll"
    if (Test-Path $AltX86) { $X86TsfDll = $AltX86 }
}

$RequiredBins = @(
    (Join-Path $BinDir "bornomala.exe"),
    (Join-Path $BinDir "bornomala-cli.exe"),
    (Join-Path $BinDir "bornomala_tsf.dll")
)
foreach ($f in $RequiredBins) {
    if (-not (Test-Path $f)) {
        throw "Missing required compiled binary: $f"
    }
}

$OutFull = Join-Path $Root $OutDir
$Staging = Join-Path $OutFull "staging"
if (Test-Path $Staging) { Remove-Item -Recurse -Force $Staging }
New-Item -ItemType Directory -Force -Path $Staging | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Staging "Assets") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Staging "data\layouts") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Staging "assets\branding") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Staging "fonts") | Out-Null

# Stage core executables and DLLs
Copy-Item (Join-Path $BinDir "bornomala.exe") (Join-Path $Staging "bornomala.exe") -Force
Copy-Item (Join-Path $BinDir "bornomala-cli.exe") (Join-Path $Staging "bornomala-cli.exe") -Force
Copy-Item (Join-Path $BinDir "bornomala_tsf.dll") (Join-Path $Staging "bornomala_tsf.dll") -Force
if (Test-Path $X86TsfDll) {
    Copy-Item $X86TsfDll (Join-Path $Staging "bornomala_tsf_x86.dll") -Force
}

Copy-Item "installer\bornomala.ico" (Join-Path $Staging "bornomala.ico") -Force
Copy-Item "installer\terms.txt" (Join-Path $Staging "TERMS.txt") -Force
Copy-Item "PRIVACY.md" (Join-Path $Staging "PRIVACY.md") -Force
Copy-Item "data\layouts\*.json" (Join-Path $Staging "data\layouts") -Force
Copy-Item @(
    "assets\branding\startup_screen_bn.bmp",
    "assets\branding\startup_screen_bn.png",
    "assets\branding\startup_screen_en.png",
    "assets\branding\logo.png",
    "assets\branding\bornomala_logo_mark.png",
    "assets\branding\bornomala_icon_512.png"
) (Join-Path $Staging "assets\branding") -Force
Copy-Item "fonts\*.ttf" (Join-Path $Staging "fonts") -Force
Copy-Item "msix\Assets\*.png" (Join-Path $Staging "Assets") -Force

# Render AppxManifest.xml with XML-escaped Partner Center Identity values
$Esc = {
    param([string]$v)
    [System.Security.SecurityElement]::Escape($v)
}
$Template = Get-Content "msix\AppxManifest.xml.template" -Raw -Encoding UTF8
$Manifest = $Template `
    -replace '\{\{IDENTITY_NAME\}\}', (& $Esc $IdentityName) `
    -replace '\{\{IDENTITY_PUBLISHER\}\}', (& $Esc $Publisher) `
    -replace '\{\{PUBLISHER_DISPLAY_NAME\}\}', (& $Esc $PublisherDisplayName) `
    -replace '\{\{VERSION\}\}', (& $Esc $Version)

[System.IO.File]::WriteAllText(
    (Join-Path $Staging "AppxManifest.xml"),
    $Manifest,
    [System.Text.UTF8Encoding]::new($false)
)

# Locate makeappx.exe from Windows 10/11 SDK
$MakeAppx = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending |
    Select-Object -First 1 -ExpandProperty FullName

if (-not $MakeAppx) {
    $Cmd = Get-Command makeappx.exe -ErrorAction SilentlyContinue
    if ($Cmd) { $MakeAppx = $Cmd.Source }
}
if (-not $MakeAppx) {
    throw "Windows SDK makeappx.exe not found. Staging folder prepared cleanly at: $Staging"
}

$OutMsix = Join-Path $OutFull "Bornomala-v${Version}-x64-msstore.msix"
if (Test-Path $OutMsix) { Remove-Item -Force $OutMsix }

Write-Host "==> Packing MSIX with $MakeAppx..."
& $MakeAppx pack /o /d $Staging /p $OutMsix /v
if ($LASTEXITCODE -ne 0) {
    throw "makeappx pack failed with exit code $LASTEXITCODE"
}

$Hash = (Get-FileHash -Algorithm SHA256 $OutMsix).Hash.ToLowerInvariant()
Write-Host "==> MSIX built cleanly (unsigned for Microsoft Partner Center auto-signing):"
Write-Host "    Path:   $OutMsix"
Write-Host "    SHA256: $Hash"
