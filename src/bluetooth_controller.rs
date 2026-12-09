use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};

use crate::{
    bluetooth::{BluetoothCommand, BluetoothState},
    runtime::{Subscription, background, spawn_watch},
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
        #[qproperty(bool, powered, READ, NOTIFY = status_changed)]
        #[qproperty(i32, connected_count, cxx_name = "connectedCount", READ, NOTIFY = status_changed)]
        #[qproperty(QVariant, devices, READ, NOTIFY = status_changed)]
        type BluetoothController = super::BluetoothControllerRust;

        #[qsignal]
        #[cxx_name = "statusChanged"]
        fn status_changed(self: Pin<&mut BluetoothController>);

        #[qinvokable]
        #[cxx_name = "togglePower"]
        fn toggle_power(self: &BluetoothController);

        #[qinvokable]
        #[cxx_name = "setPowered"]
        fn set_powered(self: &BluetoothController, powered: bool);

        #[qinvokable]
        #[cxx_name = "connectDevice"]
        fn connect_device(self: &BluetoothController, path: &QString);

        #[qinvokable]
        #[cxx_name = "disconnectDevice"]
        fn disconnect_device(self: &BluetoothController, path: &QString);
    }

    impl cxx_qt::Threading for BluetoothController {}
    impl cxx_qt::Initialize for BluetoothController {}
}

pub struct BluetoothControllerRust {
    available: bool,
    powered: bool,
    connected_count: i32,
    devices: QVariant,
    updates: Option<Subscription>,
}

impl Default for BluetoothControllerRust {
    fn default() -> Self {
        Self {
            available: false,
            powered: false,
            connected_count: 0,
            devices: QVariant::from(&QList::<QVariant>::default()),
            updates: None,
        }
    }
}

impl Initialize for ffi::BluetoothController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        self.as_mut().rust_mut().updates =
            spawn_watch(background.bluetooth.clone(), move |status| {
                qt_thread
                    .queue(move |controller| controller.apply(status))
                    .is_ok()
            });
    }
}

impl ffi::BluetoothController {
    fn apply(mut self: Pin<&mut Self>, status: Option<BluetoothState>) {
        let mut data = self.as_mut().rust_mut();
        data.available = status.is_some();
        let state = status.unwrap_or_default();
        data.powered = state.powered;
        data.connected_count = state.connected_count as i32;
        let devices: QList<QVariant> = state
            .devices
            .into_iter()
            .map(|device| {
                let mut row = QMap::<QMapPair_QString_QVariant>::default();
                row.insert(
                    QString::from("path"),
                    QVariant::from(&QString::from(&device.path)),
                );
                row.insert(
                    QString::from("name"),
                    QVariant::from(&QString::from(&device.name)),
                );
                row.insert(
                    QString::from("iconName"),
                    QVariant::from(&QString::from(&device.icon_name)),
                );
                row.insert(
                    QString::from("connected"),
                    QVariant::from(&device.connected),
                );
                let battery = device.battery_percentage.map(i32::from).unwrap_or(-1);
                row.insert(QString::from("batteryPercentage"), QVariant::from(&battery));
                QVariant::from(&row)
            })
            .collect();
        data.devices = QVariant::from(&devices);
        self.status_changed();
    }

    fn toggle_power(&self) {
        self.set_powered(!self.powered);
    }

    fn set_powered(&self, powered: bool) {
        self.send(BluetoothCommand::SetPowered(powered));
    }

    fn connect_device(&self, path: &QString) {
        self.send(BluetoothCommand::Connect(path.into()));
    }

    fn disconnect_device(&self, path: &QString) {
        self.send(BluetoothCommand::Disconnect(path.into()));
    }

    fn send(&self, command: BluetoothCommand) {
        if let Some(background) = background() {
            let _ = background.bluetooth_commands.try_send(command);
        }
    }
}
