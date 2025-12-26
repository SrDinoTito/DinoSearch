-- Initial schema for DinoSearch
-- This migration creates the basic tables for storing crawled URLs and search index

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Table for storing crawled URLs
CREATE TABLE crawled_urls (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    url VARCHAR(2048) NOT NULL UNIQUE,
    title TEXT,
    content TEXT,
    crawled_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    status_code INTEGER,
    content_type VARCHAR(255),
    content_length BIGINT,
    
    -- Indexes for performance
    CONSTRAINT crawled_urls_url_length_check CHECK (length(url) > 0),
    CONSTRAINT crawled_urls_status_code_check CHECK (status_code >= 100 AND status_code < 600)
);

-- Table for search index (inverted index)
CREATE TABLE search_index (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    term VARCHAR(255) NOT NULL,
    url_id UUID NOT NULL REFERENCES crawled_urls(id) ON DELETE CASCADE,
    frequency INTEGER NOT NULL DEFAULT 1,
    positions INTEGER[] NOT NULL DEFAULT '{}',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    
    -- Constraints
    CONSTRAINT search_index_term_length_check CHECK (length(term) > 0),
    CONSTRAINT search_index_frequency_check CHECK (frequency > 0),
    
    -- Unique constraint to prevent duplicate term-url combinations
    UNIQUE(term, url_id)
);

-- Indexes for performance
CREATE INDEX idx_crawled_urls_url ON crawled_urls(url);
CREATE INDEX idx_crawled_urls_crawled_at ON crawled_urls(crawled_at DESC);
CREATE INDEX idx_crawled_urls_status_code ON crawled_urls(status_code);

CREATE INDEX idx_search_index_term ON search_index(term);
CREATE INDEX idx_search_index_url_id ON search_index(url_id);
CREATE INDEX idx_search_index_frequency ON search_index(frequency DESC);
CREATE INDEX idx_search_index_created_at ON search_index(created_at DESC);

-- Full-text search index for terms
CREATE INDEX idx_search_index_term_gin ON search_index USING gin(to_tsvector('english', term));

-- Comments for documentation
COMMENT ON TABLE crawled_urls IS 'Stores information about URLs that have been crawled by the spider';
COMMENT ON COLUMN crawled_urls.url IS 'The full URL that was crawled';
COMMENT ON COLUMN crawled_urls.title IS 'The title extracted from the HTML page';
COMMENT ON COLUMN crawled_urls.content IS 'The text content extracted from the HTML page';
COMMENT ON COLUMN crawled_urls.status_code IS 'HTTP status code returned when crawling the URL';
COMMENT ON COLUMN crawled_urls.content_type IS 'MIME type of the content';
COMMENT ON COLUMN crawled_urls.content_length IS 'Size of the content in bytes';

COMMENT ON TABLE search_index IS 'Inverted index for full-text search functionality';
COMMENT ON COLUMN search_index.term IS 'A word or term extracted from the content';
COMMENT ON COLUMN search_index.url_id IS 'Reference to the URL where this term was found';
COMMENT ON COLUMN search_index.frequency IS 'Number of times this term appears in the document';
COMMENT ON COLUMN search_index.positions IS 'Array of positions where the term appears in the document';