use kea_core::resolve::SlotResolver;
use kea_core::store::actions::{ActionRepo, NewAction};
use kea_core::store::bindings::{Binding, BindingRepo};
use kea_core::tts::{speakable_text, TtsSettings};
use kea_engines::traits::{TtsChunkSink, TtsOpts};
use kea_engines::EngineRegistry;
use kea_platform::audio::playback::PcmChunk;
use kea_platform::audio::AudioIo;
use kea_platform::textio::TextIo;
use kea_platform::PcmFrame;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, Notify};

use crate::feature::{ActionGuard, CapKind, CapSlot, Command, Feature};

/// The reason written on the ledger row of a read the user ended. It lands in
/// the error column under the `cancelled` status, so History shows a grey
/// "stopped" rather than a red failure.
pub const STOPPED_REASON: &str = "stopped by user";

/// Where one read-aloud run is, as far as stopping it is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadAloudPhase {
    /// Nothing is running.
    Idle,
    /// Capturing the selection and turning it into audio. Nothing is audible
    /// yet; a stop abandons the synthesis.
    Synthesizing,
    /// Audio is coming out of the speakers. A stop silences it.
    Playing,
}

/// What a press of the read-aloud shortcut means right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadAloudPress {
    Start,
    Stop,
}

/// The shortcut is a toggle: a press while a run is synthesizing or speaking
/// is directed at that run, never a second one on top of it (two voices at
/// once) and never dropped (the user is reaching for silence).
pub fn read_aloud_press(phase: ReadAloudPhase) -> ReadAloudPress {
    match phase {
        ReadAloudPhase::Idle => ReadAloudPress::Start,
        ReadAloudPhase::Synthesizing | ReadAloudPhase::Playing => ReadAloudPress::Stop,
    }
}

/// Whether Escape stops the read.
///
/// Only while audio is playing, and only with the setting on. The global
/// Escape binding is registered for exactly that window, but the press is
/// decided here again because a press can arrive after the run ended and the
/// setting can be flipped mid-read.
pub fn escape_stops_read_aloud(phase: ReadAloudPhase, stop_with_esc: bool) -> bool {
    stop_with_esc && phase == ReadAloudPhase::Playing
}

/// The stop switch for the current read-aloud run, shared by everything that
/// can end one: the shortcut, Escape, the Stop button and the local API.
///
/// One instance lives on the app state. A run claims it with [`try_begin`]
/// and releases it by dropping the returned [`ReadAloudRun`], on every exit
/// path.
///
/// [`try_begin`]: ReadAloudControl::try_begin
pub struct ReadAloudControl {
    phase: Mutex<ReadAloudPhase>,
    stop: Arc<AtomicBool>,
    notify: Notify,
}

impl Default for ReadAloudControl {
    fn default() -> Self {
        Self {
            phase: Mutex::new(ReadAloudPhase::Idle),
            stop: Arc::new(AtomicBool::new(false)),
            notify: Notify::new(),
        }
    }
}

impl ReadAloudControl {
    pub fn phase(&self) -> ReadAloudPhase {
        *self.phase.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Claim the control for a new run, or `None` when one is already going.
    pub fn try_begin(&self) -> Option<ReadAloudRun<'_>> {
        let mut phase = self.phase.lock().unwrap_or_else(|p| p.into_inner());
        if *phase != ReadAloudPhase::Idle {
            return None;
        }
        *phase = ReadAloudPhase::Synthesizing;
        self.stop.store(false, Ordering::SeqCst);
        Some(ReadAloudRun { control: self })
    }

    /// Ask the current run to stop. Returns whether there was one to ask.
    pub fn request_stop(&self) -> bool {
        let phase = self.phase.lock().unwrap_or_else(|p| p.into_inner());
        if *phase == ReadAloudPhase::Idle {
            return false;
        }
        self.stop.store(true, Ordering::SeqCst);
        // A permit is stored when nobody is waiting yet, so a stop that lands
        // just before synthesis starts awaiting it is not lost.
        self.notify.notify_one();
        true
    }

    pub fn stop_requested(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// The flag playback polls. The same one [`request_stop`] sets.
    ///
    /// [`request_stop`]: ReadAloudControl::request_stop
    pub fn stop_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.stop)
    }

    /// Resolves once a stop has been requested for the current run.
    pub async fn stopped(&self) {
        loop {
            if self.stop_requested() {
                return;
            }
            // A stale permit from an earlier run only costs one more pass
            // through the flag check above.
            self.notify.notified().await;
        }
    }

    fn set_playing(&self) {
        let mut phase = self.phase.lock().unwrap_or_else(|p| p.into_inner());
        if *phase == ReadAloudPhase::Synthesizing {
            *phase = ReadAloudPhase::Playing;
        }
    }

    fn reset(&self) {
        let mut phase = self.phase.lock().unwrap_or_else(|p| p.into_inner());
        *phase = ReadAloudPhase::Idle;
        self.stop.store(false, Ordering::SeqCst);
    }
}

/// Holds the control for the length of one run; dropping it returns the
/// control to idle, including on `?` returns, cancellation and panics.
pub struct ReadAloudRun<'a> {
    control: &'a ReadAloudControl,
}

impl Drop for ReadAloudRun<'_> {
    fn drop(&mut self) {
        self.control.reset();
    }
}

/// How a read-aloud run ended when it did not fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TtsOutcome {
    /// The audio played to its end.
    Finished,
    /// The user stopped it, during synthesis or playback.
    Stopped,
}

/// Synthesis either hands back audio with its still-open ledger row, or was
/// stopped (and its row, if one was opened, is already closed).
pub enum Synthesis {
    Ready(i64, PcmFrame),
    Stopped,
}

pub struct TtsFeature;

impl Feature for TtsFeature {
    fn id(&self) -> &str {
        "tts"
    }

    fn required_caps(&self) -> Vec<CapSlot> {
        vec![CapSlot {
            name: "tts",
            kind: CapKind::Tts,
        }]
    }

    fn commands(&self) -> Vec<Command> {
        vec![Command {
            id: "read_selection".into(),
            title: "Read Selection Aloud".into(),
            default_accelerator: Some(default_tts_accelerator().into()),
        }]
    }
}

fn default_tts_accelerator() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Cmd+Shift+T"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "CommandOrControl+Shift+T"
    }
}

/// Capture the selection, synthesize it and hand the audio back with the
/// ledger row still open. The caller plays the audio and closes the row.
pub async fn run_tts_synthesize(
    engines: &EngineRegistry,
    bindings: &BindingRepo,
    actions: &ActionRepo,
    textio: &dyn TextIo,
    settings: &TtsSettings,
) -> Result<(i64, PcmFrame), String> {
    match run_tts_synthesize_stoppable(engines, bindings, actions, textio, settings, None).await? {
        Synthesis::Ready(id, frame) => Ok((id, frame)),
        // Unreachable without a control to stop it with.
        Synthesis::Stopped => Err("stopped".into()),
    }
}

/// [`run_tts_synthesize`] that gives up when `control` is stopped.
///
/// A stop during synthesis drops the in-flight engine call (an HTTP request
/// is aborted, a local engine's result is discarded) and closes the ledger row
/// as cancelled, so nothing is left pending in History.
pub async fn run_tts_synthesize_stoppable(
    engines: &EngineRegistry,
    bindings: &BindingRepo,
    actions: &ActionRepo,
    textio: &dyn TextIo,
    settings: &TtsSettings,
    control: Option<&ReadAloudControl>,
) -> Result<Synthesis, String> {
    let Some(read) = begin_read(engines, bindings, actions, textio, settings, control).await?
    else {
        return Ok(Synthesis::Stopped);
    };

    // From here the ledger row exists. Synthesis owns it only until it hands
    // the frame back: the caller plays the audio and closes the row.
    let guard = ActionGuard::new(actions, read.action_id, "tts");
    let synthesis = synthesize(engines, &read.binding, settings, &read.text);
    let result = match control {
        Some(control) => {
            tokio::select! {
                r = synthesis => Some(r),
                () = control.stopped() => None,
            }
        }
        None => Some(synthesis.await),
    };
    match result {
        Some(Ok(frame)) => Ok(Synthesis::Ready(guard.release(), frame)),
        Some(Err(e)) => Err(guard.fail(e).await),
        None => {
            guard.cancel(STOPPED_REASON).await;
            Ok(Synthesis::Stopped)
        }
    }
}

/// A read that has its text and its voice, and an open ledger row.
struct BegunRead {
    text: String,
    binding: Binding,
    action_id: i64,
}

/// The steps every read of the selection starts with: capture it, turn its
/// Markdown into speakable text, resolve the voice and open the ledger row.
/// `None` when a stop arrived during capture, before any row existed.
async fn begin_read(
    engines: &EngineRegistry,
    bindings: &BindingRepo,
    actions: &ActionRepo,
    textio: &dyn TextIo,
    settings: &TtsSettings,
    control: Option<&ReadAloudControl>,
) -> Result<Option<BegunRead>, String> {
    let captured = textio
        .capture_selection()
        .await
        .map_err(|e| e.to_string())?;
    // A stop during capture: no row exists yet, so there is nothing to close.
    if control.is_some_and(|c| c.stop_requested()) {
        return Ok(None);
    }
    if captured.trim().is_empty() {
        return Err("no selection".into());
    }
    let text = speakable_text(&captured);
    if text.is_empty() {
        return Err("the selection has no words to read, only formatting".into());
    }

    let resolver = SlotResolver::new(engines, bindings);
    let binding = resolver
        .require_tts("tts")
        .await
        .map_err(|e| e.to_string())?;

    let action_id = actions
        .record(NewAction {
            feature_id: "tts".into(),
            command: "read_selection".into(),
            engine_id: binding.engine_id.clone(),
            model: binding
                .model
                .clone()
                .or_else(|| settings.active_model.clone()),
            provider_ref: binding.provider_ref.clone(),
        })
        .await
        .map_err(|e| e.to_string())?;

    Ok(Some(BegunRead {
        text,
        binding,
        action_id,
    }))
}

/// Synthesize text that did not come from the user's selection.
///
/// The assistant speaks its own answers, so the selection-reading entry points
/// above cannot serve it: there is no selection, and the text to speak was
/// produced a moment ago by a language model — which writes Markdown, so it
/// is made speakable the same way a selection is.
///
/// `feature_id` is whose `tts` slot to resolve. Passing it rather than
/// hardcoding `"tts"` is what lets the assistant have its own voice binding —
/// a user may well want a different, faster voice for spoken answers than for
/// reading a document aloud.
pub async fn speak_text_for(
    engines: &EngineRegistry,
    bindings: &BindingRepo,
    settings: &TtsSettings,
    feature_id: &str,
    text: &str,
) -> Result<PcmFrame, String> {
    let text = speakable_text(text);
    if text.is_empty() {
        return Err("nothing to speak".into());
    }
    let binding = SlotResolver::new(engines, bindings)
        .require_tts(feature_id)
        .await
        .map_err(|e| e.to_string())?;
    synthesize(engines, &binding, settings, &text).await
}

fn tts_opts(binding: &Binding, settings: &TtsSettings) -> TtsOpts {
    TtsOpts {
        model: binding
            .model
            .clone()
            .or_else(|| settings.active_model.clone()),
        voice: settings.active_voice.clone(),
        format: None,
        provider_ref: binding.provider_ref.clone(),
        speed: Some(settings.speed),
    }
}

fn tts_engine(
    engines: &EngineRegistry,
    binding: &Binding,
) -> Result<Arc<dyn kea_engines::traits::TtsEngine>, String> {
    let engine_id = &binding.engine_id;
    engines
        .tts(engine_id)
        .ok_or_else(|| format!("no tts engine '{engine_id}'"))
}

async fn synthesize(
    engines: &EngineRegistry,
    binding: &Binding,
    settings: &TtsSettings,
    text: &str,
) -> Result<PcmFrame, String> {
    let pcm = tts_engine(engines, binding)?
        .synthesize(text, tts_opts(binding, settings))
        .await
        .map_err(|e| e.to_string())?;

    Ok(PcmFrame {
        samples: pcm.samples,
        sample_rate_hz: pcm.sample_rate_hz,
    })
}

/// The audio of one read, arriving piece by piece while the rest is still
/// being synthesized. Handed to the player, which starts on the first piece.
pub struct PcmStream {
    first: Option<PcmFrame>,
    rest: mpsc::UnboundedReceiver<PcmFrame>,
}

impl PcmStream {
    /// The next piece without waiting, for a player on a blocking thread.
    pub fn try_next(&mut self) -> PcmChunk {
        if let Some(frame) = self.first.take() {
            return PcmChunk::Ready(frame);
        }
        match self.rest.try_recv() {
            Ok(frame) => PcmChunk::Ready(frame),
            Err(mpsc::error::TryRecvError::Empty) => PcmChunk::Pending,
            Err(mpsc::error::TryRecvError::Disconnected) => PcmChunk::Done,
        }
    }

    /// The next piece, waiting for it; `None` once synthesis has finished.
    pub async fn next(&mut self) -> Option<PcmFrame> {
        match self.first.take() {
            Some(frame) => Some(frame),
            None => self.rest.recv().await,
        }
    }

    /// Every piece joined into one frame, once synthesis has finished. For a
    /// player that can only take whole audio.
    pub async fn collect(mut self) -> PcmFrame {
        let mut all = PcmFrame {
            samples: Vec::new(),
            sample_rate_hz: 0,
        };
        while let Some(frame) = self.next().await {
            all.sample_rate_hz = frame.sample_rate_hz;
            all.samples.extend_from_slice(&frame.samples);
        }
        all
    }
}

/// Reads the current selection aloud, playing it as it is synthesized, and
/// closes the ledger row the read opened.
///
/// The voice hands audio over a sentence or so at a time
/// ([`TtsEngine::synthesize_streaming`]) and `play` receives it as a
/// [`PcmStream`] the moment the first piece exists, so the wait before any
/// sound is one sentence's synthesis rather than the whole selection's. The
/// rest is synthesized while the first pieces play.
///
/// Playback is a callback because the two callers reach the speakers by
/// different routes: this crate hands the audio to [`AudioIo`], while the app
/// plays it on a blocking thread so the capture mutex behind its `AudioIo` is
/// not held for the length of the audio. The action lifecycle is the same
/// either way, so it lives here and not at the call sites.
///
/// `play` receives the stop flag to poll and must return soon after it is set;
/// synthesis of the remaining text stops with it. The run is then closed as
/// cancelled rather than ok, and [`TtsOutcome::Stopped`] comes back so the
/// caller can reset its UI. `control` moves to [`ReadAloudPhase::Playing`]
/// when the first piece arrives, just before `play` runs, which is the window
/// the app holds Escape for.
///
/// A voice that fails part-way still plays what it made, and the run is
/// recorded as failed.
///
/// [`TtsEngine::synthesize_streaming`]: kea_engines::traits::TtsEngine::synthesize_streaming
pub async fn run_tts_with_player<F, Fut>(
    engines: &EngineRegistry,
    bindings: &BindingRepo,
    actions: &ActionRepo,
    textio: &dyn TextIo,
    settings: &TtsSettings,
    control: &ReadAloudControl,
    play: F,
) -> Result<TtsOutcome, String>
where
    F: FnOnce(PcmStream, Arc<AtomicBool>) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let Some(read) =
        begin_read(engines, bindings, actions, textio, settings, Some(control)).await?
    else {
        return Ok(TtsOutcome::Stopped);
    };
    let guard = ActionGuard::new(actions, read.action_id, "tts");
    let engine = match tts_engine(engines, &read.binding) {
        Ok(engine) => engine,
        Err(e) => return Err(guard.fail(e).await),
    };

    let (tx, mut rx) = mpsc::unbounded_channel();
    let stop = control.stop_flag();
    let sink: TtsChunkSink = Box::new(move |pcm| {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        tx.send(PcmFrame {
            samples: pcm.samples,
            sample_rate_hz: pcm.sample_rate_hz,
        })
        .is_ok()
    });
    let opts = tts_opts(&read.binding, settings);
    // `None` when a stop ended it. Either way the sink, and with it the
    // sending half of the channel, is dropped when this finishes, which is
    // how the player learns there is no more audio coming.
    let synthesis = async {
        tokio::select! {
            r = engine.synthesize_streaming(&read.text, opts, sink) => Some(r.map_err(|e| e.to_string())),
            () = control.stopped() => None,
        }
    };
    tokio::pin!(synthesis);

    // Nothing plays until the first piece exists.
    let mut finished: Option<Option<Result<(), String>>> = None;
    let first = tokio::select! {
        first = rx.recv() => first,
        r = &mut synthesis => {
            finished = Some(r);
            // Whatever it sent before finishing is still in the channel.
            rx.recv().await
        }
    };

    let Some(first) = first else {
        let outcome = match finished {
            Some(outcome) => outcome,
            None => synthesis.as_mut().await,
        };
        return match outcome {
            None => {
                guard.cancel(STOPPED_REASON).await;
                Ok(TtsOutcome::Stopped)
            }
            Some(Err(e)) => Err(guard.fail(e).await),
            Some(Ok(())) if control.stop_requested() => {
                guard.cancel(STOPPED_REASON).await;
                Ok(TtsOutcome::Stopped)
            }
            Some(Ok(())) => Err(guard.fail("the voice produced no audio").await),
        };
    };
    // A stop that landed as the first piece arrived must not start any audio.
    if control.stop_requested() {
        guard.cancel(STOPPED_REASON).await;
        return Ok(TtsOutcome::Stopped);
    }

    control.set_playing();
    let stream = PcmStream {
        first: Some(first),
        rest: rx,
    };
    let rest_of_synthesis = async {
        match finished {
            Some(outcome) => outcome,
            None => synthesis.as_mut().await,
        }
    };
    let (synthesized, played) = tokio::join!(rest_of_synthesis, play(stream, control.stop_flag()));

    match played {
        Ok(()) if control.stop_requested() => {
            guard.cancel(STOPPED_REASON).await;
            Ok(TtsOutcome::Stopped)
        }
        Err(e) => Err(guard.fail(e).await),
        Ok(()) => match synthesized {
            Some(Err(e)) => Err(guard.fail(e).await),
            _ => {
                guard.succeed().await;
                Ok(TtsOutcome::Finished)
            }
        },
    }
}

pub async fn run_tts(
    engines: &EngineRegistry,
    bindings: &BindingRepo,
    actions: &ActionRepo,
    textio: &dyn TextIo,
    audio: &dyn AudioIo,
    settings: &TtsSettings,
) -> Result<(), String> {
    let control = ReadAloudControl::default();
    let _run = control.try_begin();
    run_tts_with_player(
        engines,
        bindings,
        actions,
        textio,
        settings,
        &control,
        |stream, stop| async move {
            let pcm = stream.collect().await;
            audio.play_until(pcm, stop).await.map_err(|e| e.to_string())
        },
    )
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use kea_core::store::actions::ActionStatus;
    use kea_core::store::db::{open_pool, run_config_migrations, run_data_migrations};
    use kea_engines::noop::NoopTtsEngine;
    use kea_platform::{AudioIoError, DictationState, ReplaceMode, TextIoError};
    use std::sync::{Arc, Mutex};

    struct FakeTextIo {
        selection: String,
    }

    #[async_trait]
    impl TextIo for FakeTextIo {
        async fn capture_selection(&self) -> Result<String, TextIoError> {
            Ok(self.selection.clone())
        }

        async fn replace_with_mode(
            &self,
            _text: &str,
            _mode: ReplaceMode,
        ) -> Result<(), TextIoError> {
            Ok(())
        }
    }

    struct FakePlayAudioIo {
        last_played: Mutex<Option<PcmFrame>>,
    }

    impl FakePlayAudioIo {
        fn last_played(&self) -> Option<PcmFrame> {
            self.last_played.lock().unwrap().clone()
        }
    }

    impl Default for FakePlayAudioIo {
        fn default() -> Self {
            Self {
                last_played: Mutex::new(None),
            }
        }
    }

    #[async_trait]
    impl AudioIo for FakePlayAudioIo {
        async fn start_mic(
            &mut self,
        ) -> Result<tokio::sync::mpsc::Receiver<PcmFrame>, AudioIoError> {
            let (_tx, rx) = tokio::sync::mpsc::channel(1);
            Ok(rx)
        }

        async fn stop_mic(&mut self) -> Result<PcmFrame, AudioIoError> {
            Ok(PcmFrame {
                samples: vec![],
                sample_rate_hz: 16_000,
            })
        }

        fn current_level(&self) -> f32 {
            0.0
        }

        fn state(&self) -> DictationState {
            DictationState::Idle
        }

        async fn play(&self, pcm: PcmFrame) -> Result<(), AudioIoError> {
            *self.last_played.lock().unwrap() = Some(pcm);
            Ok(())
        }
    }

    async fn test_repos() -> (BindingRepo, ActionRepo) {
        let config_pool = open_pool("sqlite::memory:").await.unwrap();
        run_config_migrations(&config_pool).await.unwrap();
        let data_pool = open_pool("sqlite::memory:").await.unwrap();
        run_data_migrations(&data_pool).await.unwrap();
        (BindingRepo::new(config_pool), ActionRepo::new(data_pool))
    }

    #[test]
    fn tts_declares_tts_slot_and_read_selection() {
        let f = TtsFeature;
        assert_eq!(f.id(), "tts");
        assert_eq!(f.required_caps()[0].name, "tts");
        assert_eq!(f.required_caps()[0].kind, CapKind::Tts);
        let cmds = f.commands();
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0].id, "read_selection");
        assert_eq!(cmds[0].title, "Read Selection Aloud");
        assert!(cmds[0].default_accelerator.is_some());
    }

    #[tokio::test]
    async fn run_tts_plays_synthesized_audio() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(NoopTtsEngine));

        let fake_audio = FakePlayAudioIo::default();
        let fake_text = FakeTextIo {
            selection: "hello world".into(),
        };

        let (bindings, actions) = test_repos().await;
        let settings = TtsSettings::default();

        run_tts(
            &reg,
            &bindings,
            &actions,
            &fake_text,
            &fake_audio,
            &settings,
        )
        .await
        .unwrap();

        let played = fake_audio.last_played().expect("audio should be played");
        assert!(!played.samples.is_empty());
        assert_eq!(played.sample_rate_hz, 24_000);

        let rows = actions.recent(1).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].feature_id, "tts");
        assert_eq!(rows[0].command, "read_selection");
        assert_eq!(rows[0].engine_id, "noop-tts");
        assert_eq!(rows[0].status, ActionStatus::Ok);
    }

    #[tokio::test]
    async fn run_tts_synthesize_returns_pcm_no_audio_needed() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(NoopTtsEngine));

        let fake_text = FakeTextIo {
            selection: "hello world".into(),
        };

        let (bindings, actions) = test_repos().await;
        let settings = TtsSettings::default();

        let (action_id, pcm) = run_tts_synthesize(&reg, &bindings, &actions, &fake_text, &settings)
            .await
            .unwrap();

        assert!(!pcm.samples.is_empty());
        assert_eq!(pcm.sample_rate_hz, 24_000);
        assert!(action_id > 0);
    }

    #[tokio::test]
    async fn run_tts_rejects_empty_selection() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(NoopTtsEngine));

        let fake_audio = FakePlayAudioIo::default();
        let fake_text = FakeTextIo {
            selection: "   ".into(),
        };

        let (bindings, actions) = test_repos().await;

        let err = run_tts(
            &reg,
            &bindings,
            &actions,
            &fake_text,
            &fake_audio,
            &TtsSettings::default(),
        )
        .await
        .unwrap_err();
        assert_eq!(err, "no selection");
        assert!(fake_audio.last_played().is_none());
    }

    // ---- stop / toggle ---------------------------------------------------

    use kea_engines::traits::{AudioPcm, EngineCaps, EngineError, TtsEngine};
    use std::time::Duration;

    /// Synthesis that never finishes, standing in for a slow cloud request.
    struct HangingTtsEngine;

    #[async_trait]
    impl TtsEngine for HangingTtsEngine {
        fn id(&self) -> &str {
            "noop-tts"
        }
        fn capabilities(&self) -> EngineCaps {
            EngineCaps {
                models: vec!["noop".into()],
            }
        }
        async fn synthesize(&self, _text: &str, _opts: TtsOpts) -> Result<AudioPcm, EngineError> {
            std::future::pending().await
        }
    }

    /// Output that plays until told to stop, like real audio would until its
    /// buffer drains. Records when playback started and when it returned.
    #[derive(Default)]
    struct EndlessAudioIo {
        started: AtomicBool,
        returned: AtomicBool,
    }

    #[async_trait]
    impl AudioIo for EndlessAudioIo {
        async fn start_mic(
            &mut self,
        ) -> Result<tokio::sync::mpsc::Receiver<PcmFrame>, AudioIoError> {
            let (_tx, rx) = tokio::sync::mpsc::channel(1);
            Ok(rx)
        }
        async fn stop_mic(&mut self) -> Result<PcmFrame, AudioIoError> {
            Ok(PcmFrame {
                samples: vec![],
                sample_rate_hz: 16_000,
            })
        }
        fn current_level(&self) -> f32 {
            0.0
        }
        fn state(&self) -> DictationState {
            DictationState::Idle
        }
        async fn play_until(
            &self,
            _pcm: PcmFrame,
            cancel: Arc<AtomicBool>,
        ) -> Result<(), AudioIoError> {
            self.started.store(true, Ordering::SeqCst);
            while !cancel.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
            self.returned.store(true, Ordering::SeqCst);
            Ok(())
        }
    }

    async fn wait_for(phase: ReadAloudPhase, control: &ReadAloudControl) {
        for _ in 0..1000 {
            if control.phase() == phase {
                return;
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        panic!("never reached {phase:?}, stuck in {:?}", control.phase());
    }

    #[test]
    fn the_shortcut_starts_when_idle_and_stops_otherwise() {
        assert_eq!(
            read_aloud_press(ReadAloudPhase::Idle),
            ReadAloudPress::Start
        );
        assert_eq!(
            read_aloud_press(ReadAloudPhase::Synthesizing),
            ReadAloudPress::Stop
        );
        assert_eq!(
            read_aloud_press(ReadAloudPhase::Playing),
            ReadAloudPress::Stop
        );
    }

    #[test]
    fn escape_stops_only_while_playing_and_only_with_the_setting_on() {
        use ReadAloudPhase::*;
        assert!(escape_stops_read_aloud(Playing, true));
        // Synthesis has no audio to silence and Escape is not even registered
        // then; a stray press must not abort it.
        assert!(!escape_stops_read_aloud(Synthesizing, true));
        assert!(!escape_stops_read_aloud(Idle, true));
        // The switch off means Escape is ignored in every phase.
        assert!(!escape_stops_read_aloud(Playing, false));
        assert!(!escape_stops_read_aloud(Synthesizing, false));
        assert!(!escape_stops_read_aloud(Idle, false));
    }

    #[test]
    fn the_control_admits_one_run_and_resets_when_it_ends() {
        let control = ReadAloudControl::default();
        assert_eq!(control.phase(), ReadAloudPhase::Idle);
        assert!(!control.request_stop(), "nothing to stop when idle");

        let run = control.try_begin().expect("idle control admits a run");
        assert_eq!(control.phase(), ReadAloudPhase::Synthesizing);
        assert!(control.try_begin().is_none(), "no second voice on top");

        control.set_playing();
        assert_eq!(control.phase(), ReadAloudPhase::Playing);

        assert!(control.request_stop());
        assert!(control.stop_requested());

        drop(run);
        assert_eq!(control.phase(), ReadAloudPhase::Idle);
        assert!(
            !control.stop_requested(),
            "a stop must not leak into the next run"
        );
        assert!(control.try_begin().is_some());
    }

    #[tokio::test]
    async fn a_stop_requested_before_anyone_waits_is_not_lost() {
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();
        control.request_stop();
        tokio::time::timeout(Duration::from_secs(1), control.stopped())
            .await
            .expect("stopped() resolves for a stop that landed first");
    }

    #[tokio::test]
    async fn stopping_playback_ends_play_and_closes_the_row_as_stopped() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(NoopTtsEngine));
        let audio = Arc::new(EndlessAudioIo::default());
        let text = FakeTextIo {
            selection: "hello".into(),
        };
        let (bindings, actions) = test_repos().await;
        let settings = TtsSettings::default();
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();

        let run = run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &settings,
            &control,
            |stream, stop| {
                let audio = Arc::clone(&audio);
                async move {
                    let pcm = stream.collect().await;
                    audio.play_until(pcm, stop).await.map_err(|e| e.to_string())
                }
            },
        );
        let stopper = async {
            wait_for(ReadAloudPhase::Playing, &control).await;
            assert!(!audio.returned.load(Ordering::SeqCst), "still playing");
            assert!(control.request_stop());
        };
        let (outcome, ()) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(run, stopper) })
                .await
                .expect("play() must end once stopped, not run to the end of the audio");

        assert_eq!(outcome.unwrap(), TtsOutcome::Stopped);
        assert!(audio.returned.load(Ordering::SeqCst));
        let rows = actions.recent(1).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].status, ActionStatus::Cancelled);
    }

    #[tokio::test]
    async fn stopping_synthesis_aborts_it_and_closes_the_row_as_stopped() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(HangingTtsEngine));
        let audio = EndlessAudioIo::default();
        let text = FakeTextIo {
            selection: "hello".into(),
        };
        let (bindings, actions) = test_repos().await;
        let settings = TtsSettings::default();
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();

        let run = run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &settings,
            &control,
            |stream, stop| async {
                let pcm = stream.collect().await;
                audio.play_until(pcm, stop).await.map_err(|e| e.to_string())
            },
        );
        let stopper = async {
            // Give the run time to reach the engine, then stop mid-synthesis.
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert_eq!(control.phase(), ReadAloudPhase::Synthesizing);
            assert!(control.request_stop());
        };
        let (outcome, ()) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(run, stopper) })
                .await
                .expect("a stop must abort synthesis that would otherwise never return");

        assert_eq!(outcome.unwrap(), TtsOutcome::Stopped);
        assert!(
            !audio.started.load(Ordering::SeqCst),
            "nothing may play after a stop during synthesis"
        );
        let rows = actions.recent(1).await.unwrap();
        assert_eq!(rows[0].status, ActionStatus::Cancelled);
    }

    #[tokio::test]
    async fn a_finished_read_is_ok_not_stopped() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(NoopTtsEngine));
        let audio = FakePlayAudioIo::default();
        let text = FakeTextIo {
            selection: "hello".into(),
        };
        let (bindings, actions) = test_repos().await;
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();

        let outcome = run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &TtsSettings::default(),
            &control,
            |stream, _stop| async {
                let pcm = stream.collect().await;
                audio.play(pcm).await.map_err(|e| e.to_string())
            },
        )
        .await
        .unwrap();

        assert_eq!(outcome, TtsOutcome::Finished);
        assert_eq!(actions.recent(1).await.unwrap()[0].status, ActionStatus::Ok);
    }

    // ---- live playback ---------------------------------------------------

    /// A voice that hands over its first sentence, then waits to be released
    /// before the second, and records what it was asked to say and whether it
    /// was told to stop.
    #[derive(Default)]
    struct SteppedTtsEngine {
        release: tokio::sync::Notify,
        heard: Mutex<Option<String>>,
        stopped_early: AtomicBool,
        finished: AtomicBool,
    }

    fn piece(n: usize) -> AudioPcm {
        AudioPcm {
            samples: vec![0.1; n],
            sample_rate_hz: 24_000,
        }
    }

    #[async_trait]
    impl TtsEngine for SteppedTtsEngine {
        fn id(&self) -> &str {
            "noop-tts"
        }
        fn capabilities(&self) -> EngineCaps {
            EngineCaps {
                models: vec!["noop".into()],
            }
        }
        async fn synthesize(&self, _text: &str, _opts: TtsOpts) -> Result<AudioPcm, EngineError> {
            Ok(piece(10))
        }
        async fn synthesize_streaming(
            &self,
            text: &str,
            _opts: TtsOpts,
            mut on_chunk: kea_engines::traits::TtsChunkSink,
        ) -> Result<(), EngineError> {
            *self.heard.lock().unwrap() = Some(text.to_string());
            if !on_chunk(piece(10)) {
                self.stopped_early.store(true, Ordering::SeqCst);
                return Ok(());
            }
            self.release.notified().await;
            if !on_chunk(piece(20)) {
                self.stopped_early.store(true, Ordering::SeqCst);
                return Ok(());
            }
            self.finished.store(true, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn playback_starts_on_the_first_piece_while_the_rest_is_synthesized() {
        let engine = Arc::new(SteppedTtsEngine::default());
        let mut reg = EngineRegistry::default();
        reg.register_tts(engine.clone());
        let text = FakeTextIo {
            selection: "First sentence. Second sentence.".into(),
        };
        let (bindings, actions) = test_repos().await;
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();
        let played = Mutex::new(Vec::new());
        let settings = TtsSettings::default();

        let run = run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &settings,
            &control,
            |mut stream, _stop| {
                let (engine, played) = (engine.clone(), &played);
                async move {
                    let first = stream.next().await.expect("a first piece");
                    // Audio is in hand while the voice is still on sentence two.
                    assert!(!engine.finished.load(Ordering::SeqCst));
                    played.lock().unwrap().push(first.samples.len());
                    engine.release.notify_one();
                    while let Some(more) = stream.next().await {
                        played.lock().unwrap().push(more.samples.len());
                    }
                    Ok(())
                }
            },
        );
        let outcome = tokio::time::timeout(Duration::from_secs(5), run)
            .await
            .expect("the read finishes")
            .unwrap();

        assert_eq!(outcome, TtsOutcome::Finished);
        assert_eq!(
            *played.lock().unwrap(),
            vec![10, 20],
            "every piece, in order"
        );
        assert_eq!(actions.recent(1).await.unwrap()[0].status, ActionStatus::Ok);
    }

    #[tokio::test]
    async fn stopping_mid_read_also_stops_the_voice() {
        let engine = Arc::new(SteppedTtsEngine::default());
        let mut reg = EngineRegistry::default();
        reg.register_tts(engine.clone());
        let text = FakeTextIo {
            selection: "First. Second.".into(),
        };
        let (bindings, actions) = test_repos().await;
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();
        let settings = TtsSettings::default();

        let run = run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &settings,
            &control,
            |mut stream, stop| async move {
                stream.next().await;
                while !stop.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(2)).await;
                }
                Ok(())
            },
        );
        let stopper = async {
            wait_for(ReadAloudPhase::Playing, &control).await;
            assert!(control.request_stop());
            // The voice is waiting on sentence two; let it try to hand it over.
            engine.release.notify_one();
        };
        let (outcome, ()) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(run, stopper) })
                .await
                .expect("a stop ends the read");

        assert_eq!(outcome.unwrap(), TtsOutcome::Stopped);
        assert!(
            !engine.finished.load(Ordering::SeqCst),
            "no second sentence"
        );
        assert_eq!(
            actions.recent(1).await.unwrap()[0].status,
            ActionStatus::Cancelled
        );
    }

    #[tokio::test]
    async fn markdown_is_removed_before_the_voice_sees_it() {
        let engine = Arc::new(SteppedTtsEngine::default());
        let mut reg = EngineRegistry::default();
        reg.register_tts(engine.clone());
        let text = FakeTextIo {
            selection: "**Where it goes over your head:**\n\n- a [link](https://x.y)".into(),
        };
        let (bindings, actions) = test_repos().await;
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();
        engine.release.notify_one();

        run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &TtsSettings::default(),
            &control,
            |stream, _stop| async {
                stream.collect().await;
                Ok(())
            },
        )
        .await
        .unwrap();

        assert_eq!(
            engine.heard.lock().unwrap().as_deref(),
            Some("Where it goes over your head:\na link")
        );
    }

    #[tokio::test]
    async fn a_selection_of_only_formatting_is_refused_without_a_row() {
        let mut reg = EngineRegistry::default();
        reg.register_tts(Arc::new(NoopTtsEngine));
        let text = FakeTextIo {
            selection: "![](badge.svg)\n\n---".into(),
        };
        let (bindings, actions) = test_repos().await;
        let control = ReadAloudControl::default();
        let _run = control.try_begin().unwrap();

        let err = run_tts_with_player(
            &reg,
            &bindings,
            &actions,
            &text,
            &TtsSettings::default(),
            &control,
            |_stream, _stop| async { Ok(()) },
        )
        .await
        .unwrap_err();

        assert!(err.contains("only formatting"), "{err}");
        assert!(actions.recent(1).await.unwrap().is_empty());
    }
}
