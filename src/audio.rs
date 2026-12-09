#[cfg(feature = "qt-plugin")]
pub(crate) mod pulse;
#[cfg(test)]
mod tests;

use std::time::Duration;

use tokio::sync::{mpsc, watch};

pub(crate) const PA_VOLUME_NORM: u32 = 65_536;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RawSink {
    pub name: String,
    pub description: String,
    pub volume_pa: u32,
    pub muted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RawSource {
    pub name: String,
    pub description: String,
    pub volume_pa: u32,
    pub muted: bool,
    pub monitor_of_sink: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RawClient {
    pub index: u32,
    pub name: Option<String>,
    pub app_name: Option<String>,
    pub icon_name: Option<String>,
    pub app_id: Option<String>,
    pub binary: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RawSinkInput {
    pub index: u32,
    pub name: Option<String>,
    pub client: Option<u32>,
    pub volume_pa: u32,
    pub muted: bool,
    pub has_volume: bool,
    pub volume_writable: bool,
    pub app_name: Option<String>,
    pub icon_name: Option<String>,
    pub app_id: Option<String>,
    pub binary: Option<String>,
    pub media_role: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AudioSnapshot {
    pub default_sink: Option<String>,
    pub default_source: Option<String>,
    pub sinks: Vec<RawSink>,
    pub sources: Vec<RawSource>,
    pub sink_inputs: Vec<RawSinkInput>,
    pub clients: Vec<RawClient>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AudioDevice {
    pub name: String,
    pub description: String,
    pub volume: i32,
    pub muted: bool,
    pub is_default: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AudioStream {
    pub index: u32,
    pub name: String,
    pub icon_name: String,
    pub volume: i32,
    pub muted: bool,
    pub volume_writable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct EndpointState {
    pub available: bool,
    pub name: String,
    pub description: String,
    pub volume: i32,
    pub muted: bool,
}

impl EndpointState {
    fn from_device(device: Option<&AudioDevice>) -> Self {
        match device {
            Some(d) => Self {
                available: true,
                name: d.name.clone(),
                description: d.description.clone(),
                volume: d.volume,
                muted: d.muted,
            },
            None => Self::default(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AudioState {
    pub available: bool,
    pub output: EndpointState,
    pub mic: EndpointState,
    pub outputs: Vec<AudioDevice>,
    pub inputs: Vec<AudioDevice>,
    pub streams: Vec<AudioStream>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AudioCommand {
    SetSinkVolume { name: String, volume: i32 },
    SetSinkMute { name: String, muted: bool },
    SetDefaultSink(String),
    SetOutputVolume(i32),
    StepOutputVolume(i32),
    ToggleOutputMute,
    SetSourceVolume { name: String, volume: i32 },
    SetSourceMute { name: String, muted: bool },
    SetDefaultSource(String),
    SetMicVolume(i32),
    ToggleMicMute,
    SetStreamVolume { index: u32, volume: i32 },
    SetStreamMute { index: u32, muted: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AudioEvent {
    Snapshot(AudioSnapshot),
    Disconnected,
}

pub(crate) trait AudioBackend {
    async fn next_event(&mut self) -> AudioEvent;
    async fn set_sink_volume(&mut self, name: &str, volume_pa: u32) -> bool;
    async fn set_sink_mute(&mut self, name: &str, muted: bool) -> bool;
    async fn set_default_sink(&mut self, name: &str) -> bool;
    async fn set_source_volume(&mut self, name: &str, volume_pa: u32) -> bool;
    async fn set_source_mute(&mut self, name: &str, muted: bool) -> bool;
    async fn set_default_source(&mut self, name: &str) -> bool;
    async fn set_sink_input_volume(&mut self, index: u32, volume_pa: u32) -> bool;
    async fn set_sink_input_mute(&mut self, index: u32, muted: bool) -> bool;
}

pub(crate) fn pa_volume_to_percent(volume: u32) -> i32 {
    ((f64::from(volume) / f64::from(PA_VOLUME_NORM)) * 100.0)
        .round()
        .clamp(0.0, 100.0) as i32
}

pub(crate) fn percent_to_pa_volume(percent: i32) -> u32 {
    let clamped = percent.clamp(0, 100);
    ((f64::from(clamped) / 100.0) * f64::from(PA_VOLUME_NORM)).round() as u32
}

fn state_from_snapshot(snapshot: &AudioSnapshot) -> AudioState {
    let default_sink = snapshot.default_sink.as_deref();
    let outputs: Vec<AudioDevice> = snapshot
        .sinks
        .iter()
        .filter(|sink| sink.name != "auto_null")
        .map(|sink| AudioDevice {
            name: sink.name.clone(),
            description: sink.description.clone(),
            volume: pa_volume_to_percent(sink.volume_pa),
            muted: sink.muted,
            is_default: default_sink == Some(sink.name.as_str()),
        })
        .collect();

    let default_source = snapshot.default_source.as_deref();
    let inputs: Vec<AudioDevice> = snapshot
        .sources
        .iter()
        .filter(|source| source.monitor_of_sink.is_none())
        .map(|source| AudioDevice {
            name: source.name.clone(),
            description: source.description.clone(),
            volume: pa_volume_to_percent(source.volume_pa),
            muted: source.muted,
            is_default: default_source == Some(source.name.as_str()),
        })
        .collect();

    let active_output = outputs
        .iter()
        .find(|d| d.is_default)
        .or_else(|| outputs.first());
    let active_input = inputs
        .iter()
        .find(|d| d.is_default)
        .or_else(|| inputs.first());

    let streams: Vec<AudioStream> = snapshot
        .sink_inputs
        .iter()
        .filter_map(|input| build_stream(input, &snapshot.clients))
        .collect();

    AudioState {
        available: !outputs.is_empty() || !inputs.is_empty() || !streams.is_empty(),
        output: EndpointState::from_device(active_output),
        mic: EndpointState::from_device(active_input),
        outputs,
        inputs,
        streams,
    }
}

fn first_non_empty<'a>(candidates: impl IntoIterator<Item = Option<&'a str>>) -> Option<String> {
    candidates
        .into_iter()
        .flatten()
        .find(|s| !s.is_empty())
        .map(str::to_owned)
}

fn build_stream(input: &RawSinkInput, clients: &[RawClient]) -> Option<AudioStream> {
    if input.media_role.as_deref() == Some("event")
        || input.name.as_deref() == Some("pulsesink probe")
    {
        return None;
    }
    let client = input
        .client
        .and_then(|cid| clients.iter().find(|c| c.index == cid));
    let app_id = input
        .app_id
        .as_deref()
        .or_else(|| client.and_then(|c| c.app_id.as_deref()));
    if matches!(
        app_id,
        Some("org.PulseAudio.pavucontrol" | "org.gnome.VolumeControl")
    ) {
        return None;
    }

    let name = first_non_empty([
        input.app_name.as_deref(),
        client.and_then(|c| c.app_name.as_deref()),
        client.and_then(|c| c.name.as_deref()),
        input.name.as_deref(),
    ])
    .unwrap_or_else(|| "Application".to_string());

    let icon_name = first_non_empty([
        input.icon_name.as_deref(),
        client.and_then(|c| c.icon_name.as_deref()),
        input.app_id.as_deref(),
        client.and_then(|c| c.app_id.as_deref()),
        input.binary.as_deref(),
        client.and_then(|c| c.binary.as_deref()),
    ])
    .unwrap_or_else(|| "audio-symbolic".to_string());

    Some(AudioStream {
        index: input.index,
        name,
        icon_name,
        volume: pa_volume_to_percent(input.volume_pa),
        muted: input.muted,
        volume_writable: input.has_volume && input.volume_writable,
    })
}

const VOLUME_STEP_PERCENT: i32 = 5;
const COALESCE_WINDOW: Duration = Duration::from_millis(16);

pub(crate) fn next_backoff(current: Duration, max: Duration) -> Duration {
    (current * 2).min(max)
}

pub(crate) async fn run_audio_loop<B, F>(
    mut connect: F,
    status: watch::Sender<AudioState>,
    commands: &mut mpsc::Receiver<AudioCommand>,
    initial_backoff: Duration,
    max_backoff: Duration,
) where
    B: AudioBackend,
    F: FnMut() -> Result<B, ()>,
{
    let mut backoff = initial_backoff;
    while !commands.is_closed() {
        if let Ok(backend) = connect() {
            backoff = initial_backoff;
            while commands.try_recv().is_ok() {}
            watch_audio(backend, status.clone(), commands).await;
            crate::publish_if_changed(&status, AudioState::default());
            if commands.is_closed() {
                break;
            }
        }
        tokio::select! {
            () = tokio::time::sleep(backoff) => {}
            cmd = commands.recv() => {
                if cmd.is_none() {
                    break;
                }
            }
        }
        backoff = next_backoff(backoff, max_backoff);
    }
}

pub(crate) async fn watch_audio(
    mut backend: impl AudioBackend,
    status: watch::Sender<AudioState>,
    commands: &mut mpsc::Receiver<AudioCommand>,
) {
    let mut state = AudioState::default();
    let mut pending = PendingVolumes::default();
    let coalesce_sleep = tokio::time::sleep(COALESCE_WINDOW);
    tokio::pin!(coalesce_sleep);
    let mut coalesce_armed = false;

    loop {
        tokio::select! {
            biased;
            event = backend.next_event() => {
                match event {
                    AudioEvent::Snapshot(snapshot) => {
                        state = state_from_snapshot(&snapshot);
                        crate::publish_if_changed(&status, state.clone());
                    }
                    AudioEvent::Disconnected => {
                        crate::publish_if_changed(&status, AudioState::default());
                        break;
                    }
                }
            }
            () = &mut coalesce_sleep, if coalesce_armed => {
                coalesce_armed = false;
                pending.flush(&mut backend).await;
            }
            command = commands.recv() => {
                let Some(command) = command else {
                    pending.flush(&mut backend).await;
                    break;
                };
                handle_command(command, &mut backend, &mut state, &mut pending).await;
                while let Ok(next) = commands.try_recv() {
                    handle_command(next, &mut backend, &mut state, &mut pending).await;
                }
                if pending.any() && !coalesce_armed {
                    coalesce_sleep.as_mut().reset(tokio::time::Instant::now() + COALESCE_WINDOW);
                    coalesce_armed = true;
                }
            }
        }
    }
}

#[derive(Default)]
struct PendingVolumes {
    sink: Option<(String, i32)>,
    source: Option<(String, i32)>,
    stream: Option<(u32, i32)>,
}

impl PendingVolumes {
    fn any(&self) -> bool {
        self.sink.is_some() || self.source.is_some() || self.stream.is_some()
    }

    async fn flush(&mut self, backend: &mut impl AudioBackend) {
        if let Some((name, volume)) = self.sink.take() {
            backend
                .set_sink_volume(&name, percent_to_pa_volume(volume))
                .await;
        }
        if let Some((name, volume)) = self.source.take() {
            backend
                .set_source_volume(&name, percent_to_pa_volume(volume))
                .await;
        }
        if let Some((index, volume)) = self.stream.take() {
            backend
                .set_sink_input_volume(index, percent_to_pa_volume(volume))
                .await;
        }
    }
}

fn stage_device_volume(
    endpoint: &mut EndpointState,
    devices: &mut [AudioDevice],
    pending: &mut Option<(String, i32)>,
    name: String,
    volume: i32,
) -> Option<(String, u32)> {
    let clamped = volume.clamp(0, 100);
    if endpoint.name == name {
        endpoint.volume = clamped;
    }
    if let Some(dev) = devices.iter_mut().find(|d| d.name == name) {
        dev.volume = clamped;
    }
    let flush_prev = match pending.as_ref() {
        Some((prev_name, _)) if prev_name != &name => {
            let (old_name, old_vol) = pending.take().unwrap();
            Some((old_name, percent_to_pa_volume(old_vol)))
        }
        _ => None,
    };
    *pending = Some((name, clamped));
    flush_prev
}

async fn handle_command(
    command: AudioCommand,
    backend: &mut impl AudioBackend,
    state: &mut AudioState,
    pending: &mut PendingVolumes,
) {
    match command {
        AudioCommand::SetSinkVolume { name, volume } => {
            if let Some((old_name, old_pa)) = stage_device_volume(
                &mut state.output,
                &mut state.outputs,
                &mut pending.sink,
                name,
                volume,
            ) {
                backend.set_sink_volume(&old_name, old_pa).await;
            }
        }
        AudioCommand::SetOutputVolume(volume) => {
            if state.output.available {
                let name = state.output.name.clone();
                if let Some((old_name, old_pa)) = stage_device_volume(
                    &mut state.output,
                    &mut state.outputs,
                    &mut pending.sink,
                    name,
                    volume,
                ) {
                    backend.set_sink_volume(&old_name, old_pa).await;
                }
            }
        }
        AudioCommand::StepOutputVolume(steps) => {
            if state.output.available && steps != 0 {
                let name = state.output.name.clone();
                let next = (state.output.volume + steps * VOLUME_STEP_PERCENT).clamp(0, 100);
                state.output.volume = next;
                if let Some(dev) = state.outputs.iter_mut().find(|d| d.name == name) {
                    dev.volume = next;
                }
                pending.sink = None;
                backend
                    .set_sink_volume(&name, percent_to_pa_volume(next))
                    .await;
            }
        }
        AudioCommand::ToggleOutputMute => {
            if state.output.available {
                let next = !state.output.muted;
                state.output.muted = next;
                if let Some(dev) = state
                    .outputs
                    .iter_mut()
                    .find(|d| d.name == state.output.name)
                {
                    dev.muted = next;
                }
                backend.set_sink_mute(&state.output.name, next).await;
            }
        }
        AudioCommand::SetSinkMute { name, muted } => {
            if state.output.name == name {
                state.output.muted = muted;
            }
            if let Some(dev) = state.outputs.iter_mut().find(|d| d.name == name) {
                dev.muted = muted;
            }
            backend.set_sink_mute(&name, muted).await;
        }
        AudioCommand::SetDefaultSink(name) => {
            pending.flush(backend).await;
            backend.set_default_sink(&name).await;
        }
        AudioCommand::SetSourceVolume { name, volume } => {
            if let Some((old_name, old_pa)) = stage_device_volume(
                &mut state.mic,
                &mut state.inputs,
                &mut pending.source,
                name,
                volume,
            ) {
                backend.set_source_volume(&old_name, old_pa).await;
            }
        }
        AudioCommand::SetMicVolume(volume) => {
            if state.mic.available {
                let name = state.mic.name.clone();
                if let Some((old_name, old_pa)) = stage_device_volume(
                    &mut state.mic,
                    &mut state.inputs,
                    &mut pending.source,
                    name,
                    volume,
                ) {
                    backend.set_source_volume(&old_name, old_pa).await;
                }
            }
        }
        AudioCommand::ToggleMicMute => {
            if state.mic.available {
                let next = !state.mic.muted;
                state.mic.muted = next;
                if let Some(dev) = state.inputs.iter_mut().find(|d| d.name == state.mic.name) {
                    dev.muted = next;
                }
                backend.set_source_mute(&state.mic.name, next).await;
            }
        }
        AudioCommand::SetSourceMute { name, muted } => {
            if state.mic.name == name {
                state.mic.muted = muted;
            }
            if let Some(dev) = state.inputs.iter_mut().find(|d| d.name == name) {
                dev.muted = muted;
            }
            backend.set_source_mute(&name, muted).await;
        }
        AudioCommand::SetDefaultSource(name) => {
            pending.flush(backend).await;
            backend.set_default_source(&name).await;
        }
        AudioCommand::SetStreamVolume { index, volume } => {
            let Some(stream) = state.streams.iter_mut().find(|s| s.index == index) else {
                return;
            };
            if !stream.volume_writable {
                return;
            }
            let clamped = volume.clamp(0, 100);
            stream.volume = clamped;
            if let Some((prev_idx, _)) = pending.stream.as_ref()
                && *prev_idx != index
            {
                let (old_idx, old_vol) = pending.stream.take().unwrap();
                backend
                    .set_sink_input_volume(old_idx, percent_to_pa_volume(old_vol))
                    .await;
            }
            pending.stream = Some((index, clamped));
        }
        AudioCommand::SetStreamMute { index, muted } => {
            let Some(stream) = state.streams.iter_mut().find(|s| s.index == index) else {
                return;
            };
            if !stream.volume_writable {
                return;
            }
            stream.muted = muted;
            backend.set_sink_input_mute(index, muted).await;
        }
    }
}
