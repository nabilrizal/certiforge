$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$destination = Join-Path $root 'resources/pdfium'
$version = '8244'
$sha = '10b05c6add7e0cdc5d675321b794215356c3ec48bff410c673d62a83538b798b'
$archive = Join-Path ([IO.Path]::GetTempPath()) ("certiforge-pdfium-" + [guid]::NewGuid() + '.tgz')
try {
    $uri = "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/$version/pdfium-win-x64.tgz"
    Invoke-WebRequest -Uri $uri -OutFile $archive
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash -ne $sha) {
        throw 'PDFium archive checksum does not match the pinned release.'
    }
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    tar -xzf $archive -C $destination bin/pdfium.dll LICENSE licenses
    if ($LASTEXITCODE -ne 0) { throw 'Could not extract the pinned PDFium archive.' }
    Copy-Item -LiteralPath (Join-Path $destination 'bin/pdfium.dll') -Destination (Join-Path $destination 'pdfium.dll') -Force
} finally {
    if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive }
}
