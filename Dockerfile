FROM rust:1.82-slim AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY tests ./tests
RUN cargo build --release --locked --bin envsync --bin envsync-action

FROM gcr.io/distroless/cc-debian12:latest
COPY --from=builder /src/target/release/envsync /usr/local/bin/envsync
COPY --from=builder /src/target/release/envsync-action /usr/local/bin/envsync-action
ENTRYPOINT ["/usr/local/bin/envsync-action"]
