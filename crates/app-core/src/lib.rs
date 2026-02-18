use derive_more::{Debug, Display};
use tokio::sync::watch;
use tokio_stream::Stream;
use tokio_stream::wrappers::WatchStream;

mod manager;
pub use manager::{App, AppManager, BoxError, StringError};

pub mod metrics;
pub mod retry;

// Re-export SubsystemHandle so consumers don't need to depend on
// tokio-graceful-shutdown directly.
pub use tokio_graceful_shutdown::SubsystemHandle;

pub mod health;

pub trait StatusManager {
    fn read(&self) -> ServiceStatus;
    fn update(&self, status: ServiceStatus);
}

pub trait ServiceStatusContext {
    fn get_service_status(&self) -> ServiceStatus {
        ServiceStatus::Ready
    }
}

#[derive(Clone, Debug, Default, Display, PartialEq, Eq, Hash)]
pub enum ServiceStatus {
    #[default]
    Init,
    Ready,
    Paused,
    Closing,
    Shutdown,
}

#[derive(Clone, Debug, Default)]
pub struct RunningStatus(watch::Sender<ServiceStatus>);

impl RunningStatus {
    pub fn new() -> Self {
        Self::default()
    }
}

impl RunningStatus {
    fn receiver(&self) -> watch::Receiver<ServiceStatus> {
        self.0.subscribe()
    }

    pub async fn changed(&self) {
        let mut receiver = self.receiver();

        // Mark the current value as seen so changed() blocks until the next update
        receiver.borrow_and_update();

        // As self owns a sender, this error is unreachable
        let _ = receiver.changed().await;
    }

    pub async fn wait_for(&self, status: ServiceStatus) {
        if self
            .receiver()
            .wait_for(|current_status| status.eq(current_status))
            .await
            .is_err()
        {
            core::future::pending::<()>().await;
        }
    }

    pub fn stream(&self) -> impl Stream<Item = ServiceStatus> + Send + 'static {
        WatchStream::new(self.receiver())
    }
}

impl StatusManager for RunningStatus {
    fn read(&self) -> ServiceStatus {
        self.0.borrow().clone()
    }

    fn update(&self, status: ServiceStatus) {
        self.0.send_if_modified(|current| {
            let previous = core::mem::replace(current, status.clone());
            status != previous
        });
    }
}

impl ServiceStatusContext for RunningStatus {
    fn get_service_status(&self) -> ServiceStatus {
        self.read()
    }
}
