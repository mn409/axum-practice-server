FROM rust:latest AS builder
WORKDIR /app
COPY . .
RUN cargo build --release
FROM debian:bookworm-slim
COPY --from=builder /app/target/release/axum_practice /usr/local/bin/axum_practice
EXPOSE 3001
CMD ["axum_practice"]
