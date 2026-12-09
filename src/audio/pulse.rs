use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::mpsc as std_mpsc, thread};

use libpulse_binding::{
    callbacks::ListResult,
    context::{
        Context, FlagSet as ContextFlagSet, State as ContextState,
        subscribe::{Facility, InterestMaskSet, Operation},
    },
    mainloop::threaded::Mainloop,
    proplist::Proplist,
    volume::{ChannelVolumes, Volume},
};
use tokio::sync::mpsc;

use super::{AudioBackend, AudioEvent, AudioSnapshot, RawClient, RawSink, RawSinkInput, RawSource};

enum PulseWrite {
    SinkVolume { name: String, volume_pa: u32 },
    SinkMute { name: String, muted: bool },
    DefaultSink(String),
    SourceVolume { name: String, volume_pa: u32 },
    SourceMute { name: String, muted: bool },
    DefaultSource(String),
    SinkInputVolume { index: u32, volume_pa: u32 },
    SinkInputMute { index: u32, muted: bool },
    Shutdown,
}

#[derive(Default)]
struct PulseCache {
    default_sink: Option<String>,
    default_source: Option<String>,
    sinks: HashMap<u32, (RawSink, u8)>,
    sources: HashMap<u32, (RawSource, u8)>,
    sink_inputs: HashMap<u32, (RawSinkInput, u8)>,
    clients: HashMap<u32, RawClient>,
    sink_channels: HashMap<String, u8>,
    source_channels: HashMap<String, u8>,
}

impl PulseCache {
    fn snapshot(&self) -> AudioSnapshot {
        let mut sinks: Vec<(u32, RawSink)> = self
            .sinks
            .iter()
            .map(|(idx, (sink, _))| (*idx, sink.clone()))
            .collect();
        sinks.sort_by_key(|(idx, _)| *idx);

        let mut sources: Vec<(u32, RawSource)> = self
            .sources
            .iter()
            .map(|(idx, (source, _))| (*idx, source.clone()))
            .collect();
        sources.sort_by_key(|(idx, _)| *idx);

        let mut sink_inputs: Vec<(u32, RawSinkInput)> = self
            .sink_inputs
            .iter()
            .map(|(idx, (input, _))| (*idx, input.clone()))
            .collect();
        sink_inputs.sort_by_key(|(idx, _)| *idx);

        let mut clients: Vec<(u32, RawClient)> = self
            .clients
            .iter()
            .map(|(idx, client)| (*idx, client.clone()))
            .collect();
        clients.sort_by_key(|(idx, _)| *idx);

        AudioSnapshot {
            default_sink: self.default_sink.clone(),
            default_source: self.default_source.clone(),
            sinks: sinks.into_iter().map(|(_, s)| s).collect(),
            sources: sources.into_iter().map(|(_, s)| s).collect(),
            sink_inputs: sink_inputs.into_iter().map(|(_, s)| s).collect(),
            clients: clients.into_iter().map(|(_, c)| c).collect(),
        }
    }
}

pub(crate) struct PulseAudioBackend {
    events: mpsc::UnboundedReceiver<AudioEvent>,
    writes: std_mpsc::Sender<PulseWrite>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Drop for PulseAudioBackend {
    fn drop(&mut self) {
        let _ = self.writes.send(PulseWrite::Shutdown);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl PulseAudioBackend {
    pub(crate) fn connect() -> Result<Self, ()> {
        let (events_tx, events_rx) = mpsc::unbounded_channel();
        let (writes_tx, writes_rx) = std_mpsc::channel();
        let (ready_tx, ready_rx) = std_mpsc::channel();
        let writes_for_cb = writes_tx.clone();

        let thread = thread::Builder::new()
            .name("customtray-pulse".into())
            .spawn(move || {
                run_pulse_thread(events_tx, writes_rx, writes_for_cb, ready_tx);
            })
            .map_err(|_| ())?;

        match ready_rx.recv() {
            Ok(true) => Ok(Self {
                events: events_rx,
                writes: writes_tx,
                thread: Some(thread),
            }),
            _ => {
                let _ = writes_tx.send(PulseWrite::Shutdown);
                let _ = thread.join();
                Err(())
            }
        }
    }
}

impl AudioBackend for PulseAudioBackend {
    async fn next_event(&mut self) -> AudioEvent {
        self.events.recv().await.unwrap_or(AudioEvent::Disconnected)
    }

    async fn set_sink_volume(&mut self, name: &str, volume_pa: u32) -> bool {
        self.writes
            .send(PulseWrite::SinkVolume {
                name: name.to_string(),
                volume_pa,
            })
            .is_ok()
    }

    async fn set_sink_mute(&mut self, name: &str, muted: bool) -> bool {
        self.writes
            .send(PulseWrite::SinkMute {
                name: name.to_string(),
                muted,
            })
            .is_ok()
    }

    async fn set_default_sink(&mut self, name: &str) -> bool {
        self.writes
            .send(PulseWrite::DefaultSink(name.to_string()))
            .is_ok()
    }

    async fn set_source_volume(&mut self, name: &str, volume_pa: u32) -> bool {
        self.writes
            .send(PulseWrite::SourceVolume {
                name: name.to_string(),
                volume_pa,
            })
            .is_ok()
    }

    async fn set_source_mute(&mut self, name: &str, muted: bool) -> bool {
        self.writes
            .send(PulseWrite::SourceMute {
                name: name.to_string(),
                muted,
            })
            .is_ok()
    }

    async fn set_default_source(&mut self, name: &str) -> bool {
        self.writes
            .send(PulseWrite::DefaultSource(name.to_string()))
            .is_ok()
    }

    async fn set_sink_input_volume(&mut self, index: u32, volume_pa: u32) -> bool {
        self.writes
            .send(PulseWrite::SinkInputVolume { index, volume_pa })
            .is_ok()
    }

    async fn set_sink_input_mute(&mut self, index: u32, muted: bool) -> bool {
        self.writes
            .send(PulseWrite::SinkInputMute { index, muted })
            .is_ok()
    }
}

fn run_pulse_thread(
    events_tx: mpsc::UnboundedSender<AudioEvent>,
    writes_rx: std_mpsc::Receiver<PulseWrite>,
    writes_for_cb: std_mpsc::Sender<PulseWrite>,
    ready_tx: std_mpsc::Sender<bool>,
) {
    let Some(mut ml) = Mainloop::new() else {
        let _ = ready_tx.send(false);
        return;
    };
    let mut proplist = Proplist::new();
    if let Some(ref mut props) = proplist {
        let _ = props.set_str(
            libpulse_binding::proplist::properties::APPLICATION_NAME,
            "Control Tray",
        );
    }
    let Some(mut context) = (match proplist.as_ref() {
        Some(props) => Context::new_with_proplist(&ml, "customtray", props),
        None => Context::new(&ml, "customtray"),
    }) else {
        let _ = ready_tx.send(false);
        return;
    };

    let ml_ptr = &mut ml as *mut Mainloop;
    let ctx_ptr = &context as *const Context;

    let ready_sent = Rc::new(RefCell::new(false));
    let ready_sent_cb = ready_sent.clone();
    let events_state = events_tx.clone();
    let writes_state = writes_for_cb;
    let ready_tx_cb = ready_tx.clone();

    context.set_state_callback(Some(Box::new(move || {
        // SAFETY: `ml` and `context` live on `run_pulse_thread` stack until after `set_state_callback(None)`.
        let state = unsafe { (*ctx_ptr).get_state() };
        match state {
            ContextState::Ready => {
                if !*ready_sent_cb.borrow() {
                    *ready_sent_cb.borrow_mut() = true;
                    let _ = ready_tx_cb.send(true);
                }
                unsafe { (*ml_ptr).signal(false) };
            }
            ContextState::Failed | ContextState::Terminated => {
                if !*ready_sent_cb.borrow() {
                    *ready_sent_cb.borrow_mut() = true;
                    let _ = ready_tx_cb.send(false);
                } else {
                    let _ = events_state.send(AudioEvent::Disconnected);
                }
                let _ = writes_state.send(PulseWrite::Shutdown);
                unsafe { (*ml_ptr).signal(false) };
            }
            _ => {}
        }
    })));

    if context
        .connect(None, ContextFlagSet::NOFLAGS, None)
        .is_err()
    {
        let _ = ready_tx.send(false);
        return;
    }

    if ml.start().is_err() {
        let _ = ready_tx.send(false);
        return;
    }

    ml.lock();
    loop {
        match context.get_state() {
            ContextState::Ready => break,
            ContextState::Failed | ContextState::Terminated => {
                ml.unlock();
                ml.stop();
                return;
            }
            _ => ml.wait(),
        }
    }

    let cache = Rc::new(RefCell::new(PulseCache::default()));
    let introspect = context.introspect();

    // Subscribe to server/sink/source events before initial introspection.
    let cache_sub = cache.clone();
    let events_sub = events_tx.clone();
    let introspect_sub = context.introspect();
    context.set_subscribe_callback(Some(Box::new(move |facility, op, index| {
        let Some(facility) = facility else { return };
        let Some(op) = op else { return };
        match (facility, op) {
            (Facility::Server, _) => {
                request_server_info(&introspect_sub, &cache_sub, &events_sub);
            }
            (Facility::Sink, Operation::Removed) => {
                let mut c = cache_sub.borrow_mut();
                if let Some((removed, _)) = c.sinks.remove(&index) {
                    c.sink_channels.remove(&removed.name);
                }
                let _ = events_sub.send(AudioEvent::Snapshot(c.snapshot()));
            }
            (Facility::Sink, Operation::New | Operation::Changed) => {
                let c = cache_sub.clone();
                let ev = events_sub.clone();
                introspect_sub.get_sink_info_by_index(index, move |res| {
                    if let ListResult::Item(info) = res {
                        update_sink(&c, info);
                        let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
                    }
                });
            }
            (Facility::Source, Operation::Removed) => {
                let mut c = cache_sub.borrow_mut();
                if let Some((removed, _)) = c.sources.remove(&index) {
                    c.source_channels.remove(&removed.name);
                }
                let _ = events_sub.send(AudioEvent::Snapshot(c.snapshot()));
            }
            (Facility::Source, Operation::New | Operation::Changed) => {
                let c = cache_sub.clone();
                let ev = events_sub.clone();
                introspect_sub.get_source_info_by_index(index, move |res| {
                    if let ListResult::Item(info) = res {
                        update_source(&c, info);
                        let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
                    }
                });
            }
            (Facility::SinkInput, Operation::Removed) => {
                let mut c = cache_sub.borrow_mut();
                c.sink_inputs.remove(&index);
                let _ = events_sub.send(AudioEvent::Snapshot(c.snapshot()));
            }
            (Facility::SinkInput, Operation::New | Operation::Changed) => {
                let c = cache_sub.clone();
                let ev = events_sub.clone();
                introspect_sub.get_sink_input_info(index, move |res| {
                    if let ListResult::Item(info) = res {
                        update_sink_input(&c, info);
                        let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
                    }
                });
            }
            (Facility::Client, Operation::Removed) => {
                let mut c = cache_sub.borrow_mut();
                c.clients.remove(&index);
                let _ = events_sub.send(AudioEvent::Snapshot(c.snapshot()));
            }
            (Facility::Client, Operation::New | Operation::Changed) => {
                let c = cache_sub.clone();
                let ev = events_sub.clone();
                introspect_sub.get_client_info(index, move |res| {
                    if let ListResult::Item(info) = res {
                        update_client(&c, info);
                        let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
                    }
                });
            }
            _ => {}
        }
    })));

    context.subscribe(
        InterestMaskSet::SERVER
            | InterestMaskSet::SINK
            | InterestMaskSet::SOURCE
            | InterestMaskSet::SINK_INPUT
            | InterestMaskSet::CLIENT,
        |_| {},
    );

    request_server_info(&introspect, &cache, &events_tx);
    {
        let c = cache.clone();
        let ev = events_tx.clone();
        introspect.get_sink_info_list(move |res| match res {
            ListResult::Item(info) => update_sink(&c, info),
            ListResult::End => {
                let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
            }
            ListResult::Error => {}
        });
    }
    {
        let c = cache.clone();
        let ev = events_tx.clone();
        introspect.get_source_info_list(move |res| match res {
            ListResult::Item(info) => update_source(&c, info),
            ListResult::End => {
                let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
            }
            ListResult::Error => {}
        });
    }
    {
        let c = cache.clone();
        let ev = events_tx.clone();
        introspect.get_client_info_list(move |res| match res {
            ListResult::Item(info) => update_client(&c, info),
            ListResult::End => {
                let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
            }
            ListResult::Error => {}
        });
    }
    {
        let c = cache.clone();
        let ev = events_tx.clone();
        introspect.get_sink_input_info_list(move |res| match res {
            ListResult::Item(info) => update_sink_input(&c, info),
            ListResult::End => {
                let _ = ev.send(AudioEvent::Snapshot(c.borrow().snapshot()));
            }
            ListResult::Error => {}
        });
    }
    ml.unlock();

    while let Ok(cmd) = writes_rx.recv() {
        match cmd {
            PulseWrite::Shutdown => break,
            PulseWrite::SinkVolume { name, volume_pa } => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    let channels = cache
                        .borrow()
                        .sink_channels
                        .get(&name)
                        .copied()
                        .unwrap_or(2);
                    let mut vols = ChannelVolumes::default();
                    vols.set(channels, Volume(volume_pa));
                    context
                        .introspect()
                        .set_sink_volume_by_name(&name, &vols, None);
                }
                ml.unlock();
            }
            PulseWrite::SinkMute { name, muted } => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    context
                        .introspect()
                        .set_sink_mute_by_name(&name, muted, None);
                }
                ml.unlock();
            }
            PulseWrite::DefaultSink(name) => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    context.set_default_sink(&name, |_| {});
                }
                ml.unlock();
            }
            PulseWrite::SourceVolume { name, volume_pa } => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    let channels = cache
                        .borrow()
                        .source_channels
                        .get(&name)
                        .copied()
                        .unwrap_or(2);
                    let mut vols = ChannelVolumes::default();
                    vols.set(channels, Volume(volume_pa));
                    context
                        .introspect()
                        .set_source_volume_by_name(&name, &vols, None);
                }
                ml.unlock();
            }
            PulseWrite::SourceMute { name, muted } => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    context
                        .introspect()
                        .set_source_mute_by_name(&name, muted, None);
                }
                ml.unlock();
            }
            PulseWrite::DefaultSource(name) => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    context.set_default_source(&name, |_| {});
                }
                ml.unlock();
            }
            PulseWrite::SinkInputVolume { index, volume_pa } => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    let entry = cache
                        .borrow()
                        .sink_inputs
                        .get(&index)
                        .map(|(raw, ch)| (raw.has_volume && raw.volume_writable, *ch));
                    if let Some((true, channels)) = entry {
                        let mut vols = ChannelVolumes::default();
                        vols.set(channels, Volume(volume_pa));
                        context
                            .introspect()
                            .set_sink_input_volume(index, &vols, None);
                    }
                }
                ml.unlock();
            }
            PulseWrite::SinkInputMute { index, muted } => {
                ml.lock();
                if context.get_state() == ContextState::Ready {
                    let writable = cache
                        .borrow()
                        .sink_inputs
                        .get(&index)
                        .is_some_and(|(raw, _)| raw.has_volume && raw.volume_writable);
                    if writable {
                        context.introspect().set_sink_input_mute(index, muted, None);
                    }
                }
                ml.unlock();
            }
        }
    }

    ml.lock();
    context.set_state_callback(None);
    context.set_subscribe_callback(None);
    context.disconnect();
    ml.unlock();
    ml.stop();
}

fn request_server_info(
    introspect: &libpulse_binding::context::introspect::Introspector,
    cache: &Rc<RefCell<PulseCache>>,
    events: &mpsc::UnboundedSender<AudioEvent>,
) {
    let c = cache.clone();
    let ev = events.clone();
    introspect.get_server_info(move |info| {
        let mut cache = c.borrow_mut();
        cache.default_sink = info.default_sink_name.as_ref().map(|s| s.to_string());
        cache.default_source = info.default_source_name.as_ref().map(|s| s.to_string());
        let _ = ev.send(AudioEvent::Snapshot(cache.snapshot()));
    });
}

fn update_sink(
    cache: &Rc<RefCell<PulseCache>>,
    info: &libpulse_binding::context::introspect::SinkInfo<'_>,
) {
    let Some(name) = info.name.as_ref().map(|s| s.to_string()) else {
        return;
    };
    let description = info
        .description
        .as_ref()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.clone());
    let channels = info.volume.len().max(1);
    let volume_pa = info.volume.avg().0;
    let mut c = cache.borrow_mut();
    c.sink_channels.insert(name.clone(), channels);
    c.sinks.insert(
        info.index,
        (
            RawSink {
                name,
                description,
                volume_pa,
                muted: info.mute,
            },
            channels,
        ),
    );
}

fn update_source(
    cache: &Rc<RefCell<PulseCache>>,
    info: &libpulse_binding::context::introspect::SourceInfo<'_>,
) {
    let Some(name) = info.name.as_ref().map(|s| s.to_string()) else {
        return;
    };
    let description = info
        .description
        .as_ref()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.clone());
    let channels = info.volume.len().max(1);
    let volume_pa = info.volume.avg().0;
    let mut c = cache.borrow_mut();
    c.source_channels.insert(name.clone(), channels);
    c.sources.insert(
        info.index,
        (
            RawSource {
                name,
                description,
                volume_pa,
                muted: info.mute,
                monitor_of_sink: info.monitor_of_sink,
            },
            channels,
        ),
    );
}

fn update_client(
    cache: &Rc<RefCell<PulseCache>>,
    info: &libpulse_binding::context::introspect::ClientInfo<'_>,
) {
    cache.borrow_mut().clients.insert(
        info.index,
        RawClient {
            index: info.index,
            name: info.name.as_ref().map(|s| s.to_string()),
            app_name: info.proplist.get_str("application.name"),
            icon_name: info.proplist.get_str("application.icon_name"),
            app_id: info.proplist.get_str("application.id"),
            binary: info.proplist.get_str("application.process.binary"),
        },
    );
}

fn update_sink_input(
    cache: &Rc<RefCell<PulseCache>>,
    info: &libpulse_binding::context::introspect::SinkInputInfo<'_>,
) {
    let channels = info.volume.len().max(1);
    let volume_pa = info.volume.avg().0;
    cache.borrow_mut().sink_inputs.insert(
        info.index,
        (
            RawSinkInput {
                index: info.index,
                name: info.name.as_ref().map(|s| s.to_string()),
                client: info.client,
                volume_pa,
                muted: info.mute,
                has_volume: info.has_volume,
                volume_writable: info.volume_writable,
                app_name: info.proplist.get_str("application.name"),
                icon_name: info.proplist.get_str("application.icon_name"),
                app_id: info.proplist.get_str("application.id"),
                binary: info.proplist.get_str("application.process.binary"),
                media_role: info.proplist.get_str("media.role"),
            },
            channels,
        ),
    );
}
