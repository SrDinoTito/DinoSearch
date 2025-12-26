# DinoSearch 🦕

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Docker](https://img.shields.io/badge/docker-ready-blue.svg)](https://www.docker.com/)

Motor de búsqueda educativo desarrollado en Rust con capacidades de crawling, indexación vectorial y búsqueda híbrida full-text.

## ✨ Características

- 🚀 **API REST** con Axum y documentación OpenAPI/Swagger
- 🕷️ **Crawling distribuido** con respeto a robots.txt y rate limiting
- 🔍 **Indexación dual**: full-text (PostgreSQL) y vectorial (pgvector)
- 📊 **Ranking multi-señal**: PageRank, relevancia semántica y frescura
- 🔐 **Autenticación JWT** para endpoints administrativos
- ✅ **Property-based testing** con proptest para garantizar correctitud
- 🐳 **Docker-ready** con docker-compose para desarrollo rápido

## 🚀 Inicio Rápido

### Con Docker (Recomendado)

```bash
# Clonar el repositorio
git clone https://github.com/SrDinoTito/DinoSearch.git
cd DinoSearch

# Levantar servicios
docker compose up --build

# El servidor estará disponible en http://localhost:3000
```

### Sin Docker

#### Requisitos

- Rust 1.70+
- PostgreSQL 15+ con extensiones `pgvector` y `pg_trgm`
- Docker (opcional)

#### Instalación

```bash
# 1. Instalar dependencias de PostgreSQL
sudo apt-get install postgresql-15 postgresql-contrib-15

# 2. Crear base de datos
createdb dinosearch

# 3. Habilitar extensiones
psql dinosearch -c "CREATE EXTENSION IF NOT EXISTS pg_trgm;"
psql dinosearch -c "CREATE EXTENSION IF NOT EXISTS pgvector;"

# 4. Configurar variables de entorno
cp .env.example .env
# Editar .env con tus credenciales

# 5. Ejecutar migraciones
sqlx migrate run

# 6. Compilar y ejecutar
cargo run --release
```

## 📖 Uso

### API REST

#### Búsqueda de Documentos

```bash
# Búsqueda simple
curl "http://localhost:3000/api/v1/search?query=rust&page=1&page_size=10"

# Respuesta
{
  "results": [
    {
      "id": "uuid",
      "url": "https://rust-lang.org",
      "title": "Rust Programming Language",
      "snippet": "Rust es un lenguaje de programación...",
      "relevance_score": 0.95,
      "domain": "rust-lang.org",
      "crawled_at": "2025-12-26T05:35:36Z"
    }
  ],
  "total_results": 42,
  "query_time_ms": 15,
  "page": 1,
  "page_size": 10,
  "total_pages": 5
}
```

#### Autenticación

```bash
# Login
curl -X POST http://localhost:3000/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "dinosearch2024"}'

# Respuesta
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
  "token_type": "Bearer",
  "expires_in": 86400
}

# Usar token para acceder a endpoints protegidos
curl http://localhost:3000/api/v1/admin/metrics \
  -H "Authorization: Bearer <token>"
```

### Documentación Interactiva

Accede a la documentación Swagger UI en: **http://localhost:3000/swagger-ui**

## 🧪 Testing

```bash
# Ejecutar todos los tests
cargo test

# Tests con output detallado
cargo test -- --nocapture

# Property-based tests
cargo test --test property_tests

# Tests de integración
cargo test --test integration_tests

# Cobertura de código
cargo tarpaulin --out Html
```

## 📊 Endpoints de la API

### Públicos

| Método | Endpoint | Descripción |
|--------|----------|-------------|
| GET | `/api/v1/health` | Estado del sistema |
| GET | `/api/v1/search` | Búsqueda de documentos |
| POST | `/api/v1/auth/login` | Autenticación |

### Administrativos (requieren JWT)

| Método | Endpoint | Descripción |
|--------|----------|-------------|
| GET | `/api/v1/admin/metrics` | Métricas del sistema |
| POST | `/api/v1/admin/crawl` | Iniciar crawling |
| GET | `/api/v1/admin/crawl/:id` | Estado de crawling |

## 🏗️ Arquitectura

```
┌─────────────┐
│   Cliente   │
└──────┬──────┘
       │
       ▼
┌─────────────────────────────────────┐
│         API REST (Axum)             │
│  ┌──────────┐  ┌─────────────────┐ │
│  │  Search  │  │  Admin/Metrics  │ │
│  └────┬─────┘  └────────┬────────┘ │
└───────┼──────────────────┼──────────┘
        │                  │
        ▼                  ▼
┌────────────────────────────────────┐
│      Query Processor               │
│  ┌──────────┐  ┌────────────────┐ │
│  │ Full-Text│  │ Vector Search  │ │
│  └────┬─────┘  └────────┬───────┘ │
└───────┼──────────────────┼─────────┘
        │                  │
        ▼                  ▼
┌────────────────────────────────────┐
│      PostgreSQL + pgvector         │
│  ┌──────────┐  ┌────────────────┐ │
│  │Documents │  │ Search Vectors │ │
│  └──────────┘  └────────────────┘ │
└────────────────────────────────────┘
        ▲
        │
┌───────┴──────┐
│   Crawler    │
│   System     │
└──────────────┘
```

## 🛠️ Tecnologías

- **[Rust](https://www.rust-lang.org/)** - Lenguaje de programación
- **[Axum](https://github.com/tokio-rs/axum)** - Framework web
- **[SQLx](https://github.com/launchbadge/sqlx)** - Cliente SQL async
- **[PostgreSQL](https://www.postgresql.org/)** - Base de datos
- **[pgvector](https://github.com/pgvector/pgvector)** - Búsqueda vectorial
- **[Tokio](https://tokio.rs/)** - Runtime asíncrono
- **[Scraper](https://github.com/causal-agent/scraper)** - Parser HTML
- **[Proptest](https://github.com/proptest-rs/proptest)** - Property-based testing

## 🗺️ Roadmap y Estado del Proyecto

**Versión Actual**: v1.1.0

DinoSearch está en desarrollo activo. Consulta el [ROADMAP.md](ROADMAP.md) para ver:
- ✅ Funcionalidades implementadas
- 🚧 Características en desarrollo
- 📋 Planes futuros

### Estado Actual

| Componente | Estado |
|------------|--------|
| API REST | ✅ Completo |
| Búsqueda Full-Text | ✅ Completo |
| Autenticación JWT | ✅ Completo |
| Crawler (extracción) | ✅ Completo |
| Crawler → BD | 🚧 Pendiente |
| Búsqueda Vectorial | 📋 Planeado |
| Interfaz Web | 📋 Planeado |

**Progreso General**: ~50%

## 📁 Estructura del Proyecto

```
dino-search/
├── src/
│   ├── api/          # API REST con Axum
│   │   ├── handlers.rs
│   │   ├── routes.rs
│   │   ├── auth.rs
│   │   └── models.rs
│   ├── analyzer/     # Análisis de contenido
│   ├── config/       # Configuración del sistema
│   ├── crawler/      # Sistema de crawling
│   ├── database/     # Modelos y repositorios
│   ├── indexer/      # Indexación full-text/vectorial
│   ├── query/        # Procesador de consultas
│   ├── ranking/      # Algoritmos de ranking
│   └── spider/       # Web spider
├── tests/            # Tests de integración
├── migrations/       # Migraciones SQL
├── scripts/          # Scripts de utilidad
│   ├── test.sh
│   ├── start.sh
│   └── test_search.sh
├── docker-compose.yml
├── Dockerfile
└── README.md
```

## 🤝 Contribuir

Las contribuciones son bienvenidas. Por favor:

1. Fork el proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

## 📝 Licencia

Este proyecto está bajo la Licencia MIT. Ver el archivo [LICENSE](LICENSE) para más detalles.

## 👤 Autor

**SrDinoTito**

- GitHub: [@SrDinoTito](https://github.com/SrDinoTito)
- Repositorio: [DinoSearch](https://github.com/SrDinoTito/DinoSearch)

## 🙏 Agradecimientos

- Inspirado en motores de búsqueda modernos como Google, Bing y DuckDuckGo
- Construido con tecnologías open-source de la comunidad Rust

---

⭐ Si este proyecto te resulta útil, considera darle una estrella en GitHub!
