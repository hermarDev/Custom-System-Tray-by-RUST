use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};
use tokio::task::AbortHandle;

use crate::{
    runtime::background,
    vault::{VaultAction, VaultRequest, VaultState, Vaults},
};

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = status_changed)]
        #[qproperty(bool, has_open_vaults, cxx_name = "hasOpenVaults", READ, NOTIFY = status_changed)]
        #[qproperty(QVariant, entries, READ, NOTIFY = status_changed)]
        type VaultController = super::VaultControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut VaultController>);

        #[qinvokable]
        #[cxx_name = "openVault"]
        fn open_vault(self: &VaultController, device: &QString);

        #[qinvokable]
        #[cxx_name = "closeVault"]
        fn close_vault(self: &VaultController, device: &QString);

        #[qinvokable]
        #[cxx_name = "openVaultInFileManager"]
        fn open_vault_in_file_manager(self: &VaultController, device: &QString);
    }

    impl cxx_qt::Threading for VaultController {}
    impl cxx_qt::Initialize for VaultController {}
}

pub struct VaultControllerRust {
    available: bool,
    has_open_vaults: bool,
    entries: QVariant,
    updates: Option<AbortHandle>,
}

impl Default for VaultControllerRust {
    fn default() -> Self {
        Self {
            available: false,
            has_open_vaults: false,
            entries: QVariant::from(&QList::<QVariant>::default()),
            updates: None,
        }
    }
}

impl Drop for VaultControllerRust {
    fn drop(&mut self) {
        if let Some(updates) = &self.updates {
            updates.abort();
        }
    }
}

impl Initialize for ffi::VaultController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let mut vaults = background.vaults.clone();
        let updates = background.runtime.spawn(async move {
            loop {
                let status = vaults.borrow_and_update().clone();
                if qt_thread
                    .queue(move |controller| controller.apply(status))
                    .is_err()
                {
                    break;
                }
                if vaults.changed().await.is_err() {
                    break;
                }
            }
        });
        self.as_mut().rust_mut().updates = Some(updates.abort_handle());
    }
}

impl ffi::VaultController {
    fn apply(mut self: Pin<&mut Self>, status: Option<Vaults>) {
        let mut data = self.as_mut().rust_mut();
        data.available = status.is_some();
        let vaults = status.unwrap_or_default();
        data.has_open_vaults = vaults.has_open_vaults;
        let entries: QList<QVariant> = vaults
            .entries
            .into_iter()
            .map(|vault| {
                let mut row = QMap::<QMapPair_QString_QVariant>::default();
                row.insert(
                    QString::from("name"),
                    QVariant::from(&QString::from(&vault.name)),
                );
                row.insert(
                    QString::from("device"),
                    QVariant::from(&QString::from(&vault.device)),
                );
                row.insert(
                    QString::from("opened"),
                    QVariant::from(&(vault.state == VaultState::Opened)),
                );
                row.insert(
                    QString::from("canToggle"),
                    QVariant::from(&(vault.state != VaultState::Unavailable)),
                );
                QVariant::from(&row)
            })
            .collect();
        data.entries = QVariant::from(&entries);
        self.status_changed();
    }

    fn open_vault(&self, device: &QString) {
        self.request(device, VaultAction::Open);
    }

    fn close_vault(&self, device: &QString) {
        self.request(device, VaultAction::Close);
    }

    fn open_vault_in_file_manager(&self, device: &QString) {
        self.request(device, VaultAction::OpenInFileManager);
    }

    fn request(&self, device: &QString, action: VaultAction) {
        if let Some(background) = background() {
            let _ = background.vault_requests.try_send(VaultRequest {
                device: device.into(),
                action,
            });
        }
    }
}
