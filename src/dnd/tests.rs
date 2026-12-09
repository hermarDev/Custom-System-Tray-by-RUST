use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use tokio::sync::{Notify, mpsc, watch};

use super::*;

#[derive(Default)]
struct FakeState {
    owner: Option<u64>,
    inhibited: bool,
    external_inhibited: bool,
    manual_until: Option<SystemTime>,
    snapshot_errors: usize,
    set_until_calls: Vec<Option<SystemTime>>,
    events: VecDeque<bool>,
}

#[derive(Clone, Default)]
struct FakeDnd {
    state: Arc<Mutex<FakeState>>,
    notify: Arc<Notify>,
}

impl FakeDnd {
    fn set_snapshot(&self, owner: Option<u64>, inhibited: bool, manual_until: Option<SystemTime>) {
        {
            let mut state = self.state.lock().unwrap();
            state.owner = owner;
            state.inhibited = inhibited;
            state.manual_until = manual_until;
            state.events.push_back(true);
        }
        self.notify.notify_one();
    }
}

impl DndAdapter for FakeDnd {
    type Owner = u64;

    async fn snapshot(&mut self) -> zbus::Result<Option<(Self::Owner, DndSnapshot)>> {
        let mut state = self.state.lock().unwrap();
        if state.snapshot_errors > 0 {
            state.snapshot_errors -= 1;
            return Err(zbus::Error::Failure("transient".into()));
        }
        Ok(state.owner.map(|owner| {
            (
                owner,
                DndSnapshot {
                    inhibited: state.inhibited,
                    manual_until: state.manual_until,
                },
            )
        }))
    }

    async fn changed(&mut self) -> bool {
        loop {
            if let Some(event) = self.state.lock().unwrap().events.pop_front() {
                return event;
            }
            self.notify.notified().await;
        }
    }

    async fn set_manual_until(&mut self, until: Option<SystemTime>) -> bool {
        let mut state = self.state.lock().unwrap();
        state.set_until_calls.push(until);
        state.manual_until = until;
        state.inhibited = state.external_inhibited || until.is_some();
        true
    }
}

#[tokio::test]
async fn hydrates_effective_inhibition_and_distinguishes_manual_from_external() {
    let future = SystemTime::now() + Duration::from_secs(3600);
    let past = SystemTime::now() - Duration::from_secs(60);

    let fake = FakeDnd::default();
    {
        let mut state = fake.state.lock().unwrap();
        state.owner = Some(1);
        state.inhibited = false;
        state.manual_until = None;
    }

    let (cmd_tx, mut cmd_rx) = mpsc::channel(4);
    let (status_tx, mut status_rx) = watch::channel(DndStatus::default());
    let task = tokio::spawn({
        let fake = fake.clone();
        async move { watch_dnd(fake, &mut cmd_rx, &status_tx).await }
    });

    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: false,
            manual: false,
        }
    );

    // External/automatic inhibition without Until -> inhibited = true, manual = false.
    fake.set_snapshot(Some(1), true, None);
    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: false,
        }
    );

    // Manual Until in future -> manual = true.
    fake.set_snapshot(Some(1), true, Some(future));
    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: true,
        }
    );

    // Expired Until in past -> manual = false.
    fake.set_snapshot(Some(1), true, Some(past));
    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: false,
        }
    );

    drop(cmd_tx);
    task.await.unwrap();
}

#[tokio::test]
async fn toggles_manual_until_and_preserves_external_inhibition() {
    let fake = FakeDnd::default();
    {
        let mut state = fake.state.lock().unwrap();
        state.owner = Some(1);
        state.inhibited = true;
        state.external_inhibited = true;
        state.manual_until = None;
    }

    let (cmd_tx, mut cmd_rx) = mpsc::channel(4);
    let (status_tx, mut status_rx) = watch::channel(DndStatus::default());
    let task = tokio::spawn({
        let fake = fake.clone();
        async move { watch_dnd(fake, &mut cmd_rx, &status_tx).await }
    });

    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: false,
        }
    );

    // Toggle on manual DND while external inhibition is active.
    cmd_tx.send(()).await.unwrap();
    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: true,
        }
    );

    // Toggle off manual DND; external inhibition remains active.
    cmd_tx.send(()).await.unwrap();
    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: false,
        }
    );

    let calls = fake.state.lock().unwrap().set_until_calls.clone();
    assert_eq!(calls.len(), 2);
    assert!(calls[0].is_some());
    assert!(calls[1].is_none());

    drop(cmd_tx);
    task.await.unwrap();
}

#[tokio::test]
async fn hides_on_service_loss_ignores_offline_toggle_and_rehydrates() {
    let future = SystemTime::now() + Duration::from_secs(3600);
    let fake = FakeDnd::default();
    {
        let mut state = fake.state.lock().unwrap();
        state.owner = Some(1);
        state.inhibited = true;
        state.manual_until = Some(future);
    }

    let (cmd_tx, mut cmd_rx) = mpsc::channel(4);
    let (status_tx, mut status_rx) = watch::channel(DndStatus::default());
    let task = tokio::spawn({
        let fake = fake.clone();
        async move { watch_dnd(fake, &mut cmd_rx, &status_tx).await }
    });

    status_rx.changed().await.unwrap();
    assert!(status_rx.borrow().available);

    fake.set_snapshot(None, false, None);
    status_rx.changed().await.unwrap();
    assert_eq!(*status_rx.borrow(), DndStatus::default());

    cmd_tx.send(()).await.unwrap();
    tokio::task::yield_now().await;
    assert!(fake.state.lock().unwrap().set_until_calls.is_empty());

    fake.set_snapshot(Some(2), false, None);
    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: false,
            manual: false,
        }
    );

    drop(cmd_tx);
    task.await.unwrap();
}

#[tokio::test]
async fn recovers_from_failed_snapshot_without_waiting_for_signal() {
    let fake = FakeDnd::default();
    {
        let mut state = fake.state.lock().unwrap();
        state.owner = Some(1);
        state.inhibited = true;
        state.snapshot_errors = 1;
    }

    let (cmd_tx, mut cmd_rx) = mpsc::channel(4);
    let (status_tx, mut status_rx) = watch::channel(DndStatus::default());
    let task = tokio::spawn({
        let fake = fake.clone();
        async move { watch_dnd(fake, &mut cmd_rx, &status_tx).await }
    });

    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: false,
        }
    );

    drop(cmd_tx);
    task.await.unwrap();
}

#[test]
fn parses_and_formats_plasmanotifyrc_until_timestamps() {
    let sample = "\
[Notifications]
PopupPosition=TopRight

[DoNotDisturb]
Until=2026-12-09T06:00:00Z
WhenFullscreen=true
";
    let parsed = parse_plasmanotifyrc_until(sample).expect("valid Until");
    assert_eq!(format_until_iso8601(parsed), "2026-12-09T06:00:00Z");

    let with_offset = "[DoNotDisturb]\nUntil=2026-12-09T08:00:00+02:00\n";
    assert_eq!(parse_plasmanotifyrc_until(with_offset), Some(parsed));

    let empty = "[DoNotDisturb]\nUntil=\n";
    assert_eq!(parse_plasmanotifyrc_until(empty), None);

    let other_section = "[Other]\nUntil=2026-12-09T06:00:00Z\n";
    assert_eq!(parse_plasmanotifyrc_until(other_section), None);
}

#[tokio::test]
async fn refreshes_when_manual_until_expires_while_inhibited_remains_true() {
    let soon = SystemTime::now() + Duration::from_millis(40);
    let fake = FakeDnd::default();
    {
        let mut state = fake.state.lock().unwrap();
        state.owner = Some(1);
        state.inhibited = true;
        state.external_inhibited = true;
        state.manual_until = Some(soon);
    }

    let (cmd_tx, mut cmd_rx) = mpsc::channel(4);
    let (status_tx, mut status_rx) = watch::channel(DndStatus::default());
    let task = tokio::spawn({
        let fake = fake.clone();
        async move { watch_dnd(fake, &mut cmd_rx, &status_tx).await }
    });

    status_rx.changed().await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: true,
        }
    );

    // Without any D-Bus PropertiesChanged signal, watch_dnd wakes when `Until` expires.
    tokio::time::timeout(Duration::from_secs(1), status_rx.changed())
        .await
        .expect("expiry wakeup")
        .unwrap();
    assert_eq!(
        *status_rx.borrow(),
        DndStatus {
            available: true,
            inhibited: true,
            manual: false,
        }
    );

    drop(cmd_tx);
    task.await.unwrap();
}
