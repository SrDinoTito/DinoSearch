-- Esquema MVP para DinoSearch
-- Esta migración crea el esquema completo para el motor de búsqueda profesional
-- Incluye: pgvector para embeddings (opcional), pg_trgm para búsqueda difusa, búsqueda full-text

-- Habilitar extensiones requeridas
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";

-- Intentar habilitar pgvector (opcional, para búsqueda semántica)
DO $$ 
BEGIN
    CREATE EXTENSION IF NOT EXISTS "pgvector";
    RAISE NOTICE 'pgvector habilitado correctamente';
EXCEPTION WHEN OTHERS THEN
    RAISE WARNING 'pgvector no disponible - búsqueda vectorial deshabilitada';
END $$;

-- Eliminar tablas antiguas si existen (migración limpia)
DROP TABLE IF EXISTS performance_metrics CASCADE;
DROP TABLE IF EXISTS crawl_jobs CASCADE;
DROP TABLE IF EXISTS named_entities CASCADE;
DROP TABLE IF EXISTS inverted_index CASCADE;
DROP TABLE IF EXISTS search_terms CASCADE;
DROP TABLE IF EXISTS domain_authority CASCADE;
DROP TABLE IF EXISTS document_links CASCADE;
DROP TABLE IF EXISTS documents CASCADE;

-- Tabla principal de documentos (reemplaza crawled_urls)
CREATE TABLE documents (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    url VARCHAR(2048) NOT NULL UNIQUE,
    title TEXT,
    content TEXT,
    content_hash VARCHAR(64),                    -- SHA-256 para detectar duplicados
    language VARCHAR(10) DEFAULT 'es',           -- Idioma del documento
    crawled_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_modified TIMESTAMPTZ,
    status_code INTEGER,
    content_type VARCHAR(255),
    content_length BIGINT,
    domain VARCHAR(255),                         -- Dominio extraído de la URL
    path TEXT,                                   -- Path de la URL
    
    -- Metadatos SEO
    meta_description TEXT,
    meta_keywords TEXT[],
    canonical_url VARCHAR(2048),
    
    -- Métricas de calidad
    word_count INTEGER DEFAULT 0,
    readability_score FLOAT DEFAULT 0.0,         -- Puntuación de legibilidad
    spam_score FLOAT DEFAULT 0.0,                -- Puntuación de spam (0-1)
    
    -- Índices de búsqueda
    search_vector tsvector,                      -- Vector para búsqueda full-text
    content_embedding TEXT,                      -- Placeholder para embedding (cambiar a vector(768) si pgvector está disponible)
    
    -- Restricciones
    CONSTRAINT documents_url_check CHECK (length(url) > 0),
    CONSTRAINT documents_spam_check CHECK (spam_score >= 0.0 AND spam_score <= 1.0)
);

-- Tabla de enlaces entre documentos (para cálculo de PageRank)
CREATE TABLE document_links (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source_doc_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    target_doc_id UUID REFERENCES documents(id) ON DELETE CASCADE,
    target_url VARCHAR(2048) NOT NULL,           -- URL destino (puede no estar crawleada)
    anchor_text TEXT,                            -- Texto del enlace
    link_type VARCHAR(50) DEFAULT 'internal',    -- internal, external, nofollow
    discovered_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    UNIQUE(source_doc_id, target_url)
);

-- Tabla de autoridad de dominios
CREATE TABLE domain_authority (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    domain VARCHAR(255) NOT NULL UNIQUE,
    pagerank_score FLOAT DEFAULT 0.0,            -- Puntuación PageRank
    trust_score FLOAT DEFAULT 0.0,               -- Puntuación de confianza
    spam_score FLOAT DEFAULT 0.0,                -- Puntuación de spam
    total_pages INTEGER DEFAULT 0,               -- Total de páginas del dominio
    total_inbound_links INTEGER DEFAULT 0,       -- Total de enlaces entrantes
    last_calculated TIMESTAMPTZ DEFAULT NOW(),
    
    CONSTRAINT domain_scores_check CHECK (
        pagerank_score >= 0.0 AND trust_score >= 0.0 AND spam_score >= 0.0
    )
);

-- Tabla de términos de búsqueda
CREATE TABLE search_terms (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    term VARCHAR(255) NOT NULL UNIQUE,
    document_frequency INTEGER DEFAULT 0,        -- Número de documentos con este término
    total_frequency BIGINT DEFAULT 0,            -- Frecuencia total en toda la colección
    idf_score FLOAT,                             -- Inverse Document Frequency pre-calculado
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Tabla de índice invertido (término -> documento)
CREATE TABLE inverted_index (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    term_id UUID NOT NULL REFERENCES search_terms(id) ON DELETE CASCADE,
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    term_frequency INTEGER NOT NULL DEFAULT 1,   -- Frecuencia del término en el documento
    positions INTEGER[] NOT NULL DEFAULT '{}',   -- Posiciones donde aparece el término
    tf_idf_score FLOAT,                          -- Puntuación TF-IDF pre-calculada
    bm25_score FLOAT,                            -- Puntuación BM25 pre-calculada
    
    UNIQUE(term_id, document_id)
);

-- Tabla de entidades nombradas extraídas
CREATE TABLE named_entities (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    entity_text VARCHAR(500) NOT NULL,           -- Texto de la entidad
    entity_type VARCHAR(50) NOT NULL,            -- PERSONA, ORGANIZACION, LUGAR, etc.
    confidence_score FLOAT DEFAULT 0.0,          -- Confianza de la extracción
    start_position INTEGER,                      -- Posición inicial en el texto
    end_position INTEGER,                        -- Posición final en el texto
    
    CONSTRAINT entities_confidence_check CHECK (
        confidence_score >= 0.0 AND confidence_score <= 1.0
    )
);

-- Tabla de trabajos de crawling
CREATE TABLE crawl_jobs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    url VARCHAR(2048) NOT NULL,
    priority INTEGER DEFAULT 5,                  -- 1 (alta) a 10 (baja)
    status VARCHAR(20) DEFAULT 'pending',        -- pending, processing, completed, failed
    scheduled_at TIMESTAMPTZ DEFAULT NOW(),
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    retry_count INTEGER DEFAULT 0,
    max_retries INTEGER DEFAULT 3,
    error_message TEXT,
    worker_id VARCHAR(100),                      -- ID del worker que procesa el trabajo
    
    CONSTRAINT crawl_priority_check CHECK (priority >= 1 AND priority <= 10)
);

-- Tabla de métricas de rendimiento
CREATE TABLE performance_metrics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    metric_name VARCHAR(100) NOT NULL,           -- Nombre de la métrica
    metric_value FLOAT NOT NULL,                 -- Valor de la métrica
    metric_unit VARCHAR(20),                     -- Unidad (ms, bytes, count, etc.)
    service_name VARCHAR(50),                    -- Servicio que genera la métrica
    timestamp TIMESTAMPTZ DEFAULT NOW(),
    metadata JSONB                               -- Datos adicionales en JSON
);

-- ============================================
-- ÍNDICES PARA OPTIMIZACIÓN DE CONSULTAS
-- ============================================

-- Índices para documentos
CREATE INDEX idx_docs_url ON documents(url);
CREATE INDEX idx_docs_domain ON documents(domain);
CREATE INDEX idx_docs_crawled_at ON documents(crawled_at DESC);
CREATE INDEX idx_docs_language ON documents(language);
CREATE INDEX idx_docs_content_hash ON documents(content_hash);

-- Índices para búsqueda full-text
CREATE INDEX idx_docs_search_vector ON documents USING gin(search_vector);
CREATE INDEX idx_docs_title_trgm ON documents USING gin(title gin_trgm_ops);

-- Índice vectorial para búsqueda semántica (deshabilitado hasta que pgvector esté disponible)
-- CREATE INDEX idx_docs_embedding ON documents 
--     USING ivfflat (content_embedding vector_cosine_ops) 
--     WITH (lists = 100);

-- Índices para grafo de enlaces
CREATE INDEX idx_links_source ON document_links(source_doc_id);
CREATE INDEX idx_links_target ON document_links(target_doc_id);
CREATE INDEX idx_links_target_url ON document_links(target_url);

-- Índices para índice invertido
CREATE INDEX idx_inverted_term ON inverted_index(term_id);
CREATE INDEX idx_inverted_doc ON inverted_index(document_id);
CREATE INDEX idx_inverted_tfidf ON inverted_index(tf_idf_score DESC);
CREATE INDEX idx_inverted_bm25 ON inverted_index(bm25_score DESC);

-- Índices para trabajos de crawling
CREATE INDEX idx_crawl_status ON crawl_jobs(status);
CREATE INDEX idx_crawl_priority ON crawl_jobs(priority, scheduled_at);

-- Índices para métricas
CREATE INDEX idx_metrics_name_time ON performance_metrics(metric_name, timestamp DESC);
CREATE INDEX idx_metrics_service ON performance_metrics(service_name, timestamp DESC);

-- ============================================
-- FUNCIONES Y TRIGGERS
-- ============================================

-- Función para actualizar search_vector automáticamente
CREATE OR REPLACE FUNCTION actualizar_vector_busqueda()
RETURNS TRIGGER AS $$
BEGIN
    NEW.search_vector := 
        setweight(to_tsvector('spanish', COALESCE(NEW.title, '')), 'A') ||
        setweight(to_tsvector('spanish', COALESCE(NEW.meta_description, '')), 'B') ||
        setweight(to_tsvector('spanish', COALESCE(NEW.content, '')), 'C');
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Trigger para auto-actualizar search_vector
CREATE TRIGGER trigger_actualizar_vector_busqueda
    BEFORE INSERT OR UPDATE ON documents
    FOR EACH ROW
    EXECUTE FUNCTION actualizar_vector_busqueda();

-- ============================================
-- DOCUMENTACIÓN DE TABLAS
-- ============================================

COMMENT ON TABLE documents IS 'Tabla principal de documentos web crawleados';
COMMENT ON TABLE document_links IS 'Grafo de enlaces para cálculo de PageRank';
COMMENT ON TABLE domain_authority IS 'Puntuaciones de autoridad a nivel de dominio';
COMMENT ON TABLE search_terms IS 'Términos únicos para el índice invertido';
COMMENT ON TABLE inverted_index IS 'Mapeo término-documento con puntuaciones';
COMMENT ON TABLE named_entities IS 'Entidades nombradas extraídas de documentos';
COMMENT ON TABLE crawl_jobs IS 'Cola de trabajos de crawling';
COMMENT ON TABLE performance_metrics IS 'Métricas de rendimiento del sistema';
