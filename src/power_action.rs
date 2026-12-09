#[cfg(feature = "qt-plugin")]
pub(crate) mod system;

use std::time::Duration;

use tokio::sync::{mpsc, watch};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PowerActions {
    pub available: bool,
    pub can_lock: bool,
    pub can_suspend: bool,
    pub can_hibernate: bool,
    pub can_power_off: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PowerActionCommand {
    Lock,
    Suspend,
    Hibernate,
    PowerOff,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PowerActionCapabilities {
    pub screen_saver_available: bool,
    pub can_suspend: String,
    pub can_hibernate: String,
    pub can_power_off: String,
}

pub(crate) trait PowerActionBackend {
    async fn snapshot(&mut self) -> zbus::Result<Option<PowerActionCapabilities>>;
    async fn changed(&mut self) -> bool;
    async fn lock(&mut self);
    async fn suspend_powerdevil(&mut self) -> bool;
    async fn suspend_login1(&mut self);
    async fn hibernate_powerdevil(&mut self) -> bool;
    async fn hibernate_login1(&mut self);
    async fn power_off(&mut self);
}

impl PowerActionCapabilities {
    pub(crate) fn into_actions(self) -> PowerActions {
        let can_lock = self.screen_saver_available;
        let can_suspend = is_available(&self.can_suspend);
        let can_hibernate = is_available(&self.can_hibernate);
        let can_power_off = is_available(&self.can_power_off);
        PowerActions {
            available: can_lock || can_suspend || can_hibernate || can_power_off,
            can_lock,
            can_suspend,
            can_hibernate,
            can_power_off,
        }
    }
}

fn is_available(capability: &str) -> bool {
    matches!(capability, "yes" | "challenge")
}

pub(crate) async fn watch_power_actions(
    mut backend: impl PowerActionBackend,
    commands: &mut mpsc::Receiver<PowerActionCommand>,
    status: &watch::Sender<PowerActions>,
) {
    while !commands.is_closed() {
        let snapshot = backend.snapshot().await;
        let retry_snapshot = snapshot.is_err();
        let next = snapshot
            .ok()
            .flatten()
            .map(PowerActionCapabilities::into_actions)
            .unwrap_or_default();
        publish(status, next);

        tokio::select! {
            biased;
            changed = backend.changed() => if !changed { break; },
            command = commands.recv() => {
                let Some(command) = command else {
                    break;
                };
                if !next.available {
                    continue;
                }
                match command {
                    PowerActionCommand::Lock if next.can_lock => backend.lock().await,
                    PowerActionCommand::Suspend if next.can_suspend => {
                        if !backend.suspend_powerdevil().await {
                            backend.suspend_login1().await;
                        }
                    }
                    PowerActionCommand::Hibernate if next.can_hibernate => {
                        if !backend.hibernate_powerdevil().await {
                            backend.hibernate_login1().await;
                        }
                    }
                    PowerActionCommand::PowerOff if next.can_power_off => backend.power_off().await,
                    _ => {}
                }
            }
            () = tokio::time::sleep(Duration::from_secs(2)), if retry_snapshot => {},
        }
    }
    publish(status, PowerActions::default());
}

fn publish(status: &watch::Sender<PowerActions>, next: PowerActions) {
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
