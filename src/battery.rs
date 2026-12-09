#[cfg(feature = "qt-plugin")]
pub(crate) mod upower;

use std::collections::HashMap;

use tokio::sync::watch;
use zbus::zvariant::OwnedValue;

type Properties = HashMap<String, OwnedValue>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BatteryState {
    #[default]
    Unknown,
    Charging,
    Discharging,
    Empty,
    FullyCharged,
    PendingCharge,
    PendingDischarge,
}

impl BatteryState {
    fn from_upower(value: u32) -> Self {
        match value {
            1 => Self::Charging,
            2 => Self::Discharging,
            3 => Self::Empty,
            4 => Self::FullyCharged,
            5 => Self::PendingCharge,
            6 => Self::PendingDischarge,
            _ => Self::Unknown,
        }
    }

    pub(crate) fn is_charging(self) -> bool {
        self == Self::Charging
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Charging => "Charging",
            Self::Discharging => "Discharging",
            Self::Empty => "Empty",
            Self::FullyCharged => "Fully charged",
            Self::PendingCharge => "Waiting to charge",
            Self::PendingDischarge => "Waiting to discharge",
            Self::Unknown => "State unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Battery {
    pub percentage: i32,
    pub state: BatteryState,
    pub time_to_empty: i32,
    pub time_to_full: i32,
    pub icon_name: String,
}

impl Battery {
    fn from_properties(properties: Properties) -> Option<Self> {
        let present = bool::try_from(properties.get("IsPresent")?).ok()?;
        let kind = u32::try_from(properties.get("Type")?).ok()?;
        let percentage = f64::try_from(properties.get("Percentage")?).ok()?;
        if !present || !matches!(kind, 2 | 3) || !percentage.is_finite() {
            return None;
        }

        let percentage = percentage.clamp(0.0, 100.0).round() as i32;
        let seconds = |name| {
            properties
                .get(name)
                .and_then(|value| i64::try_from(value).ok())
                .unwrap_or_default()
                .clamp(0, i64::from(i32::MAX)) as i32
        };
        let state = properties
            .get("State")
            .and_then(|value| u32::try_from(value).ok())
            .map(BatteryState::from_upower)
            .unwrap_or_default();
        let icon_name = properties
            .get("IconName")
            .and_then(|value| <&str>::try_from(value).ok())
            .filter(|name| {
                !name.is_empty()
                    && name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            })
            .map(str::to_owned)
            .unwrap_or_else(|| {
                let level = (percentage + 5) / 10 * 10;
                let charging = if state.is_charging() { "-charging" } else { "" };
                format!("battery-{level:03}{charging}-symbolic")
            });

        Some(Self {
            percentage,
            state,
            time_to_empty: seconds("TimeToEmpty"),
            time_to_full: seconds("TimeToFull"),
            icon_name,
        })
    }
}

pub(crate) trait DisplayDevice {
    async fn snapshot(&mut self) -> Option<Properties>;
    async fn changed(&mut self) -> bool;
}

pub(crate) async fn watch_battery(
    mut device: impl DisplayDevice,
    status: watch::Sender<Option<Battery>>,
) {
    loop {
        let battery = device.snapshot().await.and_then(Battery::from_properties);
        status.send_if_modified(|current| {
            if *current == battery {
                return false;
            }
            *current = battery;
            true
        });
        if !device.changed().await {
            status.send_if_modified(|current| current.take().is_some());
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::{mpsc, watch};

    struct FakeDisplayDevice {
        initial: Option<Properties>,
        changes: mpsc::Receiver<Option<Properties>>,
    }

    impl DisplayDevice for FakeDisplayDevice {
        async fn snapshot(&mut self) -> Option<Properties> {
            self.initial.take()
        }

        async fn changed(&mut self) -> bool {
            if let Some(properties) = self.changes.recv().await {
                self.initial = properties;
                true
            } else {
                false
            }
        }
    }

    #[tokio::test]
    async fn hydrates_battery_status_from_display_device() {
        let (_changes, mut observed) = watch_display_device(Some(discharge_properties()));
        wait_for_update(&mut observed).await;
        assert_eq!(
            *observed.borrow(),
            Some(Battery {
                percentage: 64,
                state: BatteryState::Discharging,
                time_to_empty: 5400,
                time_to_full: 0,
                icon_name: "battery-good-symbolic".into(),
            })
        );
    }

    #[tokio::test]
    async fn refreshes_charge_state_when_display_properties_change() {
        let (changes, mut observed) = watch_display_device(Some(discharge_properties()));
        wait_for_update(&mut observed).await;

        let mut charging = discharge_properties();
        charging.insert("Percentage".into(), 68.0_f64.into());
        charging.insert("State".into(), 1_u32.into());
        charging.insert("TimeToEmpty".into(), 0_i64.into());
        charging.insert("TimeToFull".into(), 2700_i64.into());
        changes.send(Some(charging)).await.unwrap();
        wait_for_update(&mut observed).await;

        let actual = observed.borrow();
        let battery = actual.as_ref().unwrap();
        assert_eq!(battery.percentage, 68);
        assert_eq!(battery.state, BatteryState::Charging);
        assert!(battery.state.is_charging());
        assert_eq!(battery.state.label(), "Charging");
        assert_eq!(battery.time_to_empty, 0);
        assert_eq!(battery.time_to_full, 2700);
    }

    #[tokio::test]
    async fn hides_unavailable_battery_and_recovers_when_upower_returns() {
        let (changes, mut observed) = watch_display_device(None);
        assert!(observed.borrow().is_none());

        changes.send(Some(discharge_properties())).await.unwrap();
        wait_for_update(&mut observed).await;
        assert!(observed.borrow().is_some());

        let mut no_battery = discharge_properties();
        no_battery.insert("IsPresent".into(), false.into());
        changes.send(Some(no_battery)).await.unwrap();
        wait_for_update(&mut observed).await;
        assert!(observed.borrow().is_none());

        changes.send(Some(discharge_properties())).await.unwrap();
        wait_for_update(&mut observed).await;
        assert!(observed.borrow().is_some());

        changes.send(None).await.unwrap();
        wait_for_update(&mut observed).await;
        assert!(observed.borrow().is_none());

        changes.send(Some(discharge_properties())).await.unwrap();
        wait_for_update(&mut observed).await;
        assert!(observed.borrow().is_some());

        drop(changes);
        wait_for_update(&mut observed).await;
        assert!(observed.borrow().is_none());
    }

    #[tokio::test]
    async fn uses_a_breeze_charge_icon_when_upower_has_no_usable_icon() {
        let mut properties = discharge_properties();
        properties.insert("Percentage".into(), 68.0_f64.into());
        properties.insert("State".into(), 1_u32.into());
        properties.insert(
            "IconName".into(),
            zbus::zvariant::Str::from("file:///tmp/invalid.svg").into(),
        );
        let (_changes, mut observed) = watch_display_device(Some(properties));
        wait_for_update(&mut observed).await;
        assert_eq!(
            observed.borrow().as_ref().unwrap().icon_name,
            "battery-070-charging-symbolic"
        );
    }

    fn watch_display_device(
        initial: Option<Properties>,
    ) -> (
        mpsc::Sender<Option<Properties>>,
        watch::Receiver<Option<Battery>>,
    ) {
        let (changes, rx) = mpsc::channel(1);
        let (status, observed) = watch::channel(None);
        tokio::spawn(watch_battery(
            FakeDisplayDevice {
                initial,
                changes: rx,
            },
            status,
        ));
        (changes, observed)
    }

    async fn wait_for_update(observed: &mut watch::Receiver<Option<Battery>>) {
        tokio::time::timeout(std::time::Duration::from_secs(2), observed.changed())
            .await
            .expect("timed out waiting for Battery")
            .expect("Battery watcher stopped");
    }

    fn discharge_properties() -> Properties {
        [
            ("IsPresent", true.into()),
            ("Type", 2_u32.into()),
            ("Percentage", 63.6_f64.into()),
            ("State", 2_u32.into()),
            ("TimeToEmpty", 5400_i64.into()),
            ("TimeToFull", 0_i64.into()),
            (
                "IconName",
                zbus::zvariant::Str::from("battery-good-symbolic").into(),
            ),
        ]
        .into_iter()
        .map(|(name, value)| (name.into(), value))
        .collect()
    }
}
