use std::{
    collections::VecDeque,
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::sync::{Notify, mpsc, watch};

use super::{
    Capability, PowerActionBackend, PowerActionCapabilities, PowerActionCommand, PowerActions,
    watch_power_actions,
};

const TEST_TIMEOUT: Duration = Duration::from_secs(5);

async fn wait<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(TEST_TIMEOUT, future)
        .await
        .expect("power_action test timed out")
}

struct FakeState {
    snapshot: Option<PowerActionCapabilities>,
    snapshot_errors: usize,
    suspend_powerdevil_ok: bool,
    hibernate_powerdevil_ok: bool,
    events: VecDeque<bool>,
}

#[derive(Clone)]
struct FakePowerActionBackend {
    state: Arc<Mutex<FakeState>>,
    notify: Arc<Notify>,
    calls: mpsc::UnboundedSender<&'static str>,
}

impl FakePowerActionBackend {
    fn new(
        initial: Option<PowerActionCapabilities>,
    ) -> (Self, mpsc::UnboundedReceiver<&'static str>) {
        let (calls_tx, calls_rx) = mpsc::unbounded_channel();
        (
            Self {
                state: Arc::new(Mutex::new(FakeState {
                    snapshot: initial,
                    snapshot_errors: 0,
                    suspend_powerdevil_ok: true,
                    hibernate_powerdevil_ok: true,
                    events: VecDeque::new(),
                })),
                notify: Arc::new(Notify::new()),
                calls: calls_tx,
            },
            calls_rx,
        )
    }

    fn set_snapshot(&self, snapshot: Option<PowerActionCapabilities>) {
        {
            let mut state = self.state.lock().unwrap();
            state.snapshot = snapshot;
            state.events.push_back(true);
        }
        self.notify.notify_one();
    }

    fn stop(&self) {
        {
            let mut state = self.state.lock().unwrap();
            state.events.push_back(false);
        }
        self.notify.notify_one();
    }
}

impl PowerActionBackend for FakePowerActionBackend {
    async fn snapshot(&mut self) -> zbus::Result<Option<PowerActionCapabilities>> {
        let mut state = self.state.lock().unwrap();
        if state.snapshot_errors > 0 {
            state.snapshot_errors -= 1;
            return Err(zbus::Error::Failure("transient".into()));
        }
        Ok(state.snapshot)
    }

    async fn changed(&mut self) -> bool {
        loop {
            if let Some(event) = self.state.lock().unwrap().events.pop_front() {
                return event;
            }
            self.notify.notified().await;
        }
    }

    async fn lock(&mut self) {
        let _ = self.calls.send("lock");
    }

    async fn suspend_powerdevil(&mut self) -> bool {
        let _ = self.calls.send("suspend_powerdevil");
        self.state.lock().unwrap().suspend_powerdevil_ok
    }

    async fn suspend_login1(&mut self) {
        let _ = self.calls.send("suspend_login1");
    }

    async fn hibernate_powerdevil(&mut self) -> bool {
        let _ = self.calls.send("hibernate_powerdevil");
        self.state.lock().unwrap().hibernate_powerdevil_ok
    }

    async fn hibernate_login1(&mut self) {
        let _ = self.calls.send("hibernate_login1");
    }

    async fn power_off(&mut self) {
        let _ = self.calls.send("power_off");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn can_capabilities_map_four_states_to_visibility() {
    let (backend, _calls_rx) = FakePowerActionBackend::new(Some(PowerActionCapabilities {
        screen_saver_available: true,
        can_suspend: Capability::Yes,
        can_hibernate: Capability::Na,
        can_power_off: Capability::Challenge,
    }));

    let (status_tx, mut status_rx) = watch::channel(PowerActions::default());
    let (_cmd_tx, mut cmd_rx) = mpsc::channel(4);

    let watcher = tokio::spawn({
        let backend = backend.clone();
        async move { watch_power_actions(backend, &mut cmd_rx, &status_tx).await }
    });

    wait(status_rx.changed()).await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        PowerActions {
            available: true,
            can_lock: true,
            can_suspend: true,
            can_hibernate: false,
            can_power_off: true,
        }
    );

    backend.set_snapshot(Some(PowerActionCapabilities {
        screen_saver_available: false,
        can_suspend: Capability::No,
        can_hibernate: Capability::Challenge,
        can_power_off: Capability::Na,
    }));
    wait(status_rx.changed()).await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        PowerActions {
            available: true,
            can_lock: false,
            can_suspend: false,
            can_hibernate: true,
            can_power_off: false,
        }
    );

    backend.set_snapshot(None);
    wait(status_rx.changed()).await.unwrap();
    assert_eq!(*status_rx.borrow(), PowerActions::default());

    backend.stop();
    wait(watcher).await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn dispatches_lock_powerdevil_sleep_hibernate_and_logout_prompt() {
    let (backend, mut calls_rx) = FakePowerActionBackend::new(Some(PowerActionCapabilities {
        screen_saver_available: true,
        can_suspend: Capability::Yes,
        can_hibernate: Capability::Challenge,
        can_power_off: Capability::Yes,
    }));

    let (status_tx, mut status_rx) = watch::channel(PowerActions::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let watcher = tokio::spawn({
        let backend = backend.clone();
        async move { watch_power_actions(backend, &mut cmd_rx, &status_tx).await }
    });

    wait(status_rx.changed()).await.unwrap();

    wait(cmd_tx.send(PowerActionCommand::Lock)).await.unwrap();
    assert_eq!(wait(calls_rx.recv()).await, Some("lock"));

    wait(cmd_tx.send(PowerActionCommand::Suspend))
        .await
        .unwrap();
    assert_eq!(wait(calls_rx.recv()).await, Some("suspend_powerdevil"));

    wait(cmd_tx.send(PowerActionCommand::Hibernate))
        .await
        .unwrap();
    assert_eq!(wait(calls_rx.recv()).await, Some("hibernate_powerdevil"));

    wait(cmd_tx.send(PowerActionCommand::PowerOff))
        .await
        .unwrap();
    assert_eq!(wait(calls_rx.recv()).await, Some("power_off"));

    assert!(calls_rx.try_recv().is_err());

    drop(cmd_tx);
    wait(watcher).await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn sleep_and_hibernate_fall_back_to_login1_when_powerdevil_fails() {
    let (backend, mut calls_rx) = FakePowerActionBackend::new(Some(PowerActionCapabilities {
        screen_saver_available: false,
        can_suspend: Capability::Yes,
        can_hibernate: Capability::Yes,
        can_power_off: Capability::No,
    }));
    {
        let mut state = backend.state.lock().unwrap();
        state.suspend_powerdevil_ok = false;
        state.hibernate_powerdevil_ok = false;
    }

    let (status_tx, mut status_rx) = watch::channel(PowerActions::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let watcher = tokio::spawn({
        let backend = backend.clone();
        async move { watch_power_actions(backend, &mut cmd_rx, &status_tx).await }
    });

    wait(status_rx.changed()).await.unwrap();

    wait(cmd_tx.send(PowerActionCommand::Suspend))
        .await
        .unwrap();
    assert_eq!(wait(calls_rx.recv()).await, Some("suspend_powerdevil"));
    assert_eq!(wait(calls_rx.recv()).await, Some("suspend_login1"));

    wait(cmd_tx.send(PowerActionCommand::Hibernate))
        .await
        .unwrap();
    assert_eq!(wait(calls_rx.recv()).await, Some("hibernate_powerdevil"));
    assert_eq!(wait(calls_rx.recv()).await, Some("hibernate_login1"));

    // Unavailable Lock and PowerOff commands are ignored.
    wait(cmd_tx.send(PowerActionCommand::Lock)).await.unwrap();
    wait(cmd_tx.send(PowerActionCommand::PowerOff))
        .await
        .unwrap();
    tokio::task::yield_now().await;
    assert!(calls_rx.try_recv().is_err());

    drop(cmd_tx);
    wait(watcher).await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn recovers_from_failed_snapshot_without_waiting_for_signal() {
    let (backend, _calls_rx) = FakePowerActionBackend::new(Some(PowerActionCapabilities {
        screen_saver_available: true,
        can_suspend: Capability::Yes,
        can_hibernate: Capability::No,
        can_power_off: Capability::Yes,
    }));
    backend.state.lock().unwrap().snapshot_errors = 1;

    let (status_tx, mut status_rx) = watch::channel(PowerActions::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(4);

    let watcher = tokio::spawn({
        let backend = backend.clone();
        async move { watch_power_actions(backend, &mut cmd_rx, &status_tx).await }
    });

    wait(status_rx.changed()).await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        PowerActions {
            available: true,
            can_lock: true,
            can_suspend: true,
            can_hibernate: false,
            can_power_off: true,
        }
    );

    drop(cmd_tx);
    wait(watcher).await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn hides_on_service_loss_ignores_offline_commands_and_rehydrates() {
    let (backend, mut calls_rx) = FakePowerActionBackend::new(Some(PowerActionCapabilities {
        screen_saver_available: true,
        can_suspend: Capability::Yes,
        can_hibernate: Capability::No,
        can_power_off: Capability::Challenge,
    }));

    let (status_tx, mut status_rx) = watch::channel(PowerActions::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(8);

    let watcher = tokio::spawn({
        let backend = backend.clone();
        async move { watch_power_actions(backend, &mut cmd_rx, &status_tx).await }
    });

    wait(status_rx.changed()).await.unwrap();
    assert!(status_rx.borrow().available);

    backend.set_snapshot(None);
    wait(status_rx.changed()).await.unwrap();
    assert_eq!(*status_rx.borrow(), PowerActions::default());

    wait(cmd_tx.send(PowerActionCommand::Lock)).await.unwrap();
    wait(cmd_tx.send(PowerActionCommand::Suspend))
        .await
        .unwrap();
    wait(cmd_tx.send(PowerActionCommand::PowerOff))
        .await
        .unwrap();
    tokio::task::yield_now().await;
    assert!(calls_rx.try_recv().is_err());

    backend.set_snapshot(Some(PowerActionCapabilities {
        screen_saver_available: false,
        can_suspend: Capability::No,
        can_hibernate: Capability::Yes,
        can_power_off: Capability::Yes,
    }));
    wait(status_rx.changed()).await.unwrap();
    assert_eq!(
        *status_rx.borrow(),
        PowerActions {
            available: true,
            can_lock: false,
            can_suspend: false,
            can_hibernate: true,
            can_power_off: true,
        }
    );

    drop(cmd_tx);
    wait(watcher).await.unwrap();
}
