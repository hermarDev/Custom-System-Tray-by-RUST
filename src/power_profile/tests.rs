use std::{collections::HashMap, time::Duration};

use tokio::sync::{mpsc, watch};
use zbus::zvariant::{OwnedValue, Str};

use super::{PowerProfiles, Profile, Properties, watch_power_profiles};

struct FakePowerProfiles {
    current: Option<Properties>,
    changes: mpsc::Receiver<Option<Properties>>,
}

impl PowerProfiles for FakePowerProfiles {
    async fn snapshot(&mut self) -> Option<Properties> {
        self.current.clone()
    }

    async fn changed(&mut self) -> bool {
        if let Some(properties) = self.changes.recv().await {
            self.current = properties;
            true
        } else {
            false
        }
    }

    async fn set_active_profile(&mut self, profile: Profile) {
        if let Some(properties) = &mut self.current {
            properties.insert("ActiveProfile".into(), Str::from(profile.name()).into());
        }
    }
}

#[tokio::test]
async fn hydrates_available_profiles_degradation_and_holds() {
    let (_changes, _requests, mut observed) =
        watch_service(Some(properties("performance", "lap-detected", true)));

    wait_for_update(&mut observed).await;
    let status = observed.borrow();
    let profile = status.as_ref().unwrap();
    assert_eq!(profile.active, Profile::Performance);
    assert_eq!(
        profile.available,
        [Profile::PowerSaver, Profile::Balanced, Profile::Performance]
    );
    assert_eq!(profile.degraded, "lap-detected");
    assert!(profile.has_holds);
}

#[tokio::test]
async fn switches_to_a_requested_profile_and_observes_the_daemon_state() {
    let (_changes, requests, mut observed) = watch_service(Some(properties("balanced", "", false)));

    wait_for_update(&mut observed).await;
    assert_eq!(
        observed.borrow().as_ref().unwrap().active,
        Profile::Balanced
    );

    requests.send(Some(Profile::PowerSaver)).unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(
        observed.borrow().as_ref().unwrap().active,
        Profile::PowerSaver
    );

    requests.send(Some(Profile::Performance)).unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(
        observed.borrow().as_ref().unwrap().active,
        Profile::Performance
    );
}

#[tokio::test]
async fn updates_changed_properties_and_recovers_after_service_loss() {
    let (changes, _requests, mut observed) = watch_service(None);
    assert!(observed.borrow().is_none());

    changes
        .send(Some(properties("performance", "lap-detected", true)))
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().as_ref().unwrap().has_holds);

    changes
        .send(Some(properties("power-saver", "", false)))
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    {
        let status = observed.borrow();
        let profile = status.as_ref().unwrap();
        assert_eq!(profile.active, Profile::PowerSaver);
        assert_eq!(profile.degraded, "");
        assert!(!profile.has_holds);
    }

    changes.send(None).await.unwrap();
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().is_none());

    changes
        .send(Some(properties("balanced", "", false)))
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(
        observed.borrow().as_ref().unwrap().active,
        Profile::Balanced
    );
}

type ServiceHarness = (
    mpsc::Sender<Option<Properties>>,
    watch::Sender<Option<Profile>>,
    watch::Receiver<Option<super::PowerProfile>>,
);

fn watch_service(current: Option<Properties>) -> ServiceHarness {
    let (changes, events) = mpsc::channel(1);
    let (status, observed) = watch::channel(None);
    let (requests, mut commands) = watch::channel(None);
    tokio::spawn(async move {
        watch_power_profiles(
            FakePowerProfiles {
                current,
                changes: events,
            },
            status,
            &mut commands,
        )
        .await;
    });

    (changes, requests, observed)
}

fn properties(active: &str, degraded: &str, held: bool) -> Properties {
    let profiles: Vec<HashMap<&str, OwnedValue>> = ["power-saver", "balanced", "performance"]
        .into_iter()
        .map(|name| HashMap::from([("Profile", Str::from(name).into())]))
        .collect();
    let mut holds = Vec::<HashMap<&str, OwnedValue>>::new();
    if held {
        holds.push(HashMap::from([
            ("ApplicationId", Str::from("dev.example.Editor").into()),
            ("Profile", Str::from("performance").into()),
            ("Reason", Str::from("Rendering").into()),
        ]));
    }
    HashMap::from([
        ("ActiveProfile".into(), Str::from(active).into()),
        ("Profiles".into(), array_value(profiles)),
        ("PerformanceDegraded".into(), Str::from(degraded).into()),
        ("ActiveProfileHolds".into(), array_value(holds)),
    ])
}

fn array_value(value: Vec<HashMap<&str, OwnedValue>>) -> OwnedValue {
    OwnedValue::try_from(zbus::zvariant::Array::from(value)).unwrap()
}

async fn wait_for_update<T>(observed: &mut watch::Receiver<T>) {
    tokio::time::timeout(Duration::from_secs(2), observed.changed())
        .await
        .expect("timed out waiting for Power Profile")
        .expect("Power Profile watcher stopped");
}
