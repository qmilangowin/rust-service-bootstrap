//! Retry utilities with exponential backoff.
//!
//! Provides [`retry_with_backoff`] for retrying fallible async operations,
//! and [`RetryConfig`] for configuring retry behaviour.
//!
//! # Example
//!
//! ```ignore
//! use app_core::retry::{RetryConfig, retry_with_backoff};
//!
//! let result = retry_with_backoff(
//!     RetryConfig::default(),
//!     "load-data",
//!     |e: &anyhow::Error| !e.to_string().contains("403"),
//!     || async { load_from_external_service().await },
//! )
//! .await?;
//! ```

use std::future::Future;
use std::time::Duration;

use tokio_retry::RetryIf;
use tokio_retry::strategy::{ExponentialBackoff, jitter};
use tracing::warn;

/// Configuration for retry behaviour.
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// Initial backoff delay in milliseconds (doubles each attempt).
    pub initial_delay_ms: u64,
    /// Maximum backoff delay.
    pub max_delay: Duration,
    /// Maximum number of attempts (including the first).
    pub max_attempts: usize,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            initial_delay_ms: 1_000,
            max_delay: Duration::from_secs(30),
            max_attempts: 5,
        }
    }
}

impl RetryConfig {
    /// Build the iterator of delays for `tokio_retry`.
    fn strategy(&self) -> impl Iterator<Item = Duration> {
        ExponentialBackoff::from_millis(self.initial_delay_ms)
            .max_delay(self.max_delay)
            .map(jitter)
            .take(self.max_attempts.saturating_sub(1))
    }
}

/// Retry an async operation with exponential backoff.
///
/// # Arguments
/// * `config` - Retry configuration (delays, max attempts).
/// * `name` - Human-readable name used in log messages.
/// * `is_retryable` - Predicate: return `true` if the error is transient and
///   should be retried, `false` to fail immediately (e.g. auth errors).
/// * `action` - The async closure to retry.
///
/// # Returns
/// `Ok(T)` on success, or the last `Err` after all attempts are exhausted (or
/// the first non-retryable error).
pub async fn retry_with_backoff<F, Fut, T, E, R>(
    config: RetryConfig,
    name: &str,
    is_retryable: R,
    action: F,
) -> Result<T, E>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: std::fmt::Display,
    R: Fn(&E) -> bool,
{
    let strategy = config.strategy();
    let attempt = std::sync::atomic::AtomicUsize::new(0);
    let max = config.max_attempts;

    RetryIf::spawn(
        strategy,
        || {
            let current = attempt.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            let fut = action();
            async move {
                let result = fut.await;
                if let Err(ref e) = result {
                    warn!(
                        name = %name,
                        attempt = current,
                        max_attempts = max,
                        error = %e,
                        "Operation failed, will retry if transient"
                    );
                }
                result
            }
        },
        |e: &E| {
            let retryable = is_retryable(e);
            if !retryable {
                warn!(name = %name, error = %e, "Non-retryable error, aborting retry");
            }
            retryable
        },
    )
    .await
}

/// Convenience predicate: treat all errors as retryable.
pub fn always_retry<E>(_: &E) -> bool {
    true
}

/// Convenience predicate: classify an error as non-retryable if its display
/// string contains any of the given substrings.
///
/// Useful for auth/permission errors that won't resolve on retry:
///
/// ```ignore
/// retry_with_backoff(config, "load", fatal_if_contains(&["403", "401", "Permission"]), action)
/// ```
pub fn fatal_if_contains(
    patterns: &'static [&'static str],
) -> impl Fn(&dyn std::fmt::Display) -> bool {
    move |e| {
        let msg = e.to_string();
        !patterns.iter().any(|p| msg.contains(p))
    }
}
