FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY anyspace-runner /usr/local/bin/anyspace-runner
RUN chmod +x /usr/local/bin/anyspace-runner
ENTRYPOINT ["/usr/local/bin/anyspace-runner"]
