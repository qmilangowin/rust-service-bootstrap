use crate::{RunningStatus, ServiceStatus, StatusManager};
use derive_more::{Debug, Display};
use std::error::Error;
use std::pin::Pin;
use std::time::Duration;
use tokio_graceful_shutdown::{SubsystemBuilder, SubsystemHandle, Toplevel};

#[derive(Debug, Display)]
#[debug("{_0}")]
#[display("{_0}")]
pub struct BoxError(pub Box<dyn Error + Send + Sync + 'static>);

impl BoxError {
    pub fn new<E: Error + Send + Sync + 'static>(value: E) -> Self {
        BoxError(Box::new(value))
    }

    pub fn from_string(value: &str) -> Self {
        Self::new(StringError(value.to_string()))
    }
}

impl Error for BoxError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}

#[derive(Debug, Display, thiserror::Error)]
#[display("{_0}")]
pub struct StringError(pub String);

/// A boxed subsystem function for type-erasure.
///
/// Uses a higher-ranked lifetime so the returned future can borrow the handle.
type SubsystemFn = Box<
    dyn for<'a> FnOnce(
            &'a mut SubsystemHandle,
        ) -> Pin<
            Box<dyn std::future::Future<Output = Result<(), BoxError>> + Send + 'a>,
        > + Send
        + Sync,
>;

struct SubsystemEntry {
    name: String,
    run: SubsystemFn,
}

/// Trait for application task management.
///
/// Services use this to register their subsystems with the app.
/// The trait is intentionally implementation-agnostic: the current
/// backend is `tokio-graceful-shutdown` but it could be swapped
/// for another crate or a hand-rolled implementation.
pub trait AppManager {
    /// Register a named subsystem.
    ///
    /// The closure receives a [`SubsystemHandle`] which provides
    /// `on_shutdown_requested()` / `create_cancellation_token()` for
    /// cooperative cancellation.
    ///
    /// Callers must `Box::pin` the returned future so it can be
    /// type-erased:
    ///
    /// ```ignore
    /// app.add_subsystem("name", |subsys| Box::pin(my_fn(subsys, arg)))
    /// ```
    fn add_subsystem<F>(self, name: impl Into<String>, f: F) -> Self
    where
        F: for<'a> FnOnce(
                &'a mut SubsystemHandle,
            ) -> Pin<
                Box<dyn std::future::Future<Output = Result<(), BoxError>> + Send + 'a>,
            > + Send
            + Sync
            + 'static;

    fn set_graceful_shutdown_timeout(self, timeout: Duration) -> Self;
    fn running_status(&self) -> RunningStatus;
}

pub struct App {
    subsystems: Vec<SubsystemEntry>,
    graceful_shutdown_timeout: Duration,
    running_status: RunningStatus,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            subsystems: Vec::new(),
            graceful_shutdown_timeout: Duration::from_secs(30),
            running_status: RunningStatus::new(),
        }
    }

    pub async fn run(self) -> Result<(), Box<dyn Error>> {
        let App {
            subsystems,
            graceful_shutdown_timeout,
            running_status,
        } = self;

        let rs = running_status.clone();

        Toplevel::new(async move |s: &mut SubsystemHandle| {
            for entry in subsystems {
                let SubsystemEntry { name, run } = entry;
                s.start(SubsystemBuilder::new(name, run));
            }

            rs.update(ServiceStatus::Ready);
            tracing::info!("application ready");
        })
        .catch_signals()
        .handle_shutdown_requests(graceful_shutdown_timeout)
        .await?;

        running_status.update(ServiceStatus::Shutdown);
        tracing::info!("application shutdown complete");

        Ok(())
    }
}

impl AppManager for App {
    fn add_subsystem<F>(mut self, name: impl Into<String>, f: F) -> Self
    where
        F: for<'a> FnOnce(
                &'a mut SubsystemHandle,
            ) -> Pin<
                Box<dyn std::future::Future<Output = Result<(), BoxError>> + Send + 'a>,
            > + Send
            + Sync
            + 'static,
    {
        self.subsystems.push(SubsystemEntry {
            name: name.into(),
            run: Box::new(f),
        });
        self
    }

    fn set_graceful_shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.graceful_shutdown_timeout = timeout;
        self
    }

    fn running_status(&self) -> RunningStatus {
        self.running_status.clone()
    }
}
