param(
    [ValidateSet("dev", "release")]
    [string]$Mode = "dev",

    [string]$Run
)

$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$outDir = "$PSScriptRoot/$Mode/$timestamp"

Write-Host "Building in $Mode mode..."
Write-Host "Output: $outDir"

New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$profile = if ($Mode -eq "release") { "--release" } else { "" }

cargo build $profile

Copy-Item "target/$Mode/*.exe" $outDir -ErrorAction SilentlyContinue
Copy-Item "target/$Mode/*.dll" $outDir -ErrorAction SilentlyContinue

if ($Run) {
    $exePath = Join-Path $outDir "$Run.exe"
    if (Test-Path $exePath) {
        Write-Host "Running $Run..."
        & $exePath
    } else {
        Write-Error "Executable not found: $exePath"
    }
}
