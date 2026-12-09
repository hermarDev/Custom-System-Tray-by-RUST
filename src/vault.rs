#[cfg(feature = "qt-plugin")]
pub(crate) mod plasma;
#[cfg(test)]
mod tests;

use std::time::Duration;

use tokio::sync::{mpsc, watch};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Vaults {
    pub has_open_vaults: bool,
    pub entries: Vec<Vault>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Vault {
    pub name: String,
    pub device: String,
    pub state: VaultState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VaultState {
    Opened,
    Closed,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VaultAction {
    Open,
    Close,
    OpenInFileManager,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VaultRequest {
    pub device: String,
    pub action: VaultAction,
}

pub(crate) trait VaultService {
    async fn snapshot(&mut self) -> Option<Vaults>;
    async fn changed(&mut self) -> bool;
    async fn perform(&mut self, request: VaultRequest);
}

const MAX_MISSING_RETRIES: u8 = 5;

pub(crate) async fn watch_vaults(
    service: impl VaultService,
    status: watch::Sender<Option<Vaults>>,
    requests: &mut mpsc::Receiver<VaultRequest>,
) {
    watch_vaults_with_retry_delay(service, status, requests, Duration::from_secs(2)).await;
}

async fn watch_vaults_with_retry_delay(
    mut service: impl VaultService,
    status: watch::Sender<Option<Vaults>>,
    requests: &mut mpsc::Receiver<VaultRequest>,
    retry_delay: Duration,
) {
    let mut missing_retries = 0_u8;
    'watch: loop {
        let snapshot = service.snapshot().await;
        status.send_if_modified(|current| {
            if *current == snapshot {
                return false;
            }
            *current = snapshot.clone();
            true
        });
        if snapshot.is_some() {
            missing_retries = 0;
        }

        let can_retry = snapshot.is_none() && missing_retries < MAX_MISSING_RETRIES;
        // The KDED name may already exist while the Vault module is still loading.
        let retry = tokio::time::sleep(retry_delay);
        tokio::pin!(retry);
        loop {
            tokio::select! {
                biased;
                changed = service.changed() => {
                    if !changed {
                        break 'watch;
                    }
                    missing_retries = 0;
                    break;
                }
                () = &mut retry, if can_retry => {
                    missing_retries += 1;
                    break;
                }
                request = requests.recv() => {
                    let Some(request) = request else {
                        break 'watch;
                    };
                    let expected = match request.action {
                        VaultAction::Open => VaultState::Closed,
                        VaultAction::Close | VaultAction::OpenInFileManager => VaultState::Opened,
                    };
                    if snapshot.as_ref().is_some_and(|vaults| {
                        vaults.entries.iter().any(|vault| {
                            vault.device == request.device && vault.state == expected
                        })
                    }) {
                        service.perform(request).await;
                    }
                }
            }
        }
    }
    status.send_if_modified(|current| current.take().is_some());
}
