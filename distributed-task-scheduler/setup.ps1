# Distributed Task Scheduler - Full Setup Script
# Run this script as Administrator

Write-Host "=== Distributed Task Scheduler Setup ===" -ForegroundColor Cyan

# 1. Start PostgreSQL if available
Write-Host "`n[1/5] Starting PostgreSQL..." -ForegroundColor Yellow
$pgService = Get-Service -Name "postgresql*" -ErrorAction SilentlyContinue
if ($pgService) {
    if ($pgService.Status -ne 'Running') {
        Start-Service $pgService.Name
        Write-Host "  PostgreSQL started" -ForegroundColor Green
    } else {
        Write-Host "  PostgreSQL already running" -ForegroundColor Green
    }
} else {
    Write-Host "  WARNING: PostgreSQL not installed. Install from https://www.postgresql.org/download/windows/" -ForegroundColor Red
    Write-Host "  Or use Docker: docker compose up -d postgres" -ForegroundColor Yellow
}

# 2. Create database
Write-Host "`n[2/5] Creating database..." -ForegroundColor Yellow
$env:PGPASSWORD = "scheduler"
& psql -U scheduler -d postgres -c "CREATE DATABASE scheduler;" 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "  Database created" -ForegroundColor Green
} else {
    Write-Host "  Database may already exist (non-fatal)" -ForegroundColor Yellow
}

# 3. Run migrations
Write-Host "`n[3/5] Running migrations..." -ForegroundColor Yellow
$migrations = Get-ChildItem -Path "migrations" -Filter "*.sql" | Sort-Object Name
foreach ($m in $migrations) {
    Write-Host "  Applying $($m.Name)..."
    & psql -U scheduler -d scheduler -f $m.FullName 2>$null
}
Write-Host "  Migrations complete" -ForegroundColor Green

# 4. Build Rust backend
Write-Host "`n[4/5] Building Rust backend..." -ForegroundColor Yellow
cargo build --release
if ($LASTEXITCODE -eq 0) {
    Write-Host "  Rust backend built" -ForegroundColor Green
} else {
    Write-Host "  Build failed!" -ForegroundColor Red
    exit 1
}

# 5. Setup Flutter app
Write-Host "`n[5/5] Setting up Flutter app..." -ForegroundColor Yellow
$flutterDir = "../task_scheduler_app"
if (Test-Path $flutterDir/pubspec.yaml) {
    Push-Location $flutterDir
    flutter pub get
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Flutter dependencies installed" -ForegroundColor Green
    }
    Pop-Location
} else {
    Write-Host "  Flutter app directory not found at $flutterDir" -ForegroundColor Red
}

Write-Host "`n=== Setup Complete ===" -ForegroundColor Cyan
Write-Host "Start the backend:   cargo run -p scheduler" -ForegroundColor Green
Write-Host "Start the Flutter app: cd ../task_scheduler_app && flutter run" -ForegroundColor Green
Write-Host "Build APK:           cd ../task_scheduler_app && flutter build apk" -ForegroundColor Green
