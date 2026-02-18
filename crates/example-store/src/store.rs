use example_core::ServiceError;

/// Example store trait. Replace `ServiceEntity` with your actual domain type.
///
/// The `mockall::automock` attribute is gated behind `test` and the `test-utils`
/// feature so mock types are never compiled into production binaries.
#[cfg_attr(any(test, feature = "test-utils"), mockall::automock)]
pub trait ServiceStore: Send + Sync {
    fn find_by_id(
        &self,
        id: i64,
    ) -> impl std::future::Future<Output = Result<Option<String>, ServiceError>> + Send;
}
