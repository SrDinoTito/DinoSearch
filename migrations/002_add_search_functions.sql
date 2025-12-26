-- Additional functions and views for search functionality

-- Function to search for URLs by term with ranking
CREATE OR REPLACE FUNCTION search_urls_by_term(search_term TEXT, result_limit INTEGER DEFAULT 10)
RETURNS TABLE (
    url_id UUID,
    url TEXT,
    title TEXT,
    total_frequency INTEGER,
    relevance_score NUMERIC
) AS $$
BEGIN
    RETURN QUERY
    SELECT 
        cu.id as url_id,
        cu.url,
        cu.title,
        SUM(si.frequency)::INTEGER as total_frequency,
        -- Simple relevance scoring based on frequency and term matches
        (SUM(si.frequency) * 
         CASE 
            WHEN cu.title ILIKE '%' || search_term || '%' THEN 2.0
            ELSE 1.0
         END)::NUMERIC as relevance_score
    FROM crawled_urls cu
    JOIN search_index si ON cu.id = si.url_id
    WHERE si.term ILIKE '%' || search_term || '%'
    GROUP BY cu.id, cu.url, cu.title
    ORDER BY relevance_score DESC, total_frequency DESC
    LIMIT result_limit;
END;
$$ LANGUAGE plpgsql;

-- Function to get statistics about the search index
CREATE OR REPLACE FUNCTION get_search_statistics()
RETURNS TABLE (
    total_urls BIGINT,
    total_terms BIGINT,
    unique_terms BIGINT,
    avg_terms_per_url NUMERIC,
    most_frequent_term TEXT,
    most_frequent_term_count BIGINT
) AS $$
BEGIN
    RETURN QUERY
    SELECT 
        (SELECT COUNT(*) FROM crawled_urls) as total_urls,
        (SELECT COUNT(*) FROM search_index) as total_terms,
        (SELECT COUNT(DISTINCT term) FROM search_index) as unique_terms,
        (SELECT ROUND(AVG(term_count), 2) 
         FROM (SELECT COUNT(*) as term_count FROM search_index GROUP BY url_id) t) as avg_terms_per_url,
        (SELECT term FROM search_index GROUP BY term ORDER BY SUM(frequency) DESC LIMIT 1) as most_frequent_term,
        (SELECT SUM(frequency) FROM search_index 
         WHERE term = (SELECT term FROM search_index GROUP BY term ORDER BY SUM(frequency) DESC LIMIT 1)) as most_frequent_term_count;
END;
$$ LANGUAGE plpgsql;

-- View for recent crawls with basic statistics
CREATE OR REPLACE VIEW recent_crawls AS
SELECT 
    cu.id,
    cu.url,
    cu.title,
    cu.crawled_at,
    cu.status_code,
    COALESCE(stats.term_count, 0) as indexed_terms,
    COALESCE(stats.total_frequency, 0) as total_term_frequency
FROM crawled_urls cu
LEFT JOIN (
    SELECT 
        url_id,
        COUNT(*) as term_count,
        SUM(frequency) as total_frequency
    FROM search_index 
    GROUP BY url_id
) stats ON cu.id = stats.url_id
ORDER BY cu.crawled_at DESC;

-- View for search term popularity
CREATE OR REPLACE VIEW popular_terms AS
SELECT 
    term,
    COUNT(DISTINCT url_id) as document_count,
    SUM(frequency) as total_frequency,
    ROUND(AVG(frequency), 2) as avg_frequency_per_document
FROM search_index
GROUP BY term
HAVING COUNT(DISTINCT url_id) > 1  -- Only terms that appear in multiple documents
ORDER BY total_frequency DESC;

-- Comments for documentation
COMMENT ON FUNCTION search_urls_by_term IS 'Searches for URLs containing a specific term with relevance scoring';
COMMENT ON FUNCTION get_search_statistics IS 'Returns overall statistics about the search index';
COMMENT ON VIEW recent_crawls IS 'Shows recently crawled URLs with indexing statistics';
COMMENT ON VIEW popular_terms IS 'Shows the most popular search terms across all documents';