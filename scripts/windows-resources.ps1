[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Icon,
    [Parameter(Mandatory)][string]$AppDir,
    [Parameter(Mandatory)][string]$ResourceFile,
    [string]$CompanyName = 'DangoVR'
)

$ErrorActionPreference = 'Stop'
$rc = (Get-Command rc.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1).Source
if (-not $rc) {
    foreach ($key in 'HKLM:\SOFTWARE\Microsoft\Windows Kits\Installed Roots',
                     'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots') {
        $kits = (Get-ItemProperty -LiteralPath $key -Name KitsRoot10 -ErrorAction SilentlyContinue).KitsRoot10
        if (-not $kits) { continue }
        $rc = Get-ChildItem -LiteralPath (Join-Path $kits 'bin') -Directory -Filter '10.*' |
            Sort-Object { [version]$_.Name } -Descending |
            ForEach-Object { Join-Path $_.FullName 'x64\rc.exe' } |
            Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } |
            Select-Object -First 1
        if ($rc) { break }
    }
}
if (-not $rc) { throw 'Windows SDK resource compiler not found. Add rc.exe to PATH.' }

Add-Type -AssemblyName System.Drawing
$nshDir = (Resolve-Path -LiteralPath (Join-Path $AppDir 'nsh')).ProviderPath
$sizes = 16, 20, 24, 32, 40, 48, 64, 256
$source = [Drawing.Image]::FromFile((Resolve-Path -LiteralPath $Icon).ProviderPath)
try {
    $writer = [IO.BinaryWriter]::new([IO.File]::Create((Join-Path $nshDir 'icon.ico')))
    $png = [IO.MemoryStream]::new()
    try {
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]$sizes.Count)
        $offset = 6 + 16 * $sizes.Count
        foreach ($size in $sizes) {
            $bitmap = [Drawing.Bitmap]::new($size, $size)
            try {
                $graphics = [Drawing.Graphics]::FromImage($bitmap)
                try {
                    $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                    $graphics.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::Half
                    $graphics.DrawImage($source, 0, 0, $size, $size)
                } finally { $graphics.Dispose() }
                $png.SetLength(0)
                $bitmap.Save($png, [Drawing.Imaging.ImageFormat]::Png)
            } finally { $bitmap.Dispose() }

            $dimension = [byte]($size % 256)
            $writer.Write($dimension)
            $writer.Write($dimension)
            $writer.Write([uint16]0)
            $writer.Write([uint16]1)
            $writer.Write([uint16]32)
            $writer.Write([uint32]$png.Length)
            $writer.Write([uint32]$offset)
            $nextEntry = $writer.BaseStream.Position
            $writer.BaseStream.Position = $offset
            $png.WriteTo($writer.BaseStream)
            $offset += $png.Length
            $writer.BaseStream.Position = $nextEntry
        }
    } finally {
        $png.Dispose()
        $writer.Dispose()
    }
} finally { $source.Dispose() }

$app = Get-Content -LiteralPath 'nsh.json' -Raw | ConvertFrom-Json
if ($app.version -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$') {
    throw "Invalid semver version in nsh.json: '$($app.version)'"
}
$numericVersion = "$($Matches[1]),$($Matches[2]),$($Matches[3])"
$coreVersion = "$($Matches[1]).$($Matches[2]).$($Matches[3])"
$buildNumber = if ($null -ne $app.build) { [int]$app.build } else { 0 }
$script = @"
LANGUAGE 0, 0
1 ICON "icon.ico"
1 24 "DangoFBT.manifest"
1 VERSIONINFO
 FILEVERSION $numericVersion,$buildNumber
 PRODUCTVERSION $numericVersion,0
 FILEFLAGSMASK 0x3f
 FILEOS 0x40004
 FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "$CompanyName"
            VALUE "FileDescription", "$($app.name)"
            VALUE "FileVersion", "$coreVersion.$buildNumber"
            VALUE "InternalName", "$($app.name)"
            VALUE "OriginalFilename", "$($app.name).exe"
            VALUE "ProductName", "$($app.name)"
            VALUE "ProductVersion", "$($app.version)"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END

"@
$rcFile = [IO.Path]::ChangeExtension($ResourceFile, '.rc')
[void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($ResourceFile))
[IO.File]::WriteAllText($rcFile, $script, [Text.Encoding]::Unicode)
& $rc /nologo /i $nshDir /i "$PSScriptRoot\..\packaging\windows" /fo $ResourceFile $rcFile
if ($LASTEXITCODE -ne 0) { throw "rc.exe failed with exit code $LASTEXITCODE" }
