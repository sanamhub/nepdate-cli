# Installs the latest nepdate release on Windows.
#
#   irm https://raw.githubusercontent.com/sanamhub/nepdate-cli/main/install.ps1 | iex
#
# Environment:
#   NEPDATE_INSTALL_DIR  where to put nepdate.exe (default: %LOCALAPPDATA%\Programs\nepdate)
#   NEPDATE_VERSION      a release tag such as v1.0.0 (default: the latest release)
#   NEPDATE_DOWNLOAD_URL a mirror holding the archives and SHA256SUMS (overrides both above)
#   NEPDATE_NO_MODIFY_PATH set to 1 to leave the user PATH alone
#
# The archive is checked against the release's SHA256SUMS before anything is installed. The
# install directory is added to the user PATH, never the machine PATH, so no admin is needed.

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$repo = 'sanamhub/nepdate-cli'
$dir = if ($env:NEPDATE_INSTALL_DIR) { $env:NEPDATE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\nepdate' }

$arch = switch ($env:PROCESSOR_ARCHITECTURE) {
    'AMD64' { 'x86_64' }
    'ARM64' { 'aarch64' }
    default { throw "nepdate install: unsupported CPU $env:PROCESSOR_ARCHITECTURE" }
}
$target = "$arch-pc-windows-msvc"
$base = if ($env:NEPDATE_DOWNLOAD_URL) {
    $env:NEPDATE_DOWNLOAD_URL
} elseif ($env:NEPDATE_VERSION) {
    "https://github.com/$repo/releases/download/$env:NEPDATE_VERSION"
} else {
    "https://github.com/$repo/releases/latest/download"
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("nepdate-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $archive = "nepdate-$target.zip"
    Write-Host "Downloading $archive"
    Invoke-WebRequest -UseBasicParsing -Uri "$base/$archive" -OutFile (Join-Path $tmp $archive)
    Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS" -OutFile (Join-Path $tmp 'SHA256SUMS')

    $line = Get-Content (Join-Path $tmp 'SHA256SUMS') | Where-Object { $_ -match " $([regex]::Escape($archive))$" }
    if (-not $line) { throw "nepdate install: $archive is not listed in SHA256SUMS" }
    $want = ($line -split ' ')[0].ToLowerInvariant()
    $got = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $archive)).Hash.ToLowerInvariant()
    if ($want -ne $got) { throw "nepdate install: checksum mismatch for ${archive}: expected $want, got $got" }

    Expand-Archive -Path (Join-Path $tmp $archive) -DestinationPath $tmp
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Copy-Item -Force (Join-Path $tmp "nepdate-$target\nepdate.exe") (Join-Path $dir 'nepdate.exe')
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $env:NEPDATE_NO_MODIFY_PATH -and -not (($userPath -split ';') -contains $dir)) {
    $newPath = if ($userPath) { "$userPath;$dir" } else { $dir }
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    $env:Path = "$env:Path;$dir"
    Write-Host "Added $dir to your user PATH. Open a new terminal to use it everywhere."
}
$version = & (Join-Path $dir 'nepdate.exe') --version
Write-Host "Installed $version to $dir\nepdate.exe"
