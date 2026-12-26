FROM rust:1.100-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY backend/crates ./backend/crates
COPY backend/services ./backend/services
RUN cargo build --release --locked -p toph-download --bin toph-download

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/toph-download /usr/local/bin/toph-download
USER 65532:65532
EXPOSE 8082
ENTRYPOINT ["toph-download"]
