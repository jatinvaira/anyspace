FROM rust:1.85-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY apps/agent/Cargo.toml ./apps/agent/Cargo.toml
COPY runner ./runner
RUN mkdir -p apps/agent/src && echo "fn main() {}" > apps/agent/src/main.rs
RUN cargo build --release -p anyspace-runner

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates docker-cli && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/target/release/anyspace-runner /usr/local/bin/anyspace-runner
ENTRYPOINT ["/usr/local/bin/anyspace-runner"]
