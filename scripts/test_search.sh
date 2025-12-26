#!/bin/bash
# Script de prueba para el motor de búsqueda DinoSearch
# Prueba los endpoints principales de la API

set -e

BASE_URL="http://localhost:3000"
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}=== PRUEBAS DE DINOSEARCH ===${NC}\n"

# 1. Health Check
echo -e "${GREEN}1. Health Check${NC}"
curl -s "$BASE_URL/api/v1/health" | jq .
echo ""

# 2. Búsqueda simple
echo -e "${GREEN}2. Búsqueda: 'rust'${NC}"
curl -s "$BASE_URL/api/v1/search?query=rust&page=1&page_size=3" | jq '{
  total_results,
  query_time_ms,
  results: .results | map({title, domain, relevance_score})
}'
echo ""

# 3. Búsqueda: tokio
echo -e "${GREEN}3. Búsqueda: 'tokio'${NC}"
curl -s "$BASE_URL/api/v1/search?query=tokio&page=1&page_size=5" | jq '{
  total_results,
  query_time_ms,
  results: .results | map({title, domain})
}'
echo ""

# 4. Búsqueda: sqlx
echo -e "${GREEN}4. Búsqueda: 'sqlx'${NC}"
curl -s "$BASE_URL/api/v1/search?query=sqlx&page=1&page_size=5" | jq '{
  total_results,
  results: .results | map({title, url})
}'
echo ""

# 5. Login
echo -e "${GREEN}5. Login (admin)${NC}"
TOKEN=$(curl -s -X POST "$BASE_URL/api/v1/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "dinosearch2024"}' | jq -r '.token')

if [ -n "$TOKEN" ] && [ "$TOKEN" != "null" ]; then
  echo "✓ Login exitoso"
  echo ""
  
  # 6. Métricas (requiere autenticación)
  echo -e "${GREEN}6. Métricas del sistema${NC}"
  curl -s "$BASE_URL/api/v1/admin/metrics" \
    -H "Authorization: Bearer $TOKEN" | jq .
else
  echo "✗ Login falló"
fi

echo ""
echo -e "${BLUE}=== PRUEBAS COMPLETADAS ===${NC}"
