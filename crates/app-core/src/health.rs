use crate::{RunningStatus, ServiceStatus, StatusManager};
use actix_web::{HttpResponse, web};
use tokio_graceful_shutdown::SubsystemHandle;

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

/// Start the health HTTP subsystem.
///
/// Returns 200 OK when the application is in `Ready` state,
/// 503 Service Unavailable otherwise.
pub async fn health_subsystem(
    subsys: &mut SubsystemHandle,
    config: HealthConfig,
    running_status: RunningStatus,
) -> Result<(), crate::manager::BoxError> {
    let bind = format!("{}:{}", config.bind_host, config.bind_port);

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

    tokio::spawn({
        let shutdown = subsys.create_cancellation_token();
        async move {
            shutdown.cancelled().await;
            server_handle.stop(true).await;
        }
    });

    server.await.map_err(crate::manager::BoxError::new)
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
