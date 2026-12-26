FROM rust:1.100-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY backend/crates ./backend/crates
COPY backend/services ./backend/services
RUN cargo build --release --locked -p toph-game --bin toph-game

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/toph-game /usr/local/bin/toph-game
RUN install -d -m 0700 -o 65532 -g 65532 /var/lib/toph-game
USER 65532:65532
EXPOSE 8081/tcp 4433/udp
ENTRYPOINT ["toph-game"]
