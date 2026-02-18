use app_core::metrics::{MetricsConfig, MetricsHandler};
use metrics::{describe_gauge, gauge};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tokio_graceful_shutdown::SubsystemHandle;

/// Prometheus-backed implementation of [`MetricsHandler`].
///
/// Wraps a [`PrometheusHandle`] and renders metrics in Prometheus exposition
/// format. This is the default implementation shipped with `app`.
/// To use a different backend, implement [`MetricsHandler`] directly.
pub struct PrometheusMetricsHandler(pub PrometheusHandle);

impl MetricsHandler for PrometheusMetricsHandler {
    fn render(&self) -> String {
        self.0.render()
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

/// Register retry metric descriptions.
pub fn describe_retry_metrics() {
    use metrics::describe_counter;
    describe_counter!(
        "retry.attempt",
        "Number of retry attempts made (excludes first try), labelled by operation"
    );
    describe_counter!(
        "retry.exhausted",
        "Number of times all retry attempts were exhausted without success, labelled by operation"
    );
    describe_counter!(
        "retry.aborted",
        "Number of times a retry was aborted due to a non-retryable error, labelled by operation"
    );
}

/// Metrics HTTP subsystem that serves `/metrics` in Prometheus exposition format.
///
/// Accepts any [`MetricsHandler`] implementation, making the HTTP backend
/// independent of the metrics exporter. The default usage passes a
/// [`PrometheusMetricsHandler`], but any type implementing [`MetricsHandler`]
/// can be substituted.
pub async fn metrics_subsystem(
    subsys: &mut SubsystemHandle,
    config: MetricsConfig,
    handler: impl MetricsHandler,
) -> Result<(), app_core::BoxError> {
    let handle = Arc::new(handler);
    let bind = format!("{}:{}", config.bind_host, config.bind_port);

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

    tokio::spawn({
        let shutdown = subsys.create_cancellation_token();
        async move {
            shutdown.cancelled().await;
            server_handle.stop(true).await;
        }
    });

    server.await.map_err(app_core::BoxError::new)
}

/// Background subsystem that periodically collects system metrics (CPU, memory).
pub async fn system_metrics_subsystem(
    subsys: &mut SubsystemHandle,
    interval: Duration,
) -> Result<(), app_core::BoxError> {
    let mut sys = System::new_all();
    let mut ticker = tokio::time::interval(interval);

    loop {
        tokio::select! {
            _ = subsys.on_shutdown_requested() => return Ok(()),
            _ = ticker.tick() => {}
        }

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

/// Background subsystem that periodically collects tokio runtime metrics.
///
/// Requires `--cfg tokio_unstable` in rustflags (set via `.cargo/config.toml`).
pub async fn tokio_metrics_subsystem(
    subsys: &mut SubsystemHandle,
    interval: Duration,
) -> Result<(), app_core::BoxError> {
    let runtime_monitor = tokio_metrics::RuntimeMonitor::new(&tokio::runtime::Handle::current());

    for sample in runtime_monitor.intervals() {
        gauge!("tokio_workers_count").set(sample.workers_count as f64);
        gauge!("tokio_total_park_count").set(sample.total_park_count as f64);
        gauge!("tokio_total_steal_count").set(sample.total_steal_count as f64);
        gauge!("tokio_total_polls_count").set(sample.total_polls_count as f64);
        gauge!("tokio_total_busy_duration_seconds").set(sample.total_busy_duration.as_secs_f64());
        gauge!("tokio_global_queue_depth").set(sample.global_queue_depth as f64);
        gauge!("tokio_total_local_queue_depth").set(sample.total_local_queue_depth as f64);
        gauge!("tokio_blocking_queue_depth").set(sample.blocking_queue_depth as f64);
        gauge!("tokio_budget_forced_yield_count").set(sample.budget_forced_yield_count as f64);

        tokio::select! {
            _ = subsys.on_shutdown_requested() => return Ok(()),
            _ = tokio::time::sleep(interval) => {}
        }
    }

    Ok(())
}
