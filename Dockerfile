FROM rust:1.99-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --locked
FROM scratch AS artifact
COPY --from=builder /app/target/release/ember /ember