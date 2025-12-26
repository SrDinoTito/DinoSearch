#!/bin/bash
# =============================================================================
# Script de Testing Automatizado para DinoSearch
# =============================================================================
# Este script ejecuta todos los tests del proyecto con diferentes opciones
# 
# Uso:
#   ./scripts/test.sh           # Ejecuta todos los tests
#   ./scripts/test.sh unit      # Solo tests unitarios
#   ./scripts/test.sh prop      # Solo property-based tests
#   ./scripts/test.sh api       # Solo tests de API
#   ./scripts/test.sh coverage  # Tests con cobertura
#   ./scripts/test.sh watch     # Tests en modo watch
# =============================================================================

set -e

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # Sin color

# Función para imprimir con color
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

# Verificar que estamos en el directorio correcto
if [ ! -f "Cargo.toml" ]; then
    print_error "Error: Ejecuta este script desde el directorio raíz del proyecto"
    exit 1
fi

# Función para ejecutar tests unitarios
run_unit_tests() {
    print_header "Ejecutando Tests Unitarios"
    cargo test --lib -- --test-threads=4
    print_success "Tests unitarios completados"
}

# Función para ejecutar property-based tests
run_property_tests() {
    print_header "Ejecutando Property-Based Tests"
    cargo test --test '*_properties*' -- --test-threads=2
    print_success "Property-based tests completados"
}

# Función para ejecutar tests de API
run_api_tests() {
    print_header "Ejecutando Tests de API"
    cargo test api -- --test-threads=2
    print_success "Tests de API completados"
}

# Función para ejecutar tests de integración
run_integration_tests() {
    print_header "Ejecutando Tests de Integración"
    cargo test --test '*' -- --test-threads=2
    print_success "Tests de integración completados"
}

# Función para ejecutar todos los tests
run_all_tests() {
    print_header "Ejecutando Todos los Tests"
    cargo test -- --test-threads=4
    print_success "Todos los tests completados"
}

# Función para ejecutar tests con cobertura
run_coverage() {
    print_header "Ejecutando Tests con Cobertura"
    
    # Verificar si cargo-tarpaulin está instalado
    if ! command -v cargo-tarpaulin &> /dev/null; then
        print_warning "cargo-tarpaulin no está instalado. Instalando..."
        cargo install cargo-tarpaulin
    fi
    
    cargo tarpaulin --out Html --output-dir coverage/
    print_success "Cobertura generada en coverage/tarpaulin-report.html"
}

# Función para ejecutar tests en modo watch
run_watch() {
    print_header "Ejecutando Tests en Modo Watch"
    
    # Verificar si cargo-watch está instalado
    if ! command -v cargo-watch &> /dev/null; then
        print_warning "cargo-watch no está instalado. Instalando..."
        cargo install cargo-watch
    fi
    
    cargo watch -x test
}

# Función para verificar formato y linting
run_checks() {
    print_header "Verificando Formato y Linting"
    
    echo "Verificando formato..."
    cargo fmt --check || {
        print_warning "Código no formateado. Ejecuta 'cargo fmt' para corregir."
    }
    
    echo "Ejecutando clippy..."
    cargo clippy -- -D warnings || {
        print_warning "Clippy encontró warnings."
    }
    
    print_success "Verificaciones completadas"
}

# Función para ejecutar benchmarks
run_benchmarks() {
    print_header "Ejecutando Benchmarks"
    
    if [ -d "benches" ]; then
        cargo bench
        print_success "Benchmarks completados"
    else
        print_warning "No hay benchmarks configurados"
    fi
}

# Función para mostrar ayuda
show_help() {
    echo "Script de Testing Automatizado para DinoSearch"
    echo ""
    echo "Uso: ./scripts/test.sh [comando]"
    echo ""
    echo "Comandos disponibles:"
    echo "  (sin argumentos)  Ejecuta todos los tests"
    echo "  unit              Solo tests unitarios"
    echo "  prop              Solo property-based tests"
    echo "  api               Solo tests de API"
    echo "  integration       Solo tests de integración"
    echo "  coverage          Tests con reporte de cobertura"
    echo "  watch             Tests en modo watch (re-ejecuta al cambiar código)"
    echo "  checks            Verifica formato y linting"
    echo "  bench             Ejecuta benchmarks"
    echo "  all               Ejecuta todo (checks + tests)"
    echo "  help              Muestra esta ayuda"
}

# Procesar argumentos
case "${1:-all}" in
    unit)
        run_unit_tests
        ;;
    prop|property)
        run_property_tests
        ;;
    api)
        run_api_tests
        ;;
    integration)
        run_integration_tests
        ;;
    coverage)
        run_coverage
        ;;
    watch)
        run_watch
        ;;
    checks)
        run_checks
        ;;
    bench|benchmark)
        run_benchmarks
        ;;
    all)
        run_checks
        run_all_tests
        ;;
    help|--help|-h)
        show_help
        ;;
    *)
        print_error "Comando desconocido: $1"
        show_help
        exit 1
        ;;
esac

echo ""
print_success "¡Script completado exitosamente!"
