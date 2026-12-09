# Opens the 3D view of the plant, rebuilt first if the code changed since the last build.
# The desktop shortcut "Genoflora" points here, so it always shows the current state of the repo.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
Write-Host 'Genoflora: building the view (fast when nothing changed)...'
cargo build --release -p geno_view
if ($LASTEXITCODE -ne 0) {
    Write-Host ''
    Write-Host 'The build failed: the view was not opened. Press Enter to close.'
    [void][Console]::ReadLine()
    exit 1
}
Start-Process -FilePath (Join-Path $root 'target\release\geno_view.exe') -WorkingDirectory $root
