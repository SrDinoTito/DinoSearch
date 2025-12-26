# =============================================================================
# Dockerfile para DinoSearch
# Multi-stage build para imagen de producción optimizada
# =============================================================================

# -----------------------------------------------------------------------------
# Stage 1: Builder
# -----------------------------------------------------------------------------
FROM rust:latest AS builder

# Instalar dependencias del sistema para compilación
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copiar archivos de dependencias primero para mejor caching
COPY Cargo.toml Cargo.lock ./

# Crear un main.rs y lib.rs dummy para compilar dependencias
RUN mkdir src && echo "fn main() {}" > src/main.rs && \
    echo "" > src/lib.rs && \
    mkdir -p src/api src/analyzer src/config src/crawler src/database \
    src/indexer src/parser src/query src/ranking src/request src/spider src/utils

# Compilar dependencias (esta capa se cachea)
RUN cargo build --release && rm -rf src

# Copiar código fuente
COPY src ./src

# Recompilar con el código real
RUN touch src/main.rs && cargo build --release

# -----------------------------------------------------------------------------
# Stage 2: Runtime
# -----------------------------------------------------------------------------
FROM debian:bookworm-slim

# Instalar dependencias de runtime
RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Crear usuario no-root por seguridad
RUN useradd -r -s /bin/false dinosearch

WORKDIR /app

# Copiar binario desde builder
COPY --from=builder /app/target/release/dino-search /app/dino-search

# Crear directorio de logs
RUN mkdir -p /app/logs && chown dinosearch:dinosearch /app/logs

# Cambiar ownership
RUN chown -R dinosearch:dinosearch /app

# Cambiar a usuario no-root
USER dinosearch

# Puerto por defecto
EXPOSE 3000

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:${DINO_API_PORT:-3000}/api/v1/health || exit 1

# Variables de entorno por defecto
ENV RUST_LOG=info
ENV DINO_MODE=api
ENV DINO_API_HOST=0.0.0.0
ENV DINO_API_PORT=3000

# Ejecutar aplicación
CMD ["./dino-search"]
