$ag_rg = ".\target\release\ag-rg.exe"
$rg = "rg.exe"
$target = "test_data_many"
$query = "SECRET_KEY"

# Ensure release build
cargo build --release

# Generate Data
Write-Host "Generating 10,000 files..."
cargo run --bin gen_many_files
Write-Host "Done."

# Warmup (optional, but good for OS cache)
Write-Host "Warming up filesystem cache..."
& $rg $query $target | Out-Null

Write-Host "Benchmarking ag-rg (Many Files)..."
$time1 = Measure-Command { & $ag_rg $query $target }
Write-Host "ag-rg: $($time1.TotalMilliseconds) ms"

Write-Host "Benchmarking ripgrep (Many Files)..."
$time2 = Measure-Command { & $rg $query $target }
Write-Host "rg:    $($time2.TotalMilliseconds) ms"

Write-Host "Cleaning up..."
Remove-Item -Recurse -Force $target
