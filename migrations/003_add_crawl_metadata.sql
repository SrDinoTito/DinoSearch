-- Add additional metadata for crawling and indexing

-- Add columns for crawl metadata
ALTER TABLE crawled_urls 
ADD COLUMN IF NOT EXISTS last_modified TIMESTAMP WITH TIME ZONE,
ADD COLUMN IF NOT EXISTS etag VARCHAR(255),
ADD COLUMN IF NOT EXISTS robots_allowed BOOLEAN DEFAULT true,
ADD COLUMN IF NOT EXISTS crawl_depth INTEGER DEFAULT 0,
ADD COLUMN IF NOT EXISTS parent_url VARCHAR(2048),
ADD COLUMN IF NOT EXISTS error_message TEXT,
ADD COLUMN IF NOT EXISTS retry_count INTEGER DEFAULT 0;

-- Add indexes for new columns
CREATE INDEX IF NOT EXISTS idx_crawled_urls_last_modified ON crawled_urls(last_modified);
CREATE INDEX IF NOT EXISTS idx_crawled_urls_crawl_depth ON crawled_urls(crawl_depth);
CREATE INDEX IF NOT EXISTS idx_crawled_urls_parent_url ON crawled_urls(parent_url);
CREATE INDEX IF NOT EXISTS idx_crawled_urls_retry_count ON crawled_urls(retry_count);

-- Add constraints (usando DO block para evitar errores si ya existen)
DO $$ 
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'crawled_urls_crawl_depth_check') THEN
        ALTER TABLE crawled_urls ADD CONSTRAINT crawled_urls_crawl_depth_check CHECK (crawl_depth >= 0);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'crawled_urls_retry_count_check') THEN
        ALTER TABLE crawled_urls ADD CONSTRAINT crawled_urls_retry_count_check CHECK (retry_count >= 0);
    END IF;
END $$;

-- Table for tracking crawl sessions
CREATE TABLE IF NOT EXISTS crawl_sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    start_url VARCHAR(2048) NOT NULL,
    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMP WITH TIME ZONE,
    status VARCHAR(50) NOT NULL DEFAULT 'running',
    max_depth INTEGER NOT NULL,
    max_urls INTEGER,
    urls_crawled INTEGER DEFAULT 0,
    urls_failed INTEGER DEFAULT 0,
    total_terms_indexed INTEGER DEFAULT 0,
    configuration JSONB,
    
    CONSTRAINT crawl_sessions_status_check CHECK (status IN ('running', 'completed', 'failed', 'cancelled')),
    CONSTRAINT crawl_sessions_max_depth_check CHECK (max_depth >= 0),
    CONSTRAINT crawl_sessions_urls_crawled_check CHECK (urls_crawled >= 0),
    CONSTRAINT crawl_sessions_urls_failed_check CHECK (urls_failed >= 0)
);

-- Add session reference to crawled_urls
ALTER TABLE crawled_urls 
ADD COLUMN IF NOT EXISTS session_id UUID REFERENCES crawl_sessions(id) ON DELETE SET NULL;

-- Indexes for crawl_sessions
CREATE INDEX IF NOT EXISTS idx_crawl_sessions_started_at ON crawl_sessions(started_at DESC);
CREATE INDEX IF NOT EXISTS idx_crawl_sessions_status ON crawl_sessions(status);
CREATE INDEX IF NOT EXISTS idx_crawl_sessions_start_url ON crawl_sessions(start_url);

-- Index for session reference
CREATE INDEX IF NOT EXISTS idx_crawled_urls_session_id ON crawled_urls(session_id);

-- Function to start a new crawl session
CREATE OR REPLACE FUNCTION start_crawl_session(
    p_start_url TEXT,
    p_max_depth INTEGER,
    p_max_urls INTEGER DEFAULT NULL,
    p_configuration JSONB DEFAULT '{}'::jsonb
) RETURNS UUID AS $$
DECLARE
    session_id UUID;
BEGIN
    INSERT INTO crawl_sessions (start_url, max_depth, max_urls, configuration)
    VALUES (p_start_url, p_max_depth, p_max_urls, p_configuration)
    RETURNING id INTO session_id;
    
    RETURN session_id;
END;
$$ LANGUAGE plpgsql;

-- Function to complete a crawl session
CREATE OR REPLACE FUNCTION complete_crawl_session(
    p_session_id UUID,
    p_status TEXT DEFAULT 'completed'
) RETURNS VOID AS $$
BEGIN
    UPDATE crawl_sessions 
    SET 
        completed_at = NOW(),
        status = p_status,
        urls_crawled = (SELECT COUNT(*) FROM crawled_urls WHERE session_id = p_session_id),
        urls_failed = (SELECT COUNT(*) FROM crawled_urls WHERE session_id = p_session_id AND status_code >= 400),
        total_terms_indexed = (SELECT COUNT(*) FROM search_index si 
                              JOIN crawled_urls cu ON si.url_id = cu.id 
                              WHERE cu.session_id = p_session_id)
    WHERE id = p_session_id;
END;
$$ LANGUAGE plpgsql;

-- View for crawl session summary
CREATE OR REPLACE VIEW crawl_session_summary AS
SELECT 
    cs.id,
    cs.start_url,
    cs.started_at,
    cs.completed_at,
    cs.status,
    cs.max_depth,
    cs.max_urls,
    cs.urls_crawled,
    cs.urls_failed,
    cs.total_terms_indexed,
    CASE 
        WHEN cs.completed_at IS NOT NULL THEN 
            EXTRACT(EPOCH FROM (cs.completed_at - cs.started_at))::INTEGER
        ELSE 
            EXTRACT(EPOCH FROM (NOW() - cs.started_at))::INTEGER
    END as duration_seconds,
    CASE 
        WHEN cs.urls_crawled > 0 THEN 
            ROUND((cs.urls_crawled::NUMERIC / NULLIF(cs.urls_crawled + cs.urls_failed, 0)) * 100, 2)
        ELSE 0
    END as success_rate_percent
FROM crawl_sessions cs
ORDER BY cs.started_at DESC;

-- Comments
COMMENT ON TABLE crawl_sessions IS 'Tracks individual crawling sessions with their configuration and results';
COMMENT ON FUNCTION start_crawl_session IS 'Starts a new crawl session and returns the session ID';
COMMENT ON FUNCTION complete_crawl_session IS 'Marks a crawl session as completed and updates statistics';
COMMENT ON VIEW crawl_session_summary IS 'Provides a summary view of all crawl sessions with calculated metrics';