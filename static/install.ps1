# Install LispM on Windows 10/11, or bring it up to date:
#
#   irm https://lispm.ai/install.ps1 | iex
#
# The installer is LispM Desktop's install.ps1, which says what it does;
# this runs the one of lispm-desktop's latest release, so that this address
# always installs the latest release.  Read it at
# https://github.com/LispMachineLab/lispm-desktop/blob/main/install.ps1

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {
}

function Get-LatestRelease {
    try {
        $resp = Invoke-RestMethod -Uri 'https://api.github.com/repos/LispMachineLab/lispm-desktop/releases/latest' -Headers @{ 'User-Agent' = 'lispm-installer' }
        if ($resp -and $resp.tag_name -match '^v[0-9]') {
            return $resp.tag_name
        }
    } catch {
    }
    return $null
}

function Main {
    $release = Get-LatestRelease
    $ref = if ($release) { $release } else { 'main' }
    $url = "https://raw.githubusercontent.com/LispMachineLab/lispm-desktop/$ref/install.ps1"
    try {
        $installer = (Invoke-WebRequest -UseBasicParsing -Uri $url).Content
    } catch {
        Write-Error 'LispM: the installer could not be downloaded; check the connection and try again'
        exit 1
    }
    & ([scriptblock]::Create($installer)) @args
}

Main @args
