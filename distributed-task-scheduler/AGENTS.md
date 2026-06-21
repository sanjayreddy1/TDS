# Agent Commands

## Build Commands
- Build all Rust crates: `cargo build --release`
- Check compilation: `cargo check` (or `cargo check -p <crate>` for a specific crate)
- Run scheduler: `cargo run -p scheduler`
- Build Flutter APK: `cd ../task_scheduler_app && flutter build apk --release`
- Run Flutter app (mobile): `cd ../task_scheduler_app && flutter run`
- Run Flutter app (desktop): `cd ../task_scheduler_app && flutter run -d windows`

## Test Commands
- Run Rust tests: `cargo test`
- Run Flutter tests: `cd ../task_scheduler_app && flutter test`

## Database
- Start via Docker: `docker compose up -d`
- Start PostgreSQL locally: `net start postgresql-x64-16`
- Run migrations manually: `psql -U scheduler -d scheduler -f migrations/001_create_jobs.sql`

## Lint
- Flutter: `cd ../task_scheduler_app && flutter analyze`
- Rust: `cargo clippy`
