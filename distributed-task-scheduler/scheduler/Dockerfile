FROM rust:1.77-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY shared shared/
COPY scheduler scheduler/

RUN cargo build --release --package scheduler

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/scheduler /usr/local/bin/scheduler
CMD ["scheduler"]
