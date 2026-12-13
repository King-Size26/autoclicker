# Autoclicker Test Runner Script
# Comprehensive test suite execution

Write-Host "=== Autoclicker Test Suite ===" -ForegroundColor Green
Write-Host ""

# Set up environment
$env:PATH = "C:\Users\alim\AppData\Local\mingw64\mingw64\bin;" + $env:PATH
$cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe"

# Check if cargo exists
if (-not (Test-Path $cargo)) {
    Write-Host "Error: Cargo not found at $cargo" -ForegroundColor Red
    exit 1
}

Write-Host "Running all tests..." -ForegroundColor Yellow
Write-Host ""

# Run unit tests
Write-Host "--- Unit Tests ---" -ForegroundColor Cyan
& $cargo test --test unit_tests
if ($LASTEXITCODE -ne 0) {
    Write-Host "Unit tests failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""

# Run integration tests
Write-Host "--- Integration Tests ---" -ForegroundColor Cyan
& $cargo test --test integration_tests
if ($LASTEXITCODE -ne 0) {
    Write-Host "Integration tests failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""

# Run E2E tests
Write-Host "--- E2E Tests ---" -ForegroundColor Cyan
& $cargo test --test e2e_tests
if ($LASTEXITCODE -ne 0) {
    Write-Host "E2E tests failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""

# Run security tests
Write-Host "--- Security Tests ---" -ForegroundColor Cyan
& $cargo test --test security_tests
if ($LASTEXITCODE -ne 0) {
    Write-Host "Security tests failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""

# Run load/stress tests
Write-Host "--- Load/Stress Tests ---" -ForegroundColor Cyan
& $cargo test --test load_stress_tests
if ($LASTEXITCODE -ne 0) {
    Write-Host "Load/Stress tests failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""

# Run all tests together
Write-Host "--- All Tests ---" -ForegroundColor Cyan
& $cargo test

if ($LASTEXITCODE -ne 0) {
    Write-Host "Some tests failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "=== All Tests Passed! ===" -ForegroundColor Green
Write-Host ""

# Optional: Run benchmarks
$runBenchmarks = Read-Host "Run benchmarks? (y/n)"
if ($runBenchmarks -eq "y" -or $runBenchmarks -eq "Y") {
    Write-Host ""
    Write-Host "--- Running Benchmarks ---" -ForegroundColor Cyan
    & $cargo bench
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Benchmarks failed!" -ForegroundColor Red
        exit 1
    }
}

Write-Host ""
Write-Host "Test suite completed successfully!" -ForegroundColor Green
