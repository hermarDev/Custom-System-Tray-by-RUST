#[cfg(feature = "qt-plugin")]
pub(crate) mod powerdevil;
#[cfg(test)]
mod tests;

use tokio::sync::{mpsc, watch};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Display {
    pub id: String,
    pub label: String,
    pub is_internal: bool,
    pub brightness: i32,
    pub maximum: i32,
}

pub(crate) trait ScreenBrightness {
    async fn snapshot(&mut self) -> Vec<Display>;
    async fn changed(&mut self) -> bool;
    async fn set_brightness(&mut self, id: &str, brightness: i32, show_indicator: bool) -> bool;
}

pub(crate) enum Command {
    Set { id: String, brightness: i32 },
    StepPrimary(i32),
}

impl Command {
    fn target(self, displays: &mut [Display]) -> Option<(&mut Display, i32, bool)> {
        match self {
            Self::Set { id, brightness } => {
                let display = displays.iter_mut().find(|display| display.id == id)?;
                let brightness = brightness.clamp(0, display.maximum);
                Some((display, brightness, false))
            }
            Self::StepPrimary(steps) => {
                let primary = displays
                    .iter()
                    .position(|display| display.is_internal)
                    .unwrap_or(0);
                let display = displays.get_mut(primary)?;
                let maximum = i64::from(display.maximum);
                let step = ((maximum + 10) / 20).max(1);
                let brightness = i64::from(display.brightness) + i64::from(steps) * step;
                Some((display, brightness.clamp(0, maximum) as i32, true))
            }
        }
    }
}

pub(crate) async fn watch_brightness(
    mut device: impl ScreenBrightness,
    status: watch::Sender<Vec<Display>>,
    commands: &mut mpsc::Receiver<Command>,
) {
    let mut displays = controllable_displays(&mut device).await;
    loop {
        publish(&status, &displays);
        tokio::select! {
            biased;
            changed = device.changed() => {
                if !changed {
                    break;
                }
                displays = controllable_displays(&mut device).await;
            }
            command = commands.recv() => {
                let Some(command) = command else { break };
                if let Some((display, brightness, show_indicator)) = command.target(&mut displays)
                    && brightness != display.brightness
                {
                    if device.set_brightness(&display.id, brightness, show_indicator).await {
                        display.brightness = brightness;
                    } else {
                        displays = controllable_displays(&mut device).await;
                        status.send_replace(displays.clone());
                    }
                }
            }
        }
    }
    publish(&status, &[]);
}

async fn controllable_displays(device: &mut impl ScreenBrightness) -> Vec<Display> {
    let mut displays = device.snapshot().await;
    displays.retain(|display| display.maximum > 0);
    for display in &mut displays {
        display.brightness = display.brightness.clamp(0, display.maximum);
    }
    displays
}

fn publish(status: &watch::Sender<Vec<Display>>, displays: &[Display]) {
    status.send_if_modified(|current| {
        if *current == displays {
            return false;
        }
        *current = displays.to_vec();
        true
    });
}
