FROM rust:1.100-bookworm AS builder
WORKDIR /build
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/crates ./crates
COPY backend/services ./services
COPY apps/game/client/assets/solmar/layout.txt /apps/game/client/assets/solmar/layout.txt
COPY apps/game/client/atlas/world.txt /apps/game/client/atlas/world.txt
RUN cargo build --release --locked -p toph-game --bin toph-game

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/target/release/toph-game /usr/local/bin/toph-game
USER 65532:65532
EXPOSE 8081
ENTRYPOINT ["toph-game"]
