use metrics::{describe_gauge, gauge};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tokio_util::sync::CancellationToken;

/// Configuration for the metrics endpoint.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct MetricsConfig {
    pub bind_host: String,
    pub bind_port: u16,
    /// System metrics polling interval in seconds
    #[serde(default = "default_system_poll_secs")]
    pub system_poll_interval_secs: u64,
}

fn default_system_poll_secs() -> u64 {
    5
}

impl MetricsConfig {
    pub fn system_poll_interval(&self) -> Duration {
        Duration::from_secs(self.system_poll_interval_secs)
    }
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            bind_host: "0.0.0.0".to_string(),
            bind_port: 9090,
            system_poll_interval_secs: 5,
        }
    }
}

/// Initialize the Prometheus metrics recorder and return the handle for rendering.
///
/// This must be called exactly once before any `metrics::*` macros are used.
/// # Panics
///
/// Panics if a metrics recorder has already been installed.
pub fn init_prometheus() -> PrometheusHandle {
    let builder = PrometheusBuilder::new();
    #[allow(clippy::expect_used)]
    builder
        .install_recorder()
        .expect("failed to install Prometheus recorder — was it already installed?")
}

/// Register well-known metric descriptions.
pub fn describe_system_metrics() {
    describe_gauge!("system_cpu_usage_percent", "Overall CPU usage percentage");
    describe_gauge!(
        "system_memory_used_bytes",
        "Physical memory currently in use"
    );
    describe_gauge!(
        "system_memory_total_bytes",
        "Total physical memory available"
    );
}

/// Register tokio runtime metric descriptions.
pub fn describe_tokio_metrics() {
    describe_gauge!(
        "tokio_workers_count",
        "Number of worker threads in the runtime"
    );
    describe_gauge!(
        "tokio_total_park_count",
        "Total number of times worker threads parked"
    );
    describe_gauge!(
        "tokio_total_steal_count",
        "Total number of tasks stolen between workers"
    );
    describe_gauge!(
        "tokio_total_polls_count",
        "Total number of task polls across all workers"
    );
    describe_gauge!(
        "tokio_total_busy_duration_seconds",
        "Total time workers spent executing tasks (seconds)"
    );
    describe_gauge!(
        "tokio_global_queue_depth",
        "Number of tasks in the global (injection) queue"
    );
    describe_gauge!(
        "tokio_total_local_queue_depth",
        "Sum of tasks in all worker local queues"
    );
    describe_gauge!(
        "tokio_blocking_queue_depth",
        "Number of tasks in the blocking thread pool queue"
    );
    describe_gauge!(
        "tokio_budget_forced_yield_count",
        "Number of times tasks were forced to yield due to budget"
    );
}

/// Metrics HTTP service that serves `/metrics` in Prometheus exposition format.
pub struct MetricsService {
    config: MetricsConfig,
    handle: PrometheusHandle,
}

impl MetricsService {
    pub fn new(config: MetricsConfig, handle: PrometheusHandle) -> Self {
        Self { config, handle }
    }
}

impl app_core::Service for MetricsService {
    type Output = Result<(), app_core::BoxError>;

    async fn start(&self, cancel: CancellationToken) -> Self::Output {
        let handle = Arc::new(self.handle.clone());
        let bind = format!("{}:{}", self.config.bind_host, self.config.bind_port);

        let server = actix_web::HttpServer::new(move || {
            let handle = handle.clone();
            actix_web::App::new().route(
                "/metrics",
                actix_web::web::get().to(move || {
                    let h = handle.clone();
                    async move { h.render() }
                }),
            )
        })
        .bind(&bind)
        .map_err(app_core::BoxError::new)?;

        tracing::info!(addr = %bind, "metrics endpoint listening");

        let server = server.run();
        let server_handle = server.handle();

        tokio::spawn(async move {
            cancel.cancelled().await;
            server_handle.stop(true).await;
        });

        server.await.map_err(app_core::BoxError::new)
    }
}

/// Background task that periodically collects system metrics (CPU, memory).
pub struct SystemMetricsCollector {
    interval: Duration,
}

impl SystemMetricsCollector {
    pub fn new(interval: Duration) -> Self {
        Self { interval }
    }
}

impl app_core::Task<app_core::BoxError> for SystemMetricsCollector {
    async fn run(self: Box<Self>) -> app_core::TaskResult<app_core::BoxError> {
        let mut sys = System::new_all();
        let mut interval = tokio::time::interval(self.interval);

        loop {
            interval.tick().await;
            sys.refresh_cpu_all();
            sys.refresh_memory();

            let cpu_usage = sys.global_cpu_usage() as f64;
            gauge!("system_cpu_usage_percent").set(cpu_usage);

            let mem_used = sys.used_memory() as f64;
            let mem_total = sys.total_memory() as f64;
            gauge!("system_memory_used_bytes").set(mem_used);
            gauge!("system_memory_total_bytes").set(mem_total);
        }
    }

    fn name(&self) -> String {
        "system_metrics_collector".to_string()
    }

    fn shutdown_type(&self) -> app_core::ShutdownType {
        app_core::ShutdownType::Managed
    }
}

/// Background task that periodically collects tokio runtime metrics.
///
/// Requires `--cfg tokio_unstable` in rustflags (set via `.cargo/config.toml`).
pub struct TokioMetricsCollector {
    interval: Duration,
    runtime_monitor: tokio_metrics::RuntimeMonitor,
}

impl TokioMetricsCollector {
    pub fn new(interval: Duration) -> Self {
        let runtime_monitor =
            tokio_metrics::RuntimeMonitor::new(&tokio::runtime::Handle::current());
        Self {
            interval,
            runtime_monitor,
        }
    }
}

impl app_core::Task<app_core::BoxError> for TokioMetricsCollector {
    async fn run(self: Box<Self>) -> app_core::TaskResult<app_core::BoxError> {
        for interval in self.runtime_monitor.intervals() {
            gauge!("tokio_workers_count").set(interval.workers_count as f64);
            gauge!("tokio_total_park_count").set(interval.total_park_count as f64);
            gauge!("tokio_total_steal_count").set(interval.total_steal_count as f64);
            gauge!("tokio_total_polls_count").set(interval.total_polls_count as f64);
            gauge!("tokio_total_busy_duration_seconds")
                .set(interval.total_busy_duration.as_secs_f64());
            gauge!("tokio_global_queue_depth").set(interval.global_queue_depth as f64);
            gauge!("tokio_total_local_queue_depth").set(interval.total_local_queue_depth as f64);
            gauge!("tokio_blocking_queue_depth").set(interval.blocking_queue_depth as f64);
            gauge!("tokio_budget_forced_yield_count")
                .set(interval.budget_forced_yield_count as f64);

            tokio::time::sleep(self.interval).await;
        }

        Ok(())
    }

    fn name(&self) -> String {
        "tokio_metrics_collector".to_string()
    }

    fn shutdown_type(&self) -> app_core::ShutdownType {
        app_core::ShutdownType::Managed
    }
}
