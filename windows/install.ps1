# Installs the Bitig TSF input method for all users and adds "Türkçe (Bitig)"
# to the current user's Turkish keyboards. Must run elevated (Administrator).
#
#   powershell -ExecutionPolicy Bypass -File install.ps1
#Requires -RunAsAdministrator
param(
    [string]$Source = $PSScriptRoot,
    [string]$Destination = (Join-Path $env:ProgramFiles 'Bitig'),
    # Skip adding the keyboard to the current user's language list.
    [switch]$NoUserKeyboard
)

$ErrorActionPreference = 'Stop'
$Tip = '041F:{71EB0109-1E9E-4985-AC4A-B3A4C7330882}{F02B8115-8260-4005-91F4-46D61A202A89}'

function Install-File([string]$From, [string]$To) {
    if (Test-Path $To) {
        try {
            Remove-Item $To -Force
        } catch {
            # The DLL is loaded by running applications: move it aside, it is
            # deleted on the next install/uninstall once those apps have exited.
            $stamp = Get-Date -Format 'yyyyMMddHHmmss'
            Rename-Item $To ("{0}.old-{1}" -f (Split-Path $To -Leaf), $stamp)
        }
    }
    Copy-Item $From $To
}

function Invoke-Regsvr32([string]$Regsvr32, [string]$Dll) {
    $p = Start-Process -FilePath $Regsvr32 -ArgumentList @('/s', "`"$Dll`"") -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "regsvr32 failed for $Dll (exit code $($p.ExitCode))" }
}

$x64 = Join-Path $Source 'bitig_tsf_x64.dll'
$x86 = Join-Path $Source 'bitig_tsf_x86.dll'
$ico = Join-Path $Source 'bitig.ico'
if (-not (Test-Path $x64)) { throw "Missing $x64 - run windows\build-windows.ps1 first." }

New-Item -ItemType Directory -Force $Destination | Out-Null
Get-ChildItem $Destination -Filter '*.old-*' -ErrorAction SilentlyContinue |
    ForEach-Object { try { Remove-Item $_.FullName -Force } catch {} }

Install-File $ico (Join-Path $Destination 'bitig.ico')
Install-File $x64 (Join-Path $Destination 'bitig_tsf_x64.dll')
Invoke-Regsvr32 (Join-Path $env:SystemRoot 'System32\regsvr32.exe') (Join-Path $Destination 'bitig_tsf_x64.dll')
Write-Host 'Registered 64-bit text service.'

$wow64 = Join-Path $env:SystemRoot 'SysWOW64\regsvr32.exe'
if ((Test-Path $x86) -and (Test-Path $wow64)) {
    Install-File $x86 (Join-Path $Destination 'bitig_tsf_x86.dll')
    Invoke-Regsvr32 $wow64 (Join-Path $Destination 'bitig_tsf_x86.dll')
    Write-Host 'Registered 32-bit text service.'
}

if (-not $NoUserKeyboard) {
    $languages = Get-WinUserLanguageList
    $turkish = $languages | Where-Object { $_.LanguageTag -eq 'tr' -or $_.LanguageTag -eq 'tr-TR' } | Select-Object -First 1
    if (-not $turkish) {
        $languages.Add('tr-TR')
        $turkish = $languages | Where-Object { $_.LanguageTag -like 'tr*' } | Select-Object -First 1
    }
    if ($turkish.InputMethodTips -notcontains $Tip) {
        $turkish.InputMethodTips.Add($Tip)
        Set-WinUserLanguageList $languages -Force
    }
    Write-Host 'Added "Türkçe (Bitig)" to your keyboards (Win+Space to switch).'
}

Write-Host "Bitig installed to $Destination"
