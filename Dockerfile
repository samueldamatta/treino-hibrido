# syntax=docker/dockerfile:1

FROM node:22-alpine AS frontend
WORKDIR /app
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

FROM rust:1.91-slim-bookworm AS backend
WORKDIR /app
# Compila só as dependências primeiro para aproveitar o cache de camadas.
COPY backend/Cargo.toml backend/Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && touch src/lib.rs \
    && cargo build --release && rm -r src
COPY backend/ ./
RUN touch src/main.rs src/lib.rs && cargo build --release

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 app
WORKDIR /app
COPY --from=backend /app/target/release/treino-hibrido /app/treino-hibrido
COPY --from=frontend /app/dist /app/static
USER app
ENV STATIC_DIR=/app/static BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
CMD ["/app/treino-hibrido"]
