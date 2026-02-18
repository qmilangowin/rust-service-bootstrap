use example_core::ServiceError;
use example_store::ServiceStore;

/// Example domain service. Wire in your store and business logic here.
pub struct DomainService<S: ServiceStore> {
    store: S,
}

impl<S: ServiceStore> DomainService<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub async fn get_by_id(&self, id: i64) -> Result<Option<String>, ServiceError> {
        self.store.find_by_id(id).await
    }
}
