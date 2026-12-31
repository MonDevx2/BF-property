FROM rust:1-slim-bookworm AS builder

WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/* \
    && useradd -r -s /usr/sbin/nologin -d /app bfapp
WORKDIR /app

COPY --from=builder /app/target/release/bf-property-api /app/bf-property-api
COPY seed_assets /app/seed_assets
COPY migrations /app/migrations
RUN mkdir -p /app/uploads && chown -R bfapp:bfapp /app

USER bfapp

EXPOSE 8080
ENV API_HOST=0.0.0.0
ENV API_PORT=8080
ENV UPLOAD_DIR=/app/uploads
ENV SEED_ASSETS_DIR=/app/seed_assets

CMD ["/app/bf-property-api"]
