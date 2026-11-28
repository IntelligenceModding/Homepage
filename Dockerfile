# syntax=docker/dockerfile:1

FROM rust:1.100-slim-bookworm AS builder
WORKDIR /app

# Cache dependency compilation separately from application source
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

# Build the actual release binary
COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 app \
    && useradd --system --uid 10001 --gid app --home /app --shell /sbin/nologin app

WORKDIR /app

COPY --from=builder /app/target/release/intelligence-homepage /usr/local/bin/intelligence-homepage
RUN mkdir -p /app/storage && chown -R app:app /app

USER app

ENV BIND_ADDR=0.0.0.0:6969 \
    FILE_PATH=/app/storage \
    RUST_LOG=info

EXPOSE 6969
VOLUME ["/app/storage"]

ENTRYPOINT ["/usr/local/bin/intelligence-homepage"]
