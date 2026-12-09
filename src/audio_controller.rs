use std::pin::Pin;

use cxx_qt::{CxxQtType, Initialize, Threading};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};

use crate::{
    audio::{AudioCommand, AudioDevice, AudioState, AudioStream},
    runtime::{Subscription, background, spawn_watch},
};

type DeviceList = QList<QVariant>;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/core/qlist/qlist_QVariant.h");
        type QList_QVariant = super::DeviceList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, available, READ, NOTIFY = audio_changed)]
        #[qproperty(bool, output_available, READ, NOTIFY = audio_changed, cxx_name = "outputAvailable")]
        #[qproperty(QString, output_name, READ, NOTIFY = audio_changed, cxx_name = "outputName")]
        #[qproperty(QString, output_description, READ, NOTIFY = audio_changed, cxx_name = "outputDescription")]
        #[qproperty(i32, output_volume, READ, NOTIFY = audio_changed, cxx_name = "outputVolume")]
        #[qproperty(bool, output_muted, READ, NOTIFY = audio_changed, cxx_name = "outputMuted")]
        #[qproperty(bool, mic_available, READ, NOTIFY = audio_changed, cxx_name = "micAvailable")]
        #[qproperty(QString, mic_name, READ, NOTIFY = audio_changed, cxx_name = "micName")]
        #[qproperty(QString, mic_description, READ, NOTIFY = audio_changed, cxx_name = "micDescription")]
        #[qproperty(i32, mic_volume, READ, NOTIFY = audio_changed, cxx_name = "micVolume")]
        #[qproperty(bool, mic_muted, READ, NOTIFY = audio_changed, cxx_name = "micMuted")]
        #[qproperty(QList_QVariant, outputs, READ, NOTIFY = audio_changed)]
        #[qproperty(QList_QVariant, inputs, READ, NOTIFY = audio_changed)]
        #[qproperty(QList_QVariant, streams, READ, NOTIFY = audio_changed)]
        type AudioController = super::AudioControllerRust;

        #[qsignal]
        #[cxx_name = "audioChanged"]
        fn audio_changed(self: Pin<&mut AudioController>);

        #[qinvokable]
        #[cxx_name = "setOutputVolume"]
        fn set_output_volume(self: &AudioController, volume: i32);

        #[qinvokable]
        #[cxx_name = "stepOutputVolume"]
        fn step_output_volume(self: &AudioController, steps: i32);

        #[qinvokable]
        #[cxx_name = "toggleOutputMute"]
        fn toggle_output_mute(self: &AudioController);

        #[qinvokable]
        #[cxx_name = "setMicVolume"]
        fn set_mic_volume(self: &AudioController, volume: i32);

        #[qinvokable]
        #[cxx_name = "toggleMicMute"]
        fn toggle_mic_mute(self: &AudioController);

        #[qinvokable]
        #[cxx_name = "setSinkVolume"]
        fn set_sink_volume(self: &AudioController, name: &QString, volume: i32);

        #[qinvokable]
        #[cxx_name = "setSinkMute"]
        fn set_sink_mute(self: &AudioController, name: &QString, muted: bool);

        #[qinvokable]
        #[cxx_name = "setDefaultSink"]
        fn set_default_sink(self: &AudioController, name: &QString);

        #[qinvokable]
        #[cxx_name = "setSourceVolume"]
        fn set_source_volume(self: &AudioController, name: &QString, volume: i32);

        #[qinvokable]
        #[cxx_name = "setSourceMute"]
        fn set_source_mute(self: &AudioController, name: &QString, muted: bool);

        #[qinvokable]
        #[cxx_name = "setDefaultSource"]
        fn set_default_source(self: &AudioController, name: &QString);

        #[qinvokable]
        #[cxx_name = "setStreamVolume"]
        fn set_stream_volume(self: &AudioController, index: i32, volume: i32);

        #[qinvokable]
        #[cxx_name = "setStreamMute"]
        fn set_stream_mute(self: &AudioController, index: i32, muted: bool);
    }

    impl cxx_qt::Threading for AudioController {}
    impl cxx_qt::Initialize for AudioController {}
}

#[derive(Default)]
pub struct AudioControllerRust {
    available: bool,
    output_available: bool,
    output_name: QString,
    output_description: QString,
    output_volume: i32,
    output_muted: bool,
    mic_available: bool,
    mic_name: QString,
    mic_description: QString,
    mic_volume: i32,
    mic_muted: bool,
    outputs: DeviceList,
    inputs: DeviceList,
    streams: DeviceList,
    updates: Option<Subscription>,
}

impl Initialize for ffi::AudioController {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(background) = background() else {
            return;
        };
        let qt_thread = self.qt_thread();
        self.as_mut().rust_mut().updates = spawn_watch(background.audio.clone(), move |state| {
            qt_thread
                .queue(move |controller| controller.apply(state))
                .is_ok()
        });
    }
}

impl ffi::AudioController {
    fn set_output_volume(&self, volume: i32) {
        self.send(AudioCommand::SetOutputVolume(volume));
    }

    fn step_output_volume(&self, steps: i32) {
        self.send(AudioCommand::StepOutputVolume(steps));
    }

    fn toggle_output_mute(&self) {
        self.send(AudioCommand::ToggleOutputMute);
    }

    fn set_mic_volume(&self, volume: i32) {
        self.send(AudioCommand::SetMicVolume(volume));
    }

    fn toggle_mic_mute(&self) {
        self.send(AudioCommand::ToggleMicMute);
    }

    fn set_sink_volume(&self, name: &QString, volume: i32) {
        self.send(AudioCommand::SetSinkVolume {
            name: name.into(),
            volume,
        });
    }

    fn set_sink_mute(&self, name: &QString, muted: bool) {
        self.send(AudioCommand::SetSinkMute {
            name: name.into(),
            muted,
        });
    }

    fn set_default_sink(&self, name: &QString) {
        self.send(AudioCommand::SetDefaultSink(name.into()));
    }

    fn set_source_volume(&self, name: &QString, volume: i32) {
        self.send(AudioCommand::SetSourceVolume {
            name: name.into(),
            volume,
        });
    }

    fn set_source_mute(&self, name: &QString, muted: bool) {
        self.send(AudioCommand::SetSourceMute {
            name: name.into(),
            muted,
        });
    }

    fn set_default_source(&self, name: &QString) {
        self.send(AudioCommand::SetDefaultSource(name.into()));
    }

    fn set_stream_volume(&self, index: i32, volume: i32) {
        if let Ok(idx) = u32::try_from(index) {
            self.send(AudioCommand::SetStreamVolume { index: idx, volume });
        }
    }

    fn set_stream_mute(&self, index: i32, muted: bool) {
        if let Ok(idx) = u32::try_from(index) {
            self.send(AudioCommand::SetStreamMute { index: idx, muted });
        }
    }

    fn send(&self, command: AudioCommand) {
        if self.rust().available
            && let Some(background) = background()
        {
            let _ = background.audio_commands.try_send(command);
        }
    }

    fn apply(mut self: Pin<&mut Self>, state: AudioState) {
        let mut data = self.as_mut().rust_mut();
        data.available = state.available;
        data.output_available = state.output.available;
        data.output_name = QString::from(&state.output.name);
        data.output_description = QString::from(&state.output.description);
        data.output_volume = state.output.volume;
        data.output_muted = state.output.muted;
        data.mic_available = state.mic.available;
        data.mic_name = QString::from(&state.mic.name);
        data.mic_description = QString::from(&state.mic.description);
        data.mic_volume = state.mic.volume;
        data.mic_muted = state.mic.muted;
        data.outputs = state.outputs.into_iter().map(device_variant).collect();
        data.inputs = state.inputs.into_iter().map(device_variant).collect();
        data.streams = state.streams.into_iter().map(stream_variant).collect();
        self.audio_changed();
    }
}

fn device_variant(device: AudioDevice) -> QVariant {
    let mut properties = QMap::<QMapPair_QString_QVariant>::default();
    properties.insert("name".into(), QVariant::from(&QString::from(device.name)));
    properties.insert(
        "description".into(),
        QVariant::from(&QString::from(device.description)),
    );
    properties.insert("volume".into(), QVariant::from(&device.volume));
    properties.insert("muted".into(), QVariant::from(&device.muted));
    properties.insert("isDefault".into(), QVariant::from(&device.is_default));
    QVariant::from(&properties)
}

fn stream_variant(stream: AudioStream) -> QVariant {
    let mut properties = QMap::<QMapPair_QString_QVariant>::default();
    properties.insert("index".into(), QVariant::from(&(stream.index as i32)));
    properties.insert("name".into(), QVariant::from(&QString::from(stream.name)));
    properties.insert(
        "iconName".into(),
        QVariant::from(&QString::from(stream.icon_name)),
    );
    properties.insert("volume".into(), QVariant::from(&stream.volume));
    properties.insert("muted".into(), QVariant::from(&stream.muted));
    properties.insert(
        "volumeWritable".into(),
        QVariant::from(&stream.volume_writable),
    );
    QVariant::from(&properties)
}
