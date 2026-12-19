# Run after package-windows.ps1. Only the temporary OpenVR registry is writable here.
param([string]$AppDir = "$PSScriptRoot\..\.nsh\out\DangoFBT")

$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ('dangofbt-driver-' + [guid]::NewGuid())
$drivers = Join-Path $root 'drivers'
$source = Join-Path $AppDir 'drivers\dangofbt'
$build = Join-Path $PSScriptRoot 'windows-driver-build.ps1'
try {
    $id = & $build $source
    $bundle = Join-Path $drivers "$id\dangofbt"
    New-Item -ItemType Directory -Path (Split-Path $bundle) -Force | Out-Null
    Copy-Item -LiteralPath $source -Destination $bundle -Recurse
    $dll = Join-Path $bundle 'bin\win64\driver_dangofbt.dll'
    [IO.File]::SetLastWriteTimeUtc($dll, [datetime]'2001-01-01')
    if ((& $build $bundle) -ne $id) { throw 'Driver build depends on its location or timestamp' }

    $paths = Join-Path $root 'openvrpaths.vrpath'
    $settings = Join-Path $root 'steamvr.vrsettings'
    $registry = @{ runtime = @($root); config = @($root); external_drivers = @($bundle) }
    $registry | ConvertTo-Json | Set-Content -LiteralPath $paths -Encoding UTF8
    '{"driver_dangofbt":{"enable":true},"driver_slimevr":{"enable":false}}' | Set-Content -LiteralPath $settings -Encoding UTF8
    $pending = Join-Path $drivers 'install.pending'
    Set-Content -LiteralPath $pending -Value $id -Encoding ASCII
    Copy-Item -LiteralPath "$PSScriptRoot\steamvr-driver.ps1" -Destination $root
    $pathsLock = [IO.File]::OpenRead($paths)
    $settingsLock = [IO.File]::OpenRead($settings)
    try {
        & "$root\steamvr-driver.ps1" -Action register -DriverDir $bundle -OpenVrPathsFile $paths -NoHttpApi
        if ($LASTEXITCODE -ne 0 -or (Test-Path $pending)) { throw 'Current registration was not acknowledged' }
    } finally {
        $settingsLock.Dispose()
        $pathsLock.Dispose()
    }

    foreach ($file in 'driver.vrdrivermanifest', 'resources\driver.vrresources', 'bin\win64\driver_dangofbt.dll') {
        $target = Join-Path $bundle $file
        [IO.File]::AppendAllText($target, ' ')
        if ((& $build $bundle) -eq $id) { throw "Change to $file did not produce a new driver directory" }
        Copy-Item -LiteralPath (Join-Path $source $file) -Destination $target -Force
    }
    Rename-Item -LiteralPath (Join-Path $bundle 'resources\driver.vrresources') -NewName 'renamed.vrresources'
    if ((& $build $bundle) -eq $id) { throw 'Renaming a driver resource did not change the driver directory' }
    Write-Host 'Driver reuse, registration and changed files passed.'
} finally {
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Force -Recurse }
}
