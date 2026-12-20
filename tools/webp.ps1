# Converts PNG images to WebP for the site.
#
#   .\tools\webp.ps1 <png> [<output folder>] [-Width <px>]
#
# <png> can be a wildcard, like Z:\Art\*.png.
#
# Output folder defaults to input folder
# Width defaults to input images width

param(
    [Parameter(Mandatory)] [string] $Path,
    [string] $OutDir,
    [int] $Width
)

foreach ($image in Get-Item $Path) {
    $dir = if ($OutDir) { $OutDir } else { $image.DirectoryName } # defaults to exporting to same directory as input
    $webp = Join-Path $dir "$($image.BaseName).webp" # defaults to same name as input

    $resize = if ($Width) { "-vf", "scale=${Width}:-1" } else { @() }
    ffmpeg -hide_banner -loglevel error -y -i $image.FullName @resize -c:v libwebp -quality 80 $webp

    if ($LASTEXITCODE -ne 0) {
        Write-Error "ffmpeg could not convert $($image.Name)"
        continue
    }

    "{0} -> {1} ({2:N0} KB)" -f $image.Name, $webp, ((Get-Item $webp).Length / 1KB)
}
