use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};
use tokio::task::AbortHandle;

use crate::{
    brightness::{Command, Display},
    runtime::background,
};

type DisplayList = QList<QVariant>;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/core/qlist/qlist_QVariant.h");
        type QList_QVariant = super::DisplayList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = displays_changed)]
        #[qproperty(QList_QVariant, displays, READ, NOTIFY = displays_changed)]
        type BrightnessController = super::BrightnessControllerRust;

        #[qsignal]
        #[cxx_name = "displaysChanged"]
        fn displays_changed(self: Pin<&mut BrightnessController>);

        #[qinvokable]
        #[cxx_name = "setBrightness"]
        fn set_brightness(self: &BrightnessController, id: &QString, brightness: i32);

        #[qinvokable]
        #[cxx_name = "stepPrimary"]
        fn step_primary(self: &BrightnessController, steps: i32);
    }

    impl cxx_qt::Threading for BrightnessController {}
    impl cxx_qt::Initialize for BrightnessController {}
}

#[derive(Default)]
pub struct BrightnessControllerRust {
    available: bool,
    displays: DisplayList,
    updates: Option<AbortHandle>,
}

impl Drop for BrightnessControllerRust {
    fn drop(&mut self) {
        if let Some(updates) = &self.updates {
            updates.abort();
        }
    }
}

impl Initialize for ffi::BrightnessController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        let mut brightness = background.brightness.clone();

        let updates = background.runtime.spawn(async move {
            loop {
                let displays = brightness.borrow_and_update().clone();
                if qt_thread
                    .queue(move |controller| controller.apply(displays))
                    .is_err()
                {
                    break;
                }
                if brightness.changed().await.is_err() {
                    break;
                }
            }
        });
        self.as_mut().rust_mut().updates = Some(updates.abort_handle());
    }
}

impl ffi::BrightnessController {
    fn set_brightness(&self, id: &QString, brightness: i32) {
        self.send(Command::Set {
            id: id.into(),
            brightness,
        });
    }

    fn step_primary(&self, steps: i32) {
        self.send(Command::StepPrimary(steps));
    }

    fn send(&self, command: Command) {
        if self.rust().available
            && let Some(background) = background()
        {
            let _ = background.brightness_commands.try_send(command);
        }
    }

    fn apply(mut self: Pin<&mut Self>, displays: Vec<Display>) {
        let mut data = self.as_mut().rust_mut();
        data.available = !displays.is_empty();
        data.displays = displays.into_iter().map(display_variant).collect();
        self.displays_changed();
    }
}

fn display_variant(display: Display) -> QVariant {
    let mut properties = QMap::<QMapPair_QString_QVariant>::default();
    properties.insert("id".into(), QVariant::from(&QString::from(display.id)));
    properties.insert(
        "label".into(),
        QVariant::from(&QString::from(display.label)),
    );
    properties.insert("brightness".into(), QVariant::from(&display.brightness));
    properties.insert("maximum".into(), QVariant::from(&display.maximum));
    QVariant::from(&properties)
}
