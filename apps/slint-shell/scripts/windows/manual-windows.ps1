# Run in a disposable Windows 11 account or guest. The operator records results.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Archive,
    [Parameter(Mandatory = $true)][string]$Build,
    [ValidateSet('VM', 'Physical')][string]$Environment = 'Physical'
)

$ErrorActionPreference = 'Stop'
# The Linux launcher only prepares files over SSH. The operator launches
# Tecloid from the VM desktop under the normal interactive token.
$remotePreparation = $Environment -eq 'VM' -and [System.Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0
if ([System.Diagnostics.Process]::GetCurrentProcess().SessionId -eq 0 -and -not $remotePreparation) {
    throw 'Run from the interactive Windows desktop.'
}
$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $remotePreparation -and $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run as a normal user in a separate test profile.'
}

if ($Environment -eq 'VM') {
    $languages = Get-WinUserLanguageList
    $changed = $false
    $requiredLayouts = @{
        'en-US' = '0409:00000409'
        'ru-RU' = '0419:00000419'
    }
    foreach ($tag in @('en-US', 'ru-RU')) {
        $language = (New-WinUserLanguageList -Language $tag)[0]
        foreach ($configured in $languages) {
            if ($configured.LanguageTag -eq $language.LanguageTag) {
                $language = $configured
                break
            }
        }
        if ($languages.LanguageTag -notcontains $language.LanguageTag) {
            $languages.Add($language)
            $changed = $true
        }
        $tip = $requiredLayouts[$tag]
        if ($language.InputMethodTips -notcontains $tip) {
            $language.InputMethodTips.Add($tip)
            $changed = $true
        }
    }
    if ($changed) {
        Set-WinUserLanguageList -LanguageList $languages -Force
    }
    $configured = Get-WinUserLanguageList
    $tips = foreach ($language in $configured) { $language.InputMethodTips }
    foreach ($tip in $requiredLayouts.Values) {
        if ($tips -notcontains $tip) {
            throw "Keyboard layout $tip is missing from the VM test profile."
        }
    }
}

$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../../..')).Path
$zip = Get-Item -LiteralPath $Archive
if ($zip.PSIsContainer -or $zip.Extension -ne '.zip') {
    throw 'Archive must be a portable Windows ZIP.'
}
$hash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash
$os = Get-CimInstance Win32_OperatingSystem
$sections = @(
    'Prepare one run',
    'Common: launch, settings and popups',
    'Mapper: Linux KDE/GNOME and Windows',
    'Windows 11',
    'Lifecycle: repeat on each applicable platform'
)
if ($Environment -eq 'Physical') {
    $sections += 'Physical hardware: VM results are insufficient'
}
$checklist = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $repo 'docs/manual-acceptance.md')
$selected = foreach ($title in $sections) {
    $section = [regex]::Match($checklist, "(?ms)^### $([regex]::Escape($title))\r?\n.*?(?=^### |\z)")
    if (-not $section.Success) { throw "Missing checklist section: $title" }
    $section.Value.TrimEnd() -replace '(?m)^- \[ \] ', '- **NOT RUN** '
}

$output = Join-Path $repo ('target/test-results/windows/manual-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Path $output | Out-Null
$package = Join-Path $output 'package'
Expand-Archive -LiteralPath $zip.FullName -DestinationPath $package
$executables = @(Get-ChildItem -LiteralPath $package -Recurse -File -Filter 'tecloid.exe')
if ($executables.Count -ne 1) {
    throw "Portable ZIP must contain exactly one tecloid.exe: $package"
}
$exe = $executables[0].FullName

$report = Join-Path $output 'manual-acceptance.md'
@(
    '# Windows manual acceptance'
    ''
    "- Date: $(Get-Date -Format o)"
    "- OS: $($os.Caption), build $($os.BuildNumber)"
    "- Environment: $Environment"
    "- Package: $($zip.Name)"
    "- Version / commit: $Build"
    "- SHA256: $hash"
    "- Executable: $exe"
    '- Devices / displays / scaling: record before testing'
    ''
    'Replace each NOT RUN with PASS, FAIL, NOT RUN (with reason), or N/A (with reason).'
    'Record expected and observed behavior for failures. Save before rebooting or signing out.'
    ''
    ($selected -join "`r`n`r`n")
) | Set-Content -LiteralPath $report -Encoding UTF8
Write-Host "Launch as a normal user: $exe"
Write-Host "Record results in: $report"
if ($Environment -eq 'VM') {
    Write-Output $changed
}
