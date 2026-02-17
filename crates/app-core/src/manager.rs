use crate::{RunningStatus, Service, ServiceStatus, ShutdownType, StatusManager, Task, TaskResult};
use derive_more::{Debug, Display};
use std::error::Error;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;
use tokio::task::AbortHandle;
use tokio_util::sync::CancellationToken;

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

/// Trait for application task management.
/// Services use this to register their tasks with the app.
pub trait AppManager {
    fn add_task(self, task: impl Task<BoxError> + 'static) -> Self;

    fn add_service(
        self,
        name: String,
        service: impl Service<Output = Result<(), BoxError>> + 'static,
    ) -> Self;

    fn set_graceful_shutdown_timeout(self, timeout: Duration) -> Self;
    fn cancellation_token(&self) -> CancellationToken;
    fn running_status(&self) -> RunningStatus;
}

type TaskFn =
    Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = TaskResult<BoxError>> + Send>> + Send>;
type ServiceFn = Box<
    dyn FnOnce(CancellationToken) -> Pin<Box<dyn Future<Output = Result<(), BoxError>> + Send>>
        + Send,
>;

struct TaskEntry {
    name: String,
    #[allow(dead_code)]
    shutdown_type: ShutdownType,
    run: TaskFn,
}

struct ServiceEntry {
    name: String,
    run: ServiceFn,
}

pub struct App {
    tasks: Vec<TaskEntry>,
    services: Vec<ServiceEntry>,
    graceful_shutdown_timeout: Duration,
    cancellation_token: CancellationToken,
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
            tasks: Vec::new(),
            services: Vec::new(),
            graceful_shutdown_timeout: Duration::from_secs(30),
            cancellation_token: CancellationToken::new(),
            running_status: RunningStatus::new(),
        }
    }

    pub async fn run(self) -> Result<(), BoxError> {
        let App {
            tasks,
            services,
            graceful_shutdown_timeout,
            cancellation_token,
            running_status,
        } = self;

        let mut join_set = tokio::task::JoinSet::new();
        let mut managed_handles: Vec<AbortHandle> = Vec::new();

        for entry in services {
            let child_token = cancellation_token.child_token();
            let ServiceEntry { name, run } = entry;
            tracing::info!(name = %name, "starting service");
            join_set.spawn(async move {
                let result = run(child_token).await;
                (name, result)
            });
        }

        for entry in tasks {
            let TaskEntry {
                name,
                run,
                shutdown_type,
            } = entry;
            tracing::info!(name = %name, "starting task");
            let handle = join_set.spawn(async move {
                let result = run().await;
                (name, result)
            });
            if matches!(shutdown_type, ShutdownType::Managed) {
                managed_handles.push(handle);
            }
        }

        running_status.update(ServiceStatus::Ready);
        tracing::info!("application ready");

        cancellation_token.cancelled().await;

        running_status.update(ServiceStatus::Closing);

        // Abort managed tasks immediately — they are background loops
        // (e.g. metrics collectors) that have no graceful shutdown path.
        for handle in &managed_handles {
            handle.abort();
        }

        tracing::info!("shutdown signal received, draining tasks");

        let drain = async {
            while let Some(result) = join_set.join_next().await {
                match result {
                    Ok((name, Ok(()))) => tracing::info!(name = %name, "stopped"),
                    Ok((name, Err(e))) => {
                        // During shutdown, service exit errors are expected
                        // (e.g. actix-web reports socket errors on macOS during teardown).
                        tracing::warn!(name = %name, error = %e, "stopped with error");
                    }
                    Err(e) if e.is_cancelled() => {
                        // Managed tasks are aborted on shutdown — this is expected.
                        tracing::debug!(error = %e, "managed task cancelled");
                    }
                    Err(e) => tracing::error!(error = %e, "task panicked"),
                }
            }
        };

        if tokio::time::timeout(graceful_shutdown_timeout, drain)
            .await
            .is_err()
        {
            tracing::warn!("graceful shutdown timed out, aborting remaining tasks");
            join_set.abort_all();
        }

        running_status.update(ServiceStatus::Shutdown);
        tracing::info!("application shutdown complete");

        Ok(())
    }
}

impl AppManager for App {
    fn add_task(mut self, task: impl Task<BoxError> + 'static) -> Self {
        let name = task.name();
        let shutdown_type = task.shutdown_type();
        let boxed = Box::new(task);
        self.tasks.push(TaskEntry {
            name,
            shutdown_type,
            run: Box::new(move || Box::pin(boxed.run())),
        });
        self
    }

    fn add_service(
        mut self,
        name: String,
        service: impl Service<Output = Result<(), BoxError>> + 'static,
    ) -> Self {
        self.services.push(ServiceEntry {
            name,
            run: Box::new(move |token| Box::pin(async move { service.start(token).await })),
        });
        self
    }

    fn set_graceful_shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.graceful_shutdown_timeout = timeout;
        self
    }

    fn cancellation_token(&self) -> CancellationToken {
        self.cancellation_token.clone()
    }

    fn running_status(&self) -> RunningStatus {
        self.running_status.clone()
    }
}
