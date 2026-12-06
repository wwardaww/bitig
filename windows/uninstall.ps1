# Removes the Bitig TSF input method. Must run elevated (Administrator).
#
#   powershell -ExecutionPolicy Bypass -File uninstall.ps1
#Requires -RunAsAdministrator
param(
    [string]$Destination = (Join-Path $env:ProgramFiles 'Bitig')
)

$ErrorActionPreference = 'Stop'
$Tip = '041F:{71EB0109-1E9E-4985-AC4A-B3A4C7330882}{F02B8115-8260-4005-91F4-46D61A202A89}'

$languages = Get-WinUserLanguageList
$changed = $false
foreach ($language in $languages) {
    if ($language.InputMethodTips -contains $Tip) {
        [void]$language.InputMethodTips.Remove($Tip)
        $changed = $true
    }
}
if ($changed) { Set-WinUserLanguageList $languages -Force }

$pairs = @(
    @{ Dll = 'bitig_tsf_x64.dll'; Regsvr32 = 'System32\regsvr32.exe' },
    @{ Dll = 'bitig_tsf_x86.dll'; Regsvr32 = 'SysWOW64\regsvr32.exe' }
)
foreach ($pair in $pairs) {
    $dll = Join-Path $Destination $pair.Dll
    $regsvr32 = Join-Path $env:SystemRoot $pair.Regsvr32
    if ((Test-Path $dll) -and (Test-Path $regsvr32)) {
        Start-Process -FilePath $regsvr32 -ArgumentList @('/u', '/s', "`"$dll`"") -Wait | Out-Null
    }
}

if (Test-Path $Destination) {
    foreach ($file in Get-ChildItem $Destination) {
        try {
            Remove-Item $file.FullName -Force
        } catch {
            if ($file.Name -notlike '*.old-*') {
                Rename-Item $file.FullName ("{0}.old-{1}" -f $file.Name, (Get-Date -Format 'yyyyMMddHHmmss'))
            }
            Write-Warning "$($file.Name) is still loaded by a running app; sign out to finish removing it."
        }
    }
    try { Remove-Item $Destination -Force -ErrorAction Stop } catch {}
}

Remove-Item 'HKCU:\Software\Bitig' -Recurse -Force -ErrorAction SilentlyContinue
Write-Host 'Bitig removed.'
