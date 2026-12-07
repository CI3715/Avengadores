# Imagen de producción de server_cc (Render Free, HTTPS lo termina Render).
# El contexto de construcción es la RAÍZ del repositorio, porque server_cc es miembro del workspace:
#   docker build -f server_cc/Dockerfile -t server_cc .
# En Render: Dockerfile Path = server_cc/Dockerfile, Docker Build Context Directory = . (raíz).

FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --locked -p server_cc

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /data appuser
WORKDIR /data
COPY --from=builder /app/target/release/server_cc /usr/local/bin/server_cc

# Valores por defecto; JWT_SECRET se define siempre en el panel de Render (nunca en la imagen).
# Render inyecta PORT; si no existe se usa SERVER_PORT (ver server_cc/src/config.rs).
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=10000 \
    DATABASE_URL=/data/server_cc.db \
    JWT_EXPIRACION_MINUTOS=60
EXPOSE 10000
USER appuser
CMD ["server_cc"]
