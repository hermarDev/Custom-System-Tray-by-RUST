use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::QString;
use tokio::task::AbortHandle;

use crate::{battery::Battery, runtime::background};

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(i32, percentage, READ, NOTIFY = status_changed)]
        #[qproperty(i32, state, READ, NOTIFY = status_changed)]
        #[qproperty(i32, time_to_empty, cxx_name = "timeToEmpty", READ, NOTIFY = status_changed)]
        #[qproperty(i32, time_to_full, cxx_name = "timeToFull", READ, NOTIFY = status_changed)]
        #[qproperty(QString, icon_name, cxx_name = "iconName", READ, NOTIFY = status_changed)]
        type BatteryController = super::BatteryControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut BatteryController>);
    }

    impl cxx_qt::Threading for BatteryController {}
    impl cxx_qt::Initialize for BatteryController {}
}

#[derive(Default)]
pub struct BatteryControllerRust {
    available: bool,
    percentage: i32,
    state: i32,
    time_to_empty: i32,
    time_to_full: i32,
    icon_name: QString,
    updates: Option<AbortHandle>,
}

impl Drop for BatteryControllerRust {
    fn drop(&mut self) {
        if let Some(updates) = &self.updates {
            updates.abort();
        }
    }
}

impl Initialize for ffi::BatteryController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let mut battery = background.battery.clone();

        let updates = background.runtime.spawn(async move {
            loop {
                let status = battery.borrow_and_update().clone();
                if qt_thread
                    .queue(move |controller| controller.apply(status))
                    .is_err()
                {
                    break;
                }
                if battery.changed().await.is_err() {
                    break;
                }
            }
        });
        self.as_mut().rust_mut().updates = Some(updates.abort_handle());
    }
}

impl ffi::BatteryController {
    fn apply(mut self: Pin<&mut Self>, battery: Option<Battery>) {
        let mut data = self.as_mut().rust_mut();
        data.available = battery.is_some();
        if let Some(battery) = battery {
            data.percentage = battery.percentage;
            data.state = battery.state;
            data.time_to_empty = battery.time_to_empty;
            data.time_to_full = battery.time_to_full;
            data.icon_name = QString::from(&battery.icon_name);
        } else {
            data.percentage = 0;
            data.state = 0;
            data.time_to_empty = 0;
            data.time_to_full = 0;
            data.icon_name = QString::default();
        }
        self.status_changed();
    }
}
