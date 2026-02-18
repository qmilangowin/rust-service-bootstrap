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
///
/// Deserializes from YAML/JSON with human-readable durations:
///
/// ```yaml
/// retry:
///   initial_delay: "1s"
///   max_delay: "30s"
///   max_attempts: 5
/// ```
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default)]
pub struct RetryConfig {
    /// Initial backoff delay (doubles each attempt). Accepts human-readable
    /// strings like `"500ms"`, `"1s"`, `"2m"`.
    #[serde(with = "humantime_serde")]
    pub initial_delay: Duration,
    /// Maximum backoff delay cap.
    #[serde(with = "humantime_serde")]
    pub max_delay: Duration,
    /// Maximum number of attempts (including the first try).
    pub max_attempts: usize,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            initial_delay: Duration::from_secs(1),
            max_delay: Duration::from_secs(30),
            max_attempts: 5,
        }
    }
}

impl RetryConfig {
    fn strategy(&self) -> impl Iterator<Item = Duration> {
        ExponentialBackoff::from_millis(self.initial_delay.as_millis() as u64)
            .max_delay(self.max_delay)
            .map(jitter)
            .take(self.max_attempts.saturating_sub(1))
    }
}

/// Retry an async operation with exponential backoff.
///
/// Emits the following metrics (labelled with `operation = name`):
/// - `retry.attempt` counter — incremented on every retry (not the first try)
/// - `retry.exhausted` counter — incremented when all attempts are used up
/// - `retry.aborted` counter — incremented on a non-retryable error
///
/// # Arguments
/// * `config` - Retry configuration (delays, max attempts).
/// * `name` - Human-readable name used in log messages and metric labels.
/// * `is_retryable` - Predicate: return `true` if the error is transient and
///   should be retried, `false` to fail immediately (e.g. auth errors).
/// * `action` - The async closure to retry.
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

    let result = RetryIf::spawn(
        strategy,
        || {
            let current = attempt.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            let fut = action();
            async move {
                let result = fut.await;
                if let Err(ref e) = result {
                    if current > 1 {
                        metrics::counter!("retry.attempt", "operation" => name.to_owned())
                            .increment(1);
                    }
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
                metrics::counter!("retry.aborted", "operation" => name.to_owned()).increment(1);
                warn!(name = %name, error = %e, "Non-retryable error, aborting retry");
            }
            retryable
        },
    )
    .await;

    if result.is_err() {
        let attempts_made = attempt.load(std::sync::atomic::Ordering::Relaxed);
        if attempts_made >= max {
            metrics::counter!("retry.exhausted", "operation" => name.to_owned()).increment(1);
        }
    }

    result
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
