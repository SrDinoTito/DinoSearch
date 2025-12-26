-- Datos de prueba para DinoSearch MVP
-- Este script inserta datos iniciales para testing y desarrollo

-- Insertar dominios de autoridad de ejemplo
INSERT INTO domain_authority (domain, pagerank_score, trust_score, spam_score, total_pages, total_inbound_links)
VALUES 
    ('example.com', 0.85, 0.90, 0.05, 100, 500),
    ('rust-lang.org', 0.95, 0.98, 0.01, 1000, 5000),
    ('docs.rs', 0.88, 0.92, 0.02, 5000, 3000),
    ('crates.io', 0.90, 0.95, 0.01, 10000, 8000),
    ('github.com', 0.99, 0.99, 0.01, 1000000, 500000)
ON CONFLICT (domain) DO NOTHING;

-- Insertar documentos de ejemplo
INSERT INTO documents (url, title, content, domain, language, status_code, content_type, word_count, readability_score, spam_score)
VALUES 
    (
        'https://rust-lang.org/learn',
        'Aprende Rust - El Lenguaje de Programación Rust',
        'Rust es un lenguaje de programación de sistemas que se enfoca en seguridad, velocidad y concurrencia. Aprende Rust con documentación oficial, tutoriales y ejemplos prácticos.',
        'rust-lang.org',
        'es',
        200,
        'text/html',
        150,
        0.75,
        0.01
    ),
    (
        'https://docs.rs/sqlx/latest/sqlx/',
        'SQLx - Documentación de Rust',
        'SQLx es una biblioteca de Rust para interactuar con bases de datos SQL de forma asíncrona y con verificación de tipos en tiempo de compilación.',
        'docs.rs',
        'es',
        200,
        'text/html',
        200,
        0.80,
        0.02
    ),
    (
        'https://crates.io/crates/tokio',
        'Tokio - Runtime Asíncrono para Rust',
        'Tokio es un runtime asíncrono para Rust que proporciona las herramientas necesarias para escribir aplicaciones de red confiables y eficientes.',
        'crates.io',
        'es',
        200,
        'text/html',
        180,
        0.78,
        0.01
    ),
    (
        'https://github.com/rust-lang/rust',
        'Rust Programming Language - GitHub',
        'Repositorio oficial del lenguaje de programación Rust. Empowering everyone to build reliable and efficient software.',
        'github.com',
        'en',
        200,
        'text/html',
        250,
        0.82,
        0.01
    ),
    (
        'https://example.com/tutorial-rust',
        'Tutorial de Rust para Principiantes',
        'Este tutorial te guiará paso a paso en el aprendizaje de Rust, desde los conceptos básicos hasta temas avanzados como ownership y lifetimes.',
        'example.com',
        'es',
        200,
        'text/html',
        300,
        0.70,
        0.05
    )
ON CONFLICT (url) DO NOTHING;

-- Insertar términos de búsqueda de ejemplo
INSERT INTO search_terms (term, document_frequency, total_frequency, idf_score)
VALUES 
    ('rust', 5, 25, 0.0),
    ('programación', 4, 12, 0.22),
    ('tutorial', 2, 5, 0.92),
    ('asíncrono', 2, 4, 0.92),
    ('base de datos', 1, 3, 1.61),
    ('tokio', 1, 2, 1.61),
    ('sqlx', 1, 2, 1.61),
    ('github', 1, 2, 1.61),
    ('documentación', 2, 4, 0.92),
    ('aprender', 2, 3, 0.92)
ON CONFLICT (term) DO NOTHING;

-- Insertar trabajos de crawling de ejemplo
INSERT INTO crawl_jobs (url, priority, status, scheduled_at)
VALUES 
    ('https://rust-lang.org/tools', 1, 'pending', NOW()),
    ('https://docs.rs/serde/latest/serde/', 2, 'pending', NOW()),
    ('https://crates.io/crates/axum', 3, 'pending', NOW()),
    ('https://blog.rust-lang.org/', 4, 'pending', NOW()),
    ('https://play.rust-lang.org/', 5, 'pending', NOW())
ON CONFLICT DO NOTHING;

-- Insertar métricas de rendimiento iniciales
INSERT INTO performance_metrics (metric_name, metric_value, metric_unit, service_name, metadata)
VALUES 
    ('startup_time', 1.5, 'seconds', 'dinosearch', '{"version": "0.1.0"}'),
    ('db_pool_size', 10, 'connections', 'database', '{"max": 20}'),
    ('memory_usage', 128, 'MB', 'dinosearch', '{"heap": 100, "stack": 28}')
ON CONFLICT DO NOTHING;

-- Comentario: Los datos de prueba están listos para desarrollo y testing
