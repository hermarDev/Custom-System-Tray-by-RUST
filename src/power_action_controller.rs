use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};

use crate::{
    power_action::{PowerActionCommand, PowerActions},
    runtime::{Subscription, background, spawn_watch},
};

#[cxx_qt::bridge]
mod ffi {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(bool, can_lock, cxx_name = "canLock", READ, NOTIFY = status_changed)]
        #[qproperty(bool, can_suspend, cxx_name = "canSuspend", READ, NOTIFY = status_changed)]
        #[qproperty(bool, can_hibernate, cxx_name = "canHibernate", READ, NOTIFY = status_changed)]
        #[qproperty(bool, can_power_off, cxx_name = "canPowerOff", READ, NOTIFY = status_changed)]
        type PowerActionController = super::PowerActionControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut PowerActionController>);

        #[qinvokable]
        fn lock(self: &PowerActionController);

        #[qinvokable]
        fn sleep(self: &PowerActionController);

        #[qinvokable]
        fn hibernate(self: &PowerActionController);

        #[qinvokable]
        #[cxx_name = "powerOff"]
        fn power_off(self: &PowerActionController);
    }

    impl cxx_qt::Threading for PowerActionController {}
    impl cxx_qt::Initialize for PowerActionController {}
}

#[derive(Default)]
pub struct PowerActionControllerRust {
    available: bool,
    can_lock: bool,
    can_suspend: bool,
    can_hibernate: bool,
    can_power_off: bool,
    _subscription: Option<Subscription>,
}

impl Initialize for ffi::PowerActionController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let subscription = spawn_watch(background.power_action.clone(), move |snapshot| {
            qt_thread
                .queue(move |controller| controller.apply(snapshot))
                .is_ok()
        });
        self.as_mut().rust_mut()._subscription = subscription;
    }
}

impl ffi::PowerActionController {
    fn lock(&self) {
        if self.rust().can_lock {
            self.send(PowerActionCommand::Lock);
        }
    }

    fn sleep(&self) {
        if self.rust().can_suspend {
            self.send(PowerActionCommand::Suspend);
        }
    }

    fn hibernate(&self) {
        if self.rust().can_hibernate {
            self.send(PowerActionCommand::Hibernate);
        }
    }

    fn power_off(&self) {
        if self.rust().can_power_off {
            self.send(PowerActionCommand::PowerOff);
        }
    }

    fn send(&self, command: PowerActionCommand) {
        if self.rust().available
            && let Some(background) = background()
        {
            let _ = background.power_action_commands.try_send(command);
        }
    }

    fn apply(mut self: Pin<&mut Self>, status: PowerActions) {
        let mut data = self.as_mut().rust_mut();
        data.available = status.available;
        data.can_lock = status.can_lock;
        data.can_suspend = status.can_suspend;
        data.can_hibernate = status.can_hibernate;
        data.can_power_off = status.can_power_off;
        self.status_changed();
    }
}
