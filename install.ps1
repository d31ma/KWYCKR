$ErrorActionPreference = 'Stop'

$script:KwyckrSteps = 5
$script:KwyckrStep = 0

function Write-KwyckrStep {
    param([string]$Message)
    $script:KwyckrStep += 1
    $percent = [Math]::Floor(($script:KwyckrStep * 100) / $script:KwyckrSteps)
    $filled = [Math]::Floor(($script:KwyckrStep * 24) / $script:KwyckrSteps)
    $empty = 24 - $filled
    $bar = ('#' * $filled) + ('-' * $empty)
    Write-Host ("KWYCKR [{0}] {1,3}%  {2}" -f $bar, $percent, $Message)
    Write-Progress -Activity 'KWYCKR install' -Status $Message -PercentComplete $percent
}

function Write-KwyckrBanner {
    Write-Host 'KWYCKR installer'
    Write-Host 'Bringing the kwyckr binary online...'
    Write-Host ''
}

function Get-KwyckrBaseUrl {
    if ($env:KWYCKR_BASE_URL) {
        return $env:KWYCKR_BASE_URL
    }
    $repo = 'd31ma/KWYCKR'
    return "https://github.com/$repo/releases/latest/download"
}

function Get-KwyckrInstallDirectory {
    if ($env:KWYCKR_INSTALL_DIR) {
        return $env:KWYCKR_INSTALL_DIR
    }
    $directory = Join-Path $env:LOCALAPPDATA 'Kwyckr'
    return $directory
}

function Get-KwyckrArchitecture {
    $architecture = ''
    try {
        $architecture = [string][System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture
    } catch {
        $architecture = ''
    }
    if (-not $architecture) {
        $architecture = $env:PROCESSOR_ARCHITECTURE
        if ($env:PROCESSOR_ARCHITEW6432) {
            $architecture = $env:PROCESSOR_ARCHITEW6432
        }
    }
    if ($architecture -eq 'Arm64') {
        return 'arm64'
    }
    return 'x64'
}

function Get-KwyckrAsset {
    param([string]$Architecture)
    return "kwyckr-windows-$Architecture.exe"
}

function Get-KwyckrChecksums {
    param([string]$BaseUrl, [string]$asset)
    $sumsContent = (Invoke-WebRequest -Uri "$BaseUrl/$asset.sha256" -UseBasicParsing).Content
    if ($sumsContent -is [byte[]]) {
        return [Text.Encoding]::UTF8.GetString($sumsContent)
    }
    return [string]$sumsContent
}

function Assert-KwyckrChecksum {
    param([string]$BaseUrl, [string]$asset, [string]$download)
    $sums = Get-KwyckrChecksums $BaseUrl $asset
    $pattern = "^[0-9a-fA-F]{64}\s+$([regex]::Escape($asset))$"
    $line = $sums -split "`n" | Where-Object { $_.Trim() -match $pattern } | Select-Object -First 1
    if (-not $line) {
        throw "No checksum published for $asset. Aborting."
    }
    $expected = ($line.Trim() -split '\s+')[0].ToLower()
    $actual = (Get-FileHash -Algorithm SHA256 $download).Hash.ToLower()
    if ($expected -ne $actual) {
        throw "Checksum mismatch for $asset. Aborting."
    }
}

function Install-KwyckrBinary {
    param([string]$download, [string]$exe, [string]$backup)
    if (Test-Path $exe) {
        [IO.File]::Replace($download, $exe, $backup)
        Remove-Item $backup -Force
        return
    }
    Move-Item -Path $download -Destination $exe
}

function Add-KwyckrToUserPath {
    param([string]$dest)
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if ($userPath -like "*$dest*") {
        return
    }
    [Environment]::SetEnvironmentVariable('Path', "$userPath;$dest", 'User')
    Write-Host "Added $dest to your user PATH (restart your terminal to pick it up)."
}

function Invoke-KwyckrInstall {
    $base = Get-KwyckrBaseUrl
    $architecture = Get-KwyckrArchitecture
    $asset = Get-KwyckrAsset $architecture

    Write-KwyckrBanner
    Write-KwyckrStep "Detected windows/$architecture"

    $dest = Get-KwyckrInstallDirectory
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    $exe = Join-Path $dest 'kwyckr.exe'
    $download = Join-Path $dest ("kwyckr-{0}.download" -f [Guid]::NewGuid().ToString('N'))
    $backup = Join-Path $dest ("kwyckr-{0}.backup" -f [Guid]::NewGuid().ToString('N'))
    Write-KwyckrStep "Selected install directory: $dest"

    try {
        Write-KwyckrStep "Downloading $asset"
        Invoke-WebRequest -Uri "$base/$asset" -OutFile $download

        Write-KwyckrStep 'Verifying release checksum'
        Assert-KwyckrChecksum $base $asset $download

        Write-KwyckrStep 'Installing kwyckr'
        Install-KwyckrBinary $download $exe $backup
    } finally {
        Remove-Item $download -Force -ErrorAction SilentlyContinue
        Remove-Item $backup -Force -ErrorAction SilentlyContinue
    }

    Add-KwyckrToUserPath $dest
    Write-Host "Installed kwyckr to $exe"

    Write-Progress -Activity 'KWYCKR install' -Completed
    Write-Host "Run 'kwyckr --help' to get started."
}

Invoke-KwyckrInstall
