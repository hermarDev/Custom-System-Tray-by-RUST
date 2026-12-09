#[cfg(feature = "qt-plugin")]
pub(crate) mod kwin;

use std::{collections::HashMap, time::Duration};

use tokio::sync::{mpsc, watch};
use zbus::zvariant::OwnedValue;

type Properties = HashMap<String, OwnedValue>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NightLight {
    pub available: bool,
    pub enabled: bool,
    pub running: bool,
    pub inhibited: bool,
    pub inhibition_held: bool,
    pub current_temperature: u32,
    pub target_temperature: u32,
}

impl NightLight {
    fn from_properties(properties: &Properties) -> Option<Self> {
        let boolean = |name| bool::try_from(properties.get(name)?).ok();
        let temperature = |name| u32::try_from(properties.get(name)?).ok();
        Some(Self {
            available: boolean("available")?,
            enabled: boolean("enabled")?,
            running: boolean("running")?,
            inhibited: boolean("inhibited")?,
            inhibition_held: false,
            current_temperature: temperature("currentTemperature")?,
            target_temperature: temperature("targetTemperature")?,
        })
    }
}

pub(crate) trait NightLightAdapter {
    type Owner: Eq;

    async fn snapshot(&mut self) -> zbus::Result<Option<(Self::Owner, Properties)>>;
    async fn changed(&mut self) -> bool;
    async fn inhibit(&mut self, owner: &Self::Owner) -> Option<u32>;
    async fn uninhibit(&mut self, owner: &Self::Owner, cookie: u32) -> bool;
}

pub(crate) async fn watch_night_light(
    mut kwin: impl NightLightAdapter,
    commands: &mut mpsc::Receiver<()>,
    status: &watch::Sender<NightLight>,
) {
    let mut held: Option<(_, u32)> = None;
    while !commands.is_closed() {
        let snapshot = kwin.snapshot().await;
        let retry_snapshot = snapshot.is_err();
        let snapshot = snapshot.ok().flatten();
        if let Some((holder, cookie)) = &held
            && !retry_snapshot
            && snapshot.as_ref().is_none_or(|(owner, _)| owner != holder)
        {
            let released = kwin.uninhibit(holder, *cookie).await;
            held = None;
            if !released {
                // Disconnect so KWin releases the old sender's inhibition.
                break;
            }
        }
        let mut next = snapshot
            .as_ref()
            .and_then(|(_, properties)| NightLight::from_properties(properties))
            .unwrap_or_default();
        next.inhibition_held = snapshot.is_some() && held.is_some();
        publish(status, next);
        tokio::select! {
            biased;
            changed = kwin.changed() => if !changed { break; },
            command = commands.recv() => {
                if command.is_none() || commands.is_closed() {
                    break;
                }
                let Some((owner, _)) = snapshot.filter(|_| next.available) else {
                    continue;
                };
                if let Some((holder, cookie)) = held.take() {
                    if !kwin.uninhibit(&holder, cookie).await {
                        // Disconnect so KWin can release the cookie if the call failed.
                        break;
                    }
                } else if let Some(cookie) = kwin.inhibit(&owner).await {
                    held = Some((owner, cookie));
                } else {
                    break;
                }
            },
            () = tokio::time::sleep(Duration::from_secs(2)), if retry_snapshot => {},
        }
    }
    publish(status, NightLight::default());
    if let Some((owner, cookie)) = held {
        kwin.uninhibit(&owner, cookie).await;
    }
}

fn publish(status: &watch::Sender<NightLight>, next: NightLight) {
    status.send_if_modified(|current| {
        if *current == next {
            return false;
        }
        *current = next;
        true
    });
}

#[cfg(test)]
mod tests;
