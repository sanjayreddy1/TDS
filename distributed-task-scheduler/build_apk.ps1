# Build APK script
# Prerequisites: Flutter SDK installed, Android SDK configured

Write-Host "=== Building Task Scheduler APK ===" -ForegroundColor Cyan

$flutterDir = "../task_scheduler_app"

if (-not (Test-Path "$flutterDir/pubspec.yaml")) {
    Write-Host "ERROR: Flutter app not found at $flutterDir" -ForegroundColor Red
    exit 1
}

Push-Location $flutterDir

Write-Host "`n[1/3] Cleaning previous builds..." -ForegroundColor Yellow
flutter clean
if ($LASTEXITCODE -ne 0) {
    Write-Host "Clean failed!" -ForegroundColor Red
    Pop-Location
    exit 1
}

Write-Host "`n[2/3] Getting dependencies..." -ForegroundColor Yellow
flutter pub get
if ($LASTEXITCODE -ne 0) {
    Write-Host "pub get failed!" -ForegroundColor Red
    Pop-Location
    exit 1
}

Write-Host "`n[3/3] Building APK..." -ForegroundColor Yellow
flutter build apk --release
if ($LASTEXITCODE -eq 0) {
    Write-Host "`nAPK built successfully!" -ForegroundColor Green
    Write-Host "Location: $flutterDir/build/app/outputs/flutter-apk/app-release.apk" -ForegroundColor Green
} else {
    Write-Host "`nAPK build failed!" -ForegroundColor Red
}

Pop-Location
