//! # Rate Limiter por Dominio
//!
//! Controla la velocidad de requests por dominio para ser respetuoso

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};
use tokio::time::sleep;
use tracing::debug;

/// Información de rate limiting para un dominio
#[derive(Debug, Clone)]
struct DomainRateInfo {
    last_request: Instant,
    min_delay: Duration,
}

/// Rate limiter por dominio
pub struct RateLimiter {
    domains: RwLock<HashMap<String, DomainRateInfo>>,
    default_delay: Duration,
}

impl RateLimiter {
    /// Crea un nuevo rate limiter con delay por defecto de 1 segundo
    pub fn new() -> Self {
        Self {
            domains: RwLock::new(HashMap::new()),
            default_delay: Duration::from_secs(1),
        }
    }

    /// Crea un rate limiter con delay personalizado
    pub fn with_delay(delay_ms: u64) -> Self {
        Self {
            domains: RwLock::new(HashMap::new()),
            default_delay: Duration::from_millis(delay_ms),
        }
    }

    /// Espera el tiempo necesario antes de hacer un request a un dominio
    pub async fn wait_for_domain(&self, url: &str) {
        let domain = match self.extract_domain(url) {
            Some(d) => d,
            None => return,
        };

        let delay = self.calculate_delay(&domain);
        
        if !delay.is_zero() {
            debug!(
                domain = %domain,
                delay_ms = delay.as_millis(),
                "Esperando rate limit"
            );
            sleep(delay).await;
        }

        self.update_last_request(&domain);
    }

    /// Calcula el delay necesario para un dominio
    fn calculate_delay(&self, domain: &str) -> Duration {
        let domains = self.domains.read().unwrap();
        
        if let Some(info) = domains.get(domain) {
            let elapsed = info.last_request.elapsed();
            if elapsed < info.min_delay {
                info.min_delay - elapsed
            } else {
                Duration::ZERO
            }
        } else {
            Duration::ZERO
        }
    }

    /// Actualiza el timestamp del último request a un dominio
    fn update_last_request(&self, domain: &str) {
        let mut domains = self.domains.write().unwrap();
        
        domains.insert(
            domain.to_string(),
            DomainRateInfo {
                last_request: Instant::now(),
                min_delay: self.default_delay,
            },
        );
    }

    /// Establece un delay personalizado para un dominio específico
    pub fn set_domain_delay(&self, domain: &str, delay: Duration) {
        let mut domains = self.domains.write().unwrap();
        
        if let Some(info) = domains.get_mut(domain) {
            info.min_delay = delay;
        } else {
            domains.insert(
                domain.to_string(),
                DomainRateInfo {
                    last_request: Instant::now() - delay, // Permitir request inmediato
                    min_delay: delay,
                },
            );
        }
    }

    /// Extrae el dominio de una URL
    fn extract_domain(&self, url: &str) -> Option<String> {
        url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(String::from))
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_domain() {
        let limiter = RateLimiter::new();
        
        assert_eq!(
            limiter.extract_domain("https://example.com/path"),
            Some("example.com".to_string())
        );
        assert_eq!(
            limiter.extract_domain("http://test.org/page"),
            Some("test.org".to_string())
        );
    }

    #[tokio::test]
    async fn test_rate_limiting() {
        let limiter = RateLimiter::with_delay(100);
        let url = "https://example.com/test";

        let start = Instant::now();
        
        // Primera request - no debería esperar
        limiter.wait_for_domain(url).await;
        let first_elapsed = start.elapsed();
        
        // Segunda request - debería esperar ~100ms
        limiter.wait_for_domain(url).await;
        let second_elapsed = start.elapsed();

        assert!(first_elapsed.as_millis() < 50);
        assert!(second_elapsed.as_millis() >= 100);
    }
}
