use example_core::ServiceError;
use example_store::ServiceStore;

use crate::grpc_metrics::record_grpc_call;

/// Example domain service. Wire in your store and business logic here.
pub struct DomainService<S: ServiceStore> {
    store: S,
}

impl<S: ServiceStore> DomainService<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    /// Fetch a record by ID, instrumented with standard gRPC metrics.
    ///
    /// Emits `grpc_requests_total`, `grpc_errors_total`, and
    /// `grpc_request_duration_seconds` labelled with `service="domain"` and
    /// `method="get_by_id"`. See [`crate::grpc_metrics`] for the full pattern.
    pub async fn get_by_id(&self, id: i64) -> Result<Option<String>, ServiceError> {
        record_grpc_call("domain", "get_by_id", self.store.find_by_id(id)).await
    }
}
