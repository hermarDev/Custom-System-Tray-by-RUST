use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use tokio::sync::{mpsc, watch};

use crate::{
    night_light::NightLight,
    runtime::{background, watch_kwin},
};

#[cxx_qt::bridge]
mod ffi {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(bool, enabled, READ, NOTIFY = status_changed)]
        #[qproperty(bool, running, READ, NOTIFY = status_changed)]
        #[qproperty(bool, inhibited, READ, NOTIFY = status_changed)]
        #[qproperty(bool, inhibition_held, cxx_name = "inhibitionHeld", READ, NOTIFY = status_changed)]
        #[qproperty(u32, current_temperature, cxx_name = "currentTemperature", READ, NOTIFY = status_changed)]
        #[qproperty(u32, target_temperature, cxx_name = "targetTemperature", READ, NOTIFY = status_changed)]
        type NightLightController = super::NightLightControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut NightLightController>);

        #[qinvokable]
        #[cxx_name = "toggleInhibition"]
        fn toggle_inhibition(self: &NightLightController);
    }

    impl cxx_qt::Threading for NightLightController {}
    impl cxx_qt::Initialize for NightLightController {}
}

#[derive(Default)]
pub struct NightLightControllerRust {
    available: bool,
    enabled: bool,
    running: bool,
    inhibited: bool,
    inhibition_held: bool,
    current_temperature: u32,
    target_temperature: u32,
    // Dropping the sender lets the worker release this controller's inhibition.
    commands: Option<mpsc::Sender<()>>,
}

impl Initialize for ffi::NightLightController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let (commands, requests) = mpsc::channel(1);
        let (publish, mut status) = watch::channel(NightLight::default());

        self.as_mut().rust_mut().commands = Some(commands);
        background.runtime.spawn(watch_kwin(requests, publish));
        background.runtime.spawn(async move {
            while status.changed().await.is_ok() {
                let snapshot = *status.borrow_and_update();
                if qt_thread
                    .queue(move |controller| controller.apply(snapshot))
                    .is_err()
                {
                    break;
                }
            }
        });
    }
}

impl ffi::NightLightController {
    fn toggle_inhibition(&self) {
        let data = self.rust();
        if data.available
            && let Some(commands) = &data.commands
        {
            let _ = commands.try_send(());
        }
    }

    fn apply(mut self: Pin<&mut Self>, status: NightLight) {
        let mut data = self.as_mut().rust_mut();
        data.available = status.available;
        data.enabled = status.enabled;
        data.running = status.running;
        data.inhibited = status.inhibited;
        data.inhibition_held = status.inhibition_held;
        data.current_temperature = status.current_temperature;
        data.target_temperature = status.target_temperature;
        self.status_changed();
    }
}
