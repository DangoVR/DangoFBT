<#
.SYNOPSIS
Packages DangoFBT for Windows with the guided calibration overlay and OpenVR driver.

.DESCRIPTION
Builds the NSH bundle, desktop runtime, overlay UI, optional Inno Setup update
helper, and release OpenVR driver, stages them (plus optional `openvr_api.dll`
from `$env:DANGOFBT_OPENVR_LIB` / `$env:SLIMEVR_OPENVR_LIB` or
`third_party\openvr\win64\openvr_api.dll`) into a clean `.nsh\out\DangoFBT`,
signs owned binaries when `-SignToolCommand` is provided, writes
`nsh\assets\standalone-inventory.json`, rebuilds `.nsh\out\DangoFBT.zip`, and
compiles `.nsh\out\DangoFBT.iss` if Inno Setup (`ISCC.exe`) is installed.
#>
[CmdletBinding()]
param(
    [string]$OutDir = ".nsh\out",
    [string]$CargoExe = "cargo.exe",
    [string]$NshExe = "nsh.exe",
    [switch]$RequireInno,
    [switch]$RequireUpdater,
    [string]$SignToolCommand = $env:DANGOFBT_WIN_SIGN_TOOL,
    [string]$SignTimestampUrl = $env:DANGOFBT_WIN_SIGN_TIMESTAMP_URL,
    [string]$VerifyPublisher = $env:DANGOFBT_WIN_SIGN_PUBLISHER,
    [string]$PreviousSignedDriverDir = $env:DANGOFBT_PREVIOUS_SIGNED_DRIVER_DIR,
    [string]$BundledExtensionsDir = $env:DANGOFBT_BUNDLED_EXTENSIONS_DIR,
    [switch]$SkipHelperBuild
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

$utf8NoBom = [Text.UTF8Encoding]::new($false)

function Assert-ValidBuildNumber {
    param($RawBuild)
    if ($null -eq $RawBuild -or $RawBuild -is [bool] -or $RawBuild -is [string]) {
        throw "Invalid 'build' in nsh.json: expected integer in 1..65535"
    }
    if ($RawBuild -isnot [int] -and $RawBuild -isnot [long] -and $RawBuild -isnot [decimal]) {
        throw "Invalid 'build' in nsh.json: expected integer in 1..65535"
    }
    $dbl = [double]$RawBuild
    if ([Math]::Floor($dbl) -ne $dbl) {
        throw "Invalid 'build' in nsh.json: expected integer in 1..65535, got '$RawBuild'"
    }
    $val = [int64]$RawBuild
    if ($val -lt 1 -or $val -gt 65535) {
        throw "Invalid 'build' in nsh.json: expected integer in 1..65535, got $val"
    }
    return [int]$val
}

function Assert-Base64Key32 {
    param(
        [Parameter(Mandatory = $true)][string]$Value,
        [Parameter(Mandatory = $true)][string]$FieldName
    )
    $trimmed = $Value.Trim()
    if ([string]::IsNullOrEmpty($trimmed) -or $trimmed -match '\s') {
        throw "Invalid ${FieldName}: expected 32 bytes of base64"
    }
    try {
        $bytes = [Convert]::FromBase64String($trimmed)
    } catch {
        throw "Invalid ${FieldName}: expected 32 bytes of base64"
    }
    if ($bytes.Length -ne 32) {
        throw "Invalid ${FieldName}: expected 32 bytes of base64, got $($bytes.Length) bytes"
    }
    return $trimmed
}

function Assert-UpdaterUrl {
    param(
        [Parameter(Mandatory = $true)][string]$Url,
        [Parameter(Mandatory = $true)][string]$FieldName
    )
    $trimmed = $Url.Trim()
    $sepIdx = $trimmed.IndexOf("://")
    if ($sepIdx -le 0) {
        throw "Invalid ${FieldName} '$Url': expected https:// URL (or loopback http:// for local tests)"
    }
    $scheme = $trimmed.Substring(0, $sepIdx).ToLowerInvariant()
    $rest = $trimmed.Substring($sepIdx + 3)
    $endIdx = $rest.IndexOfAny([char[]]@('/', '?', '#'))
    $authority = if ($endIdx -ge 0) { $rest.Substring(0, $endIdx) } else { $rest }
    $authorityLower = $authority.ToLowerInvariant()
    if ([string]::IsNullOrEmpty($authorityLower) -or $authorityLower.Contains('\')) {
        throw "Invalid ${FieldName} '$Url': malformed authority"
    }
    if ($authorityLower.Contains('@')) {
        throw "Invalid ${FieldName} '$Url': URL must not carry credentials"
    }

    $hostPart = $null
    $portPart = $null
    if ($authorityLower.StartsWith('[')) {
        $closeIdx = $authorityLower.IndexOf(']')
        if ($closeIdx -le 1) {
            throw "Invalid ${FieldName} '$Url': malformed IPv6 host"
        }
        $inner = $authorityLower.Substring(1, $closeIdx - 1)
        if ($inner.Contains('[')) {
            throw "Invalid ${FieldName} '$Url': malformed IPv6 host"
        }
        $hostPart = $authorityLower.Substring(0, $closeIdx + 1)
        $tail = $authorityLower.Substring($closeIdx + 1)
        if (-not [string]::IsNullOrEmpty($tail)) {
            if (-not $tail.StartsWith(':')) {
                throw "Invalid ${FieldName} '$Url': malformed port"
            }
            $portPart = $tail.Substring(1)
        }
    } else {
        if ($authorityLower.Contains('[') -or $authorityLower.Contains(']')) {
            throw "Invalid ${FieldName} '$Url': malformed host"
        }
        $colonIdx = $authorityLower.IndexOf(':')
        if ($colonIdx -ge 0) {
            $hostPart = $authorityLower.Substring(0, $colonIdx)
            $portPart = $authorityLower.Substring($colonIdx + 1)
        } else {
            $hostPart = $authorityLower
        }
    }
    if ([string]::IsNullOrEmpty($hostPart)) {
        throw "Invalid ${FieldName} '$Url': empty host"
    }
    if (-not [string]::IsNullOrEmpty($portPart)) {
        $portNum = 0
        if ($portPart -notmatch '^\d+$' -or -not [UInt16]::TryParse($portPart, [ref]$portNum)) {
            throw "Invalid ${FieldName} '$Url': invalid port '$portPart'"
        }
    }

    $isLoopback = ($scheme -eq 'http') -and ($hostPart -in @('127.0.0.1', 'localhost', '[::1]'))
    if ($scheme -ne 'https' -and -not $isLoopback) {
        throw "Invalid ${FieldName} '$Url': expected https:// URL (or loopback http:// for local tests)"
    }
    return $trimmed
}

function Assert-RootKeysBlock {
    param(
        [Parameter(Mandatory = $true)]$Block,
        [Parameter(Mandatory = $true)][string]$BlockName
    )
    if (-not $Block.PSObject.Properties['roots'] -or $null -eq $Block.roots) {
        throw "${BlockName}.roots: expected at least one 32-byte base64 root key"
    }
    $roots = @($Block.roots)
    if ($roots.Count -eq 0) {
        throw "${BlockName}.roots: expected at least one 32-byte base64 root key"
    }
    foreach ($root in $roots) {
        if ($root -isnot [string]) {
            throw "${BlockName}.roots: expected base64 string entries"
        }
        [void](Assert-Base64Key32 -Value $root -FieldName "${BlockName}.roots")
    }
}

function Assert-OptionalStrictBool {
    param(
        [AllowNull()]$Parent,
        [Parameter(Mandatory = $true)][string]$PropertyName,
        [Parameter(Mandatory = $true)][string]$FieldName
    )
    if ($null -eq $Parent -or -not $Parent.PSObject.Properties[$PropertyName]) {
        return $false
    }
    $val = $Parent.$PropertyName
    if ($val -isnot [bool]) {
        $shown = if ($null -eq $val) { 'null' } else { "'$val'" }
        throw "Invalid ${FieldName}: expected boolean true/false, got $shown"
    }
    return [bool]$val
}

function Build-UpdaterConfigJson {
    param(
        [Parameter(Mandatory = $true)]$Manifest,
        [Parameter(Mandatory = $true)][int]$BuildNumber,
        [Parameter(Mandatory = $true)][bool]$RequireAppUpdater,
        [string]$DefaultStableFeedUrl = "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        [string]$DefaultBetaFeedUrl = "https://updates.dangovr.dev/dangofbt/beta/latest.json",
        [string]$DefaultNightlyFeedUrl = "https://updates.dangovr.dev/dangofbt/nightly/latest.json"
    )
    $updaterBlock = if ($Manifest.PSObject.Properties['updater']) { $Manifest.updater } else { $null }
    $extensionsBlock = if ($Manifest.PSObject.Properties['extensions'] -and $null -ne $Manifest.extensions) { $Manifest.extensions } else { $null }
    $packagesBlock = if ($updaterBlock -and $updaterBlock.PSObject.Properties['packages'] -and $null -ne $updaterBlock.packages) { $updaterBlock.packages } else { $null }

    $publicKey = $null
    if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_PUBLIC_KEY)) {
        $publicKey = $env:DANGOFBT_UPDATER_PUBLIC_KEY.Trim()
    } elseif ($updaterBlock -and $updaterBlock.PSObject.Properties['publicKey'] -and -not [string]::IsNullOrWhiteSpace([string]$updaterBlock.publicKey)) {
        $publicKey = ([string]$updaterBlock.publicKey).Trim()
    }

    $updaterSource = if ($updaterBlock -and $updaterBlock.PSObject.Properties['source'] -and -not [string]::IsNullOrWhiteSpace([string]$updaterBlock.source)) {
        ([string]$updaterBlock.source).Trim()
    } else {
        $null
    }
    $allowHttp = Assert-OptionalStrictBool -Parent $updaterBlock -PropertyName 'allowHttp' -FieldName 'updater.allowHttp'
    if ($allowHttp -and $updaterSource -ne 'runtime') {
        throw "updater.allowHttp=true is only permitted when updater.source='runtime'"
    }
    if ($updaterSource -eq 'runtime' -and [string]::IsNullOrEmpty($publicKey)) {
        throw "updater.source='runtime' requires a valid updater publicKey"
    }

    if ($null -ne $extensionsBlock) {
        Assert-RootKeysBlock -Block $extensionsBlock -BlockName "extensions"
        if ($extensionsBlock.PSObject.Properties['source'] -and [string]$extensionsBlock.source -eq 'runtime' -and [string]::IsNullOrEmpty($publicKey)) {
            throw "extensions.source='runtime' requires a valid updater publicKey"
        }
    }
    if ($null -ne $packagesBlock) {
        Assert-RootKeysBlock -Block $packagesBlock -BlockName "packages"
        $pkgSource = if ($packagesBlock.PSObject.Properties['source']) { [string]$packagesBlock.source } else { $null }
        $pkgAllowHttp = Assert-OptionalStrictBool -Parent $packagesBlock -PropertyName 'allowHttp' -FieldName 'packages.allowHttp'
        if ($pkgAllowHttp -and $pkgSource -ne 'runtime') {
            throw "packages.allowHttp=true is only permitted when packages.source='runtime'"
        }
        if ($pkgSource -eq 'runtime' -and [string]::IsNullOrEmpty($publicKey)) {
            throw "packages.source='runtime' requires a valid updater publicKey"
        }
    }

    if ([string]::IsNullOrEmpty($publicKey)) {
        if ($RequireAppUpdater) {
            throw "Missing updater public key (-RequireUpdater requires DANGOFBT_UPDATER_PUBLIC_KEY or nsh.json updater.publicKey)"
        }
        if ($null -ne $extensionsBlock) {
            $extOnly = [ordered]@{
                id         = [string]$Manifest.id
                name       = [string]$Manifest.name
                version    = [string]$Manifest.version
                build      = $BuildNumber
                extensions = $extensionsBlock
            }
            return ($extOnly | ConvertTo-Json -Compress -Depth 10)
        }
        return $null
    }

    $validatedKey = Assert-Base64Key32 -Value $publicKey -FieldName "publicKey"

    $feedUrl = $null
    if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_URL)) {
        $feedUrl = $env:DANGOFBT_UPDATER_URL.Trim()
    } elseif ($updaterBlock -and $updaterBlock.PSObject.Properties['url'] -and -not [string]::IsNullOrWhiteSpace([string]$updaterBlock.url)) {
        $feedUrl = ([string]$updaterBlock.url).Trim()
    } else {
        $feedUrl = $DefaultStableFeedUrl
    }
    $feedUrl = Assert-UpdaterUrl -Url $feedUrl -FieldName "url"

    $channels = [ordered]@{}
    if ($updaterBlock -and $updaterBlock.PSObject.Properties['channels'] -and $null -ne $updaterBlock.channels) {
        foreach ($prop in $updaterBlock.channels.PSObject.Properties) {
            if (-not [string]::IsNullOrWhiteSpace([string]$prop.Value)) {
                $channels[$prop.Name] = ([string]$prop.Value).Trim()
            }
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_BETA_URL)) {
        $channels['beta'] = $env:DANGOFBT_UPDATER_BETA_URL.Trim()
    } elseif (-not $channels.Contains('beta') -or [string]::IsNullOrWhiteSpace([string]$channels['beta'])) {
        $channels['beta'] = $DefaultBetaFeedUrl
    }
    if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_UPDATER_NIGHTLY_URL)) {
        $channels['nightly'] = $env:DANGOFBT_UPDATER_NIGHTLY_URL.Trim()
    } elseif (-not $channels.Contains('nightly') -or [string]::IsNullOrWhiteSpace([string]$channels['nightly'])) {
        $channels['nightly'] = $DefaultNightlyFeedUrl
    }

    foreach ($channelName in @($channels.Keys)) {
        if ($channelName -notmatch '^[A-Za-z0-9._-]+$') {
            throw "Invalid updater channel name '$channelName'"
        }
        $channels[$channelName] = Assert-UpdaterUrl -Url ([string]$channels[$channelName]) -FieldName "channels.$channelName"
    }

    $cfg = [ordered]@{
        id        = [string]$Manifest.id
        name      = [string]$Manifest.name
        version   = [string]$Manifest.version
        build     = $BuildNumber
        url       = $feedUrl
        channels  = $channels
        publicKey = $validatedKey
    }
    if (-not [string]::IsNullOrEmpty($updaterSource)) {
        $cfg['source'] = $updaterSource
    }
    if ($allowHttp) {
        $cfg['allowHttp'] = $true
    }
    if ($null -ne $packagesBlock) {
        $cfg['packages'] = $packagesBlock
    }
    if ($null -ne $extensionsBlock) {
        $cfg['extensions'] = $extensionsBlock
    }

    return ($cfg | ConvertTo-Json -Compress -Depth 10)
}

function Find-SignToolExe {
    $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $kitsRoot = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
    if (Test-Path -LiteralPath $kitsRoot -PathType Container) {
        $candidates = Get-ChildItem -LiteralPath $kitsRoot -Directory |
            Sort-Object Name -Descending |
            ForEach-Object { Join-Path $_.FullName "x64\signtool.exe" } |
            Where-Object { Test-Path -LiteralPath $_ -PathType Leaf }
        if ($candidates) { return @($candidates)[0] }
    }
    throw "signtool.exe not found on PATH or in Windows 10/11 SDK."
}

function Split-SignToolTokens {
    param([Parameter(Mandatory = $true)][string]$CommandText)
    # Normalize Inno Setup's $q quote escape into standard double quotes before tokenizing.
    $normalized = $CommandText.Replace('$q', '"')
    $tokens = [System.Collections.Generic.List[string]]::new()
    $current = [System.Text.StringBuilder]::new()
    $inQuotes = $false
    $hasToken = $false
    for ($i = 0; $i -lt $normalized.Length; $i++) {
        $ch = $normalized[$i]
        if ($ch -eq '"') {
            $inQuotes = -not $inQuotes
            $hasToken = $true
            continue
        }
        if (-not $inQuotes -and [char]::IsWhiteSpace($ch)) {
            if ($hasToken) {
                $tokens.Add($current.ToString())
                [void]$current.Clear()
                $hasToken = $false
            }
            continue
        }
        [void]$current.Append($ch)
        $hasToken = $true
    }
    if ($inQuotes) {
        throw "Unterminated quote in SignToolCommand: $CommandText"
    }
    if ($hasToken) {
        $tokens.Add($current.ToString())
    }
    return [string[]]$tokens.ToArray()
}

function Format-InnoSignToolToken {
    param([Parameter(Mandatory = $true)][string]$Token)
    if ($Token -eq '$f') { return '$f' }
    if ($Token -match '[\s"]') {
        return '$q' + $Token.Replace('"', '') + '$q'
    }
    return $Token
}

function Resolve-SignToolSpec {
    param(
        [Parameter(Mandatory = $true)][string]$CommandTemplate,
        [string]$TimestampUrl
    )
    $rawTokens = Split-SignToolTokens -CommandText $CommandTemplate.Trim()
    if ($rawTokens.Count -eq 0) {
        throw "SignToolCommand cannot be empty."
    }

    $tokens = [System.Collections.Generic.List[string]]::new()
    foreach ($tok in $rawTokens) {
        $tokens.Add($tok)
    }

    if (-not [string]::IsNullOrWhiteSpace($TimestampUrl)) {
        $ts = $TimestampUrl.Trim()
        $replacedPlaceholder = $false
        for ($i = 0; $i -lt $tokens.Count; $i++) {
            if ($tokens[$i].Contains('$timestamp')) {
                $tokens[$i] = $tokens[$i].Replace('$timestamp', $ts)
                $replacedPlaceholder = $true
            }
        }
        $hasTimestampFlag = $false
        foreach ($tok in $tokens) {
            if ($tok -ieq '/tr' -or $tok -ieq '/t') {
                $hasTimestampFlag = $true
                break
            }
        }
        $isSignTool = ($tokens[0] -match '(?i)(?:^|[\\/])signtool(?:\.exe)?$')
        if (-not $replacedPlaceholder -and $isSignTool -and -not $hasTimestampFlag) {
            $insertAt = $tokens.IndexOf('$f')
            if ($insertAt -lt 0) { $insertAt = $tokens.Count }
            $tokens.Insert($insertAt, '/tr')
            $tokens.Insert($insertAt + 1, $ts)
            $tokens.Insert($insertAt + 2, '/td')
            $tokens.Insert($insertAt + 3, 'sha256')
        }
    }

    if (-not $tokens.Contains('$f')) {
        $tokens.Add('$f')
    }

    $innoTemplate = ($tokens | ForEach-Object { Format-InnoSignToolToken -Token $_ }) -join ' '
    return [PSCustomObject]@{
        Executable   = $tokens[0]
        ArgTokens    = if ($tokens.Count -gt 1) { [string[]]$tokens.GetRange(1, $tokens.Count - 1).ToArray() } else { [string[]]@() }
        InnoTemplate = $innoTemplate
    }
}

function Invoke-SignPeFile {
    param(
        [Parameter(Mandatory = $true)]$SignSpec,
        [Parameter(Mandatory = $true)][string]$FilePath
    )
    $fullPath = (Resolve-Path -LiteralPath $FilePath).ProviderPath
    $invokeArgs = [System.Collections.Generic.List[string]]::new()
    foreach ($tok in $SignSpec.ArgTokens) {
        if ($tok -eq '$f') {
            $invokeArgs.Add($fullPath)
        } else {
            $invokeArgs.Add($tok.Replace('$f', $fullPath))
        }
    }
    Write-Host "signing: $fullPath" -ForegroundColor DarkGray
    & $SignSpec.Executable @invokeArgs
    if ($LASTEXITCODE -ne 0) {
        throw "Authenticode signing failed (exit $LASTEXITCODE) for $fullPath"
    }
}

function Parse-X509SubjectRdns {
    param([Parameter(Mandatory = $true)][string]$Subject)
    $rdns = [System.Collections.Generic.List[object]]::new()
    $i = 0
    $len = $Subject.Length
    while ($i -lt $len) {
        while ($i -lt $len -and ($Subject[$i] -eq ',' -or [char]::IsWhiteSpace($Subject[$i]))) { $i++ }
        if ($i -ge $len) { break }
        $keyStart = $i
        while ($i -lt $len -and $Subject[$i] -ne '=') { $i++ }
        if ($i -ge $len) { break }
        $key = $Subject.Substring($keyStart, $i - $keyStart).Trim().ToUpperInvariant()
        $i++
        while ($i -lt $len -and [char]::IsWhiteSpace($Subject[$i])) { $i++ }
        $valBuilder = [System.Text.StringBuilder]::new()
        if ($i -lt $len -and $Subject[$i] -eq '"') {
            $i++
            while ($i -lt $len) {
                if ($Subject[$i] -eq '"') {
                    if (($i + 1) -lt $len -and $Subject[$i + 1] -eq '"') {
                        [void]$valBuilder.Append('"')
                        $i += 2
                        continue
                    }
                    $i++
                    break
                }
                [void]$valBuilder.Append($Subject[$i])
                $i++
            }
            while ($i -lt $len -and $Subject[$i] -ne ',') { $i++ }
        } else {
            while ($i -lt $len -and $Subject[$i] -ne ',') {
                [void]$valBuilder.Append($Subject[$i])
                $i++
            }
        }
        $val = ($valBuilder.ToString().Trim() -replace '\s+', ' ')
        $rdns.Add([PSCustomObject]@{ Key = $key; Value = $val })
    }
    return $rdns.ToArray()
}

function Test-PublisherMatchesLeafCertificate {
    param(
        [Parameter(Mandatory = $true)][string]$Subject,
        [string]$SimpleName,
        [Parameter(Mandatory = $true)][string]$ExpectedPublisher
    )
    $expected = ($ExpectedPublisher.Trim() -replace '\s+', ' ')
    if ([string]::IsNullOrEmpty($expected)) { return $true }

    $normalizedSubject = ($Subject.Trim() -replace '\s+', ' ')
    if ($normalizedSubject.Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
        return $true
    }
    if (-not [string]::IsNullOrWhiteSpace($SimpleName)) {
        $normSimple = ($SimpleName.Trim() -replace '\s+', ' ')
        if ($normSimple.Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            return $true
        }
    }
    foreach ($rdn in (Parse-X509SubjectRdns -Subject $Subject)) {
        if (($rdn.Key -eq 'CN' -or $rdn.Key -eq 'O') -and
            $rdn.Value.Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            return $true
        }
    }
    return $false
}

function Assert-AuthenticodeSignature {
    param(
        [Parameter(Mandatory = $true)][string]$SignToolExe,
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string]$ExpectedPublisher
    )
    $fullPath = (Resolve-Path -LiteralPath $FilePath).ProviderPath
    $verifyOutput = & $SignToolExe verify /pa /v $fullPath 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw "Authenticode verification failed for ${fullPath}:`n$($verifyOutput -join "`n")"
    }
    if (-not [string]::IsNullOrWhiteSpace($ExpectedPublisher)) {
        $sig = Get-AuthenticodeSignature -LiteralPath $fullPath
        if ($null -eq $sig -or $sig.Status -ne [System.Management.Automation.SignatureStatus]::Valid -or $null -eq $sig.SignerCertificate) {
            throw "Authenticode leaf certificate is missing or invalid for ${fullPath} (status: $($sig.Status))"
        }
        $leafSubject = [string]$sig.SignerCertificate.Subject
        $leafSimple = $sig.SignerCertificate.GetNameInfo([Security.Cryptography.X509Certificates.X509NameType]::SimpleName, $false)
        if (-not (Test-PublisherMatchesLeafCertificate -Subject $leafSubject -SimpleName $leafSimple -ExpectedPublisher $ExpectedPublisher)) {
            throw "Authenticode leaf publisher mismatch for ${fullPath}: expected '$ExpectedPublisher', got leaf subject '$leafSubject'"
        }
    }
}

function Get-PeAuthenticodePayloadHash {
    param([Parameter(Mandatory = $true)][string]$FilePath)
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $FilePath).ProviderPath)
    if ($bytes.Length -lt 64 -or $bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) {
        throw "Not a valid PE binary: $FilePath"
    }
    $peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
    if ($peOffset -lt 0 -or ($peOffset + 26) -gt $bytes.Length -or
        $bytes[$peOffset] -ne 0x50 -or $bytes[$peOffset + 1] -ne 0x45 -or
        $bytes[$peOffset + 2] -ne 0 -or $bytes[$peOffset + 3] -ne 0) {
        throw "Invalid PE header: $FilePath"
    }
    $optOffset = $peOffset + 24
    $magic = [BitConverter]::ToUInt16($bytes, $optOffset)
    $checkSumOffset = $optOffset + 64
    $secDirOffset = switch ($magic) {
        0x10B { $optOffset + 128 }
        0x20B { $optOffset + 144 }
        default { throw "Unsupported PE optional header magic 0x$($magic.ToString('X')) in $FilePath" }
    }
    $certOffsetU = [BitConverter]::ToUInt32($bytes, $secDirOffset)
    $certSizeU = [BitConverter]::ToUInt32($bytes, $secDirOffset + 4)

    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        [void]$sha.TransformBlock($bytes, 0, $checkSumOffset, $null, 0)
        $afterCheckSum = $checkSumOffset + 4
        [void]$sha.TransformBlock($bytes, $afterCheckSum, $secDirOffset - $afterCheckSum, $null, 0)
        $afterSecDir = $secDirOffset + 8
        $payloadEnd = if ($certOffsetU -gt 0 -and $certSizeU -gt 0 -and $certOffsetU -le [uint32]$bytes.Length) { [int]$certOffsetU } else { $bytes.Length }
        if ($payloadEnd -gt $afterSecDir) {
            [void]$sha.TransformBlock($bytes, $afterSecDir, $payloadEnd - $afterSecDir, $null, 0)
        }
        [void]$sha.TransformFinalBlock([byte[]]@(), 0, 0)
        return ([BitConverter]::ToString($sha.Hash).Replace('-', '').ToLowerInvariant())
    } finally {
        $sha.Dispose()
    }
}

function Stage-BundledExtensions {
    param(
        [Parameter(Mandatory = $true)][string]$AssetsDir,
        [string]$SourceDir
    )
    $destDir = Join-Path $AssetsDir "bundled-extensions"
    $existingDest = Get-Item -LiteralPath $destDir -Force -ErrorAction SilentlyContinue
    if ($null -ne $existingDest) {
        if (-not $existingDest.PSIsContainer) {
            Remove-Item -LiteralPath $destDir -Force
        } elseif ($existingDest.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            [IO.Directory]::Delete($destDir)
        } else {
            Remove-Item -LiteralPath $destDir -Recurse -Force
        }
    }
    if ([string]::IsNullOrWhiteSpace($SourceDir)) {
        return
    }
    $cleanSource = $SourceDir.Trim()
    if ($cleanSource.Length -gt 3 -or ($cleanSource.Length -gt 1 -and -not ($cleanSource.Length -eq 3 -and $cleanSource[1] -eq ':'))) {
        $cleanSource = $cleanSource.TrimEnd('\', '/')
    }
    if (-not (Test-Path -LiteralPath $cleanSource)) {
        throw "Bundled extensions directory not found: $SourceDir"
    }
    $srcItem = Get-Item -LiteralPath $cleanSource -Force
    if ($srcItem.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "Bundled extensions directory must not be a symlink or reparse point: $SourceDir"
    }
    if (-not $srcItem.PSIsContainer) {
        throw "Bundled extensions path is not a directory: $SourceDir"
    }

    $entries = @(Get-ChildItem -LiteralPath $srcItem.FullName -Force | Sort-Object Name)
    $pkgs = [System.Collections.Generic.List[IO.FileInfo]]::new()
    foreach ($entry in $entries) {
        if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Bundled extensions directory must not contain symlink or reparse point: $($entry.Name)"
        }
        if ($entry.PSIsContainer) {
            throw "Bundled extensions directory must not contain subdirectories: $($entry.Name)"
        }
        if (-not $entry.Name.EndsWith(".nshpkg", [StringComparison]::Ordinal)) {
            throw "Unexpected file in bundled extensions directory (expected *.nshpkg): $($entry.Name)"
        }
        $stem = $entry.Name.Substring(0, $entry.Name.Length - 7)
        if ($stem -cnotmatch '^dev\.dangovr\.dangofbt\.[A-Za-z0-9._-]+$' -or $stem.Contains("..") -or $stem.EndsWith(".")) {
            throw "Invalid bundled extension filename '$($entry.Name)': stem must match ^dev\.dangovr\.dangofbt\.[A-Za-z0-9._-]+$ without '..' or trailing '.'"
        }
        if ($entry.Length -lt 4) {
            throw "Bundled extension package is empty or truncated: $($entry.Name)"
        }
        $magic = New-Object byte[] 4
        $fs = [IO.File]::OpenRead($entry.FullName)
        try {
            $read = $fs.Read($magic, 0, 4)
        } finally {
            $fs.Dispose()
        }
        if ($read -ne 4 -or $magic[0] -ne 0x4E -or $magic[1] -ne 0x53 -or $magic[2] -ne 0x48 -or $magic[3] -ne 0x50) {
            throw "Invalid bundled extension package magic in '$($entry.Name)' (expected ASCII 'NSHP')"
        }
        $pkgs.Add($entry)
    }
    if ($pkgs.Count -eq 0) {
        throw "Bundled extensions directory contains no *.nshpkg files: $SourceDir"
    }

    New-Item -ItemType Directory -Path $destDir -Force | Out-Null
    foreach ($pkg in $pkgs) {
        $destFile = Join-Path $destDir $pkg.Name
        Copy-Item -LiteralPath $pkg.FullName -Destination $destFile -Force
        Write-Host "staged bundled extension: $destFile"
    }
}

$buildTimeUtc = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_TIME_UTC)) {
    $env:DANGOFBT_BUILD_TIME_UTC.Trim()
} elseif (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
    $env:SLIMEVR_BUILD_TIME_UTC.Trim()
} else {
    [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
}
$displaySha = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_GIT_SHA)) {
    $env:DANGOFBT_BUILD_GIT_SHA.Trim()
} elseif (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) {
    $env:SLIMEVR_BUILD_GIT_SHA.Trim()
} elseif ((Test-Path -LiteralPath ".git") -and (Get-Command git -ErrorAction SilentlyContinue)) {
    $gitOut = (& git rev-parse HEAD 2>$null)
    if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($gitOut)) { $gitOut.Trim() } else { "unknown" }
} elseif (Test-Path -LiteralPath ".dangofbt-git-sha" -PathType Leaf) {
    $fileSha = Get-Content -LiteralPath ".dangofbt-git-sha" -Raw
    if (-not [string]::IsNullOrWhiteSpace($fileSha)) { $fileSha.Trim() } else { "unknown" }
} else {
    "unknown"
}
Write-Host "build metadata: gitSha=$displaySha buildTime=$buildTimeUtc" -ForegroundColor DarkGray

$manifest = Get-Content -LiteralPath "nsh.json" -Raw | ConvertFrom-Json
$appName = $manifest.name
if ([string]::IsNullOrWhiteSpace($appName)) {
    throw "Missing 'name' in nsh.json"
}
if ($manifest.version -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$') {
    throw "Invalid semver version in nsh.json: '$($manifest.version)'"
}
$buildNumber = Assert-ValidBuildNumber -RawBuild $manifest.build
$fileVersion = "$($Matches[1]).$($Matches[2]).$($Matches[3]).$buildNumber"

$updaterConfigJson = Build-UpdaterConfigJson -Manifest $manifest -BuildNumber $buildNumber -RequireAppUpdater ([bool]$RequireUpdater)

$requireUpdaterHelper = ($RequireInno -and $RequireUpdater)
$helperSrc = Join-Path $PWD "ext\dangofbt-native\src\bin\updater_helper.rs"
if ($requireUpdaterHelper) {
    if ($SkipHelperBuild) {
        throw "-SkipHelperBuild cannot be combined with -RequireInno and -RequireUpdater (updater-enabled Inno Setup requires dangofbt-updater-helper.exe)."
    }
    if (-not (Test-Path -LiteralPath $helperSrc -PathType Leaf)) {
        throw "Missing updater helper source ($helperSrc); updater-enabled Inno Setup requires dangofbt-updater-helper.exe."
    }
}

$isccCandidates = [System.Collections.Generic.List[string]]::new()
$isccCmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($isccCmd -and $isccCmd.Source) {
    $isccCandidates.Add($isccCmd.Source)
}
foreach ($candidate in @(
    (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
    (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe"),
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
    (Join-Path $env:USERPROFILE "AppData\Local\Programs\Inno Setup 6\ISCC.exe")
)) {
    if ($candidate) {
        $isccCandidates.Add($candidate)
    }
}
$isccExe = $isccCandidates |
    Where-Object {
        (Test-Path -LiteralPath $_ -PathType Leaf) -and
        (Test-Path -LiteralPath (Join-Path (Split-Path -Parent $_) "Default.isl") -PathType Leaf)
    } |
    Select-Object -First 1
if (-not $isccExe) {
    $isccExe = $isccCandidates |
        Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } |
        Select-Object -First 1
}
if ($RequireInno -and -not $isccExe) {
    throw "ISCC.exe not found (-RequireInno requires Inno Setup 6 to be installed)."
}
$innoRoot = if ($isccExe) { Split-Path -Parent $isccExe } else { $null }

$signingEnabled = -not [string]::IsNullOrWhiteSpace($SignToolCommand)
$signSpec = $null
$signToolVerifyExe = $null
if ($signingEnabled) {
    $signSpec = Resolve-SignToolSpec -CommandTemplate $SignToolCommand -TimestampUrl $SignTimestampUrl
    $signToolVerifyExe = Find-SignToolExe
}

$appPublisher = "DangoVR"
$brandRs = Join-Path $PWD "crates\dangofbt-host-core\src\brand.rs"
if (Test-Path -LiteralPath $brandRs -PathType Leaf) {
    $brandText = Get-Content -LiteralPath $brandRs -Raw
    if ($brandText -match 'pub const ORG_NAME:\s*&str\s*=\s*"([^"]+)"') {
        $appPublisher = $Matches[1]
    }
}

New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
$resolvedOut = (Resolve-Path -LiteralPath $OutDir).ProviderPath
$appDir = Join-Path $resolvedOut $appName
if (Test-Path -LiteralPath $appDir) {
    try {
        Remove-Item -LiteralPath $appDir -Recurse -Force -ErrorAction Stop
    } catch {
        throw "Failed to clean staging directory '$appDir' (close any running $appName.exe or file lock and retry): $($_.Exception.Message)"
    }
}
New-Item -ItemType Directory -Path $appDir -Force | Out-Null

$staleHelper = Join-Path $resolvedOut "dangofbt-updater-helper.exe"
if (Test-Path -LiteralPath $staleHelper) {
    Remove-Item -LiteralPath $staleHelper -Force
}

$nativeManifest = "ext\dangofbt-native\Cargo.toml"
$native = (& $CargoExe metadata --manifest-path $nativeManifest --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$stagedFont = Join-Path $native.target_directory 'NotoSansSC-UI[wght].ttf'
$runtime = Join-Path $native.target_directory 'release\dangofbt_native.dll'

Write-Host "`n== build Windows desktop runtime" -ForegroundColor Cyan
try {
    $env:DANGOFBT_PACKAGE_TTF = $stagedFont
    & $CargoExe rustc --locked --release --manifest-path $nativeManifest --lib --crate-type cdylib --features windows-desktop
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Remove-Item Env:DANGOFBT_PACKAGE_TTF -ErrorAction SilentlyContinue
}

$updaterHelperStaged = $null
if (-not $SkipHelperBuild -and (Test-Path -LiteralPath $helperSrc -PathType Leaf)) {
    Write-Host "`n== build Windows updater handoff helper" -ForegroundColor Cyan
    & $CargoExe build --locked --release --manifest-path $nativeManifest --bin dangofbt-updater-helper
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $helperBuilt = Join-Path $native.target_directory 'release\dangofbt-updater-helper.exe'
    if (-not (Test-Path -LiteralPath $helperBuilt -PathType Leaf)) {
        throw "Missing built updater helper: $helperBuilt"
    }
    Copy-Item -LiteralPath $helperBuilt -Destination $staleHelper -Force
    $updaterHelperStaged = $staleHelper
    Write-Host "staged updater helper for Inno Setup: $updaterHelperStaged"
}
if ($requireUpdaterHelper -and (-not $updaterHelperStaged -or -not (Test-Path -LiteralPath $updaterHelperStaged -PathType Leaf))) {
    throw "Required updater helper binary was not staged: $staleHelper"
}

Write-Host "`n== build desktop bundle and executable" -ForegroundColor Cyan
$bundleDir = Join-Path $appDir 'nsh'
$bundleOut = Join-Path $PWD 'target\windows-bundle'
if (Test-Path -LiteralPath $bundleOut) { Remove-Item -LiteralPath $bundleOut -Recurse -Force }
& $NshExe build . --release --out $bundleOut
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Keep the executable small: on a fresh install Windows can fault in its first 16 MiB.
$res = Join-Path $PWD 'target\DangoFBT.res'
New-Item -ItemType Directory -Path $bundleDir -Force | Out-Null
& "$PSScriptRoot\windows-resources.ps1" -Icon $manifest.icon.windows -AppDir $appDir -ResourceFile $res -CompanyName $appPublisher
$exe = Join-Path $PWD "target\$appName.exe"
& rustc.exe --edition 2024 -C opt-level=s -C strip=symbols -C "link-arg=$res" packaging\windows\main.rs -o $exe
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Copy-Item -LiteralPath $exe, $runtime -Destination $appDir -Force
Copy-Item -LiteralPath (Join-Path $bundleOut 'bundle.nshc') -Destination $bundleDir -Force
$info = $manifest | Select-Object name, id, version, build, appearance, window, singleInstance | ConvertTo-Json -Compress -Depth 10
[IO.File]::WriteAllText((Join-Path (Resolve-Path $bundleDir).ProviderPath 'app.json'), $info, $utf8NoBom)
$assets = Join-Path $bundleDir 'assets'
if (Test-Path -LiteralPath $assets) { Remove-Item -LiteralPath $assets -Recurse -Force }
Copy-Item -LiteralPath (Join-Path $bundleOut 'assets') -Destination $assets -Recurse
$fonts = Join-Path $assets 'assets\fonts'
Copy-Item -LiteralPath $stagedFont -Destination $fonts -Force
Remove-Item -LiteralPath (Join-Path $fonts 'NotoSansSC-UI[wght].woff2') -Force

$updaterConfigPath = Join-Path $assets 'nsh-updater.json'
if ($null -ne $updaterConfigJson) {
    [IO.File]::WriteAllText($updaterConfigPath, $updaterConfigJson, $utf8NoBom)
    Write-Host "staged updater config: $updaterConfigPath"
} elseif (Test-Path -LiteralPath $updaterConfigPath) {
    Remove-Item -LiteralPath $updaterConfigPath -Force
}

Write-Host "`n== prepare SteamVR driver" -ForegroundColor Cyan
& $CargoExe build --locked --release -p dangofbt-openvr-driver
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = (& $CargoExe metadata --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$driverDll = Join-Path $metadata.target_directory "release\dangofbt_openvr_driver.dll"
if (-not (Test-Path -LiteralPath $driverDll -PathType Leaf)) {
    throw "Missing built OpenVR driver: $driverDll"
}

$repoRoot = (Get-Location).Path
$bundledDriverId = "dangofbt"
$brandRs = Join-Path $repoRoot "crates\dangofbt-host-core\src\brand.rs"
if (Test-Path -LiteralPath $brandRs -PathType Leaf) {
    $brandText = Get-Content -LiteralPath $brandRs -Raw
    if ($brandText -match 'pub const BUNDLED_DRIVER_ID:\s*&str\s*=\s*"([^"]+)"') {
        $bundledDriverId = $Matches[1]
    }
}

Write-Host "`n== build SteamVR overlay UI" -ForegroundColor Cyan
$overlayOut = Join-Path $env:TEMP ("dangofbt-overlay-" + [Guid]::NewGuid().ToString("N"))
try {
    & $NshExe build crates\dangofbt-overlay\ui --out $overlayOut
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $bundle = Get-Item -LiteralPath (Join-Path $overlayOut "bundle.js")
    if (-not $bundle.Length) { throw "Empty SteamVR overlay bundle: $bundle" }
    Copy-Item -LiteralPath $bundle.FullName -Destination (Join-Path $appDir "overlay.js") -Force
} finally {
    if (Test-Path -LiteralPath $overlayOut) { Remove-Item -LiteralPath $overlayOut -Recurse -Force }
}

Write-Host "`n== stage SteamVR resources, tools, and $bundledDriverId OpenVR driver into $appDir" -ForegroundColor Cyan
Copy-Item -LiteralPath "crates\dangofbt-overlay\resources\dashboard.vrmanifest" -Destination $appDir -Force
Copy-Item -LiteralPath $manifest.icon.windows -Destination (Join-Path $appDir "dango-dashboard.png") -Force
$inputDir = Join-Path $appDir "input"
New-Item -ItemType Directory -Path $inputDir -Force | Out-Null
Copy-Item -Path "crates\dangofbt-overlay\resources\input\*.json" -Destination $inputDir -Force
Copy-Item -LiteralPath "scripts\steamvr-driver.ps1" -Destination (Join-Path $appDir "steamvr-driver.ps1") -Force
Copy-Item -LiteralPath "scripts\DangoFBT-Tools.cmd" -Destination (Join-Path $appDir "$appName-Tools.cmd") -Force

$toolsStage = Join-Path $appDir "tools"
New-Item -ItemType Directory -Path $toolsStage -Force | Out-Null
foreach ($toolScript in @("windows-tools-menu.ps1", "windows-firewall.ps1", "esp-drivers.ps1", "windows-elevated-setup.ps1")) {
    Copy-Item -LiteralPath (Join-Path "scripts" $toolScript) -Destination (Join-Path $toolsStage $toolScript) -Force
}

$espSrc = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_ESP_DRIVERS_DIR)) { $env:DANGOFBT_ESP_DRIVERS_DIR } else { $env:SLIMEVR_ESP_DRIVERS_DIR }
if ([string]::IsNullOrWhiteSpace($espSrc) -and (Test-Path -LiteralPath "third_party\esp-drivers" -PathType Container)) {
    $espSrc = "third_party\esp-drivers"
}
if (-not [string]::IsNullOrWhiteSpace($espSrc) -and (Test-Path -LiteralPath $espSrc -PathType Container)) {
    $espStage = Join-Path $appDir "drivers\esp"
    if (Test-Path -LiteralPath $espStage) { Remove-Item -LiteralPath $espStage -Recurse -Force }
    Copy-Item -LiteralPath $espSrc -Destination $espStage -Recurse -Force
    Write-Host "staged offline ESP drivers: $espStage"
}

$driverStage = Join-Path $appDir "drivers\$bundledDriverId"
if (Test-Path -LiteralPath $driverStage) {
    Remove-Item -LiteralPath $driverStage -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $driverStage "bin\win64") -Force | Out-Null
Copy-Item -LiteralPath "crates\dangofbt-openvr-driver\resources\driver.vrdrivermanifest" -Destination (Join-Path $driverStage "driver.vrdrivermanifest") -Force
Copy-Item -LiteralPath "crates\dangofbt-openvr-driver\resources\resources" -Destination (Join-Path $driverStage "resources") -Recurse -Force
foreach ($model in "virtual_tracker", "wifi_tracker", "hid_tracker") {
    foreach ($ext in "obj", "mtl", "png") {
        $resource = Join-Path $driverStage "resources\rendermodels\$model\$model.$ext"
        if (!(Test-Path -LiteralPath $resource -PathType Leaf) -or !(Get-Item -LiteralPath $resource).Length) {
            throw "Missing OpenVR render model resource: $resource"
        }
    }
}
$stagedDriverDll = Join-Path $driverStage "bin\win64\driver_$bundledDriverId.dll"
Copy-Item -LiteralPath $driverDll -Destination $stagedDriverDll -Force

if (Test-Path -LiteralPath "third_party\openvr\LICENSE" -PathType Leaf) {
    Copy-Item -LiteralPath "third_party\openvr\LICENSE" -Destination (Join-Path $appDir "LICENSE-OPENVR.txt") -Force
}

$openvrSrc = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_OPENVR_LIB)) { $env:DANGOFBT_OPENVR_LIB } else { $env:SLIMEVR_OPENVR_LIB }
if ([string]::IsNullOrWhiteSpace($openvrSrc) -and (Test-Path -LiteralPath "third_party\openvr\win64\openvr_api.dll" -PathType Leaf)) {
    $openvrSrc = "third_party\openvr\win64\openvr_api.dll"
}
if (-not [string]::IsNullOrWhiteSpace($openvrSrc)) {
    if (-not (Test-Path -LiteralPath $openvrSrc -PathType Leaf)) {
        throw "OpenVR runtime not found: $openvrSrc"
    }
    Copy-Item -LiteralPath $openvrSrc -Destination (Join-Path $appDir "openvr_api.dll") -Force
    Write-Host "staged OpenVR runtime: $(Join-Path $appDir 'openvr_api.dll')"
} else {
    Write-Host "note: openvr_api.dll not staged (set DANGOFBT_OPENVR_LIB to bundle it alongside $appName.exe)"
}

if ($signingEnabled) {
    Write-Host "`n== sign owned Windows binaries (preserving third-party openvr_api.dll)" -ForegroundColor Cyan
    $reusedSignedDriver = $false
    if (-not [string]::IsNullOrWhiteSpace($PreviousSignedDriverDir) -and (Test-Path -LiteralPath $PreviousSignedDriverDir -PathType Container)) {
        $prevCandidates = @(
            (Join-Path $PreviousSignedDriverDir "bin\win64\driver_$bundledDriverId.dll"),
            (Join-Path $PreviousSignedDriverDir "driver_$bundledDriverId.dll")
        )
        $prevSignedDll = $prevCandidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
        if ($prevSignedDll) {
            $newUnsignedHash = Get-PeAuthenticodePayloadHash -FilePath $stagedDriverDll
            $prevUnsignedHash = Get-PeAuthenticodePayloadHash -FilePath $prevSignedDll
            if ($newUnsignedHash -eq $prevUnsignedHash) {
                Assert-AuthenticodeSignature -SignToolExe $signToolVerifyExe -FilePath $prevSignedDll -ExpectedPublisher $VerifyPublisher
                Copy-Item -LiteralPath $prevSignedDll -Destination $stagedDriverDll -Force
                $reusedSignedDriver = $true
                Write-Host "reused previously signed driver_dangofbt.dll (PE payload hash $newUnsignedHash unchanged)"
            }
        }
    }

    $peTargets = [System.Collections.Generic.List[string]]::new()
    $peTargets.Add((Join-Path $appDir "$appName.exe"))
    $peTargets.Add((Join-Path $appDir "dangofbt_native.dll"))
    if (-not $reusedSignedDriver) {
        $peTargets.Add($stagedDriverDll)
    }
    if ($updaterHelperStaged) {
        $peTargets.Add($updaterHelperStaged)
    }

    foreach ($peFile in $peTargets) {
        Invoke-SignPeFile -SignSpec $signSpec -FilePath $peFile
    }

    $verifyTargets = [System.Collections.Generic.List[string]]::new()
    $verifyTargets.Add((Join-Path $appDir "$appName.exe"))
    $verifyTargets.Add((Join-Path $appDir "dangofbt_native.dll"))
    $verifyTargets.Add($stagedDriverDll)
    if ($updaterHelperStaged) {
        $verifyTargets.Add($updaterHelperStaged)
    }
    foreach ($peFile in $verifyTargets) {
        Assert-AuthenticodeSignature -SignToolExe $signToolVerifyExe -FilePath $peFile -ExpectedPublisher $VerifyPublisher
    }
}

# Compute driver build hash after signing/reusing driver_dangofbt.dll so unchanged signed drivers reuse their directory.
$driverBuild = & "$PSScriptRoot\windows-driver-build.ps1" -DriverDir $driverStage
Write-Host "SteamVR driver: $driverBuild"

# Stage optional signed official extension packages before generating standalone-inventory.json.
Stage-BundledExtensions -AssetsDir $assets -SourceDir $BundledExtensionsDir

# Write standalone-inventory.json right before creating the portable ZIP (excluded from Inno Setup).
$inventoryRelPath = "nsh/assets/standalone-inventory.json"
$inventoryPath = Join-Path $assets "standalone-inventory.json"
if (Test-Path -LiteralPath $inventoryPath) {
    Remove-Item -LiteralPath $inventoryPath -Force
}
$fileList = [System.Collections.Generic.List[string]]::new()
$resolvedAppDir = (Resolve-Path -LiteralPath $appDir).ProviderPath
$appDirPrefix = $resolvedAppDir.TrimEnd('\', '/') + [IO.Path]::DirectorySeparatorChar
foreach ($item in (Get-ChildItem -LiteralPath $resolvedAppDir -Recurse -Force)) {
    if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        $relBad = $item.FullName.Substring($appDirPrefix.Length).Replace('\', '/')
        throw "Standalone archive must not contain symlink or reparse point: $relBad"
    }
    if (-not $item.PSIsContainer) {
        $rel = $item.FullName.Substring($appDirPrefix.Length).Replace('\', '/')
        $fileList.Add($rel)
    }
}
if (-not $fileList.Contains($inventoryRelPath)) {
    $fileList.Add($inventoryRelPath)
}
$sortedFiles = [string[]]$fileList.ToArray()
[Array]::Sort($sortedFiles, [StringComparer]::Ordinal)
$inventoryObj = [ordered]@{
    schemaVersion = 1
    distribution  = "standalone"
    platform      = "windows-x86_64"
    appId         = [string]$manifest.id
    version       = [string]$manifest.version
    build         = $buildNumber
    files         = $sortedFiles
}
[IO.File]::WriteAllText($inventoryPath, ($inventoryObj | ConvertTo-Json -Compress -Depth 5), $utf8NoBom)

$zipPath = Join-Path $resolvedOut "$appName.zip"
Write-Host "`n== rebuild $zipPath with SteamVR overlay and driver" -ForegroundColor Cyan
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $resolvedAppDir,
    $zipPath,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $true
)

# Verify single top-level root and expected standalone contents in the ZIP.
$zipArchive = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
try {
    $expectedPrefix = "$appName/"
    $hasInventory = $false
    $hasUpdaterConfig = $false
    foreach ($entry in $zipArchive.Entries) {
        $norm = $entry.FullName.Replace('\', '/')
        if (-not $norm.StartsWith($expectedPrefix, [StringComparison]::Ordinal)) {
            throw "ZIP entry '$norm' is outside single top-level root '$expectedPrefix'"
        }
        if ($norm -eq "${expectedPrefix}nsh/assets/standalone-inventory.json") {
            $hasInventory = $true
        }
        if ($norm -eq "${expectedPrefix}nsh/assets/nsh-updater.json") {
            $hasUpdaterConfig = $true
        }
        if ($norm -eq "${expectedPrefix}dangofbt-updater-helper.exe") {
            throw "Portable ZIP must not contain Inno Setup updater helper: $norm"
        }
    }
    if (-not $hasInventory) {
        throw "Portable ZIP is missing ${expectedPrefix}nsh/assets/standalone-inventory.json"
    }
    if ($null -ne $updaterConfigJson -and -not $hasUpdaterConfig) {
        throw "Portable ZIP is missing ${expectedPrefix}nsh/assets/nsh-updater.json"
    }
} finally {
    $zipArchive.Dispose()
}

function Read-InstallerFtlMessages {
    param(
        [Parameter(Mandatory = $true)][string]$Locale,
        [Parameter(Mandatory = $true)][string]$RepoRoot,
        [Parameter(Mandatory = $true)][string]$AppName,
        [Parameter(Mandatory = $true)][string]$BundledDriverId
    )
    $ftlPath = Join-Path $RepoRoot "assets\i18n\$Locale\translation.ftl"
    $values = @{}
    if (-not (Test-Path -LiteralPath $ftlPath -PathType Leaf)) {
        return $values
    }
    $currentKey = $null
    $currentParts = [System.Collections.Generic.List[string]]::new()
    foreach ($rawLine in [System.IO.File]::ReadAllLines($ftlPath, [System.Text.UTF8Encoding]::new($false))) {
        $line = $rawLine.TrimStart([char]0xFEFF)
        $trimmed = $line.Trim()
        if ([string]::IsNullOrEmpty($trimmed)) { continue }
        $indented = $line.StartsWith(" ") -or $line.StartsWith("`t")
        if ($trimmed.StartsWith("#")) {
            if ($currentKey -and $currentParts.Count -gt 0) {
                $values[$currentKey] = ($currentParts -join " ").Trim()
            }
            $currentKey = $null
            $currentParts.Clear()
        } elseif ($indented -and $currentKey) {
            $currentParts.Add($trimmed)
        } else {
            if ($currentKey -and $currentParts.Count -gt 0) {
                $values[$currentKey] = ($currentParts -join " ").Trim()
            }
            $currentKey = $null
            $currentParts.Clear()
            if ($line -match '^([A-Za-z][A-Za-z0-9_-]*)\s*=\s*(.*)$') {
                $k = $Matches[1]
                if ($k.StartsWith("installer-")) {
                    $currentKey = $k
                    $v = $Matches[2].Trim()
                    if ($v) { $currentParts.Add($v) }
                }
            }
        }
    }
    if ($currentKey -and $currentParts.Count -gt 0) {
        $values[$currentKey] = ($currentParts -join " ").Trim()
    }
    $resolved = @{}
    foreach ($entry in $values.GetEnumerator()) {
        $text = $entry.Value
        $text = $text.Replace("{ -app-name }", $AppName)
        $text = $text.Replace("{ -bundled-driver-name }", $BundledDriverId)
        $text = $text.Replace("%", "%%")
        $resolved[$entry.Key] = $text
    }
    return $resolved
}

$installerLanguages = @(
    @{ Inno = "en";    Ftl = "en";      CompilerIsl = "Default.isl";                 RepoIsl = $null },
    @{ Inno = "zh_CN"; Ftl = "zh-Hans"; CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\ChineseSimplified.isl" },
    @{ Inno = "zh_TW"; Ftl = "zh-Hant"; CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\ChineseTraditional.isl" },
    @{ Inno = "ja";    Ftl = "ja";      CompilerIsl = "Languages\Japanese.isl";      RepoIsl = $null },
    @{ Inno = "ko";    Ftl = "ko";      CompilerIsl = "Languages\Korean.isl";        RepoIsl = $null },
    @{ Inno = "de";    Ftl = "de";      CompilerIsl = "Languages\German.isl";        RepoIsl = $null },
    @{ Inno = "fr";    Ftl = "fr";      CompilerIsl = "Languages\French.isl";        RepoIsl = $null },
    @{ Inno = "es";    Ftl = "es-ES";   CompilerIsl = "Languages\Spanish.isl";       RepoIsl = $null },
    @{ Inno = "pt_BR"; Ftl = "pt-BR";   CompilerIsl = "Languages\BrazilianPortuguese.isl"; RepoIsl = $null },
    @{ Inno = "ru";    Ftl = "ru";      CompilerIsl = "Languages\Russian.isl";       RepoIsl = $null },
    @{ Inno = "it";    Ftl = "it";      CompilerIsl = "Languages\Italian.isl";       RepoIsl = $null },
    @{ Inno = "nl";    Ftl = "nl";      CompilerIsl = "Languages\Dutch.isl";         RepoIsl = $null },
    @{ Inno = "pl";    Ftl = "pl";      CompilerIsl = "Languages\Polish.isl";        RepoIsl = $null },
    @{ Inno = "cs";    Ftl = "cs";      CompilerIsl = "Languages\Czech.isl";         RepoIsl = $null },
    @{ Inno = "uk";    Ftl = "uk";      CompilerIsl = "Languages\Ukrainian.isl";     RepoIsl = $null },
    @{ Inno = "tr";    Ftl = "tr";      CompilerIsl = "Languages\Turkish.isl";       RepoIsl = $null },
    @{ Inno = "vi";    Ftl = "vi";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Vietnamese.isl" },
    @{ Inno = "th";    Ftl = "th";      CompilerIsl = "Languages\Thai.isl";          RepoIsl = $null },
    @{ Inno = "ar";    Ftl = "ar";      CompilerIsl = "Languages\Arabic.isl";        RepoIsl = $null },
    @{ Inno = "he";    Ftl = "he";      CompilerIsl = "Languages\Hebrew.isl";        RepoIsl = $null },
    @{ Inno = "sv";    Ftl = "sv-SE";   CompilerIsl = "Languages\Swedish.isl";       RepoIsl = $null },
    @{ Inno = "nb";    Ftl = "nb-NO";   CompilerIsl = "Languages\Norwegian.isl";     RepoIsl = $null },
    @{ Inno = "da";    Ftl = "da";      CompilerIsl = "Languages\Danish.isl";        RepoIsl = $null },
    @{ Inno = "fi";    Ftl = "fi";      CompilerIsl = "Languages\Finnish.isl";       RepoIsl = $null },
    @{ Inno = "et";    Ftl = "et";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Estonian.isl" },
    @{ Inno = "lt";    Ftl = "lt";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Lithuanian.isl" },
    @{ Inno = "el";    Ftl = "el";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Greek.isl" },
    @{ Inno = "hr";    Ftl = "hr-HR";   CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Croatian.isl" }
)
$taskMessageMap = @(
    @{ Cm = "TaskGroupSteamVr";             Ftl = "installer-group-steamvr" },
    @{ Cm = "TaskGroupSystem";              Ftl = "installer-group-system" },
    @{ Cm = "TaskSteamVrKeep";              Ftl = "installer-task-steamvr_keep" },
    @{ Cm = "TaskSteamVrInstall";           Ftl = "installer-task-steamvr_install" },
    @{ Cm = "TaskFirewall";                 Ftl = "installer-task-firewall" },
    @{ Cm = "TaskEsp";                      Ftl = "installer-task-esp" },
    @{ Cm = "UninstallOptionsTitle";        Ftl = "installer-uninstall-title" },
    @{ Cm = "UninstallOptionsDesc";         Ftl = "installer-uninstall-desc" },
    @{ Cm = "UninstallPurgeDataLabel";      Ftl = "installer-uninstall-purge-label" },
    @{ Cm = "UninstallPurgeDataHint";       Ftl = "installer-uninstall-purge-hint" },
    @{ Cm = "UninstallRemoveFirewallLabel"; Ftl = "installer-uninstall-firewall-label" },
    @{ Cm = "UninstallRemoveFirewallHint";  Ftl = "installer-uninstall-firewall-hint" },
    @{ Cm = "UninstallContinueButton";      Ftl = "installer-uninstall-continue" },
    @{ Cm = "UninstallPurgeConfirm";        Ftl = "installer-uninstall-purge-confirm" }
)

$enMessages = Read-InstallerFtlMessages -Locale "en" -RepoRoot $repoRoot -AppName $appName -BundledDriverId $bundledDriverId
$langLines = [System.Collections.Generic.List[string]]::new()
$cmLines = [System.Collections.Generic.List[string]]::new()

foreach ($entry in $installerLanguages) {
    $msgFile = $null
    if ($entry.RepoIsl) {
        $fullRepoIsl = Join-Path $repoRoot $entry.RepoIsl
        if (-not (Test-Path -LiteralPath $fullRepoIsl -PathType Leaf)) {
            throw "Missing bundled Inno Setup language file: $fullRepoIsl"
        }
        $msgFile = (Resolve-Path -LiteralPath $fullRepoIsl).ProviderPath
    } elseif ($entry.CompilerIsl) {
        if ($innoRoot -and -not (Test-Path -LiteralPath (Join-Path $innoRoot $entry.CompilerIsl) -PathType Leaf)) {
            if ($entry.Inno -eq "en") {
                throw "Missing Inno Setup Default.isl under $innoRoot"
            }
            Write-Warning "Skipping optional Inno Setup language $($entry.Inno): missing $($entry.CompilerIsl)"
            continue
        }
        $msgFile = "compiler:$($entry.CompilerIsl)"
    }

    $langLines.Add("Name: `"$($entry.Inno)`"; MessagesFile: `"$msgFile`"")
    $locMessages = if ($entry.Ftl -eq "en") {
        $enMessages
    } else {
        Read-InstallerFtlMessages -Locale $entry.Ftl -RepoRoot $repoRoot -AppName $appName -BundledDriverId $bundledDriverId
    }
    foreach ($mapEntry in $taskMessageMap) {
        $text = if ($locMessages.ContainsKey($mapEntry.Ftl)) { $locMessages[$mapEntry.Ftl] } else { $enMessages[$mapEntry.Ftl] }
        if ([string]::IsNullOrWhiteSpace($text)) {
            throw "Missing installer translation key '$($mapEntry.Ftl)' for locale '$($entry.Ftl)'"
        }
        $cmLines.Add("$($entry.Inno).$($mapEntry.Cm)=$text")
    }
}

[IO.File]::WriteAllText((Join-Path $resolvedOut 'current.txt'), $driverBuild, [Text.Encoding]::ASCII)

$signDirectives = if ($signingEnabled) {
    "SignTool=dangofbt`r`nSignedUninstaller=yes"
} else {
    ""
}
$updaterHelperLine = if ($updaterHelperStaged) {
    'Source: "dangofbt-updater-helper.exe"; DestDir: "{app}"; Flags: ignoreversion'
} else {
    ""
}

$issPath = Join-Path $resolvedOut "$appName.iss"
$issContent = [IO.File]::ReadAllText((Join-Path $repoRoot 'packaging\windows\installer.iss'))
$issContent = $issContent.Replace('@AppId@', $manifest.id)
$issContent = $issContent.Replace('@AppName@', $appName)
$issContent = $issContent.Replace('@Version@', $manifest.version)
$issContent = $issContent.Replace('@FileVersion@', $fileVersion)
$issContent = $issContent.Replace('@Publisher@', $appPublisher)
$issContent = $issContent.Replace('@DriverBuild@', $driverBuild)
$issContent = $issContent.Replace('@DriverId@', $bundledDriverId)
$issContent = $issContent.Replace('@ConfigDirName@', 'dangofbt')
$issContent = $issContent.Replace('@Languages@', ($langLines -join "`r`n"))
$issContent = $issContent.Replace('@CustomMessages@', ($cmLines -join "`r`n"))
$issContent = $issContent.Replace("@SignDirectives@`r`n", $(if ($signDirectives) { "$signDirectives`r`n" } else { "" }))
$issContent = $issContent.Replace("@SignDirectives@`n", $(if ($signDirectives) { "$signDirectives`n" } else { "" }))
$issContent = $issContent.Replace('@SignDirectives@', $signDirectives)
$issContent = $issContent.Replace("@UpdaterHelperFile@`r`n", $(if ($updaterHelperLine) { "$updaterHelperLine`r`n" } else { "" }))
$issContent = $issContent.Replace("@UpdaterHelperFile@`n", $(if ($updaterHelperLine) { "$updaterHelperLine`n" } else { "" }))
$issContent = $issContent.Replace('@UpdaterHelperFile@', $updaterHelperLine)
[IO.File]::WriteAllText($issPath, $issContent, [Text.UTF8Encoding]::new($true))

if ($isccExe) {
    Write-Host "`n== compile $issPath -> $resolvedOut" -ForegroundColor Cyan
    $isccArgs = [System.Collections.Generic.List[string]]::new()
    if ($signingEnabled) {
        $isccArgs.Add("/Sdangofbt=$($signSpec.InnoTemplate)")
    }
    $isccArgs.Add("/O$resolvedOut")
    $isccArgs.Add($issPath)
    & $isccExe @isccArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    if ($signingEnabled) {
        $setupExe = Join-Path $resolvedOut "$appName-setup.exe"
        if (-not (Test-Path -LiteralPath $setupExe -PathType Leaf)) {
            throw "Expected compiled installer not found: $setupExe"
        }
        Assert-AuthenticodeSignature -SignToolExe $signToolVerifyExe -FilePath $setupExe -ExpectedPublisher $VerifyPublisher
    }
} else {
    Write-Warning "ISCC.exe not found; $OutDir\$appName-setup.exe was NOT rebuilt with the SteamVR overlay and driver."
}

Write-Host "`npackaged: $appDir and $zipPath" -ForegroundColor Green
