# syntax=docker/dockerfile:1
FROM rust:1.86-slim AS builder

WORKDIR /app
RUN rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.130 --locked

COPY Cargo.toml ./
COPY crates ./crates
COPY static ./static

RUN cargo build -p collage-wasm --target wasm32-unknown-unknown --release \
    && wasm-bindgen --target web --no-typescript --out-dir static/pkg target/wasm32-unknown-unknown/release/collage_wasm.wasm \
    && cargo build -p collage-server --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app
COPY --from=builder /app/target/release/collage-server /usr/local/bin/collage-server
COPY --from=builder /app/static /app/static

ENV HOST=0.0.0.0
ENV PORT=8080
ENV STATIC_DIR=/app/static
EXPOSE 8080

CMD ["collage-server"]
