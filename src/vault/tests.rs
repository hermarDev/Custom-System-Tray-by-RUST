use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::*;

use tokio::sync::{mpsc, watch};

struct FakeVaultService {
    current: Option<Vaults>,
    changes: mpsc::Receiver<Option<Vaults>>,
    actions: mpsc::UnboundedSender<VaultRequest>,
    snapshot_calls: Arc<AtomicUsize>,
}

struct Watcher {
    changes: mpsc::Sender<Option<Vaults>>,
    observed: watch::Receiver<Option<Vaults>>,
    requests: mpsc::Sender<VaultRequest>,
    actions: mpsc::UnboundedReceiver<VaultRequest>,
}

impl VaultService for FakeVaultService {
    async fn snapshot(&mut self) -> Option<Vaults> {
        self.snapshot_calls.fetch_add(1, Ordering::Relaxed);
        self.current.clone()
    }

    async fn changed(&mut self) -> bool {
        let Some(snapshot) = self.changes.recv().await else {
            return false;
        };
        self.current = snapshot;
        true
    }

    async fn perform(&mut self, request: VaultRequest) {
        self.actions.send(request).unwrap();
    }
}

#[tokio::test]
async fn lists_vaults_and_tracks_open_state_and_service_restarts() {
    let mut watcher = start_watcher(snapshot(false));
    let changes = &watcher.changes;
    let observed = &mut watcher.observed;
    wait_for_update(observed).await;
    assert_eq!(*observed.borrow(), snapshot(false));

    changes.send(snapshot(true)).await.unwrap();
    wait_for_update(observed).await;
    assert_eq!(*observed.borrow(), snapshot(true));

    changes.send(None).await.unwrap();
    wait_for_update(observed).await;
    assert_eq!(*observed.borrow(), None);

    changes.send(snapshot(false)).await.unwrap();
    wait_for_update(observed).await;
    assert_eq!(*observed.borrow(), snapshot(false));

    changes.send(Some(Vaults::default())).await.unwrap();
    wait_for_update(observed).await;
    assert_eq!(*observed.borrow(), Some(Vaults::default()));
}

#[tokio::test]
async fn only_dispatches_actions_valid_for_the_selected_vault() {
    let Watcher {
        changes,
        mut observed,
        requests,
        mut actions,
    } = start_watcher(snapshot(false));
    wait_for_update(&mut observed).await;
    let device = "/home/user/.vaults/work.enc";
    let request = |action, device: &str| VaultRequest {
        device: device.into(),
        action,
    };

    for invalid in [
        request(VaultAction::OpenInFileManager, device),
        request(VaultAction::Close, device),
        request(VaultAction::Open, "/unknown"),
    ] {
        requests.send(invalid).await.unwrap();
    }
    let open = request(VaultAction::Open, device);
    requests.send(open.clone()).await.unwrap();
    assert_eq!(next_action(&mut actions).await, open);

    let mut busy = snapshot(false).unwrap();
    busy.entries[0].state = VaultState::Unavailable;
    busy.entries.push(Vault {
        name: "Personal vault".into(),
        device: "/home/user/.vaults/personal.enc".into(),
        state: VaultState::Closed,
    });
    changes.send(Some(busy)).await.unwrap();
    wait_for_update(&mut observed).await;
    requests.send(open).await.unwrap();
    let open_personal = request(VaultAction::Open, "/home/user/.vaults/personal.enc");
    requests.send(open_personal.clone()).await.unwrap();
    assert_eq!(next_action(&mut actions).await, open_personal);

    changes.send(snapshot(true)).await.unwrap();
    wait_for_update(&mut observed).await;
    for action in [VaultAction::OpenInFileManager, VaultAction::Close] {
        let valid = request(action, device);
        requests.send(valid.clone()).await.unwrap();
        assert_eq!(next_action(&mut actions).await, valid);
    }
}

#[tokio::test]
async fn stops_polling_missing_vault_module_until_service_changes() {
    let (changes, rx) = mpsc::channel(1);
    let (status, mut observed) = watch::channel(None);
    let (_requests, mut pending) = mpsc::channel(4);
    let (actions, _dispatched) = mpsc::unbounded_channel();
    let snapshot_calls = Arc::new(AtomicUsize::new(0));
    let service = FakeVaultService {
        current: None,
        changes: rx,
        actions,
        snapshot_calls: Arc::clone(&snapshot_calls),
    };
    tokio::spawn(async move {
        watch_vaults_with_retry_delay(service, status, &mut pending, Duration::from_millis(10))
            .await;
    });

    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        snapshot_calls.load(Ordering::Relaxed),
        1 + usize::from(MAX_MISSING_RETRIES)
    );

    changes.send(snapshot(false)).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(*observed.borrow(), snapshot(false));
    assert_eq!(
        snapshot_calls.load(Ordering::Relaxed),
        2 + usize::from(MAX_MISSING_RETRIES)
    );
}

fn snapshot(open: bool) -> Option<Vaults> {
    Some(Vaults {
        has_open_vaults: open,
        entries: vec![Vault {
            name: "Work vault".into(),
            device: "/home/user/.vaults/work.enc".into(),
            state: if open {
                VaultState::Opened
            } else {
                VaultState::Closed
            },
        }],
    })
}

fn start_watcher(initial: Option<Vaults>) -> Watcher {
    let (changes, rx) = mpsc::channel(1);
    let (status, observed) = watch::channel(None);
    let (requests, mut pending) = mpsc::channel(4);
    let (actions, dispatched) = mpsc::unbounded_channel();
    let service = FakeVaultService {
        current: initial,
        changes: rx,
        actions,
        snapshot_calls: Arc::new(AtomicUsize::new(0)),
    };
    tokio::spawn(async move { watch_vaults(service, status, &mut pending).await });
    Watcher {
        changes,
        observed,
        requests,
        actions: dispatched,
    }
}

async fn wait_for_update(observed: &mut watch::Receiver<Option<Vaults>>) {
    tokio::time::timeout(std::time::Duration::from_secs(2), observed.changed())
        .await
        .expect("timed out waiting for Plasma Vault")
        .expect("Plasma Vault watcher stopped");
}

async fn next_action(actions: &mut mpsc::UnboundedReceiver<VaultRequest>) -> VaultRequest {
    tokio::time::timeout(std::time::Duration::from_secs(2), actions.recv())
        .await
        .expect("timed out waiting for a vault action")
        .expect("Plasma Vault watcher stopped")
}
