#[cfg(feature = "qt-plugin")]
pub(crate) mod ppd;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use tokio::sync::watch;
use zbus::zvariant::OwnedValue;

type Properties = HashMap<String, OwnedValue>;
type ProfileEntries = Vec<Properties>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Profile {
    PowerSaver,
    Balanced,
    Performance,
}

impl Profile {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::PowerSaver, Self::Balanced, Self::Performance]
            .into_iter()
            .find(|profile| profile.name() == name)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::PowerSaver => "power-saver",
            Self::Balanced => "balanced",
            Self::Performance => "performance",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PowerProfile {
    pub active: Profile,
    pub available: Vec<Profile>,
    pub degraded: String,
    pub has_holds: bool,
}

impl PowerProfile {
    fn from_properties(mut properties: Properties) -> Option<Self> {
        let active = Profile::from_name(properties.get("ActiveProfile")?.try_into().ok()?)?;
        let available: Vec<_> = ProfileEntries::try_from(properties.remove("Profiles")?)
            .ok()?
            .iter()
            .filter_map(|entry| Profile::from_name(entry.get("Profile")?.try_into().ok()?))
            .collect();
        if available.is_empty() {
            return None;
        }

        let degraded = properties
            .remove("PerformanceDegraded")
            .and_then(|value| String::try_from(value).ok())
            .unwrap_or_default();
        let has_holds = properties
            .remove("ActiveProfileHolds")
            .and_then(|value| ProfileEntries::try_from(value).ok())
            .is_some_and(|holds| !holds.is_empty());
        Some(Self {
            active,
            available,
            degraded,
            has_holds,
        })
    }
}

pub(crate) trait PowerProfiles {
    async fn snapshot(&mut self) -> Option<Properties>;
    async fn changed(&mut self) -> bool;
    async fn set_active_profile(&mut self, profile: Profile);
}

pub(crate) async fn watch_power_profiles(
    mut service: impl PowerProfiles,
    status: watch::Sender<Option<PowerProfile>>,
    commands: &mut watch::Receiver<Option<Profile>>,
) {
    loop {
        let profile = service
            .snapshot()
            .await
            .and_then(PowerProfile::from_properties);
        status.send_if_modified(|current| {
            if *current == profile {
                return false;
            }
            *current = profile;
            true
        });
        let watching = tokio::select! {
            changed = service.changed() => changed,
            Ok(()) = commands.changed() => {
                let requested = *commands.borrow_and_update();
                let supported = requested.filter(|profile| {
                    status.borrow().as_ref().is_some_and(|current| {
                        current.active != *profile && current.available.contains(profile)
                    })
                });
                if let Some(profile) = supported {
                    service.set_active_profile(profile).await;
                }
                true
            }
        };
        if !watching {
            status.send_if_modified(|current| current.take().is_some());
            break;
        }
    }
}
