<#
.SYNOPSIS
Packages DangoFBT as an Android APK using the installed Android SDK, NDK, and `nsh.exe`.

.DESCRIPTION
Auto-detects ANDROID_HOME (`%LOCALAPPDATA%\Android\Sdk`) and ANDROID_NDK_HOME (latest under `ndk\`),
compiles `android\libs\dangofbt-android-glue.jar` if missing or stale, stamps build metadata, and
runs `nsh.exe package . --target android`.
#>
[CmdletBinding()]
param(
    [string]$Abi = "arm64-v8a,x86_64",
    [string]$OutDir = ".nsh\out",
    [string]$NshExe = "nsh.exe",
    [string]$AndroidId = "dev.dangovr.dangofbt",
    [switch]$Run,
    [switch]$VerboseNsh
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

# Refresh Windows Machine + User PATH so nsh.exe/cargo.exe/jdk resolve when invoked from WSL.
$machinePath = [Environment]::GetEnvironmentVariable("Path", "Machine")
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$env:Path = (@($machinePath, $userPath, $cargoBin, $env:Path) | Where-Object { -not [string]::IsNullOrWhiteSpace($_) }) -join ";"

if ([string]::IsNullOrWhiteSpace($env:ANDROID_HOME)) {
    if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_SDK_ROOT)) {
        $env:ANDROID_HOME = $env:ANDROID_SDK_ROOT
    } elseif (Test-Path -LiteralPath "$env:LOCALAPPDATA\Android\Sdk") {
        $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
    }
}
if ([string]::IsNullOrWhiteSpace($env:ANDROID_HOME) -or -not (Test-Path -LiteralPath $env:ANDROID_HOME)) {
    throw "Android SDK not found. Set ANDROID_HOME or install Android SDK under $env:LOCALAPPDATA\Android\Sdk."
}

if ([string]::IsNullOrWhiteSpace($env:ANDROID_NDK_HOME)) {
    $ndkRoot = Join-Path $env:ANDROID_HOME "ndk"
    if (Test-Path -LiteralPath $ndkRoot) {
        $latestNdk = Get-ChildItem -LiteralPath $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1
        if ($null -ne $latestNdk) {
            $env:ANDROID_NDK_HOME = $latestNdk.FullName
        }
    }
}
if ([string]::IsNullOrWhiteSpace($env:ANDROID_NDK_HOME) -or -not (Test-Path -LiteralPath $env:ANDROID_NDK_HOME)) {
    throw "Android NDK not found under $env:ANDROID_HOME\ndk. Install NDK (Side by side) in Android Studio SDK Manager."
}
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME

$ndkLlvmBin = Join-Path $env:ANDROID_NDK_HOME "toolchains\llvm\prebuilt\windows-x86_64\bin"
if (Test-Path -LiteralPath $ndkLlvmBin) {
    $env:Path = "$ndkLlvmBin;$env:Path"
}
if ([string]::IsNullOrWhiteSpace($env:LIBCLANG_PATH)) {
    $systemLlvmBin = "C:\Program Files\LLVM\bin"
    if (Test-Path -LiteralPath (Join-Path $systemLlvmBin "libclang.dll")) {
        $env:LIBCLANG_PATH = $systemLlvmBin
    } elseif (Test-Path -LiteralPath (Join-Path $ndkLlvmBin "libclang.dll")) {
        $env:LIBCLANG_PATH = $ndkLlvmBin
    }
}

if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_TIME_UTC)) {
    if (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
        $env:DANGOFBT_BUILD_TIME_UTC = $env:SLIMEVR_BUILD_TIME_UTC
    } else {
        $env:DANGOFBT_BUILD_TIME_UTC = [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
    }
}
if ([string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
    $env:SLIMEVR_BUILD_TIME_UTC = $env:DANGOFBT_BUILD_TIME_UTC
}
if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_GIT_SHA)) {
    $resolvedSha = $null
    if (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) {
        $resolvedSha = $env:SLIMEVR_BUILD_GIT_SHA.Trim()
    } elseif ((Test-Path -LiteralPath ".git") -and (Get-Command git -ErrorAction SilentlyContinue)) {
        $gitOut = (& git rev-parse --short HEAD 2>$null)
        if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($gitOut)) {
            $resolvedSha = $gitOut.Trim()
        }
    } elseif (Test-Path -LiteralPath ".slimevr-git-sha" -PathType Leaf) {
        $fileSha = Get-Content -LiteralPath ".slimevr-git-sha" -Raw
        if (-not [string]::IsNullOrWhiteSpace($fileSha)) {
            $resolvedSha = $fileSha.Trim()
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($resolvedSha)) {
        $env:DANGOFBT_BUILD_GIT_SHA = $resolvedSha
        $env:SLIMEVR_BUILD_GIT_SHA = $resolvedSha
    }
}

Write-Host "ANDROID_HOME=$($env:ANDROID_HOME)" -ForegroundColor DarkGray
Write-Host "ANDROID_NDK_HOME=$($env:ANDROID_NDK_HOME)" -ForegroundColor DarkGray

$argsList = @("package", ".", "--target", "android", "--abi", $Abi, "--id", $AndroidId, "--out", $OutDir)
if ($Run) {
    $argsList += "--run"
}
if ($VerboseNsh) {
    $argsList += "-v"
}

Write-Host "`n== $NshExe $($argsList -join ' ')" -ForegroundColor Cyan
& $NshExe @argsList
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
