use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::{QString, QStringList};
use tokio::task::AbortHandle;

use crate::{
    power_profile::{PowerProfile, Profile},
    runtime::background,
};

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(QString, active_profile, cxx_name = "activeProfile", READ, NOTIFY = status_changed)]
        #[qproperty(QStringList, available_profiles, cxx_name = "availableProfiles", READ, NOTIFY = status_changed)]
        #[qproperty(QString, performance_degraded, cxx_name = "performanceDegraded", READ, NOTIFY = status_changed)]
        #[qproperty(bool, has_holds, cxx_name = "hasHolds", READ, NOTIFY = status_changed)]
        type PowerProfileController = super::PowerProfileControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut PowerProfileController>);

        #[qinvokable]
        #[cxx_name = "requestProfile"]
        fn request_profile(self: Pin<&mut PowerProfileController>, name: &QString);
    }

    impl cxx_qt::Threading for PowerProfileController {}
    impl cxx_qt::Initialize for PowerProfileController {}
}

#[derive(Default)]
pub struct PowerProfileControllerRust {
    available: bool,
    active_profile: QString,
    available_profiles: QStringList,
    performance_degraded: QString,
    has_holds: bool,
    updates: Option<AbortHandle>,
}

impl Drop for PowerProfileControllerRust {
    fn drop(&mut self) {
        if let Some(updates) = &self.updates {
            updates.abort();
        }
    }
}

impl Initialize for ffi::PowerProfileController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let mut profiles = background.power_profile.clone();

        let updates = background.runtime.spawn(async move {
            loop {
                let status = profiles.borrow_and_update().clone();
                if qt_thread
                    .queue(move |controller| controller.apply(status))
                    .is_err()
                {
                    break;
                }
                if profiles.changed().await.is_err() {
                    break;
                }
            }
        });
        self.as_mut().rust_mut().updates = Some(updates.abort_handle());
    }
}

impl ffi::PowerProfileController {
    fn request_profile(self: Pin<&mut Self>, name: &QString) {
        if let Some(profile) = Profile::from_name(&name.to_string())
            && let Some(background) = background()
        {
            background.profile_requests.send_replace(Some(profile));
        }
    }

    fn apply(mut self: Pin<&mut Self>, profile: Option<PowerProfile>) {
        let mut data = self.as_mut().rust_mut();
        data.available = profile.is_some();
        if let Some(profile) = profile {
            data.active_profile = QString::from(profile.active.name());
            data.available_profiles = profile
                .available
                .into_iter()
                .map(|profile| QString::from(profile.name()))
                .collect();
            data.performance_degraded = QString::from(&profile.degraded);
            data.has_holds = profile.has_holds;
        } else {
            data.active_profile = QString::default();
            data.available_profiles = QStringList::default();
            data.performance_degraded = QString::default();
            data.has_holds = false;
        }
        self.status_changed();
    }
}
