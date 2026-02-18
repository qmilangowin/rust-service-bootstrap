//! gRPC instrumentation helpers.
//!
//! Provides [`record_grpc_call`] for wrapping tonic handler calls with
//! standard request/error/duration metrics. Copy this pattern into any
//! gRPC service crate.
//!
//! # Metrics emitted
//!
//! | Metric | Type | Labels |
//! |--------|------|--------|
//! | `grpc_requests_total` | counter | `service`, `method` |
//! | `grpc_errors_total` | counter | `service`, `method` |
//! | `grpc_request_duration_seconds` | histogram | `service`, `method` |
//!
//! # Example
//!
//! ```ignore
//! use example_service::grpc_metrics::record_grpc_call;
//!
//! async fn get_by_id(&self, request: Request<GetByIdRequest>) -> Result<Response<GetByIdResponse>, Status> {
//!     record_grpc_call("domain", "get_by_id", async move {
//!         // handler logic here
//!         Ok(Response::new(GetByIdResponse { ... }))
//!     })
//!     .await
//! }
//! ```

use std::future::Future;
use std::time::Instant;

/// Wrap an async gRPC handler with standard observability metrics.
///
/// Increments `grpc_requests_total` on every call, `grpc_errors_total` on
/// error, and records elapsed time in `grpc_request_duration_seconds`.
///
/// # Arguments
/// * `service` - Logical service name (e.g. `"invoices"`).
/// * `method` - RPC method name (e.g. `"get_invoices"`).
/// * `f` - The async future representing the handler body.
pub async fn record_grpc_call<F, T, E>(
    service: &'static str,
    method: &'static str,
    f: F,
) -> Result<T, E>
where
    F: Future<Output = Result<T, E>>,
    E: std::fmt::Display,
{
    metrics::counter!("grpc_requests_total", "service" => service, "method" => method).increment(1);

    let start = Instant::now();
    let result = f.await;
    let elapsed = start.elapsed().as_secs_f64();

    metrics::histogram!(
        "grpc_request_duration_seconds",
        "service" => service,
        "method" => method
    )
    .record(elapsed);

    if let Err(ref e) = result {
        tracing::warn!(
            service = %service,
            method = %method,
            error = %e,
            "gRPC call failed"
        );
        metrics::counter!("grpc_errors_total", "service" => service, "method" => method)
            .increment(1);
    }

    result
}

/// Register descriptions for gRPC metrics.
///
/// Call this once at startup alongside other `describe_*` calls.
pub fn describe_grpc_metrics() {
    metrics::describe_counter!(
        "grpc_requests_total",
        "Total number of gRPC requests received, labelled by service and method"
    );
    metrics::describe_counter!(
        "grpc_errors_total",
        "Total number of gRPC requests that returned an error, labelled by service and method"
    );
    metrics::describe_histogram!(
        "grpc_request_duration_seconds",
        "gRPC request duration in seconds, labelled by service and method"
    );
}
