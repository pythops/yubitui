FROM --platform=linux/amd64 rust:alpine AS build-x86_64

RUN apk add --no-cache \
    build-base \
    pkgconf \
    eudev-dev \
    pcsc-lite-dev \
    pcsc-lite-static

WORKDIR /app
COPY . .
RUN cargo build --release --target x86_64-unknown-linux-musl

FROM --platform=linux/arm64 rust:alpine AS build-aarch64
RUN apk add --no-cache \
    build-base \
    pkgconf \
    eudev-dev \
    pcsc-lite-dev \
    pcsc-lite-static

WORKDIR /app
COPY . .
RUN cargo build --release --target aarch64-unknown-linux-musl

FROM scratch as exporter
COPY --from=build-x86_64 /app/target/x86_64-unknown-linux-musl/release/yubitui /yubitui-x86_64-unknown-linux-musl
COPY --from=build-aarch64 /app/target/aarch64-unknown-linux-musl/release/yubitui /yubitui-aarch64-unknown-linux-musl
