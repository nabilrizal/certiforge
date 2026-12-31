param(
    [Parameter(Mandatory)] [string] $Artifacts,
    [Parameter(Mandatory)] [string] $Workspace
)

$ErrorActionPreference = 'Stop'
$folder = Get-ChildItem -LiteralPath $Artifacts -Filter '*_x64-setup.exe' -File
$cli = Get-ChildItem -LiteralPath $Artifacts -Filter 'certiforge-cli-*-x64.zip' -File
if (@($folder).Count -ne 1 -or @($cli).Count -ne 1) { throw 'Expected one desktop installer and one CLI archive.' }
if (Get-Process -Name certiforge-desktop -ErrorAction SilentlyContinue) { throw 'A CertiForge session already exists.' }
$installedApps = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue
if ($installedApps | Where-Object { $_.DisplayName -like 'CertiForge*' }) { throw 'Runner already has CertiForge installed.' }
if (Test-Path -LiteralPath (Join-Path $env:LOCALAPPDATA 'id.certiforge.app')) { throw 'Runner already has a CertiForge profile.' }

$destination = Join-Path $Workspace 'installed'
if (Test-Path -LiteralPath $destination) { throw 'Installer target must be new.' }
New-Item -ItemType Directory -Path $Workspace -Force | Out-Null
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version | Format-List

$expected = Get-Content -LiteralPath (Join-Path $Artifacts 'SHA256SUMS.txt')
foreach ($asset in @($folder, $cli)) {
    $sha = (Get-FileHash -LiteralPath $asset.FullName).Hash.ToLowerInvariant()
    if ($expected -notcontains "$sha  $($asset.Name)") { throw "Checksum mismatch for $($asset.Name)." }
}

$install = Start-Process -FilePath $folder.FullName -ArgumentList @('/S', "/D=$destination") -Wait -WindowStyle Hidden -PassThru
if ($install.ExitCode -ne 0) { throw "NSIS installation failed: $($install.ExitCode)" }
$app = Join-Path $destination 'certiforge-desktop.exe'
$remove = Join-Path $destination 'uninstall.exe'
foreach ($name in 'certiforge-desktop.exe','uninstall.exe','pdfium.dll','THIRD_PARTY_LICENSES.md','licenses-js/Svelte-MIT.md') {
    if (!(Test-Path -LiteralPath (Join-Path $destination $name))) { throw "Missing installed file: $name" }
}
Write-Output 'Fresh per-user NSIS installation and installed resources verified.'

try {
    $harness = Join-Path $Workspace 'harness'
    npm.cmd install --prefix $harness --ignore-scripts --no-fund --no-audit playwright-core@1.66.1
    if ($LASTEXITCODE -ne 0) { throw 'Could not install the Playwright smoke-test harness.' }
    $env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $Workspace 'webview'
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9294'
    $process = Start-Process -FilePath $app -WorkingDirectory $destination -WindowStyle Hidden -PassThru
    try {
        node (Join-Path $PSScriptRoot 'smoke-installed.mjs') (Join-Path $harness 'node_modules/playwright-core') 9294 $Workspace
        if ($LASTEXITCODE -ne 0) { throw 'Installed desktop smoke test failed.' }
    } finally {
        if (!$process.HasExited) { Stop-Process -Id $process.Id -ErrorAction SilentlyContinue }
    }

    $cliPath = Join-Path $Workspace 'cli'
    Expand-Archive -LiteralPath $cli.FullName -DestinationPath $cliPath
    $output = Join-Path $Workspace 'output'
    & (Join-Path $cliPath 'certiforge.exe') generate --project (Join-Path $Workspace 'installed-editor.ckproj') --data (Join-Path $Workspace 'participants.csv') --out $output --no-zip
    if ($LASTEXITCODE -ne 0) { throw 'Bundled CLI export failed.' }
    if (!(Test-Path -LiteralPath (Join-Path $output '2026-02-01_1.234,6_Ya.pdf'))) { throw 'Bundled CLI output did not preserve the column formats.' }
    Write-Output 'Packaged CLI read the desktop project and exported the expected PDF.'
} finally {
    $uninstall = Start-Process -FilePath $remove -ArgumentList '/S' -Wait -WindowStyle Hidden -PassThru
    if ($uninstall.ExitCode -ne 0) { throw "NSIS uninstall failed: $($uninstall.ExitCode)" }
    if (Test-Path -LiteralPath $app) { throw 'The application executable remains installed.' }
    $remaining = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue
    if ($remaining | Where-Object { $_.DisplayName -like 'CertiForge*' }) { throw 'The uninstall entry remains registered.' }
    Write-Output 'Uninstall removed the application executable and registration.'
}
