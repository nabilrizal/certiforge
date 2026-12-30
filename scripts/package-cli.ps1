$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$metadata = cargo metadata --locked --filter-platform x86_64-pc-windows-msvc --format-version 1 --manifest-path (Join-Path $root 'Cargo.toml') | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Could not read Cargo workspace metadata.' }
$package = $metadata.packages | Where-Object { $_.name -eq 'certiforge-cli' }
$binary = Join-Path $metadata.target_directory 'release/certiforge.exe'
$pdfium = Join-Path $root 'resources/pdfium'
$dist = Join-Path $root 'dist'
$stage = Join-Path $dist ("certiforge-cli-" + $package.version + "-x64")
$archive = "$stage.zip"
if (Test-Path -LiteralPath $stage) { throw "Package directory already exists: $stage" }
New-Item -ItemType Directory -Force -Path $stage,(Join-Path $stage 'fonts'),(Join-Path $stage 'examples') | Out-Null
Copy-Item -LiteralPath $binary,(Join-Path $pdfium 'pdfium.dll') -Destination $stage
Copy-Item -LiteralPath (Join-Path $pdfium 'LICENSE') -Destination (Join-Path $stage 'LICENSE-PDFium')
Copy-Item -LiteralPath (Join-Path $pdfium 'licenses') -Destination (Join-Path $stage 'licenses-pdfium') -Recurse
Copy-Item -LiteralPath (Join-Path $root 'README.md') -Destination (Join-Path $stage 'README-CLI.txt')
Copy-Item -LiteralPath (Join-Path $root 'LICENSE-MIT'),(Join-Path $root 'LICENSE-APACHE'),(Join-Path $root 'THIRD_PARTY_LICENSES.md') -Destination $stage
Copy-Item -Path (Join-Path $root 'resources/fonts/*') -Destination (Join-Path $stage 'fonts')
Copy-Item -LiteralPath (Join-Path $root 'examples/peserta.csv') -Destination (Join-Path $stage 'examples')
foreach ($dependency in ($metadata.packages | Where-Object { $_.source })) {
    $source = Split-Path -Parent $dependency.manifest_path
    $notices = @(Get-ChildItem -LiteralPath $source -File | Where-Object { $_.Name -match '^(LICENSE|COPYING|NOTICE|COPYRIGHT)([-_.]|$)' })
    if ($dependency.license_file) {
        $notices += Get-Item -LiteralPath (Join-Path $source $dependency.license_file)
    }
    if ($notices.Count -eq 0) { continue }
    $folder = Join-Path (Join-Path $stage 'licenses-rust') ($dependency.name + '-' + $dependency.version)
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    $notices | Sort-Object FullName -Unique | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination $folder
    }
}
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $archive
$hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $(Split-Path -Leaf $archive)" | Set-Content -Encoding ascii -LiteralPath (Join-Path $dist 'SHA256SUMS.txt')
