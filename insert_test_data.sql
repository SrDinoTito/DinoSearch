-- Insertar datos de prueba en DinoSearch

-- Insertar algunos documentos de ejemplo
INSERT INTO documents (url, title, content, domain, language, word_count) VALUES
('https://www.rust-lang.org/', 
 'Rust Programming Language', 
 'Rust es un lenguaje de programación de sistemas que se ejecuta increíblemente rápido, previene segfaults y garantiza la seguridad de hilos. Rust es un lenguaje moderno que combina el rendimiento de C++ con la seguridad de lenguajes de alto nivel.',
 'rust-lang.org',
 'es',
 45),

('https://doc.rust-lang.org/book/',
 'The Rust Programming Language Book',
 'El libro oficial de Rust es una guía completa para aprender Rust desde cero. Cubre conceptos fundamentales como ownership, borrowing, lifetimes, traits, y mucho más. Es el recurso perfecto para principiantes y desarrolladores experimentados.',
 'doc.rust-lang.org',
 'es',
 38),

('https://www.postgresql.org/',
 'PostgreSQL: The World''s Most Advanced Open Source Database',
 'PostgreSQL es un potente sistema de base de datos relacional de código abierto. Tiene más de 30 años de desarrollo activo y una arquitectura probada que le ha ganado una sólida reputación por su confiabilidad, integridad de datos y corrección.',
 'postgresql.org',
 'es',
 48),

('https://axum.rs/',
 'Axum Web Framework',
 'Axum es un framework web ergonómico y modular construido con Tokio, Tower y Hyper. Diseñado para crear aplicaciones web y APIs en Rust de manera eficiente y segura. Axum aprovecha el sistema de tipos de Rust para prevenir errores en tiempo de compilación.',
 'axum.rs',
 'es',
 47),

('https://www.docker.com/',
 'Docker: Containerization Platform',
 'Docker es una plataforma de contenedores que permite empaquetar aplicaciones con todas sus dependencias en contenedores portátiles. Los contenedores Docker son ligeros, rápidos y garantizan que tu aplicación funcione de la misma manera en cualquier entorno.',
 'docker.com',
 'es',
 42);

-- Verificar los datos insertados
SELECT id, url, title, word_count FROM documents;
