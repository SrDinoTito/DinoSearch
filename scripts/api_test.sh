#!/bin/bash
# =============================================================================
# Script de Pruebas de API para DinoSearch
# =============================================================================
# Este script permite probar todos los endpoints de la API de forma interactiva
# 
# Uso:
#   ./scripts/api_test.sh              # Menú interactivo
#   ./scripts/api_test.sh health       # Solo health check
#   ./scripts/api_test.sh search "rust" # Búsqueda directa
#   ./scripts/api_test.sh login        # Obtener token
#   ./scripts/api_test.sh all          # Ejecutar todas las pruebas
# =============================================================================

set -e

# Configuración
API_BASE="${DINO_API_URL:-http://localhost:3000}"
API_VERSION="v1"
API_URL="${API_BASE}/api/${API_VERSION}"

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # Sin color

# Token JWT (se obtiene con login)
TOKEN=""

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

print_info() {
    echo -e "${CYAN}ℹ $1${NC}"
}

# Función para formatear JSON
format_json() {
    if command -v jq &> /dev/null; then
        echo "$1" | jq '.'
    else
        echo "$1"
    fi
}

# =============================================================================
# ENDPOINTS PÚBLICOS
# =============================================================================

# Health Check
test_health() {
    print_header "Health Check"
    print_info "GET ${API_URL}/health"
    
    response=$(curl -s -w "\n%{http_code}" "${API_URL}/health")
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" = "200" ]; then
        print_success "Sistema saludable (HTTP $http_code)"
        format_json "$body"
    else
        print_error "Error en health check (HTTP $http_code)"
        echo "$body"
    fi
}

# Búsqueda
test_search() {
    local query="${1:-rust programming}"
    local page="${2:-1}"
    local page_size="${3:-10}"
    
    print_header "Búsqueda: '$query'"
    print_info "GET ${API_URL}/search?query=${query}&page=${page}&page_size=${page_size}"
    
    response=$(curl -s -w "\n%{http_code}" \
        "${API_URL}/search?query=$(echo "$query" | sed 's/ /+/g')&page=${page}&page_size=${page_size}")
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" = "200" ]; then
        print_success "Búsqueda exitosa (HTTP $http_code)"
        format_json "$body"
    else
        print_error "Error en búsqueda (HTTP $http_code)"
        echo "$body"
    fi
}

# Búsqueda interactiva
interactive_search() {
    print_header "🔍 Buscador DinoSearch"
    
    while true; do
        echo -e "\n${CYAN}Ingresa tu búsqueda (o 'salir' para terminar):${NC}"
        read -r query
        
        if [ "$query" = "salir" ] || [ "$query" = "exit" ] || [ "$query" = "q" ]; then
            print_info "¡Hasta luego!"
            break
        fi
        
        if [ -z "$query" ]; then
            print_warning "La consulta no puede estar vacía"
            continue
        fi
        
        test_search "$query"
    done
}

# =============================================================================
# AUTENTICACIÓN
# =============================================================================

# Login
test_login() {
    local username="${1:-admin}"
    local password="${2:-dinosearch2024}"
    
    print_header "Login"
    print_info "POST ${API_URL}/auth/login"
    
    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "{\"username\": \"${username}\", \"password\": \"${password}\"}" \
        "${API_URL}/auth/login")
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" = "200" ]; then
        print_success "Login exitoso (HTTP $http_code)"
        TOKEN=$(echo "$body" | grep -o '"token":"[^"]*"' | cut -d'"' -f4)
        if [ -n "$TOKEN" ]; then
            print_success "Token obtenido: ${TOKEN:0:50}..."
            echo "$TOKEN" > /tmp/dino_token.txt
            print_info "Token guardado en /tmp/dino_token.txt"
        fi
        format_json "$body"
    else
        print_error "Error en login (HTTP $http_code)"
        echo "$body"
    fi
}

# Cargar token guardado
load_token() {
    if [ -f /tmp/dino_token.txt ]; then
        TOKEN=$(cat /tmp/dino_token.txt)
        print_info "Token cargado desde /tmp/dino_token.txt"
    else
        print_warning "No hay token guardado. Ejecuta 'login' primero."
    fi
}

# =============================================================================
# ENDPOINTS ADMINISTRATIVOS (requieren token)
# =============================================================================

# Métricas
test_metrics() {
    load_token
    
    print_header "Métricas del Sistema"
    print_info "GET ${API_URL}/admin/metrics"
    
    if [ -z "$TOKEN" ]; then
        print_error "Se requiere autenticación. Ejecuta 'login' primero."
        return 1
    fi
    
    response=$(curl -s -w "\n%{http_code}" \
        -H "Authorization: Bearer ${TOKEN}" \
        "${API_URL}/admin/metrics")
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" = "200" ]; then
        print_success "Métricas obtenidas (HTTP $http_code)"
        format_json "$body"
    elif [ "$http_code" = "401" ]; then
        print_error "No autorizado. Token inválido o expirado."
        echo "$body"
    else
        print_error "Error obteniendo métricas (HTTP $http_code)"
        echo "$body"
    fi
}

# Iniciar Crawling
test_start_crawl() {
    local url="${1:-https://example.com}"
    local max_depth="${2:-2}"
    local max_urls="${3:-100}"
    
    load_token
    
    print_header "Iniciar Crawling"
    print_info "POST ${API_URL}/admin/crawl"
    
    if [ -z "$TOKEN" ]; then
        print_error "Se requiere autenticación. Ejecuta 'login' primero."
        return 1
    fi
    
    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Authorization: Bearer ${TOKEN}" \
        -H "Content-Type: application/json" \
        -d "{\"url\": \"${url}\", \"max_depth\": ${max_depth}, \"max_urls\": ${max_urls}}" \
        "${API_URL}/admin/crawl")
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" = "200" ]; then
        print_success "Crawling iniciado (HTTP $http_code)"
        format_json "$body"
    else
        print_error "Error iniciando crawling (HTTP $http_code)"
        echo "$body"
    fi
}

# =============================================================================
# PRUEBAS COMPLETAS
# =============================================================================

run_all_tests() {
    print_header "🦕 Ejecutando Todas las Pruebas de API"
    
    echo -e "\n${YELLOW}1. Health Check${NC}"
    test_health
    
    echo -e "\n${YELLOW}2. Búsqueda Pública${NC}"
    test_search "rust"
    
    echo -e "\n${YELLOW}3. Login${NC}"
    test_login
    
    echo -e "\n${YELLOW}4. Métricas (requiere auth)${NC}"
    test_metrics
    
    echo -e "\n${YELLOW}5. Iniciar Crawling (requiere auth)${NC}"
    test_start_crawl "https://example.com" 1 10
    
    print_header "✅ Pruebas Completadas"
}

# =============================================================================
# MENÚ INTERACTIVO
# =============================================================================

show_menu() {
    print_header "🦕 DinoSearch API Tester"
    echo -e "${CYAN}URL Base: ${API_URL}${NC}\n"
    
    echo "Endpoints Públicos:"
    echo "  1) Health Check"
    echo "  2) Búsqueda"
    echo "  3) Búsqueda Interactiva"
    echo ""
    echo "Autenticación:"
    echo "  4) Login"
    echo ""
    echo "Endpoints Admin (requieren token):"
    echo "  5) Métricas"
    echo "  6) Iniciar Crawling"
    echo ""
    echo "Otros:"
    echo "  7) Ejecutar todas las pruebas"
    echo "  8) Abrir Swagger UI"
    echo "  0) Salir"
    echo ""
    echo -n "Selecciona una opción: "
}

open_swagger() {
    local swagger_url="${API_BASE}/swagger-ui"
    print_info "Abriendo Swagger UI: $swagger_url"
    
    if command -v xdg-open &> /dev/null; then
        xdg-open "$swagger_url" 2>/dev/null &
    elif command -v open &> /dev/null; then
        open "$swagger_url"
    else
        print_warning "No se pudo abrir el navegador. Visita: $swagger_url"
    fi
}

interactive_menu() {
    while true; do
        show_menu
        read -r choice
        
        case $choice in
            1) test_health ;;
            2) 
                echo -n "Ingresa la consulta: "
                read -r query
                test_search "$query"
                ;;
            3) interactive_search ;;
            4) test_login ;;
            5) test_metrics ;;
            6)
                echo -n "URL a crawlear [https://example.com]: "
                read -r url
                url="${url:-https://example.com}"
                test_start_crawl "$url"
                ;;
            7) run_all_tests ;;
            8) open_swagger ;;
            0) 
                print_info "¡Hasta luego!"
                exit 0
                ;;
            *)
                print_warning "Opción no válida"
                ;;
        esac
        
        echo ""
        echo -n "Presiona Enter para continuar..."
        read -r
    done
}

# =============================================================================
# PUNTO DE ENTRADA
# =============================================================================

show_help() {
    echo "DinoSearch API Tester"
    echo ""
    echo "Uso: $0 [comando] [argumentos]"
    echo ""
    echo "Comandos:"
    echo "  (sin argumentos)    Menú interactivo"
    echo "  health              Health check"
    echo "  search <query>      Búsqueda"
    echo "  login               Obtener token JWT"
    echo "  metrics             Obtener métricas (requiere login previo)"
    echo "  crawl <url>         Iniciar crawling (requiere login previo)"
    echo "  all                 Ejecutar todas las pruebas"
    echo "  interactive         Buscador interactivo"
    echo "  swagger             Abrir Swagger UI"
    echo "  help                Mostrar esta ayuda"
    echo ""
    echo "Variables de entorno:"
    echo "  DINO_API_URL        URL base de la API (default: http://localhost:3000)"
}

case "${1:-menu}" in
    health)
        test_health
        ;;
    search)
        test_search "${2:-rust}"
        ;;
    login)
        test_login "${2:-admin}" "${3:-dinosearch2024}"
        ;;
    metrics)
        test_metrics
        ;;
    crawl)
        test_start_crawl "${2:-https://example.com}" "${3:-2}" "${4:-100}"
        ;;
    all)
        run_all_tests
        ;;
    interactive)
        interactive_search
        ;;
    swagger)
        open_swagger
        ;;
    menu)
        interactive_menu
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
