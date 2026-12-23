# Windows mirror of build.sh (PowerShell 5.1+ / PowerShell 7+).
# Builds a memories directory from base\ plus any selected feature packs.

$ErrorActionPreference = 'Stop'

$ScriptPath = $MyInvocation.MyCommand.Path
$ScriptDir = Split-Path -Parent $ScriptPath
$ScriptName = Split-Path -Leaf $ScriptPath
$BaseDir = Join-Path $ScriptDir 'base'
$FeaturesDir = Join-Path $ScriptDir 'features'

function Fail {
    param([string]$Message)
    [Console]::Error.WriteLine("error: $Message")
    exit 1
}

function Get-CanonicalPath {
    param([string]$Path)
    return [System.IO.Path]::GetFullPath($Path)
}

function Normalize-Path {
    param([string]$Path)
    $full = [System.IO.Path]::GetFullPath($Path)
    $root = [System.IO.Path]::GetPathRoot($full)
    $sep = [System.IO.Path]::DirectorySeparatorChar
    $alt = [System.IO.Path]::AltDirectorySeparatorChar
    if ($full.Length -gt $root.Length) {
        $full = $full.TrimEnd([char[]]@($sep, $alt))
    }
    return $full
}

function Test-SameOrInside {
    param([string]$Path, [string]$Root)
    $sep = [System.IO.Path]::DirectorySeparatorChar
    $alt = [System.IO.Path]::AltDirectorySeparatorChar
    $p = (Normalize-Path $Path).TrimEnd([char[]]@($sep, $alt))
    $r = (Normalize-Path $Root).TrimEnd([char[]]@($sep, $alt))
    $comparison = if ([int]$sep -eq 92) { [System.StringComparison]::OrdinalIgnoreCase } else { [System.StringComparison]::Ordinal }
    if ($p.Equals($r, $comparison)) { return $true }
    return $p.StartsWith($r + [string]$sep, $comparison)
}

function Show-Usage {
    param([int]$Status = 1)
    $avail = @()
    if (Test-Path -LiteralPath $FeaturesDir -PathType Container) {
        $avail = @(Get-ChildItem -LiteralPath $FeaturesDir -Directory | Sort-Object Name | ForEach-Object { $_.Name })
    }
    $availableText = if ($avail.Count -gt 0) { $avail -join ' ' } else { 'none' }
    $text = @"
Usage: $ScriptName /PATH/TO/MEMORIES[/] [FEATURE_NAME...]

Builds a memories directory from base\ plus any selected feature packs.
Accepts full prefixed names (e.g. 350_local_tickets) or short names (e.g. local_tickets).
Preserves existing local-only (0[5-9]X_*) and project-specific (9XX_*) files; merges missing patterns into an existing
.gitignore (base and feature packs) and creates inner\900_project.md (header only) when absent.
Never removes files: previously installed feature packs left unselected are reported with a warning so you can delete
them yourself.
Pick one ticket feature: 350_local_tickets or 400_external_tickets (not both).

Available features: $availableText
Example:
  $ScriptName ..\my_project\docs\memories audit hardening security local_tickets
"@
    [Console]::Error.WriteLine($text)
    exit $Status
}

$RawArgs = @($args)
if ($RawArgs.Count -lt 1) { Show-Usage 1 }
if ($RawArgs[0] -eq '-h' -or $RawArgs[0] -eq '--help' -or $RawArgs[0] -eq '/?') { Show-Usage 0 }
$TargetInput = [string]$RawArgs[0]
$FeatureNames = @()
if ($RawArgs.Count -gt 1) {
    $FeatureNames = @($RawArgs[1..($RawArgs.Count - 1)])
}

while ($TargetInput.Length -gt 1 -and ($TargetInput.EndsWith('\') -or $TargetInput.EndsWith('/'))) {
    $TargetInput = $TargetInput.Substring(0, $TargetInput.Length - 1)
}
if ([string]::IsNullOrWhiteSpace($TargetInput)) { Fail 'target directory cannot be empty' }

if (-not (Test-Path -LiteralPath $BaseDir -PathType Container)) {
    Fail "base directory not found at $BaseDir"
}

$TargetFull = Normalize-Path $TargetInput
$ScriptFull = Normalize-Path $ScriptDir
$BaseFull = Normalize-Path $BaseDir
$FeaturesFull = Normalize-Path $FeaturesDir

$targetRoot = Normalize-Path ([System.IO.Path]::GetPathRoot($TargetFull))
if ([string]::IsNullOrEmpty($TargetFull) -or ($TargetFull -eq $targetRoot)) {
    Fail 'refusing to build into the filesystem root'
}
if ((Test-Path -LiteralPath $TargetFull) -and -not (Test-Path -LiteralPath $TargetFull -PathType Container)) {
    Fail "target exists and is not a directory: $TargetInput"
}
if ((Test-SameOrInside $TargetFull $BaseFull) -or (Test-SameOrInside $TargetFull $FeaturesFull) -or
    (Test-SameOrInside $TargetFull $ScriptFull)) {
    Fail "target '$TargetInput' is inside or equals the build source tree ($ScriptDir); choose another directory"
}
if (Test-SameOrInside $ScriptFull $TargetFull) {
    Fail "target '$TargetInput' contains the build source tree ($ScriptDir); choose another directory"
}
$TargetDir = $TargetFull

function Resolve-FeatureDir {
    param([string]$Name)
    $exact = Join-Path $FeaturesDir $Name
    if (Test-Path -LiteralPath $exact -PathType Container) { return $exact }
    $pattern = '^[0-9][0-9][0-9]_' + [regex]::Escape($Name) + '$'
    $candidates = @()
    if (Test-Path -LiteralPath $FeaturesDir -PathType Container) {
        $candidates = @(Get-ChildItem -LiteralPath $FeaturesDir -Directory | Where-Object { $_.Name -match $pattern })
    }
    if ($candidates.Count -eq 1) { return $candidates[0].FullName }
    return $null
}

$ResolvedDirs = @()
$ResolvedNames = @()

foreach ($feat in $FeatureNames) {
    if ([string]::IsNullOrWhiteSpace($feat) -or $feat -match '[\\/]' -or $feat -eq '..' -or $feat -eq '.') {
        Fail "invalid feature name '$feat'"
    }
    $resolved = Resolve-FeatureDir $feat
    if (-not $resolved) {
        [Console]::Error.WriteLine("error: unknown or ambiguous feature '$feat' (not found in $FeaturesDir)")
        Show-Usage 1
    }
    $featName = Split-Path -Leaf $resolved
    if ($ResolvedNames -notcontains $featName) {
        $ResolvedDirs += $resolved
        $ResolvedNames += $featName
    }
}

if (($ResolvedNames -contains '350_local_tickets') -and ($ResolvedNames -contains '400_external_tickets')) {
    Fail 'pick one of 350_local_tickets or 400_external_tickets (mutually exclusive)'
}

function Copy-Tree {
    param([string]$Src, [string]$Dst)
    if (-not (Test-Path -LiteralPath $Dst -PathType Container)) {
        [void][System.IO.Directory]::CreateDirectory($Dst)
    }
    foreach ($item in Get-ChildItem -LiteralPath $Src -Force) {
        $destItem = Join-Path $Dst $item.Name
        if ($item.PSIsContainer) {
            Copy-Tree $item.FullName $destItem
        } else {
            [System.IO.File]::Copy($item.FullName, $destItem, $true)
        }
    }
}

function Copy-Pack {
    param([string]$Src, [string]$Dst)
    if (-not (Test-Path -LiteralPath $Dst -PathType Container)) {
        [void][System.IO.Directory]::CreateDirectory($Dst)
    }
    foreach ($item in Get-ChildItem -LiteralPath $Src -Force) {
        if (-not $item.PSIsContainer -and $item.Name -eq '.gitignore') { continue }
        $destItem = Join-Path $Dst $item.Name
        if ($item.PSIsContainer) {
            Copy-Tree $item.FullName $destItem
        } else {
            [System.IO.File]::Copy($item.FullName, $destItem, $true)
        }
    }
}

function Merge-GitIgnore {
    param([string]$Src, [string]$Dst)
    if (-not (Test-Path -LiteralPath $Src -PathType Leaf)) { return }
    if (-not (Test-Path -LiteralPath $Dst -PathType Leaf)) {
        [System.IO.File]::Copy($Src, $Dst, $true)
        return
    }
    $content = [System.IO.File]::ReadAllText($Dst)
    if ($content.Length -gt 0 -and -not $content.EndsWith("`n")) {
        [System.IO.File]::AppendAllText($Dst, "`n")
    }
    $existing = New-Object 'System.Collections.Generic.HashSet[string]'
    foreach ($line in [System.IO.File]::ReadAllLines($Dst)) {
        [void]$existing.Add($line)
    }
    $toAppend = @()
    foreach ($line in [System.IO.File]::ReadAllLines($Src)) {
        if (-not $existing.Contains($line)) {
            $toAppend += $line
            [void]$existing.Add($line)
        }
    }
    if ($toAppend.Count -gt 0) {
        [System.IO.File]::AppendAllLines($Dst, [string[]]$toAppend)
    }
}

function Get-StaleFeatureFiles {
    param([string]$FeaturesPath, [string]$TargetPath, [string[]]$SelectedNames)
    $stale = @()
    if (-not (Test-Path -LiteralPath $FeaturesPath -PathType Container)) { return $stale }
    foreach ($packDir in Get-ChildItem -LiteralPath $FeaturesPath -Directory) {
        if ($SelectedNames -contains $packDir.Name) { continue }
        $innerDir = Join-Path $packDir.FullName 'inner'
        if (Test-Path -LiteralPath $innerDir -PathType Container) {
            foreach ($f in (Get-ChildItem -LiteralPath $innerDir -File | Where-Object { $_.Name -like '*.md' })) {
                if (Test-Path -LiteralPath (Join-Path (Join-Path $TargetPath 'inner') $f.Name)) {
                    $stale += ('inner/' + $f.Name)
                }
            }
        }
        $detailsDir = Join-Path $packDir.FullName 'details'
        if (Test-Path -LiteralPath $detailsDir -PathType Container) {
            foreach ($d in (Get-ChildItem -LiteralPath $detailsDir -Directory | Where-Object { $_.Name -like 'CSF_*' })) {
                if (Test-Path -LiteralPath (Join-Path (Join-Path $TargetPath 'details') $d.Name)) {
                    $stale += ('details/' + $d.Name)
                }
            }
        }
    }
    return $stale
}

[void][System.IO.Directory]::CreateDirectory((Join-Path $TargetDir 'inner'))
[void][System.IO.Directory]::CreateDirectory((Join-Path $TargetDir 'details'))

Write-Output "Installing base -> $TargetDir"
Copy-Pack $BaseDir $TargetDir
Merge-GitIgnore (Join-Path $BaseDir '.gitignore') (Join-Path $TargetDir '.gitignore')

$projectMemory = Join-Path (Join-Path $TargetDir 'inner') '900_project.md'
if (-not (Test-Path -LiteralPath $projectMemory)) {
    $enDash = [string][char]0x2013
    $header = '# Project Memories (project-specific, band 900' + $enDash + '999)' + "`n"
    [System.IO.File]::WriteAllText($projectMemory, $header, [System.Text.UTF8Encoding]::new($false))
}

for ($i = 0; $i -lt $ResolvedDirs.Count; $i++) {
    Write-Output "Installing feature '$($ResolvedNames[$i])' -> $TargetDir"
    Copy-Pack $ResolvedDirs[$i] $TargetDir
    Merge-GitIgnore (Join-Path $ResolvedDirs[$i] '.gitignore') (Join-Path $TargetDir '.gitignore')
}

$stale = @(Get-StaleFeatureFiles $FeaturesDir $TargetDir $ResolvedNames)
if ($stale.Count -gt 0) {
    [Console]::Error.WriteLine("warning: feature files from unselected packs are still present in ${TargetDir}:")
    foreach ($item in $stale) { [Console]::Error.WriteLine("  $item") }
    [Console]::Error.WriteLine('warning: build.ps1 never removes files; delete them yourself if they are no longer wanted (local-only 0[5-9]X_* and project 9XX_* files are preserved).')
}

if ($ResolvedNames.Count -gt 0) {
    Write-Output "Done. Built memories at $TargetDir (base + $($ResolvedNames -join ' '))."
} else {
    Write-Output "Done. Built memories at $TargetDir (base)."
}
