param(
    [string]$Executable = 'target/debug/rust-daw-desktop.exe',
    [string]$Cli = 'target/release/daw-cli.exe',
    [string]$Fixture = 'docs/examples/midi-export.json',
    [string]$Output = 'target/midi-export/desktop',
    [int]$Port = 9262,
    [switch]$Native,
    [switch]$CaptureDocs
)
$ErrorActionPreference = 'Stop'
$workspacePath = Split-Path -Parent $PSScriptRoot
$executablePath = (Resolve-Path -LiteralPath $Executable).Path
$cliPath = (Resolve-Path -LiteralPath $Cli).Path
$fixturePath = (Resolve-Path -LiteralPath $Fixture).Path
$portProbe = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, $Port)
try { $portProbe.Start() } finally { $portProbe.Stop() }
$previousArguments = [Environment]::GetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', 'Process')
$midiDesktopProcess = $null
try {
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$Port"
    $midiDesktopProcess = Start-Process -FilePath $executablePath -WorkingDirectory $workspacePath -WindowStyle Hidden -PassThru
    & node (Join-Path $PSScriptRoot 'midi-export-desktop.mjs') $Port $cliPath $fixturePath $Output $executablePath ([bool]$Native).ToString() ([bool]$CaptureDocs).ToString()
    if ($LASTEXITCODE -ne 0) { throw 'MIDI export desktop verification failed.' }
    [void]$midiDesktopProcess.CloseMainWindow()
    if (-not $midiDesktopProcess.WaitForExit(10000)) { throw 'Desktop did not close within ten seconds.' }
    if ($midiDesktopProcess.ExitCode -ne 0) { throw "Desktop exit code: $($midiDesktopProcess.ExitCode)" }
    Write-Output 'MIDI export WebView2 verification passed; window closed normally.'
} finally {
    [Environment]::SetEnvironmentVariable('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', $previousArguments, 'Process')
    if ($null -ne $midiDesktopProcess -and -not $midiDesktopProcess.HasExited) {
        [void]$midiDesktopProcess.CloseMainWindow()
        if (-not $midiDesktopProcess.WaitForExit(5000)) { Stop-Process -Id $midiDesktopProcess.Id }
    }
}
