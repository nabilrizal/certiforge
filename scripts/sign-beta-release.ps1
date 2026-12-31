param(
    [Parameter(Mandatory)] [string] $Assets,
    [Parameter(Mandatory)] [string] $Tag,
    [Parameter(Mandatory)] [string] $Repository
)

$ErrorActionPreference = 'Stop'
if ($Tag -cnotmatch '^v\d+\.\d+\.\d+-beta\.\d+$') { throw 'Expected a versioned beta tag.' }
if ($Repository -cnotmatch '^[a-zA-Z0-9-]+/[a-zA-Z0-9_.-]+$') { throw 'Invalid GitHub repository.' }
if (!$env:TAURI_SIGNING_PRIVATE_KEY -or !$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
    throw 'Expected the updater key and password from the release environment.'
}

$version = $Tag.Substring(1)
$installer = Get-Item -LiteralPath (Join-Path $Assets "CertiForge_${version}_x64-setup.exe")
$tauri = Join-Path $PSScriptRoot '../node_modules/.bin/tauri.cmd'
& $tauri signer sign --app-version $version $installer.FullName
if ($LASTEXITCODE -ne 0) { throw 'Tauri updater signing failed.' }
$signature = (Get-Content -LiteralPath "$($installer.FullName).sig" -Raw).Trim()
if (!( [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($signature)).StartsWith('untrusted comment:') )) {
    throw 'Unexpected updater signature format.'
}
$url = "https://github.com/$Repository/releases/download/$Tag/$($installer.Name)"
[ordered]@{
    version = $version
    notes = 'See the versioned GitHub release for full release notes.'
    pub_date = [DateTimeOffset]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    platforms = @{
        'windows-x86_64' = @{
            signature = $signature
            url = $url
        }
    }
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $Assets 'latest-beta.json') -Encoding utf8NoBOM

$files = Get-ChildItem -LiteralPath $Assets -File | Where-Object Name -ne 'SHA256SUMS.txt' | Sort-Object Name
$files | ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $($_.Name)" } |
    Set-Content -LiteralPath (Join-Path $Assets 'SHA256SUMS.txt') -Encoding ascii
