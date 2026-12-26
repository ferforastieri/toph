FROM rust:1.100.1-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends python3 && rustup target add wasm32-unknown-unknown \
    && curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.22.3/trunk-x86_64-unknown-linux-gnu.tar.gz \
       | tar -xz -C /usr/local/bin trunk

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY shared shared
COPY apps/portal apps/portal
COPY apps/game/client apps/game/client
COPY apps/game/build-web.sh apps/game/package-region.py apps/game/solmar.toml apps/game/

RUN cd /src/apps/portal && cargo build --release --locked
RUN bash apps/game/build-web.sh

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /src/apps/portal/target/release/toph-portal /app/toph-portal
COPY --from=builder /src/apps/portal/public /app/public

ENV TOPH_BIND_ADDR=0.0.0.0:3000 \
    TOPH_PORTAL_PUBLIC_DIR=/app/public

EXPOSE 3000
CMD ["/app/toph-portal"]
