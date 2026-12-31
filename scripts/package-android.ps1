<#
.SYNOPSIS
Packages DangoFBT as an Android APK or AAB using the installed Android SDK, NDK, and `nsh.exe`.

.DESCRIPTION
Auto-detects ANDROID_HOME (`%LOCALAPPDATA%\Android\Sdk`) and ANDROID_NDK_HOME (latest under `ndk\`),
verifies `android\libs\dangofbt-android-glue.jar` matches `android\java\src\**\*.java`,
stamps build metadata, and runs `nsh.exe package . --target android`.
Release keystore passwords are read exclusively from `$env:NSH_KEYSTORE_PASSWORD` (never via CLI args).
Release signing enables update checks. Use `-ReleaseUpdates` only to stage an APK for separate
release signing. Debug builds omit update checks even when CI supplies updater settings.
`nsh.json` uses the checked-in `android\libs\dangofbt-android-glue.jar`.
After changing the Java sources, rebuild the JAR with `scripts/build-android-glue.sh` (or pass
`-RebuildGlue`) before packaging.
#>
[CmdletBinding()]
param(
    [string]$Abi = "arm64-v8a,x86_64",
    [string]$OutDir = ".nsh\out",
    [string]$NshExe = "nsh.exe",
    [string]$AndroidId = "dev.dangovr.dangofbt",
    [ValidateSet("apk", "aab")]
    [string]$Format = "apk",
    [string]$Keystore = $env:DANGOFBT_ANDROID_KEYSTORE,
    [string]$KeyAlias = $env:DANGOFBT_ANDROID_KEY_ALIAS,
    [switch]$RequireReleaseSigning,
    [switch]$ReleaseUpdates,
    [switch]$RebuildGlue,
    [switch]$SkipGlueCheck,
    [switch]$Run,
    [switch]$VerboseNsh
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

if ($Format -eq "aab" -and $Run) {
    throw "-Run cannot be used with -Format aab (Android App Bundles cannot be installed directly via adb)."
}

$hasKeystore = -not [string]::IsNullOrWhiteSpace($Keystore)
$hasKeyAlias = -not [string]::IsNullOrWhiteSpace($KeyAlias)
$hasKeystorePassword = -not [string]::IsNullOrWhiteSpace($env:NSH_KEYSTORE_PASSWORD)

if ($RequireReleaseSigning) {
    $missing = [System.Collections.Generic.List[string]]::new()
    if (-not $hasKeystore) { $missing.Add("-Keystore / DANGOFBT_ANDROID_KEYSTORE") }
    if (-not $hasKeyAlias) { $missing.Add("-KeyAlias / DANGOFBT_ANDROID_KEY_ALIAS") }
    if (-not $hasKeystorePassword) { $missing.Add("NSH_KEYSTORE_PASSWORD env var") }
    if ($missing.Count -gt 0) {
        throw "Release signing required (-RequireReleaseSigning) but missing: $($missing -join ', ')"
    }
}
if ($hasKeystore -or $hasKeyAlias) {
    if (-not ($hasKeystore -and $hasKeyAlias -and $hasKeystorePassword)) {
        throw "Incomplete Android signing configuration: provide -Keystore, -KeyAlias, and env var NSH_KEYSTORE_PASSWORD together."
    }
    if (-not (Test-Path -LiteralPath $Keystore -PathType Leaf)) {
        throw "Android keystore file not found: $Keystore"
    }
}
$debugKey = $hasKeystore -and ($KeyAlias -eq "androiddebugkey" -or [IO.Path]::GetFileName($Keystore) -eq "debug.keystore")
if ($debugKey -and ($RequireReleaseSigning -or $ReleaseUpdates)) {
    throw "A debug keystore cannot sign a release."
}
if ($ReleaseUpdates -and -not $hasKeystore -and ($Run -or $Format -ne "apk")) {
    throw "-ReleaseUpdates without a keystore requires a staged APK. Sign it before installation."
}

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

function Find-AndroidPlatformJar {
    param([Parameter(Mandatory = $true)][string]$SdkHome)
    if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_JAR) -and (Test-Path -LiteralPath $env:ANDROID_JAR -PathType Leaf)) {
        return $env:ANDROID_JAR
    }
    $platformsDir = Join-Path $SdkHome "platforms"
    if (-not (Test-Path -LiteralPath $platformsDir -PathType Container)) { return $null }
    $jars = @(
        Get-ChildItem -LiteralPath $platformsDir -Directory |
            Sort-Object { if ($_.Name -match '(\d+)') { [int]$Matches[1] } else { 0 } } -Descending |
            ForEach-Object { Join-Path $_.FullName "android.jar" } |
            Where-Object { Test-Path -LiteralPath $_ -PathType Leaf }
    )
    if ($jars.Count -gt 0) { return $jars[0] }
    return $null
}

function Find-JavacExe {
    $cmd = Get-Command javac.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $cmd = Get-Command javac -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    if (-not [string]::IsNullOrWhiteSpace($env:JAVA_HOME)) {
        $cand = Join-Path $env:JAVA_HOME "bin\javac.exe"
        if (Test-Path -LiteralPath $cand -PathType Leaf) { return $cand }
    }
    return $null
}

function Get-StreamSha256Hex {
    param([Parameter(Mandatory = $true)][IO.Stream]$Stream)
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        return ([BitConverter]::ToString($sha.ComputeHash($Stream)).Replace('-', '').ToLowerInvariant())
    } finally {
        $sha.Dispose()
    }
}

function Invoke-RebuildAndroidGlue {
    $bashCmd = Get-Command bash.exe -ErrorAction SilentlyContinue
    if (-not $bashCmd) {
        $bashCmd = Get-Command bash -ErrorAction SilentlyContinue
    }
    if (-not $bashCmd) {
        throw "Cannot run scripts/build-android-glue.sh (-RebuildGlue): bash not found on PATH."
    }
    Write-Host "`n== rebuild android\libs\dangofbt-android-glue.jar" -ForegroundColor Cyan
    & $bashCmd.Source "scripts/build-android-glue.sh"
    if ($LASTEXITCODE -ne 0) {
        throw "scripts/build-android-glue.sh failed with exit code $LASTEXITCODE"
    }
}

if ($RebuildGlue) {
    Invoke-RebuildAndroidGlue
}

if (-not $SkipGlueCheck) {
    $glueJar = Join-Path $PWD "android\libs\dangofbt-android-glue.jar"
    if (-not (Test-Path -LiteralPath $glueJar -PathType Leaf)) {
        throw "Missing Android glue JAR: $glueJar. Run scripts/build-android-glue.sh (or pass -RebuildGlue) before packaging."
    }
    $javaRoot = Join-Path $PWD "android\java\src"
    if (Test-Path -LiteralPath $javaRoot -PathType Container) {
        $javaFiles = @(Get-ChildItem -LiteralPath $javaRoot -Recurse -Filter "*.java" -File | Sort-Object FullName)
        if ($javaFiles.Count -gt 0) {
            Add-Type -AssemblyName System.IO.Compression.FileSystem
            $jarClassHashes = @{}
            $jarZip = [System.IO.Compression.ZipFile]::OpenRead($glueJar)
            try {
                foreach ($entry in $jarZip.Entries) {
                    $norm = $entry.FullName.Replace('\', '/')
                    if ($norm.EndsWith(".class", [StringComparison]::Ordinal)) {
                        $s = $entry.Open()
                        try {
                            $jarClassHashes[$norm] = Get-StreamSha256Hex -Stream $s
                        } finally {
                            $s.Dispose()
                        }
                    }
                }
            } finally {
                $jarZip.Dispose()
            }

            $javaRootPrefix = $javaRoot.TrimEnd('\', '/') + [IO.Path]::DirectorySeparatorChar
            $missingClasses = [System.Collections.Generic.List[string]]::new()
            foreach ($jf in $javaFiles) {
                $relJava = $jf.FullName.Substring($javaRootPrefix.Length).Replace('\', '/')
                $expectedClass = [IO.Path]::ChangeExtension($relJava, ".class").Replace('\', '/')
                if (-not $jarClassHashes.ContainsKey($expectedClass)) {
                    $missingClasses.Add($expectedClass)
                }
            }
            if ($missingClasses.Count -gt 0) {
                throw "Android glue JAR ($glueJar) is missing compiled class(es): $($missingClasses -join ', '). Run scripts/build-android-glue.sh (or pass -RebuildGlue) before packaging."
            }

            # Deterministic bytecode freshness check (independent of filesystem mtimes or .git presence).
            $javacExe = Find-JavacExe
            $androidJar = Find-AndroidPlatformJar -SdkHome $env:ANDROID_HOME
            if ($javacExe -and $androidJar) {
                $tmpClasses = Join-Path ([IO.Path]::GetTempPath()) ("dangofbt-glue-check-" + [Guid]::NewGuid().ToString("N"))
                New-Item -ItemType Directory -Path $tmpClasses -Force | Out-Null
                try {
                    $javacHelp = (& $javacExe --help 2>&1) -join "`n"
                    $javacArgs = if ($javacHelp -match '--release') {
                        @("--release", "11", "-classpath", $androidJar, "-d", $tmpClasses)
                    } else {
                        @("-source", "8", "-target", "8", "-classpath", $androidJar, "-d", $tmpClasses)
                    }
                    $javacArgs += @($javaFiles | ForEach-Object { $_.FullName })
                    & $javacExe @javacArgs
                    if ($LASTEXITCODE -ne 0) {
                        throw "javac failed while verifying Android glue sources against $glueJar"
                    }
                    $tmpPrefix = $tmpClasses.TrimEnd('\', '/') + [IO.Path]::DirectorySeparatorChar
                    $builtHashes = @{}
                    foreach ($cf in (Get-ChildItem -LiteralPath $tmpClasses -Recurse -Filter "*.class" -File)) {
                        $relClass = $cf.FullName.Substring($tmpPrefix.Length).Replace('\', '/')
                        $fs = [IO.File]::OpenRead($cf.FullName)
                        try {
                            $builtHashes[$relClass] = Get-StreamSha256Hex -Stream $fs
                        } finally {
                            $fs.Dispose()
                        }
                    }
                    $mismatches = [System.Collections.Generic.List[string]]::new()
                    foreach ($key in $builtHashes.Keys) {
                        if (-not $jarClassHashes.ContainsKey($key) -or $jarClassHashes[$key] -ne $builtHashes[$key]) {
                            $mismatches.Add($key)
                        }
                    }
                    foreach ($key in $jarClassHashes.Keys) {
                        if (-not $builtHashes.ContainsKey($key)) {
                            $mismatches.Add("stale:$key")
                        }
                    }
                    if ($mismatches.Count -gt 0) {
                        throw "Android glue JAR ($glueJar) bytecode does not match android\java\src ($($mismatches -join ', ')). Run scripts/build-android-glue.sh (or pass -RebuildGlue) before packaging."
                    }
                } finally {
                    if (Test-Path -LiteralPath $tmpClasses) {
                        Remove-Item -LiteralPath $tmpClasses -Recurse -Force -ErrorAction SilentlyContinue
                    }
                }
            } elseif ($RequireReleaseSigning) {
                throw "Cannot verify Android glue JAR bytecode (-RequireReleaseSigning requires javac and android.jar, or pass -RebuildGlue)."
            }
        }
    }
}

$ndkLlvmBin = Join-Path $env:ANDROID_NDK_HOME "toolchains\llvm\prebuilt\windows-x86_64\bin"
if (Test-Path -LiteralPath $ndkLlvmBin) {
    $env:Path = "$ndkLlvmBin;$env:Path"
}
if ([string]::IsNullOrWhiteSpace($env:LIBCLANG_PATH)) {
    $systemLlvmBin = Join-Path $env:ProgramFiles "LLVM\bin"
    if (Test-Path -LiteralPath (Join-Path $systemLlvmBin "libclang.dll")) {
        $env:LIBCLANG_PATH = $systemLlvmBin
    } elseif (Test-Path -LiteralPath (Join-Path $ndkLlvmBin "libclang.dll")) {
        $env:LIBCLANG_PATH = $ndkLlvmBin
    }
}

Write-Host "ANDROID_HOME=$($env:ANDROID_HOME)" -ForegroundColor DarkGray
Write-Host "ANDROID_NDK_HOME=$($env:ANDROID_NDK_HOME)" -ForegroundColor DarkGray

# Android omits the desktop modules that createNativeBridge.ts imports during type checking.
if (-not (Test-Path -LiteralPath ".nsh\tsconfig.json" -PathType Leaf) -or
    -not (Test-Path -LiteralPath ".nsh\types\nsh\globals.d.ts" -PathType Leaf) -or
    -not (Test-Path -LiteralPath ".nsh\types\dangofbt-native.d.ts" -PathType Leaf) -or
    -not (Test-Path -LiteralPath ".nsh\types\dangofbt-desktop-nshm.d.ts" -PathType Leaf) -or
    -not (Test-Path -LiteralPath ".nsh\types\dangofbt-devtools-nshm.d.ts" -PathType Leaf)) {
    $warmupOut = Join-Path ([IO.Path]::GetTempPath()) ("dangofbt-nsh-types-" + [Guid]::NewGuid().ToString("N"))
    $warmupArgs = @("build", ".", "--release", "--out", $warmupOut)
    if ($VerboseNsh) {
        $warmupArgs += "-v"
    }
    Write-Host "`n== $NshExe $($warmupArgs -join ' ') (generate .nsh/tsconfig.json and .nsh/types)" -ForegroundColor Cyan
    try {
        & $NshExe @warmupArgs
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        if (Test-Path -LiteralPath $warmupOut) {
            Remove-Item -LiteralPath $warmupOut -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

$argsList = @("package", ".", "--target", "android", "--format", $Format, "--abi", $Abi, "--id", $AndroidId, "--out", $OutDir)
if ($hasKeystore) {
    $argsList += @("--keystore", $Keystore, "--key-alias", $KeyAlias)
}
if ($Run) {
    $argsList += "--run"
}
if ($VerboseNsh) {
    $argsList += "-v"
}

Write-Host "`n== $NshExe $($argsList -join ' ')" -ForegroundColor Cyan
$previousPackageId = $env:DANGOFBT_MOBILE_PACKAGE_ID
$previousBuildTime = $env:DANGOFBT_BUILD_TIME_UTC
$previousGitSha = $env:DANGOFBT_BUILD_GIT_SHA
$nshJsonPath = Join-Path $PWD "nsh.json"
$originalNshJsonBytes = $null
try {
    $overridePublicKey = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_PUBLIC_KEY)) { $env:DANGOFBT_UPDATER_PUBLIC_KEY.Trim() } else { $null }
    $overrideUrl = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_URL)) { $env:DANGOFBT_UPDATER_URL.Trim() } else { $null }
    $overrideBetaUrl = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_BETA_URL)) { $env:DANGOFBT_UPDATER_BETA_URL.Trim() } else { $null }
    $overrideNightlyUrl = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_NIGHTLY_URL)) { $env:DANGOFBT_UPDATER_NIGHTLY_URL.Trim() } else { $null }
    $hasUpdaterOverride = ($null -ne $overridePublicKey) -or ($null -ne $overrideUrl) -or ($null -ne $overrideBetaUrl) -or ($null -ne $overrideNightlyUrl)
    if ($hasUpdaterOverride -and (Test-Path -LiteralPath $nshJsonPath -PathType Leaf)) {
        $utf8NoBom = [Text.UTF8Encoding]::new($false)
        $originalNshJsonBytes = [IO.File]::ReadAllBytes($nshJsonPath)
        $manifest = [IO.File]::ReadAllText($nshJsonPath, $utf8NoBom) | ConvertFrom-Json
        if (-not $manifest.PSObject.Properties['updater'] -or $null -eq $manifest.updater) {
            $manifest | Add-Member -NotePropertyName 'updater' -NotePropertyValue ([PSCustomObject]@{}) -Force
        }
        if ($null -ne $overridePublicKey) {
            $manifest.updater | Add-Member -NotePropertyName 'publicKey' -NotePropertyValue $overridePublicKey -Force
        }
        if ($null -ne $overrideUrl) {
            $manifest.updater | Add-Member -NotePropertyName 'url' -NotePropertyValue $overrideUrl -Force
        }
        if (($null -ne $overrideBetaUrl) -or ($null -ne $overrideNightlyUrl)) {
            if (-not $manifest.updater.PSObject.Properties['channels'] -or $null -eq $manifest.updater.channels) {
                $manifest.updater | Add-Member -NotePropertyName 'channels' -NotePropertyValue ([PSCustomObject]@{}) -Force
            }
            if ($null -ne $overrideBetaUrl) {
                $manifest.updater.channels | Add-Member -NotePropertyName 'beta' -NotePropertyValue $overrideBetaUrl -Force
            }
            if ($null -ne $overrideNightlyUrl) {
                $manifest.updater.channels | Add-Member -NotePropertyName 'nightly' -NotePropertyValue $overrideNightlyUrl -Force
            }
        }
        [IO.File]::WriteAllText($nshJsonPath, (($manifest | ConvertTo-Json -Depth 20) + "`n"), $utf8NoBom)
    }

    $env:DANGOFBT_MOBILE_PACKAGE_ID = if ($ReleaseUpdates -or ($hasKeystore -and -not $debugKey)) { $AndroidId } else { $null }
    if ([string]::IsNullOrWhiteSpace($previousBuildTime)) {
        $env:DANGOFBT_BUILD_TIME_UTC = if ([string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
            [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
        } else { $env:SLIMEVR_BUILD_TIME_UTC }
    }
    if ([string]::IsNullOrWhiteSpace($previousGitSha)) {
        if (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) {
            $env:DANGOFBT_BUILD_GIT_SHA = $env:SLIMEVR_BUILD_GIT_SHA.Trim()
        } elseif ((Test-Path -LiteralPath ".git") -and (Get-Command git -ErrorAction SilentlyContinue)) {
            $gitOut = (& git rev-parse HEAD 2>$null)
            if ($LASTEXITCODE -eq 0 -and $gitOut) { $env:DANGOFBT_BUILD_GIT_SHA = $gitOut.Trim() }
        } elseif (Test-Path -LiteralPath ".dangofbt-git-sha" -PathType Leaf) {
            $fileSha = Get-Content -LiteralPath ".dangofbt-git-sha" -Raw
            if ($fileSha) { $env:DANGOFBT_BUILD_GIT_SHA = $fileSha.Trim() }
        }
    }
    # Only Cargo checks external inputs such as assets/i18n and nsh.json.
    if (Test-Path -LiteralPath ".nsh\rust-describe\.built" -PathType Container) {
        Remove-Item ".nsh\rust-describe\.built\*-nsh-app-*-android*---profile-runner.json" -Force
    }
    & $NshExe @argsList
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    if ($null -ne $originalNshJsonBytes) {
        [IO.File]::WriteAllBytes($nshJsonPath, $originalNshJsonBytes)
    }
    $env:DANGOFBT_MOBILE_PACKAGE_ID = $previousPackageId
    $env:DANGOFBT_BUILD_TIME_UTC = $previousBuildTime
    $env:DANGOFBT_BUILD_GIT_SHA = $previousGitSha
}
