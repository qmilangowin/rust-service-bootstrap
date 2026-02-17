use crate::{RunningStatus, ServiceStatus, StatusManager};
use actix_web::{HttpResponse, web};
use tokio_util::sync::CancellationToken;

/// Configuration for the health endpoint.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct HealthConfig {
    pub bind_host: String,
    pub bind_port: u16,
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            bind_host: "0.0.0.0".to_string(),
            bind_port: 8080,
        }
    }
}

/// Health service that exposes an HTTP `/health` endpoint.
///
/// Returns 200 OK when the application is in `Ready` state,
/// 503 Service Unavailable otherwise.
#[derive(Clone)]
pub struct HealthService {
    config: HealthConfig,
    running_status: RunningStatus,
}

impl HealthService {
    pub fn new(config: HealthConfig, running_status: RunningStatus) -> Self {
        Self {
            config,
            running_status,
        }
    }
}

impl crate::Service for HealthService {
    type Output = Result<(), crate::manager::BoxError>;

    async fn start(&self, cancel: CancellationToken) -> Self::Output {
        let running_status = self.running_status.clone();
        let bind = format!("{}:{}", self.config.bind_host, self.config.bind_port);

        let server = actix_web::HttpServer::new(move || {
            actix_web::App::new()
                .app_data(web::Data::new(running_status.clone()))
                .route("/health", web::get().to(health_handler))
        })
        .bind(&bind)
        .map_err(crate::manager::BoxError::new)?;

        tracing::info!(addr = %bind, "health endpoint listening");

        let server = server.run();
        let server_handle = server.handle();

        tokio::spawn(async move {
            cancel.cancelled().await;
            server_handle.stop(true).await;
        });

        server.await.map_err(crate::manager::BoxError::new)
    }
}

async fn health_handler(status: web::Data<RunningStatus>) -> HttpResponse {
    let current = status.read();
    match current {
        ServiceStatus::Ready => HttpResponse::Ok().body("OK"),
        ServiceStatus::Init => HttpResponse::ServiceUnavailable().body("Initializing"),
        ServiceStatus::Closing => HttpResponse::ServiceUnavailable().body("Shutting down"),
        ServiceStatus::Shutdown => HttpResponse::ServiceUnavailable().body("Shutdown"),
        ServiceStatus::Paused => HttpResponse::ServiceUnavailable().body("Paused"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = HealthConfig::default();
        assert_eq!(config.bind_host, "0.0.0.0");
        assert_eq!(config.bind_port, 8080);
    }
}
