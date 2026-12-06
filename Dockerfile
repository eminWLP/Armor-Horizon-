# syntax=docker/dockerfile:1
FROM rust:1.83-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY xtask ./xtask
RUN cargo build --release --locked -p server

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/server /usr/local/bin/armor-horizon-server
COPY data ./data
COPY public ./public
ENV HOST=127.0.0.1
ENV PORT=8080
EXPOSE 8080
CMD ["/usr/local/bin/armor-horizon-server"]
