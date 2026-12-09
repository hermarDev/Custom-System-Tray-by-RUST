use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};

use crate::{
    airplane_mode::{AirplaneModeCommand, AirplaneModeState},
    runtime::{Subscription, background, spawn_watch},
};

#[cxx_qt::bridge]
mod ffi {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(bool, active, READ, NOTIFY = status_changed)]
        type AirplaneModeController = super::AirplaneModeControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut AirplaneModeController>);

        #[qinvokable]
        fn toggle(self: &AirplaneModeController);

        #[qinvokable]
        #[cxx_name = "setActive"]
        fn set_active(self: &AirplaneModeController, active: bool);
    }

    impl cxx_qt::Threading for AirplaneModeController {}
    impl cxx_qt::Initialize for AirplaneModeController {}
}

#[derive(Default)]
pub struct AirplaneModeControllerRust {
    available: bool,
    active: bool,
    updates: Option<Subscription>,
}

impl Initialize for ffi::AirplaneModeController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        self.as_mut().rust_mut().updates =
            spawn_watch(background.airplane_mode.clone(), move |state| {
                qt_thread
                    .queue(move |controller| controller.apply(state))
                    .is_ok()
            });
    }
}

impl ffi::AirplaneModeController {
    fn apply(mut self: Pin<&mut Self>, state: AirplaneModeState) {
        let mut data = self.as_mut().rust_mut();
        data.available = state.available;
        data.active = state.active;
        self.status_changed();
    }

    fn toggle(&self) {
        self.send(AirplaneModeCommand::Toggle);
    }

    fn set_active(&self, active: bool) {
        self.send(AirplaneModeCommand::SetActive(active));
    }

    fn send(&self, command: AirplaneModeCommand) {
        if let Some(background) = background() {
            let _ = background.airplane_mode_commands.try_send(command);
        }
    }
}
