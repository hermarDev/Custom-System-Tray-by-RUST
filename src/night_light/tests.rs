use std::time::Duration;

use tokio::{
    sync::{mpsc, watch},
    task::JoinHandle,
    time::timeout,
};

use super::{NightLight, NightLightAdapter, Properties, watch_night_light};

type Snapshot = Option<(u32, Properties)>;

struct FakeKWin {
    snapshot: Snapshot,
    fail_first_snapshot: bool,
    changes: mpsc::Receiver<Snapshot>,
    releases: mpsc::UnboundedSender<(u32, u32)>,
}

impl NightLightAdapter for FakeKWin {
    type Owner = u32;

    async fn snapshot(&mut self) -> zbus::Result<Snapshot> {
        if std::mem::take(&mut self.fail_first_snapshot) {
            return Err(zbus::fdo::Error::Failed("Temporary property read failure".into()).into());
        }
        Ok(self.snapshot.clone())
    }

    async fn changed(&mut self) -> bool {
        if let Some(snapshot) = self.changes.recv().await {
            self.snapshot = snapshot;
            true
        } else {
            false
        }
    }

    async fn inhibit(&mut self, _owner: &u32) -> Option<u32> {
        if let Some((_, properties)) = &mut self.snapshot {
            properties.insert("inhibited".into(), true.into());
        }
        Some(42)
    }

    async fn uninhibit(&mut self, owner: &u32, cookie: u32) -> bool {
        let _ = self.releases.send((*owner, cookie));
        if let Some((active_owner, properties)) = &mut self.snapshot
            && active_owner == owner
        {
            properties.insert("inhibited".into(), false.into());
        }
        true
    }
}

struct Session {
    changes: mpsc::Sender<Snapshot>,
    commands: mpsc::Sender<()>,
    status: watch::Receiver<NightLight>,
    releases: mpsc::UnboundedReceiver<(u32, u32)>,
    task: JoinHandle<()>,
}

impl Session {
    fn start(snapshot: Snapshot) -> Self {
        Self::start_with_snapshot(snapshot, false)
    }

    fn start_with_snapshot(snapshot: Snapshot, fail_first_snapshot: bool) -> Self {
        let (changes, updates) = mpsc::channel(1);
        let (commands, mut requests) = mpsc::channel(1);
        let (publish, status) = watch::channel(NightLight::default());
        let (report_release, releases) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            watch_night_light(
                FakeKWin {
                    snapshot,
                    fail_first_snapshot,
                    changes: updates,
                    releases: report_release,
                },
                &mut requests,
                &publish,
            )
            .await;
        });
        Self {
            changes,
            commands,
            status,
            releases,
            task,
        }
    }

    async fn next(&mut self) -> NightLight {
        timeout(Duration::from_secs(4), self.status.changed())
            .await
            .expect("Night Light status did not update")
            .unwrap();
        *self.status.borrow_and_update()
    }
}

fn settings(available: bool, running: bool, temperature: u32) -> Properties {
    [
        ("available".into(), available.into()),
        ("enabled".into(), true.into()),
        ("running".into(), running.into()),
        ("inhibited".into(), false.into()),
        ("currentTemperature".into(), temperature.into()),
        ("targetTemperature".into(), 3800_u32.into()),
    ]
    .into()
}

#[tokio::test]
async fn publishes_initial_and_changed_kwin_properties() {
    let mut session = Session::start(Some((1, settings(true, false, 6500))));
    let initial = session.next().await;
    assert!(initial.available);
    assert!(initial.enabled);
    assert!(!initial.running);
    assert!(!initial.inhibited);
    assert_eq!(initial.current_temperature, 6500);
    assert_eq!(initial.target_temperature, 3800);

    let mut properties = settings(true, true, 4100);
    properties.insert("targetTemperature".into(), 4000_u32.into());
    session.changes.send(Some((1, properties))).await.unwrap();
    let changed = session.next().await;
    assert!(changed.running);
    assert_eq!(changed.current_temperature, 4100);
    assert_eq!(changed.target_temperature, 4000);
}

#[tokio::test]
async fn toggles_inhibition_and_returns_the_cookie_to_its_owner() {
    let mut session = Session::start(Some((1, settings(true, true, 4100))));
    assert!(!session.next().await.inhibited);

    session.commands.send(()).await.unwrap();
    let paused = session.next().await;
    assert!(paused.inhibited);
    assert!(paused.inhibition_held);

    session.commands.send(()).await.unwrap();
    let resumed = session.next().await;
    assert!(!resumed.inhibited);
    assert!(!resumed.inhibition_held);
    assert_eq!(session.releases.try_recv().unwrap(), (1, 42));
}

#[tokio::test]
async fn releases_an_active_cookie_when_the_controller_is_destroyed() {
    let mut session = Session::start(Some((2, settings(true, true, 4100))));
    session.next().await;
    session.commands.send(()).await.unwrap();
    assert!(session.next().await.inhibition_held);

    drop(session.commands);
    timeout(Duration::from_secs(2), session.task)
        .await
        .expect("Night Light task did not stop")
        .unwrap();
    assert_eq!(session.releases.try_recv().unwrap(), (2, 42));
}

#[tokio::test]
async fn hides_without_kwin_and_rehydrates_with_the_replacement_owner() {
    let mut session = Session::start(Some((1, settings(true, true, 4100))));
    assert!(session.next().await.available);
    session.commands.send(()).await.unwrap();
    assert!(session.next().await.inhibition_held);

    session.changes.send(None).await.unwrap();
    assert!(!session.next().await.available);
    assert_eq!(session.releases.try_recv().unwrap(), (1, 42));

    session
        .changes
        .send(Some((2, settings(false, false, 6500))))
        .await
        .unwrap();
    assert!(!session.next().await.available);

    session
        .changes
        .send(Some((2, settings(true, false, 6500))))
        .await
        .unwrap();
    let replacement = session.next().await;
    assert!(replacement.available);
    assert!(!replacement.inhibition_held);
    session.commands.send(()).await.unwrap();
    assert!(session.next().await.inhibition_held);
}

#[tokio::test]
async fn recovers_from_a_failed_snapshot_without_waiting_for_a_kwin_signal() {
    let mut session = Session::start_with_snapshot(Some((1, settings(true, true, 4100))), true);
    let recovered = session.next().await;
    assert!(recovered.available);
    assert_eq!(recovered.current_temperature, 4100);
}
