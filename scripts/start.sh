#!/bin/bash
# =============================================================================
# Script de Inicio para DinoSearch
# =============================================================================
# Este script levanta todos los servicios necesarios para DinoSearch
# 
# Uso:
#   ./scripts/start.sh           # Levantar servicios básicos
#   ./scripts/start.sh --admin   # Incluir pgAdmin
#   ./scripts/start.sh --crawler # Incluir crawler
#   ./scripts/start.sh --all     # Todos los servicios
#   ./scripts/start.sh --dev     # Modo desarrollo (sin Docker)
#   ./scripts/start.sh --stop    # Detener servicios
#   ./scripts/start.sh --logs    # Ver logs
# =============================================================================

set -e

# Colores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

print_header() {
    echo -e "\n${BLUE}========================================${NC}"
    echo -e "${BLUE}$1${NC}"
    echo -e "${BLUE}========================================${NC}\n"
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠ $1${NC}"
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
}

print_info() {
    echo -e "${CYAN}ℹ $1${NC}"
}

# Verificar que estamos en el directorio correcto
check_directory() {
    if [ ! -f "Cargo.toml" ]; then
        print_error "Error: Ejecuta este script desde el directorio raíz del proyecto"
        exit 1
    fi
}

# Verificar dependencias
check_dependencies() {
    print_info "Verificando dependencias..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker no está instalado"
        exit 1
    fi
    
    if ! command -v docker-compose &> /dev/null && ! docker compose version &> /dev/null; then
        print_error "Docker Compose no está instalado"
        exit 1
    fi
    
    print_success "Dependencias verificadas"
}

# Crear archivo .env si no existe
setup_env() {
    if [ ! -f ".env" ]; then
        print_warning "Archivo .env no encontrado, creando desde .env.example..."
        if [ -f ".env.example" ]; then
            cp .env.example .env
            print_success "Archivo .env creado"
        else
            print_warning "Creando .env con valores por defecto..."
            cat > .env << EOF
# DinoSearch Configuration
DINO_DB_HOST=localhost
DINO_DB_PORT=5432
DINO_DB_NAME=dinosearch
DINO_DB_USER=dinouser
DINO_DB_PASSWORD=dinopass
DINO_API_PORT=3000
DINO_MODE=api
RUST_LOG=info,dino_search=debug
EOF
            print_success "Archivo .env creado con valores por defecto"
        fi
    fi
}

# Levantar servicios con Docker Compose
start_docker() {
    local profiles=""
    
    case "$1" in
        --admin)
            profiles="--profile admin"
            ;;
        --crawler)
            profiles="--profile crawler"
            ;;
        --all)
            profiles="--profile admin --profile crawler"
            ;;
    esac
    
    print_header "🦕 Iniciando DinoSearch"
    
    # Usar docker compose o docker-compose según disponibilidad
    if docker compose version &> /dev/null; then
        COMPOSE_CMD="docker compose"
    else
        COMPOSE_CMD="docker-compose"
    fi
    
    print_info "Construyendo imágenes..."
    $COMPOSE_CMD build
    
    print_info "Levantando servicios..."
    $COMPOSE_CMD $profiles up -d
    
    print_success "Servicios iniciados"
    
    # Esperar a que los servicios estén listos
    print_info "Esperando a que los servicios estén listos..."
    sleep 5
    
    # Verificar estado
    show_status
}

# Detener servicios
stop_docker() {
    print_header "Deteniendo DinoSearch"
    
    if docker compose version &> /dev/null; then
        docker compose --profile admin --profile crawler down
    else
        docker-compose --profile admin --profile crawler down
    fi
    
    print_success "Servicios detenidos"
}

# Mostrar logs
show_logs() {
    if docker compose version &> /dev/null; then
        docker compose logs -f
    else
        docker-compose logs -f
    fi
}

# Mostrar estado de servicios
show_status() {
    print_header "Estado de Servicios"
    
    if docker compose version &> /dev/null; then
        docker compose ps
    else
        docker-compose ps
    fi
    
    echo ""
    print_info "URLs disponibles:"
    echo -e "  ${CYAN}API:${NC}        http://localhost:3000/api/v1"
    echo -e "  ${CYAN}Swagger:${NC}    http://localhost:3000/swagger-ui"
    echo -e "  ${CYAN}Health:${NC}     http://localhost:3000/api/v1/health"
    
    # Verificar si pgAdmin está corriendo
    if docker ps | grep -q dinosearch-pgadmin; then
        echo -e "  ${CYAN}pgAdmin:${NC}    http://localhost:5050"
    fi
    
    echo ""
    print_info "Credenciales por defecto:"
    echo -e "  ${CYAN}API Login:${NC}  admin / dinosearch2024"
    
    if docker ps | grep -q dinosearch-pgadmin; then
        echo -e "  ${CYAN}pgAdmin:${NC}    admin@dinosearch.local / admin123"
    fi
}

# Modo desarrollo (sin Docker)
start_dev() {
    print_header "🦕 Modo Desarrollo"
    
    print_warning "Asegúrate de tener PostgreSQL corriendo localmente"
    print_info "Puedes usar: docker compose up -d postgres"
    
    echo ""
    print_info "Iniciando servidor de desarrollo..."
    
    export DINO_MODE=api
    export DINO_API_PORT=3000
    export RUST_LOG=debug
    
    cargo run
}

# Ejecutar migraciones
run_migrations() {
    print_header "Ejecutando Migraciones"
    
    if docker compose version &> /dev/null; then
        docker compose exec postgres psql -U dinouser -d dinosearch -f /docker-entrypoint-initdb.d/004_mvp_schema.sql
    else
        docker-compose exec postgres psql -U dinouser -d dinosearch -f /docker-entrypoint-initdb.d/004_mvp_schema.sql
    fi
    
    print_success "Migraciones ejecutadas"
}

# Mostrar ayuda
show_help() {
    echo "DinoSearch - Script de Inicio"
    echo ""
    echo "Uso: $0 [opción]"
    echo ""
    echo "Opciones:"
    echo "  (sin argumentos)  Levantar servicios básicos (API + PostgreSQL)"
    echo "  --admin           Incluir pgAdmin para administración de BD"
    echo "  --crawler         Incluir servicio de crawling"
    echo "  --all             Todos los servicios"
    echo "  --dev             Modo desarrollo (sin Docker, solo cargo run)"
    echo "  --stop            Detener todos los servicios"
    echo "  --logs            Ver logs de los servicios"
    echo "  --status          Mostrar estado de servicios"
    echo "  --migrate         Ejecutar migraciones de base de datos"
    echo "  --help            Mostrar esta ayuda"
}

# =============================================================================
# PUNTO DE ENTRADA
# =============================================================================

check_directory

case "${1:-start}" in
    --admin|--crawler|--all)
        check_dependencies
        setup_env
        start_docker "$1"
        ;;
    --dev)
        setup_env
        start_dev
        ;;
    --stop)
        stop_docker
        ;;
    --logs)
        show_logs
        ;;
    --status)
        show_status
        ;;
    --migrate)
        run_migrations
        ;;
    --help|-h)
        show_help
        ;;
    start|"")
        check_dependencies
        setup_env
        start_docker
        ;;
    *)
        print_error "Opción desconocida: $1"
        show_help
        exit 1
        ;;
esac
