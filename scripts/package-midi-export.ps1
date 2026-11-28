param(
    [string]$Gui = 'target/debug/rust-daw-desktop.exe',
    [string]$Cli = 'target/midi-export/release-core/release/daw-cli.exe',
    [string]$Root = 'target/midi-export'
)
$ErrorActionPreference = 'Stop'
function Get-MidiFileSha256([string]$Path) {
    $stream = [System.IO.File]::OpenRead((Resolve-Path -LiteralPath $Path).Path)
    $algorithm = [System.Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($algorithm.ComputeHash($stream)).Replace('-', '').ToLowerInvariant() }
    finally { $algorithm.Dispose(); $stream.Dispose() }
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$packageName = 'AudioMOTORR-midi-export-preview-win-x64'
$packagePath = Join-Path $Root $packageName
$archivePath = Join-Path $Root "$packageName.zip"
if ((Test-Path -LiteralPath $packagePath) -or (Test-Path -LiteralPath $archivePath)) {
    throw 'Package destination must be new. Choose a fresh -Root to repeat packaging.'
}
New-Item -ItemType Directory -Path $packagePath | Out-Null
foreach ($folder in @('docs/examples', 'docs/screenshots', 'howToRunThis', 'progress', 'verification')) {
    New-Item -ItemType Directory -Path (Join-Path $packagePath $folder) -Force | Out-Null
}
Copy-Item -LiteralPath $Gui -Destination (Join-Path $packagePath 'rust-daw-desktop.exe')
Copy-Item -LiteralPath $Cli -Destination (Join-Path $packagePath 'daw-cli.exe')
foreach ($file in @(
    'docs/examples/midi-export.json',
    'docs/examples/midi-export.mid',
    'docs/midi-export-contract.md',
    'docs/midi-import-contract.md',
    'docs/screenshots/midi-export-1000.png',
    'docs/screenshots/midi-export-360.png',
    'howToRunThis/18-exportacion-midi.md',
    'progress/exportacion-midi.md'
)) {
    Copy-Item -LiteralPath $file -Destination (Join-Path $packagePath $file)
}
foreach ($result in @('check-final-result.json', 'release-result.json', 'build-result.json')) {
    Copy-Item -LiteralPath (Join-Path 'target/midi-export' $result) -Destination (Join-Path $packagePath "verification/$result")
}
Copy-Item -LiteralPath 'target/midi-export/desktop/latest.json' -Destination (Join-Path $packagePath 'verification/desktop.json')
@'
AudioMOTORR - MIDI export preview (Windows x64)

Open rust-daw-desktop.exe; WebView2 runtime must be installed.
Open docs/examples/midi-export.json, then review and export from the MIDI panel.
Use a new destination filename and accept the displayed tempo rounding.
The MIDI contains notes/tempo and silent tracks, not the instrument or mixer.
The desktop binary is debug, and the device-free CLI is release.

From PowerShell in this folder:
  .\daw-cli.exe midi-export-preview --project docs/examples/midi-export.json
  .\daw-cli.exe export-midi --project docs/examples/midi-export.json --output my-song.mid --allow-tempo-rounding
  .\daw-cli.exe import-midi --input my-song.mid --output my-song.json --parts 0,1,2,3

Guide: howToRunThis/18-exportacion-midi.md
Contract: docs/midi-export-contract.md
Local verification: verification/
SHA256SUMS.txt covers every included file except itself.
This is a local portable preview, without installer or hosted publication.
'@ | Set-Content -Encoding utf8 -LiteralPath (Join-Path $packagePath 'LEEME.txt')
$resolvedPackagePath = (Resolve-Path -LiteralPath $packagePath).Path
$packageFiles = @(Get-ChildItem -LiteralPath $resolvedPackagePath -File -Recurse | Sort-Object FullName | ForEach-Object {
    @{ path=$_.FullName.Substring($resolvedPackagePath.Length + 1).Replace('\','/'); sha256=(Get-MidiFileSha256 $_.FullName); bytes=$_.Length }
})
$packageFiles | ForEach-Object { "$($_.sha256)  $($_.path)" } | Set-Content -Encoding utf8 -LiteralPath (Join-Path $packagePath 'SHA256SUMS.txt')
$checksumPath = Join-Path $packagePath 'SHA256SUMS.txt'
$packageFiles += @{ path='SHA256SUMS.txt'; sha256=(Get-MidiFileSha256 $checksumPath); bytes=(Get-Item -LiteralPath $checksumPath).Length }
[System.IO.Compression.ZipFile]::CreateFromDirectory($resolvedPackagePath, [System.IO.Path]::GetFullPath($archivePath), [System.IO.Compression.CompressionLevel]::Optimal, $false)
$extractedPath = Join-Path $Root 'package extracted with spaces'
if (Test-Path -LiteralPath $extractedPath) { throw 'Extraction destination already exists.' }
[System.IO.Compression.ZipFile]::ExtractToDirectory([System.IO.Path]::GetFullPath($archivePath), [System.IO.Path]::GetFullPath($extractedPath))
foreach ($file in $packageFiles) {
    $actualHash = Get-MidiFileSha256 (Join-Path $extractedPath $file.path)
    if ($actualHash -ne $file.sha256) { throw "Extracted file hash mismatch: $($file.path)" }
}
$manifest = @{
    recorded_utc=[DateTime]::UtcNow.ToString('o')
    archive=(Resolve-Path -LiteralPath $archivePath).Path
    archive_bytes=(Get-Item -LiteralPath $archivePath).Length
    archive_sha256=(Get-MidiFileSha256 $archivePath)
    extracted_path=(Resolve-Path -LiteralPath $extractedPath).Path
    verified_files=$packageFiles.Count
    files=$packageFiles
}
$manifest | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 -LiteralPath (Join-Path $Root 'package-manifest.json')
[pscustomobject]$manifest | Select-Object archive,archive_bytes,archive_sha256,verified_files | ConvertTo-Json
