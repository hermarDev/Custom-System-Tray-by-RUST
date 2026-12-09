use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};

use crate::{
    dnd::DndStatus,
    runtime::{Subscription, background, spawn_watch},
};

#[cxx_qt::bridge]
mod ffi {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(bool, inhibited, READ, NOTIFY = status_changed)]
        #[qproperty(bool, manual, READ, NOTIFY = status_changed)]
        type DndController = super::DndControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut DndController>);

        #[qinvokable]
        fn toggle(self: &DndController);
    }

    impl cxx_qt::Threading for DndController {}
    impl cxx_qt::Initialize for DndController {}
}

#[derive(Default)]
pub struct DndControllerRust {
    available: bool,
    inhibited: bool,
    manual: bool,
    _subscription: Option<Subscription>,
}

impl Initialize for ffi::DndController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let subscription = spawn_watch(background.dnd.clone(), move |snapshot| {
            qt_thread
                .queue(move |controller| controller.apply(snapshot))
                .is_ok()
        });
        self.as_mut().rust_mut()._subscription = subscription;
    }
}

impl ffi::DndController {
    fn toggle(&self) {
        if self.rust().available
            && let Some(background) = background()
        {
            let _ = background.dnd_commands.try_send(());
        }
    }

    fn apply(mut self: Pin<&mut Self>, status: DndStatus) {
        let mut data = self.as_mut().rust_mut();
        data.available = status.available;
        data.inhibited = status.inhibited;
        data.manual = status.manual;
        self.status_changed();
    }
}
