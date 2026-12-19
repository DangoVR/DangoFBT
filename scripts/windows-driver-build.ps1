param([Parameter(Mandatory)][string]$DriverDir)

$ErrorActionPreference = 'Stop'
# SteamVR can keep the DLL mapped. Only a changed payload needs a new directory.
[string[]]$paths = Get-ChildItem -LiteralPath $DriverDir -Recurse -File -Force -Name
[Array]::Sort($paths, [StringComparer]::Ordinal)
$entries = foreach ($path in $paths) {
    $file = Get-FileHash -LiteralPath (Join-Path $DriverDir $path) -Algorithm SHA256
    "$($file.Hash) $path"
}
$sha = [Security.Cryptography.SHA256]::Create()
try {
    $digest = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($entries -join "`n"))
    'build-' + [BitConverter]::ToString($digest, 0, 16).Replace('-', '').ToLowerInvariant()
} finally {
    $sha.Dispose()
}
