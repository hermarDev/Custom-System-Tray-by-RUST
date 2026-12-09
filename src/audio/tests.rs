use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::sync::{mpsc, watch};

use super::*;

struct FakeAudioBackend {
    events: mpsc::UnboundedReceiver<AudioEvent>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl FakeAudioBackend {
    fn new() -> (
        Self,
        mpsc::UnboundedSender<AudioEvent>,
        Arc<Mutex<Vec<String>>>,
    ) {
        let (tx, rx) = mpsc::unbounded_channel();
        let calls = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                events: rx,
                calls: calls.clone(),
            },
            tx,
            calls,
        )
    }
}

impl AudioBackend for FakeAudioBackend {
    async fn next_event(&mut self) -> AudioEvent {
        self.events.recv().await.unwrap_or(AudioEvent::Disconnected)
    }

    async fn set_sink_volume(&mut self, name: &str, volume_pa: u32) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("sink_vol:{name}:{volume_pa}"));
        true
    }

    async fn set_sink_mute(&mut self, name: &str, muted: bool) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("sink_mute:{name}:{muted}"));
        true
    }

    async fn set_default_sink(&mut self, name: &str) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("default_sink:{name}"));
        true
    }

    async fn set_source_volume(&mut self, name: &str, volume_pa: u32) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("source_vol:{name}:{volume_pa}"));
        true
    }

    async fn set_source_mute(&mut self, name: &str, muted: bool) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("source_mute:{name}:{muted}"));
        true
    }

    async fn set_default_source(&mut self, name: &str) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("default_source:{name}"));
        true
    }

    async fn set_sink_input_volume(&mut self, index: u32, volume_pa: u32) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("stream_vol:{index}:{volume_pa}"));
        true
    }

    async fn set_sink_input_mute(&mut self, index: u32, muted: bool) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(format!("stream_mute:{index}:{muted}"));
        true
    }
}

#[tokio::test]
async fn filters_auto_null_and_monitors_and_hydrates_defaults() {
    let snapshot = AudioSnapshot {
        default_sink: Some("alsa_output.speakers".into()),
        default_source: Some("alsa_input.mic".into()),
        sinks: vec![
            RawSink {
                name: "auto_null".into(),
                description: "Dummy Output".into(),
                volume_pa: PA_VOLUME_NORM,
                muted: false,
            },
            RawSink {
                name: "alsa_output.speakers".into(),
                description: "Speakers".into(),
                volume_pa: 32_768, // 50%
                muted: false,
            },
            RawSink {
                name: "bluez_output.headphones".into(),
                description: "Headphones".into(),
                volume_pa: 98_304, // 150% -> clamped to 100%
                muted: true,
            },
        ],
        sources: vec![
            RawSource {
                name: "alsa_output.speakers.monitor".into(),
                description: "Monitor of Speakers".into(),
                volume_pa: PA_VOLUME_NORM,
                muted: false,
                monitor_of_sink: Some(42),
            },
            RawSource {
                name: "alsa_input.mic".into(),
                description: "Built-in Mic".into(),
                volume_pa: 17_990, // 27%
                muted: false,
                monitor_of_sink: None,
            },
        ],
        ..Default::default()
    };

    let (backend, events_tx, _calls) = FakeAudioBackend::new();
    let (status_tx, mut status_rx) = watch::channel(AudioState::default());
    let (_cmd_tx, mut cmd_rx) = mpsc::channel(16);

    let task = tokio::spawn(async move {
        watch_audio(backend, status_tx, &mut cmd_rx).await;
    });

    events_tx.send(AudioEvent::Snapshot(snapshot)).unwrap();
    status_rx.changed().await.unwrap();

    let state = status_rx.borrow().clone();
    assert!(state.available);
    assert!(state.output_available);
    assert_eq!(state.output_name, "alsa_output.speakers");
    assert_eq!(state.output_description, "Speakers");
    assert_eq!(state.output_volume, 50);
    assert!(!state.output_muted);
    assert_eq!(state.outputs.len(), 2);
    assert!(state.outputs.iter().all(|s| s.name != "auto_null"));
    assert_eq!(state.outputs[0].volume, 50);
    assert!(state.outputs[0].is_default);
    assert_eq!(state.outputs[1].volume, 100);
    assert!(!state.outputs[1].is_default);

    assert!(state.mic_available);
    assert_eq!(state.mic_name, "alsa_input.mic");
    assert_eq!(state.mic_description, "Built-in Mic");
    assert_eq!(state.mic_volume, 27);
    assert!(!state.mic_muted);
    assert_eq!(state.inputs.len(), 1);
    assert!(state.inputs[0].is_default);

    events_tx.send(AudioEvent::Disconnected).unwrap();
    status_rx.changed().await.unwrap();
    assert!(!status_rx.borrow().available);

    task.await.unwrap();
}

#[tokio::test]
async fn clamps_steps_mutes_switches_defaults_and_coalesces_slider_writes() {
    let snapshot = AudioSnapshot {
        default_sink: Some("alsa_output.speakers".into()),
        default_source: Some("alsa_input.mic".into()),
        sinks: vec![
            RawSink {
                name: "alsa_output.speakers".into(),
                description: "Speakers".into(),
                volume_pa: 32_768, // 50%
                muted: false,
            },
            RawSink {
                name: "bluez_output.headphones".into(),
                description: "Headphones".into(),
                volume_pa: 32_768,
                muted: false,
            },
        ],
        sources: vec![RawSource {
            name: "alsa_input.mic".into(),
            description: "Built-in Mic".into(),
            volume_pa: 32_768,
            muted: false,
            monitor_of_sink: None,
        }],
        ..Default::default()
    };

    let (backend, events_tx, calls) = FakeAudioBackend::new();
    let (status_tx, mut status_rx) = watch::channel(AudioState::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(32);

    let task = tokio::spawn(async move {
        watch_audio(backend, status_tx, &mut cmd_rx).await;
    });

    events_tx.send(AudioEvent::Snapshot(snapshot)).unwrap();
    status_rx.changed().await.unwrap();

    // Burst of rapid slider writes for the same sink should coalesce to the latest value.
    for v in [20, 35, 50, 65, 80] {
        cmd_tx
            .send(AudioCommand::SetSinkVolume {
                name: "alsa_output.speakers".into(),
                volume: v,
            })
            .await
            .unwrap();
    }
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Clamping >100% and <0%, stepping, muting, and default switching.
    cmd_tx
        .send(AudioCommand::SetOutputVolume(150))
        .await
        .unwrap();
    cmd_tx.send(AudioCommand::SetMicVolume(-10)).await.unwrap();
    cmd_tx
        .send(AudioCommand::StepOutputVolume(2))
        .await
        .unwrap();
    cmd_tx.send(AudioCommand::ToggleOutputMute).await.unwrap();
    cmd_tx.send(AudioCommand::ToggleMicMute).await.unwrap();
    cmd_tx
        .send(AudioCommand::SetDefaultSink(
            "bluez_output.headphones".into(),
        ))
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetDefaultSource("alsa_input.mic".into()))
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetSinkMute {
            name: "bluez_output.headphones".into(),
            muted: true,
        })
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetSourceVolume {
            name: "alsa_input.mic".into(),
            volume: 75,
        })
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetSourceMute {
            name: "alsa_input.mic".into(),
            muted: false,
        })
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(50)).await;
    drop(cmd_tx);
    task.await.unwrap();

    let recorded = calls.lock().unwrap().clone();
    let sink_vol_calls: Vec<&String> = recorded
        .iter()
        .filter(|c| c.starts_with("sink_vol:alsa_output.speakers:"))
        .collect();
    // Coalesced burst (only 80%) + clamped 150%->100% + StepOutputVolume(2) from 100%->100% (or 50%->60%)
    assert!(
        sink_vol_calls
            .iter()
            .any(|c| *c == &format!("sink_vol:alsa_output.speakers:{}", percent_to_pa_volume(80))),
        "expected coalesced 80% call in {sink_vol_calls:?}"
    );
    assert!(
        !sink_vol_calls
            .iter()
            .any(|c| *c == &format!("sink_vol:alsa_output.speakers:{}", percent_to_pa_volume(20))),
        "expected intermediate burst value 20% to be coalesced away in {sink_vol_calls:?}"
    );
    assert!(recorded.contains(&format!("sink_vol:alsa_output.speakers:{PA_VOLUME_NORM}")));
    assert!(recorded.contains(&"source_vol:alsa_input.mic:0".to_string()));
    assert!(recorded.contains(&"sink_mute:alsa_output.speakers:true".to_string()));
    assert!(recorded.contains(&"source_mute:alsa_input.mic:true".to_string()));
    assert!(recorded.contains(&"default_sink:bluez_output.headphones".to_string()));
    assert!(recorded.contains(&"default_source:alsa_input.mic".to_string()));
    assert!(recorded.contains(&"sink_mute:bluez_output.headphones:true".to_string()));
    assert!(recorded.contains(&format!(
        "source_vol:alsa_input.mic:{}",
        percent_to_pa_volume(75)
    )));
    assert!(recorded.contains(&"source_mute:alsa_input.mic:false".to_string()));
}

#[tokio::test]
async fn clears_stale_state_and_reconnects_with_bounded_backoff() {
    let max = Duration::from_secs(2);
    assert_eq!(
        next_backoff(Duration::from_millis(250), max),
        Duration::from_millis(500)
    );
    assert_eq!(
        next_backoff(Duration::from_millis(500), max),
        Duration::from_millis(1000)
    );
    assert_eq!(
        next_backoff(Duration::from_millis(1000), max),
        Duration::from_millis(2000)
    );
    assert_eq!(
        next_backoff(Duration::from_millis(2000), max),
        Duration::from_millis(2000)
    );

    let (status_tx, mut status_rx) = watch::channel(AudioState::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(16);

    let attempt = Arc::new(Mutex::new(0usize));
    let attempt_clone = attempt.clone();

    let (b1, e1, _) = FakeAudioBackend::new();
    let (b2, e2, _) = FakeAudioBackend::new();
    let backends = Arc::new(Mutex::new(VecDeque::from([Err(()), Ok(b1), Ok(b2)])));

    let task = tokio::spawn(async move {
        run_audio_loop(
            || {
                let mut n = attempt_clone.lock().unwrap();
                *n += 1;
                backends.lock().unwrap().pop_front().unwrap_or(Err(()))
            },
            status_tx,
            &mut cmd_rx,
            Duration::from_millis(10),
            Duration::from_millis(40),
        )
        .await;
    });

    e1.send(AudioEvent::Snapshot(AudioSnapshot {
        default_sink: Some("s1".into()),
        sinks: vec![RawSink {
            name: "s1".into(),
            description: "Speakers".into(),
            volume_pa: PA_VOLUME_NORM,
            muted: false,
        }],
        ..Default::default()
    }))
    .unwrap();

    status_rx.changed().await.unwrap();
    assert!(status_rx.borrow().available);
    assert_eq!(status_rx.borrow().output_name, "s1");

    // Simulate pipewire-pulse disconnect
    e1.send(AudioEvent::Disconnected).unwrap();
    status_rx.changed().await.unwrap();
    assert!(!status_rx.borrow().available);
    assert!(status_rx.borrow().outputs.is_empty());

    // Queue an offline command while disconnected; it should be drained before reconnecting.
    cmd_tx.send(AudioCommand::ToggleOutputMute).await.unwrap();

    e2.send(AudioEvent::Snapshot(AudioSnapshot {
        default_sink: Some("s2".into()),
        sinks: vec![RawSink {
            name: "s2".into(),
            description: "USB DAC".into(),
            volume_pa: 32_768,
            muted: false,
        }],
        ..Default::default()
    }))
    .unwrap();

    status_rx.changed().await.unwrap();
    let rehydrated = status_rx.borrow().clone();
    assert!(rehydrated.available);
    assert_eq!(rehydrated.output_name, "s2");
    assert!(!rehydrated.output_muted);
    assert_eq!(*attempt.lock().unwrap(), 3);

    drop(cmd_tx);
    e2.send(AudioEvent::Disconnected).unwrap();
    task.await.unwrap();
}

#[tokio::test]
async fn filters_internal_streams_resolves_app_metadata_and_guards_writes() {
    let (backend, events, calls) = FakeAudioBackend::new();
    let (status_tx, mut status_rx) = watch::channel(AudioState::default());
    let (cmd_tx, mut cmd_rx) = mpsc::channel(16);

    let task = tokio::spawn(async move {
        watch_audio(backend, status_tx, &mut cmd_rx).await;
    });

    events
        .send(AudioEvent::Snapshot(AudioSnapshot {
            clients: vec![
                RawClient {
                    index: 10,
                    name: Some("Firefox Client".into()),
                    app_name: Some("Firefox".into()),
                    icon_name: Some("firefox".into()),
                    ..Default::default()
                },
                RawClient {
                    index: 11,
                    name: Some("Custom Player".into()),
                    binary: Some("custom-player".into()),
                    ..Default::default()
                },
                RawClient {
                    index: 12,
                    app_id: Some("org.PulseAudio.pavucontrol".into()),
                    ..Default::default()
                },
            ],
            sink_inputs: vec![
                RawSinkInput {
                    index: 1,
                    name: Some("Playback Stream".into()),
                    client: Some(10),
                    volume_pa: 32_768, // 50%
                    muted: false,
                    has_volume: true,
                    volume_writable: true,
                    ..Default::default()
                },
                RawSinkInput {
                    index: 2,
                    name: Some("Audio Stream".into()),
                    client: Some(11),
                    volume_pa: 98_304, // 150% -> clamped to 100%
                    muted: true,
                    has_volume: true,
                    volume_writable: false,
                    ..Default::default()
                },
                RawSinkInput {
                    index: 3,
                    name: Some("bell-window-system".into()),
                    media_role: Some("event".into()),
                    has_volume: true,
                    volume_writable: true,
                    ..Default::default()
                },
                RawSinkInput {
                    index: 4,
                    name: Some("pulsesink probe".into()),
                    has_volume: true,
                    volume_writable: true,
                    ..Default::default()
                },
                RawSinkInput {
                    index: 5,
                    name: Some("Peak detect".into()),
                    client: Some(12),
                    has_volume: true,
                    volume_writable: true,
                    ..Default::default()
                },
                RawSinkInput {
                    index: 6,
                    name: Some("GNOME Volume Control".into()),
                    app_id: Some("org.gnome.VolumeControl".into()),
                    has_volume: true,
                    volume_writable: true,
                    ..Default::default()
                },
                RawSinkInput {
                    index: 7,
                    name: Some("Unnamed Stream".into()),
                    volume_pa: PA_VOLUME_NORM,
                    has_volume: false,
                    volume_writable: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }))
        .unwrap();

    status_rx.changed().await.unwrap();
    let state = status_rx.borrow().clone();
    assert_eq!(state.streams.len(), 3);

    assert_eq!(state.streams[0].index, 1);
    assert_eq!(state.streams[0].name, "Firefox");
    assert_eq!(state.streams[0].icon_name, "firefox");
    assert_eq!(state.streams[0].volume, 50);
    assert!(!state.streams[0].muted);
    assert!(state.streams[0].volume_writable);

    assert_eq!(state.streams[1].index, 2);
    assert_eq!(state.streams[1].name, "Custom Player");
    assert_eq!(state.streams[1].icon_name, "custom-player");
    assert_eq!(state.streams[1].volume, 100);
    assert!(state.streams[1].muted);
    assert!(!state.streams[1].volume_writable);

    assert_eq!(state.streams[2].index, 7);
    assert_eq!(state.streams[2].name, "Unnamed Stream");
    assert_eq!(state.streams[2].icon_name, "audio-x-generic");
    assert!(!state.streams[2].volume_writable);

    // Non-writable streams (index 2: !volume_writable, index 7: !has_volume) must not issue writes.
    cmd_tx
        .send(AudioCommand::SetStreamVolume {
            index: 2,
            volume: 20,
        })
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetStreamMute {
            index: 2,
            muted: false,
        })
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetStreamVolume {
            index: 7,
            volume: 20,
        })
        .await
        .unwrap();

    // Writable stream: rapid volume writes coalesce and clamp to 0..=100; mute writes immediately.
    cmd_tx
        .send(AudioCommand::SetStreamVolume {
            index: 1,
            volume: 40,
        })
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetStreamVolume {
            index: 1,
            volume: 140,
        })
        .await
        .unwrap();
    cmd_tx
        .send(AudioCommand::SetStreamMute {
            index: 1,
            muted: true,
        })
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(50)).await;
    drop(cmd_tx);
    task.await.unwrap();

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec![
            "stream_mute:1:true".to_string(),
            format!("stream_vol:1:{PA_VOLUME_NORM}"),
        ]
    );
}
