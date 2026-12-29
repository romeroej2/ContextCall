//! Interview mode runtime: two warm Claude conversations per recording session.
//!
//! The fast tier drafts what the candidate can say (first token in ~1 s with
//! thinking off); the deep tier (Opus) streams the technical depth alongside.
//! Both keep the whole interview as context, so follow-ups make sense. A new
//! question interrupts whatever is still streaming.

use contextcall_core::intelligence::anthropic_client::{
    self, AnthropicAuth, AnthropicConfig, AnthropicSession,
};
use contextcall_core::intelligence::claude_client::{ClaudeCliConfig, ClaudeCliSession};
use contextcall_core::intelligence::conversation::{ContentBlock, ConversationSession, TurnEvent};
use contextcall_core::intelligence::interview_engine::{
    self, CopilotRole, GateOutput, InterviewProfile, InterviewTracker, NoneGate, QuestionSignal,
};
use contextcall_core::models::Utterance;
use contextcall_core::settings::AppSettings;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, oneshot};

pub const QUESTION_EVENT: &str = "interview-question";
pub const ANSWER_EVENT: &str = "interview-answer";
pub const STATUS_EVENT: &str = "interview-status";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Fast,
    Deep,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionPayload {
    pub id: String,
    pub question: String,
    pub manual: bool,
    pub asked_at: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerPayload {
    pub id: String,
    pub tier: Tier,
    /// "delta" | "done" | "dismissed" | "error"
    pub kind: &'static str,
    pub text: String,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusPayload {
    /// "starting" | "ready" | "error" | "stopped"
    pub state: &'static str,
    pub message: String,
    pub fast_model: String,
    pub deep_model: Option<String>,
}

struct Tiered {
    session: tokio::sync::Mutex<Arc<dyn ConversationSession>>,
    /// Generation of the question turn this session is streaming (0 = none; the
    /// priming turn never counts, so it is never interrupted).
    answering: AtomicU64,
}

#[derive(Clone)]
struct AnswerRequest {
    id: String,
    turn: Vec<ContentBlock>,
    generation: u64,
    started: Instant,
    manual: bool,
}

pub struct InterviewRuntime {
    app: AppHandle,
    fast: Tiered,
    deep: Option<Tiered>,
    tracker: Mutex<InterviewTracker>,
    segment_epoch: AtomicU64,
    generation: AtomicU64,
    auto_answer: bool,
    library: Arc<contextcall_core::intelligence::document_library::DocumentLibrary>,
    stopped: std::sync::atomic::AtomicBool,
    settings: AppSettings,
    workspace: PathBuf,
    priming: Vec<ContentBlock>,
}

fn claude_config(
    settings: &AppSettings,
    workspace: PathBuf,
    tier: Tier,
    language: &str,
) -> ClaudeCliConfig {
    let role = CopilotRole::from_setting(&settings.interview_role);
    let (model, system_prompt, thinking, web_search) = match tier {
        Tier::Fast => (
            settings.interview_fast_model.clone(),
            interview_engine::fast_system_prompt(language, role),
            false,
            false,
        ),
        Tier::Deep => (
            settings.interview_deep_model.clone(),
            interview_engine::deep_system_prompt(language, role),
            settings.interview_deep_thinking,
            settings.interview_deep_web_search,
        ),
    };
    ClaudeCliConfig {
        command_path: settings.claude_cli_path.clone(),
        model,
        system_prompt,
        working_dir: workspace,
        thinking,
        effort: None,
        web_search,
    }
}

/// Interview model settings hold CLI aliases; the Messages API needs full ids.
pub(crate) fn api_model_id(model: &str) -> String {
    match model.trim().to_ascii_lowercase().as_str() {
        "haiku" => "claude-haiku-5-5".into(),
        "sonnet" => "claude-sonnet-5-5".into(),
        "opus" => "claude-opus-5-5".into(),
        "" => anthropic_client::DEFAULT_MODEL.into(),
        _ => model.trim().to_string(),
    }
}

/// Same tiers over the Anthropic Messages API (Console key from the keychain).
/// Thinking and web search are CLI-only options and are not used here.
fn anthropic_config(
    settings: &AppSettings,
    tier: Tier,
    language: &str,
) -> Result<AnthropicConfig, String> {
    let key = contextcall_core::keychain::KeyEntry::anthropic_api_key()
        .load()
        .filter(|key| !key.trim().is_empty())
        .ok_or("Add your Anthropic API key in Settings → AI → Anthropic API")?;
    let role = CopilotRole::from_setting(&settings.interview_role);
    let (model, system_prompt, max_tokens) = match tier {
        Tier::Fast => (
            &settings.interview_fast_model,
            interview_engine::fast_system_prompt(language, role),
            600,
        ),
        Tier::Deep => (
            &settings.interview_deep_model,
            interview_engine::deep_system_prompt(language, role),
            1500,
        ),
    };
    let base_url = settings.anthropic_api_base_url.trim();
    Ok(AnthropicConfig {
        base_url: if base_url.is_empty() {
            anthropic_client::DEFAULT_BASE_URL.into()
        } else {
            base_url.to_string()
        },
        system_prompt,
        max_tokens,
        ..AnthropicConfig::new(
            AnthropicAuth::from_mode(&settings.anthropic_api_auth_mode, key),
            api_model_id(model),
        )
    })
}

async fn spawn_session(
    settings: &AppSettings,
    workspace: PathBuf,
    tier: Tier,
) -> Result<Arc<dyn ConversationSession>, String> {
    let language = settings.answer_locale().to_owned();
    match settings.interview_backend.as_str() {
        "anthropic-api" => {
            let session = AnthropicSession::new(anthropic_config(settings, tier, &language)?);
            Ok(Arc::new(session) as Arc<dyn ConversationSession>)
        }
        _ => {
            let config = claude_config(settings, workspace, tier, &language);
            let session = ClaudeCliSession::spawn(&config).await?;
            Ok(Arc::new(session) as Arc<dyn ConversationSession>)
        }
    }
}

pub fn load_profile(settings: &AppSettings) -> Result<InterviewProfile, String> {
    let resume = match settings
        .interview_resume_path
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        Some(path) => Some(interview_engine::load_resume(std::path::Path::new(path))?),
        None => None,
    };
    Ok(InterviewProfile {
        role: CopilotRole::from_setting(&settings.interview_role),
        resume,
        job_description: settings.interview_job_description.clone(),
        extra_context: if settings.is_consultant_mode() {
            format!(
                "{}\nMeeting strategy: {}\nObjective: {}",
                settings.interview_extra_context,
                settings.meeting_guide.strategy(),
                settings.meeting_guide.objective
            )
        } else {
            settings.interview_extra_context.clone()
        },
        response_language: settings.answer_locale().to_owned(),
    })
}

fn emit_status(
    app: &AppHandle,
    state: &'static str,
    message: impl Into<String>,
    settings: &AppSettings,
) {
    let _ = app.emit(
        STATUS_EVENT,
        &StatusPayload {
            state,
            message: message.into(),
            fast_model: settings.interview_fast_model.clone(),
            deep_model: settings
                .interview_deep_enabled
                .then(|| settings.interview_deep_model.clone()),
        },
    );
}

impl InterviewRuntime {
    /// Spawn both sessions and send the profile so they are warm before the first question.
    pub async fn start(
        app: AppHandle,
        settings: AppSettings,
        workspace: PathBuf,
    ) -> Result<Arc<Self>, String> {
        emit_status(&app, "starting", "Starting copilot…", &settings);
        let profile = load_profile(&settings)?;

        let fast_fut = spawn_session(&settings, workspace.clone(), Tier::Fast);
        let deep_fut = async {
            if settings.interview_deep_enabled {
                spawn_session(&settings, workspace.clone(), Tier::Deep)
                    .await
                    .map(Some)
            } else {
                Ok(None)
            }
        };
        let (fast, deep, library) = tokio::join!(
            fast_fut,
            deep_fut,
            crate::engine::load_document_library(&settings),
        );
        let library = Arc::new(library?);
        let fast = fast?;
        let deep = match deep {
            Ok(deep) => deep,
            Err(err) => {
                log::warn!("interview deep tier unavailable: {err}");
                let mut fast_only = settings.clone();
                fast_only.interview_deep_enabled = false;
                emit_status(
                    &app,
                    "error",
                    format!("Deep answers unavailable: {err}"),
                    &fast_only,
                );
                None
            }
        };

        let priming = interview_engine::priming_turn(&profile);
        let fast_prime = Arc::clone(&fast);
        let deep_prime = deep.clone();
        let runtime = Arc::new(Self {
            app: app.clone(),
            fast: Tiered {
                session: tokio::sync::Mutex::new(fast),
                answering: AtomicU64::new(0),
            },
            deep: deep.map(|session| Tiered {
                session: tokio::sync::Mutex::new(session),
                answering: AtomicU64::new(0),
            }),
            tracker: Mutex::new(InterviewTracker::new()),
            segment_epoch: AtomicU64::new(0),
            generation: AtomicU64::new(0),
            auto_answer: settings.interview_auto_answer,
            library,
            stopped: std::sync::atomic::AtomicBool::new(false),
            settings: settings.clone(),
            workspace,
            priming: priming.clone(),
        });

        let started = Instant::now();
        let fast_prime = prime(fast_prime, priming.clone());
        let deep_prime = deep_prime.map(|session| prime(session, priming));
        let status_app = app.clone();
        let mut status_settings = settings;
        status_settings.interview_deep_enabled = runtime.deep.is_some();
        let weak_runtime = Arc::downgrade(&runtime);
        tauri::async_runtime::spawn(async move {
            let (fast_result, _) = tokio::join!(fast_prime, async {
                if let Some(deep_prime) = deep_prime {
                    if let Err(err) = deep_prime.await {
                        log::warn!("interview deep priming failed: {err}");
                    }
                }
            });
            let Some(runtime) = weak_runtime.upgrade() else {
                return;
            };
            if runtime.stopped.load(Ordering::SeqCst) {
                return;
            }
            match fast_result {
                Ok(()) => {
                    log::info!(
                        "interview copilot primed in {}ms",
                        started.elapsed().as_millis()
                    );
                    emit_status(&status_app, "ready", "Copilot ready", &status_settings);
                }
                Err(err) => emit_status(&status_app, "error", err, &status_settings),
            }
        });

        Ok(runtime)
    }

    pub fn on_utterance(self: &Arc<Self>, utterance: &Utterance, continues: bool) {
        let mut tracker = self.tracker.lock().unwrap();
        let epoch = self.segment_epoch.fetch_add(1, Ordering::SeqCst) + 1;
        let trigger = tracker.on_segment(&utterance.speaker, &utterance.text, continues);
        drop(tracker);
        if !self.auto_answer {
            let _ = self.app.emit("copilot-trace", "manual-only");
            return;
        }
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        if let Some(trigger) = trigger {
            let _ = self.app.emit(
                "copilot-trace",
                match trigger.signal {
                    QuestionSignal::Explicit => "explicit-question",
                    _ => "likely-question",
                },
            );
            self.ask(trigger.question, trigger.signal, false, false);
        } else if continues && matches!(utterance.speaker, contextcall_core::models::Speaker::Them)
        {
            // A very short trailing fragment may be discarded by the VAD.
            // Cancel this fallback on the next final, manual request or shutdown.
            let runtime = Arc::downgrade(self);
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(3800)).await;
                let Some(runtime) = runtime.upgrade() else {
                    return;
                };
                let mut tracker = runtime.tracker.lock().unwrap();
                if runtime.stopped.load(Ordering::SeqCst)
                    || runtime.segment_epoch.load(Ordering::SeqCst) != epoch
                {
                    return;
                }
                let trigger = tracker.finish_question();
                drop(tracker);
                if let Some(trigger) = trigger {
                    let _ = runtime.app.emit("copilot-trace", "cut-fallback");
                    runtime.ask(trigger.question, trigger.signal, false, false);
                }
            });
        } else {
            let _ = self.app.emit("copilot-trace", "no-question");
        }
    }

    /// Answer on demand: a typed question (answered as the user's own knowledge
    /// question), or what the interviewer just said.
    pub fn answer_now(self: &Arc<Self>, question: Option<String>) -> Result<(), String> {
        self.segment_epoch.fetch_add(1, Ordering::SeqCst);
        match question
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty())
        {
            Some(typed) => self.ask(typed, QuestionSignal::Explicit, true, true),
            None => {
                let heard = self
                    .tracker
                    .lock()
                    .unwrap()
                    .take_manual_question()
                    .ok_or("Nothing from the other side yet — type a question instead")?;
                self.ask(heard, QuestionSignal::Explicit, true, false);
            }
        }
        Ok(())
    }

    fn ask(self: &Arc<Self>, question: String, signal: QuestionSignal, manual: bool, direct: bool) {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let id = uuid::Uuid::new_v4().to_string();
        let context = self.tracker.lock().unwrap().take_context(&question);
        log::info!(
            "interview question: signal={signal:?} manual={manual} direct={direct} chars={} contextLines={}",
            question.chars().count(),
            context.len()
        );

        let _ = self.app.emit(
            QUESTION_EVENT,
            &QuestionPayload {
                id: id.clone(),
                question: question.clone(),
                manual,
                asked_at: chrono::Utc::now().to_rfc3339(),
            },
        );

        let mut turn = if direct {
            interview_engine::direct_question_turn(&question, &context)
        } else if manual {
            interview_engine::manual_response_turn(&question, &context)
        } else {
            interview_engine::question_turn(&question, &context)
        };
        let started = Instant::now();
        let reference_query = self.settings.meeting_guide.query(&question);
        let terms = self.settings.meeting_guide.hints(&question);
        if !terms.is_empty() {
            turn.push(ContentBlock::text(format!(
                "Possible project spellings, reference data only: {:?}",
                terms
            )));
        }
        let library = Arc::clone(&self.library);
        let runtime = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let references =
                tokio::task::spawn_blocking(move || library.context_for_question(&reference_query))
                    .await
                    .unwrap_or_default();
            if !runtime.is_current(generation) {
                let _ = runtime.app.emit("copilot-trace", "superseded");
                return;
            }
            turn.extend(references);
            runtime.dispatch_answer(
                AnswerRequest {
                    id,
                    turn,
                    generation,
                    started,
                    manual,
                },
                signal != QuestionSignal::Explicit && !manual,
            );
        });
    }

    fn dispatch_answer(self: &Arc<Self>, request: AnswerRequest, wait_for_gate: bool) {
        let (gate_open_tx, gate_open_rx) = oneshot::channel::<bool>();

        let runtime = Arc::clone(self);
        let fast_request = request.clone();
        tauri::async_runtime::spawn(async move {
            runtime
                .run_tier(Tier::Fast, fast_request, Some(gate_open_tx))
                .await;
        });

        if self.deep.is_some() {
            let runtime = Arc::clone(self);
            // Explicit questions start the deep tier at once; likely ones wait for the
            // fast tier to confirm this is a real question (not NONE).
            tauri::async_runtime::spawn(async move {
                if wait_for_gate && !gate_open_rx.await.unwrap_or(false) {
                    if runtime.is_current(request.generation) {
                        let _ = runtime.app.emit(
                            ANSWER_EVENT,
                            &AnswerPayload {
                                id: request.id,
                                tier: Tier::Deep,
                                kind: "dismissed",
                                text: String::new(),
                                elapsed_ms: request.started.elapsed().as_millis() as u64,
                            },
                        );
                    }
                    return;
                }
                runtime.run_tier(Tier::Deep, request, None).await;
            });
        }
    }

    fn tier(&self, tier: Tier) -> Option<&Tiered> {
        match tier {
            Tier::Fast => Some(&self.fast),
            Tier::Deep => self.deep.as_ref(),
        }
    }

    fn is_current(&self, generation: u64) -> bool {
        !self.stopped.load(Ordering::SeqCst) && self.generation.load(Ordering::SeqCst) == generation
    }

    async fn run_tier(
        self: Arc<Self>,
        tier: Tier,
        request: AnswerRequest,
        mut gate_open: Option<oneshot::Sender<bool>>,
    ) {
        let AnswerRequest {
            id,
            turn,
            generation,
            started,
            manual,
        } = request;
        let Some(tiered) = self.tier(tier) else {
            return;
        };
        if !self.is_current(generation) {
            return;
        }
        let emit = |kind: &'static str, text: String| {
            let _ = self.app.emit(
                ANSWER_EVENT,
                &AnswerPayload {
                    id: id.clone(),
                    tier,
                    kind,
                    text,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                },
            );
        };
        let session = {
            let mut slot = tiered.session.lock().await;
            if !slot.is_alive() {
                match spawn_session(&self.settings, self.workspace.clone(), tier).await {
                    Ok(replacement) => {
                        if let Err(err) =
                            prime(Arc::clone(&replacement), self.priming.clone()).await
                        {
                            if self.is_current(generation) {
                                emit("error", err);
                            }
                            return;
                        }
                        *slot = replacement;
                    }
                    Err(err) => {
                        if self.is_current(generation) {
                            emit("error", err);
                        }
                        return;
                    }
                }
            }
            Arc::clone(&slot)
        };
        if !self.is_current(generation) {
            return;
        }
        if tiered.answering.swap(generation, Ordering::SeqCst) != 0 {
            // A stalled write must not block the next turn indefinitely.
            if tokio::time::timeout(Duration::from_secs(2), session.interrupt())
                .await
                .is_err()
            {
                session.abort().await;
                if self.is_current(generation) {
                    emit(
                        "error",
                        "The AI connection stalled. Ask the question again.".into(),
                    );
                }
                return;
            }
        }
        if !self.is_current(generation) {
            return;
        }

        let (tx, mut rx) = mpsc::unbounded_channel();
        let send_session = Arc::clone(&session);
        let runtime = Arc::clone(&self);
        let send = tokio::spawn(async move {
            let result = send_session.send_turn(turn, tx).await;
            if let Some(tiered) = runtime.tier(tier) {
                let _ = tiered.answering.compare_exchange(
                    generation,
                    0,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                );
            }
            result
        });

        let mut gate = NoneGate::default();
        let mut released = false;
        let mut dismissed = false;
        let mut received_delta = false;
        let deadline = tokio::time::Instant::now()
            + match tier {
                Tier::Fast => Duration::from_secs(60),
                Tier::Deep => Duration::from_secs(120),
            };
        loop {
            let event = match tokio::time::timeout_at(deadline, rx.recv()).await {
                Ok(Some(event)) => event,
                Ok(None) => break,
                Err(_) => {
                    if self.is_current(generation) {
                        session.abort().await;
                        emit(
                            "error",
                            "The AI answer timed out. Ask again to retry.".into(),
                        );
                    }
                    return;
                }
            };
            if !self.is_current(generation) {
                let _ = self.app.emit("copilot-trace", "superseded");
                // Superseded: the newer question's run_tier interrupts this turn.
                break;
            }
            if matches!(&event, TurnEvent::Done { text, .. } if text.trim().is_empty())
                && !received_delta
            {
                emit(
                    "error",
                    "The AI returned an empty answer. Try again.".into(),
                );
                break;
            }
            let output = match &event {
                TurnEvent::TextDelta(delta) => {
                    received_delta |= !delta.trim().is_empty();
                    gate.push(delta)
                }
                TurnEvent::Done { text, .. } if !received_delta && !text.is_empty() => {
                    match gate.push(text) {
                        GateOutput::Pending => gate.finish(),
                        output => output,
                    }
                }
                TurnEvent::Done { .. } => gate.finish(),
                TurnEvent::Error(_) => GateOutput::Pending,
            };
            match output {
                GateOutput::Emit(text) => {
                    if !released {
                        released = true;
                        log::info!(
                            "interview {tier:?} first text after {}ms",
                            started.elapsed().as_millis()
                        );
                        if let Some(tx) = gate_open.take() {
                            let _ = tx.send(true);
                        }
                    }
                    if !text.is_empty() {
                        emit("delta", text);
                    }
                }
                GateOutput::Suppressed => {
                    if !dismissed {
                        dismissed = true;
                        if let Some(tx) = gate_open.take() {
                            let _ = tx.send(false);
                        }
                        if manual {
                            emit(
                                "error",
                                "The AI did not provide an answer. Try again.".into(),
                            );
                        } else {
                            emit("dismissed", String::new());
                        }
                    }
                }
                GateOutput::Pending => {}
            }
            match event {
                TurnEvent::Done { text, .. } => {
                    if !gate.is_suppressed() {
                        emit("done", text);
                    }
                    break;
                }
                TurnEvent::Error(err) => {
                    if err != "interrupted" {
                        emit("error", err);
                    }
                    break;
                }
                TurnEvent::TextDelta(_) => {}
            }
        }

        if let Some(tx) = gate_open.take() {
            let _ = tx.send(false);
        }
        if !self.is_current(generation) {
            return;
        }
        if let Ok(Err(err)) = send.await {
            if self.is_current(generation) {
                emit("error", err);
            }
        }
    }

    pub async fn shutdown(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.fast.session.lock().await.abort().await;
        if let Some(deep) = &self.deep {
            deep.session.lock().await.abort().await;
        }
    }
}

async fn prime(
    session: Arc<dyn ConversationSession>,
    turn: Vec<ContentBlock>,
) -> Result<(), String> {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let send = session.send_turn(turn, tx);
    let wait = async {
        while let Some(event) = rx.recv().await {
            match event {
                TurnEvent::Done { .. } => return Ok(()),
                TurnEvent::Error(err) => return Err(err),
                TurnEvent::TextDelta(_) => {}
            }
        }
        Err("Interview session closed while loading the profile".to_string())
    };
    match tokio::time::timeout(Duration::from_secs(45), async {
        let (sent, waited) = tokio::join!(send, wait);
        sent?;
        waited
    })
    .await
    {
        Ok(result) => result,
        Err(_) => {
            session.abort().await;
            Err("The AI timed out while loading the copilot profile".into())
        }
    }
}

pub fn status_stopped(app: &AppHandle, settings: &AppSettings) {
    emit_status(app, "stopped", "Copilot stopped", settings);
}
