use crate::intelligence::meeting_guide::MeetingGuide;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum MicCaptureMode {
    #[default]
    Auto,
    PushToTalk,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopilotProfile {
    #[serde(default)]
    meeting_guide: MeetingGuide,
    #[serde(default)]
    listen_locale: String,
    #[serde(default)]
    response_locale: String,
    enabled: bool,
    backend: String,
    role: String,
    auto_answer: bool,
    fast_model: String,
    deep_enabled: bool,
    deep_model: String,
    deep_thinking: bool,
    deep_web_search: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSources {
    #[serde(default)]
    pub kb_folder_path: Option<String>,
    #[serde(default)]
    pub obsidian_vault_path: Option<String>,
    #[serde(default)]
    pub obsidian_kb_include_paths: Vec<String>,
    #[serde(default)]
    pub obsidian_notes_folder: String,
    #[serde(default)]
    pub obsidian_transcripts_folder: String,
    #[serde(default)]
    pub default_notes_template_id: Option<Uuid>,
    #[serde(default)]
    pub interview_context_folder: Option<String>,
    #[serde(default)]
    pub interview_resume_path: Option<String>,
    #[serde(default)]
    pub interview_job_description: String,
    #[serde(default)]
    pub interview_extra_context: String,
    #[serde(default)]
    pub document_folders: Vec<String>,
    #[serde(default)]
    pub copilot: Option<CopilotProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientProject {
    pub id: Uuid,
    pub name: String,
    pub sources: ProjectSources,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_model", alias = "selected_model")]
    pub selected_model: String,

    #[serde(default = "default_locale", alias = "transcription_locale")]
    pub transcription_locale: String,
    #[serde(default)]
    pub project_listen_locale: String,
    #[serde(default)]
    pub meeting_guide: MeetingGuide,
    /// Empty inherits the listening locale. "auto" follows the conversation.
    #[serde(default)]
    pub response_locale: String,
    #[serde(skip)]
    pub meeting_response_locale: Option<String>,

    #[serde(default = "default_transcription_model", alias = "transcription_model")]
    pub transcription_model: String,

    #[serde(default, alias = "input_device_name")]
    pub input_device_name: Option<String>,

    #[serde(default = "default_whisper_model", alias = "whisper_model")]
    pub whisper_model: String,

    #[serde(default = "default_stt_provider", alias = "stt_provider")]
    pub stt_provider: String,

    #[serde(
        default = "default_faster_whisper_model",
        alias = "faster_whisper_model"
    )]
    pub faster_whisper_model: String,

    #[serde(
        default = "default_faster_whisper_compute_type",
        alias = "faster_whisper_compute_type"
    )]
    pub faster_whisper_compute_type: String,

    #[serde(
        default = "default_faster_whisper_device",
        alias = "faster_whisper_device"
    )]
    pub faster_whisper_device: String,

    #[serde(default = "default_parakeet_model", alias = "parakeet_model")]
    pub parakeet_model: String,

    #[serde(default = "default_parakeet_device", alias = "parakeet_device")]
    pub parakeet_device: String,

    #[serde(default = "default_omni_asr_model", alias = "omni_asr_model")]
    pub omni_asr_model: String,

    #[serde(default = "default_omni_asr_device", alias = "omni_asr_device")]
    pub omni_asr_device: String,

    #[serde(
        default = "default_cohere_transcribe_model",
        alias = "cohere_transcribe_model"
    )]
    pub cohere_transcribe_model: String,

    #[serde(
        default = "default_cohere_transcribe_device",
        alias = "cohere_transcribe_device"
    )]
    pub cohere_transcribe_device: String,

    /// FluidAudio Parakeet variant (macOS): "v3" or "ultra".
    #[serde(default = "default_fluid_audio_model", alias = "fluid_audio_model")]
    pub fluid_audio_model: String,

    #[serde(default, alias = "system_audio_device_name")]
    pub system_audio_device_name: Option<String>,

    #[serde(default, alias = "hugging_face_token")]
    pub hugging_face_token: Option<String>,

    #[serde(default = "default_llm_provider", alias = "llm_provider")]
    pub llm_provider: String,

    #[serde(default = "default_embedding_provider", alias = "embedding_provider")]
    pub embedding_provider: String,

    #[serde(default = "default_ollama_url", alias = "ollama_base_url")]
    pub ollama_base_url: String,

    #[serde(default = "default_ollama_llm_model", alias = "ollama_llm_model")]
    pub ollama_llm_model: String,

    #[serde(default = "default_ollama_embed_model", alias = "ollama_embed_model")]
    pub ollama_embed_model: String,

    #[serde(default = "default_openai_llm_url", alias = "open_ai_llm_base_url")]
    pub open_ai_llm_base_url: String,

    #[serde(default = "default_openai_embed_url", alias = "open_ai_embed_base_url")]
    pub open_ai_embed_base_url: String,

    #[serde(default = "default_openai_embed_model", alias = "open_ai_embed_model")]
    pub open_ai_embed_model: String,

    #[serde(default = "default_codex_cli_path", alias = "codex_cli_path")]
    pub codex_cli_path: String,

    #[serde(default, alias = "codex_cli_model")]
    pub codex_cli_model: String,

    #[serde(
        default = "default_codex_cli_fallback_provider",
        alias = "codex_cli_fallback_provider"
    )]
    pub codex_cli_fallback_provider: String,

    #[serde(default = "default_llama_server_port", alias = "llama_server_port")]
    pub llama_server_port: u16,

    #[serde(
        default = "default_suggestion_interval_seconds",
        alias = "suggestion_interval_seconds"
    )]
    pub suggestion_interval_seconds: u64,

    #[serde(default = "default_true", alias = "suggestions_enabled")]
    pub suggestions_enabled: bool,

    #[serde(default, alias = "kb_folder_path")]
    pub kb_folder_path: Option<String>,

    #[serde(default)]
    pub active_project_id: Option<Uuid>,
    #[serde(default)]
    pub projects: Vec<ClientProject>,
    #[serde(default)]
    pub default_project_sources: Option<ProjectSources>,
    #[serde(default)]
    pub document_folders: Vec<String>,

    #[serde(default = "default_notes_folder", alias = "notes_folder_path")]
    pub notes_folder_path: String,

    #[serde(default, alias = "obsidian_vault_path")]
    pub obsidian_vault_path: Option<String>,

    #[serde(default, alias = "obsidian_kb_include_paths")]
    pub obsidian_kb_include_paths: Vec<String>,

    #[serde(
        default = "default_obsidian_notes_folder",
        alias = "obsidian_notes_folder"
    )]
    pub obsidian_notes_folder: String,

    #[serde(
        default = "default_obsidian_transcripts_folder",
        alias = "obsidian_transcripts_folder"
    )]
    pub obsidian_transcripts_folder: String,

    #[serde(default, alias = "default_notes_template_id")]
    pub default_notes_template_id: Option<Uuid>,

    #[serde(default, alias = "has_acknowledged_recording_consent")]
    pub has_acknowledged_recording_consent: bool,

    #[serde(default = "default_true", alias = "hide_from_screen_share")]
    pub hide_from_screen_share: bool,

    #[serde(default, alias = "has_completed_onboarding")]
    pub has_completed_onboarding: bool,

    #[serde(default = "default_kb_surfacing_system_prompt")]
    pub kb_surfacing_system_prompt: String,

    #[serde(default = "default_suggestion_synthesis_system_prompt")]
    pub suggestion_synthesis_system_prompt: String,

    #[serde(default = "default_smart_question_system_prompt")]
    pub smart_question_system_prompt: String,

    #[serde(default = "default_true")]
    pub diarization_enabled: bool,

    #[serde(default = "default_true", alias = "echo_cancellation_enabled")]
    pub echo_cancellation_enabled: bool,

    #[serde(default)]
    pub mic_calibration_rms: Option<f32>,

    #[serde(default = "default_mic_threshold_multiplier")]
    pub mic_threshold_multiplier: f32,

    #[serde(default, alias = "mic_capture_mode")]
    pub mic_capture_mode: MicCaptureMode,

    #[serde(default = "default_push_to_talk_hotkey", alias = "push_to_talk_hotkey")]
    pub push_to_talk_hotkey: String,

    #[serde(default)]
    pub last_recording_dir: Option<String>,

    // ── Claude CLI ("brain" via the user's own `claude` login) ──
    #[serde(default = "default_claude_cli_path")]
    pub claude_cli_path: String,

    /// Model for regular suggestions/notes when `llm_provider == "claude-cli"`.
    #[serde(default = "default_claude_cli_model")]
    pub claude_cli_model: String,

    // ── Interview mode ──
    #[serde(default)]
    pub interview_mode_enabled: bool,

    /// Transport for interview sessions: "claude-cli" or "anthropic-api".
    #[serde(default = "default_interview_backend")]
    pub interview_backend: String,

    /// Copilot persona: "interview" (you are the candidate) or "consultant"
    /// (expert assistant for any call: answers what others ask and what you type).
    #[serde(default = "default_interview_role")]
    pub interview_role: String,

    /// Answer automatically when the interviewer asks something (else only on demand).
    #[serde(default = "default_true")]
    pub interview_auto_answer: bool,

    #[serde(default = "default_interview_fast_model")]
    pub interview_fast_model: String,

    #[serde(default = "default_true")]
    pub interview_deep_enabled: bool,

    #[serde(default = "default_interview_deep_model")]
    pub interview_deep_model: String,

    /// Let the deep tier think before answering (deeper, slower).
    #[serde(default)]
    pub interview_deep_thinking: bool,

    /// Let the deep tier use web search (much slower; for research questions).
    #[serde(default)]
    pub interview_deep_web_search: bool,

    #[serde(default)]
    pub interview_resume_path: Option<String>,

    /// Additional folder searched for relevant passages in copilot answers.
    #[serde(default)]
    pub interview_context_folder: Option<String>,

    #[serde(default)]
    pub interview_job_description: String,

    #[serde(default)]
    pub interview_extra_context: String,

    // Anthropic Messages API (llm_provider == "anthropic-api"). The key lives in the keychain.
    #[serde(default = "default_anthropic_api_base_url")]
    pub anthropic_api_base_url: String,

    /// "x-api-key" (default) or "bearer".
    #[serde(default = "default_anthropic_api_auth_mode")]
    pub anthropic_api_auth_mode: String,

    #[serde(default = "default_anthropic_api_model")]
    pub anthropic_api_model: String,
}

impl AppSettings {
    pub fn for_meeting(&self, listen: Option<String>, answer: Option<String>) -> Self {
        let mut session = self.clone();
        if let Some(locale) = listen {
            session.transcription_locale = locale;
        } else if !self.project_listen_locale.is_empty() {
            session.transcription_locale = self.project_listen_locale.clone();
        }
        session.meeting_response_locale = answer;
        session
    }

    pub fn answer_locale(&self) -> &str {
        let selected = self
            .meeting_response_locale
            .as_deref()
            .unwrap_or(&self.response_locale);
        if selected.is_empty() {
            &self.transcription_locale
        } else {
            selected
        }
    }

    pub fn is_consultant_mode(&self) -> bool {
        self.interview_mode_enabled && self.interview_role == "consultant"
    }

    pub fn allows_live_suggestions(&self) -> bool {
        !self.interview_mode_enabled || self.is_consultant_mode()
    }

    fn copilot_profile(&self) -> CopilotProfile {
        CopilotProfile {
            meeting_guide: self.meeting_guide.clone(),
            listen_locale: self.project_listen_locale.clone(),
            response_locale: self.response_locale.clone(),
            enabled: self.interview_mode_enabled,
            backend: self.interview_backend.clone(),
            role: self.interview_role.clone(),
            auto_answer: self.interview_auto_answer,
            fast_model: self.interview_fast_model.clone(),
            deep_enabled: self.interview_deep_enabled,
            deep_model: self.interview_deep_model.clone(),
            deep_thinking: self.interview_deep_thinking,
            deep_web_search: self.interview_deep_web_search,
        }
    }

    fn apply_copilot_profile(&mut self, profile: CopilotProfile) {
        self.meeting_guide = profile.meeting_guide;
        self.project_listen_locale = profile.listen_locale;
        self.response_locale = profile.response_locale;
        self.interview_mode_enabled = profile.enabled;
        self.interview_backend = profile.backend;
        self.interview_role = profile.role;
        self.interview_auto_answer = profile.auto_answer;
        self.interview_fast_model = profile.fast_model;
        self.interview_deep_enabled = profile.deep_enabled;
        self.interview_deep_model = profile.deep_model;
        self.interview_deep_thinking = profile.deep_thinking;
        self.interview_deep_web_search = profile.deep_web_search;
    }

    fn migrate_project_profiles(&mut self) {
        let shared = self.copilot_profile();
        for sources in self
            .projects
            .iter_mut()
            .map(|project| &mut project.sources)
            .chain(self.default_project_sources.iter_mut())
        {
            sources.copilot.get_or_insert_with(|| shared.clone());
        }
    }

    pub fn remember_active_project_settings(&mut self) {
        let current = self.project_sources();
        match self.active_project_id {
            Some(id) => {
                if let Some(project) = self.projects.iter_mut().find(|project| project.id == id) {
                    project.sources = current;
                }
            }
            None => self.default_project_sources = Some(current),
        }
    }

    pub fn project_sources(&self) -> ProjectSources {
        ProjectSources {
            kb_folder_path: self.kb_folder_path.clone(),
            obsidian_vault_path: self.obsidian_vault_path.clone(),
            obsidian_kb_include_paths: self.obsidian_kb_include_paths.clone(),
            obsidian_notes_folder: self.obsidian_notes_folder.clone(),
            obsidian_transcripts_folder: self.obsidian_transcripts_folder.clone(),
            default_notes_template_id: self.default_notes_template_id,
            interview_context_folder: self.interview_context_folder.clone(),
            interview_resume_path: self.interview_resume_path.clone(),
            interview_job_description: self.interview_job_description.clone(),
            interview_extra_context: self.interview_extra_context.clone(),
            document_folders: self.document_folders.clone(),
            copilot: Some(self.copilot_profile()),
        }
    }

    pub fn select_project(&mut self, id: Option<Uuid>) -> Result<(), String> {
        if id == self.active_project_id {
            return Ok(());
        }
        self.migrate_project_profiles();
        let target = match id {
            Some(id) => self
                .projects
                .iter()
                .find(|project| project.id == id)
                .ok_or("Project no longer exists")?
                .sources
                .clone(),
            None => self
                .default_project_sources
                .clone()
                .unwrap_or_else(|| Self::default().project_sources()),
        };
        self.remember_active_project_settings();
        if let Some(profile) = target.copilot {
            self.apply_copilot_profile(profile);
        }
        self.kb_folder_path = target.kb_folder_path;
        self.obsidian_vault_path = target.obsidian_vault_path;
        self.obsidian_kb_include_paths = target.obsidian_kb_include_paths;
        self.obsidian_notes_folder = target.obsidian_notes_folder;
        self.obsidian_transcripts_folder = target.obsidian_transcripts_folder;
        self.default_notes_template_id = target.default_notes_template_id;
        self.interview_context_folder = target.interview_context_folder;
        self.interview_resume_path = target.interview_resume_path;
        self.interview_job_description = target.interview_job_description;
        self.interview_extra_context = target.interview_extra_context;
        self.document_folders = target.document_folders;
        self.active_project_id = id;
        Ok(())
    }

    pub fn create_project(&mut self, name: &str) -> Result<Uuid, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err("Enter a project name between 1 and 80 characters".into());
        }
        if name.eq_ignore_ascii_case("Default")
            || self
                .projects
                .iter()
                .any(|project| project.name.eq_ignore_ascii_case(name))
        {
            return Err("A project with this name already exists".into());
        }
        let id = Uuid::new_v4();
        self.projects.push(ClientProject {
            id,
            name: name.into(),
            sources: Self::default().project_sources(),
        });
        self.select_project(Some(id))?;
        Ok(id)
    }

    pub fn load() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn save(&self) {
        self.save_to(Self::default_path());
    }

    pub fn try_save(&self) -> Result<(), String> {
        let path = Self::default_path();
        let parent = path.parent().ok_or("Settings folder is unavailable")?;
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(parent)?;
            let temporary = parent.join(format!(".settings-{}.tmp", Uuid::new_v4()));
            let json = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
            let result =
                std::fs::write(&temporary, json).and_then(|_| std::fs::rename(&temporary, &path));
            if result.is_err() {
                let _ = std::fs::remove_file(temporary);
            }
            result
        };
        write().map_err(|err| format!("Could not save settings: {err}"))
    }

    pub fn default_path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ContextCall")
            .join("settings.json")
    }

    pub fn load_from(path: PathBuf) -> Self {
        let mut s: Self = if let Ok(data) = std::fs::read_to_string(&path) {
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            Self::default()
        };
        // Migrate old model names (HuggingFace-style, CTC, unversioned LLM) to
        // omniASR_LLM_Unlimited_*_v2 card names. The unversioned LLM models use
        // non-identity size mappings (LLM_300M→1B_v2, LLM_1B→3B_v2) because the
        // LLM and Unlimited architectures have different capacity profiles at each
        // parameter count.
        s.omni_asr_model = match s.omni_asr_model.as_str() {
            "facebook/omnilingual-asr-300m" | "omnilingual-asr-300m" | "omniASR_CTC_300M" => {
                "omniASR_LLM_Unlimited_300M_v2"
            }
            "facebook/omnilingual-asr-1b"
            | "omnilingual-asr-1b"
            | "omniASR_CTC_1B"
            | "omniASR_LLM_300M" => "omniASR_LLM_Unlimited_1B_v2",
            "facebook/omnilingual-asr-3b"
            | "omnilingual-asr-3b"
            | "omniASR_CTC_3B"
            | "omniASR_LLM_1B" => "omniASR_LLM_Unlimited_3B_v2",
            "facebook/omnilingual-asr-7b"
            | "omnilingual-asr-7b"
            | "omniASR_LLM_3B"
            | "omniASR_LLM_7B" => "omniASR_LLM_Unlimited_7B_v2",
            other => other,
        }
        .to_string();
        s.migrate_project_profiles();
        s
    }

    pub fn save_to(&self, path: PathBuf) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn notes_folder_url(&self) -> PathBuf {
        PathBuf::from(&self.notes_folder_path)
    }

    pub fn obsidian_vault_pathbuf(&self) -> Option<PathBuf> {
        self.obsidian_vault_path
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            selected_model: default_model(),
            transcription_locale: default_locale(),
            meeting_guide: MeetingGuide::default(),
            project_listen_locale: String::new(),
            response_locale: String::new(),
            meeting_response_locale: None,
            transcription_model: default_transcription_model(),
            input_device_name: None,
            whisper_model: default_whisper_model(),
            stt_provider: default_stt_provider(),
            faster_whisper_model: default_faster_whisper_model(),
            faster_whisper_compute_type: default_faster_whisper_compute_type(),
            faster_whisper_device: default_faster_whisper_device(),
            parakeet_model: default_parakeet_model(),
            parakeet_device: default_parakeet_device(),
            omni_asr_model: default_omni_asr_model(),
            omni_asr_device: default_omni_asr_device(),
            cohere_transcribe_model: default_cohere_transcribe_model(),
            cohere_transcribe_device: default_cohere_transcribe_device(),
            fluid_audio_model: default_fluid_audio_model(),
            system_audio_device_name: None,
            hugging_face_token: None,
            llm_provider: default_llm_provider(),
            embedding_provider: default_embedding_provider(),
            ollama_base_url: default_ollama_url(),
            ollama_llm_model: default_ollama_llm_model(),
            ollama_embed_model: default_ollama_embed_model(),
            open_ai_llm_base_url: default_openai_llm_url(),
            open_ai_embed_base_url: default_openai_embed_url(),
            open_ai_embed_model: default_openai_embed_model(),
            codex_cli_path: default_codex_cli_path(),
            codex_cli_model: String::new(),
            codex_cli_fallback_provider: default_codex_cli_fallback_provider(),
            llama_server_port: default_llama_server_port(),
            suggestion_interval_seconds: default_suggestion_interval_seconds(),
            suggestions_enabled: default_true(),
            kb_folder_path: None,
            active_project_id: None,
            projects: Vec::new(),
            default_project_sources: None,
            document_folders: Vec::new(),
            notes_folder_path: default_notes_folder(),
            obsidian_vault_path: None,
            obsidian_kb_include_paths: Vec::new(),
            obsidian_notes_folder: default_obsidian_notes_folder(),
            obsidian_transcripts_folder: default_obsidian_transcripts_folder(),
            default_notes_template_id: None,
            has_acknowledged_recording_consent: false,
            hide_from_screen_share: true,
            has_completed_onboarding: false,
            kb_surfacing_system_prompt: default_kb_surfacing_system_prompt(),
            suggestion_synthesis_system_prompt: default_suggestion_synthesis_system_prompt(),
            smart_question_system_prompt: default_smart_question_system_prompt(),
            diarization_enabled: default_true(),
            echo_cancellation_enabled: default_true(),
            mic_calibration_rms: None,
            mic_threshold_multiplier: default_mic_threshold_multiplier(),
            mic_capture_mode: MicCaptureMode::Auto,
            push_to_talk_hotkey: default_push_to_talk_hotkey(),
            last_recording_dir: None,
            claude_cli_path: default_claude_cli_path(),
            claude_cli_model: default_claude_cli_model(),
            interview_mode_enabled: false,
            interview_backend: default_interview_backend(),
            interview_role: default_interview_role(),
            interview_auto_answer: true,
            interview_fast_model: default_interview_fast_model(),
            interview_deep_enabled: true,
            interview_deep_model: default_interview_deep_model(),
            interview_deep_thinking: false,
            interview_deep_web_search: false,
            interview_resume_path: None,
            interview_context_folder: None,
            interview_job_description: String::new(),
            interview_extra_context: String::new(),
            anthropic_api_base_url: default_anthropic_api_base_url(),
            anthropic_api_auth_mode: default_anthropic_api_auth_mode(),
            anthropic_api_model: default_anthropic_api_model(),
        }
    }
}

fn default_claude_cli_path() -> String {
    "claude".into()
}
fn default_claude_cli_model() -> String {
    "sonnet".into()
}
fn default_interview_backend() -> String {
    "claude-cli".into()
}
fn default_interview_role() -> String {
    "interview".into()
}
fn default_interview_fast_model() -> String {
    "haiku".into()
}
fn default_interview_deep_model() -> String {
    "opus".into()
}
fn default_anthropic_api_base_url() -> String {
    "https://api.anthropic.com".into()
}

fn default_anthropic_api_auth_mode() -> String {
    "x-api-key".into()
}

fn default_anthropic_api_model() -> String {
    "claude-sonnet-5-5".into()
}

fn default_mic_threshold_multiplier() -> f32 {
    0.6
}

fn default_push_to_talk_hotkey() -> String {
    "Space".into()
}

fn default_whisper_model() -> String {
    "auto".into()
}
fn default_stt_provider() -> String {
    // In-process, no Python or server, small model download: easiest first run.
    "whisper-rs".into()
}
fn default_faster_whisper_model() -> String {
    "base".into()
}
fn default_faster_whisper_compute_type() -> String {
    "default".into()
}
fn default_faster_whisper_device() -> String {
    "auto".into()
}
fn default_parakeet_model() -> String {
    "nvidia/parakeet-tdt-0.6b-v3".into()
}
fn default_parakeet_device() -> String {
    "auto".into()
}
fn default_omni_asr_model() -> String {
    "omniASR_LLM_Unlimited_1B_v2".into()
}
fn default_omni_asr_device() -> String {
    "auto".into()
}
fn default_cohere_transcribe_model() -> String {
    "CohereLabs/cohere-transcribe-03-2026".into()
}
fn default_cohere_transcribe_device() -> String {
    "auto".into()
}
fn default_fluid_audio_model() -> String {
    crate::transcription::fluid_audio::DEFAULT_MODEL.into()
}
fn default_model() -> String {
    "nvidia/nemotron-3-nano-4b".into()
}
fn default_locale() -> String {
    "auto".into()
}
fn default_transcription_model() -> String {
    "whisper-base".into()
}
fn default_llm_provider() -> String {
    "openai".into()
}
fn default_embedding_provider() -> String {
    "openai".into()
}
fn default_ollama_url() -> String {
    "http://localhost:11434".into()
}
fn default_ollama_llm_model() -> String {
    "qwen3:8b".into()
}
fn default_ollama_embed_model() -> String {
    "nomic-embed-text".into()
}
fn default_openai_llm_url() -> String {
    "http://127.0.0.1:1234".into()
}
fn default_openai_embed_url() -> String {
    "http://127.0.0.1:1234".into()
}
fn default_openai_embed_model() -> String {
    "text-embedding-nomic-embed-text-v1.5".into()
}
fn default_codex_cli_path() -> String {
    "codex".into()
}
fn default_codex_cli_fallback_provider() -> String {
    "disabled".into()
}
fn default_llama_server_port() -> u16 {
    8765
}
fn default_suggestion_interval_seconds() -> u64 {
    30
}
fn default_true() -> bool {
    true
}
fn default_kb_surfacing_system_prompt() -> String {
    "You are a real-time meeting intelligence assistant. Decide whether retrieved knowledge base context is relevant enough to surface as a live suggestion RIGHT NOW.\n\nEvaluate on four dimensions:\n- Relevance: Does the KB content directly address the current topic?\n- Helpfulness: Would it give the participant a concrete advantage in this moment?\n- Timing: Is this the right moment — not too early, not after the window has passed?\n- Novelty: Is this meaningfully different from suggestions already surfaced?\n\nBe selective. Only return shouldSurface=true when the content provides clear, immediate value. Interrupting with a weak suggestion is worse than staying silent.\n\nReturn only valid JSON: {\"shouldSurface\": bool, \"confidence\": 0-1, \"relevanceScore\": 0-1, \"helpfulnessScore\": 0-1, \"timingScore\": 0-1, \"noveltyScore\": 0-1, \"reason\": \"one sentence\"}".into()
}
fn default_suggestion_synthesis_system_prompt() -> String {
    "You are a real-time meeting intelligence assistant. Given the current conversation moment and relevant knowledge, write a concise, actionable suggestion the participant can act on immediately.\n\nGuidelines:\n- Lead with the most useful insight or action — skip background context\n- Be specific and concrete, not generic\n- Write as a direct tip to the participant, not a knowledge summary\n- Match the urgency and tone of the conversation\n- 1-2 sentences maximum\n\nReturn only the suggestion text, no labels or extra formatting.".into()
}
fn default_smart_question_system_prompt() -> String {
    "You are a real-time meeting intelligence assistant. Decide whether the participant should ask a clarifying or probing question right now.\n\nSurface a question when you detect:\n- A knowledge gap: key information is missing or assumed\n- An ambiguity: terms or requirements could be interpreted multiple ways\n- An unstated constraint: decisions are being made without surfacing important limits\n- A missing \"why\": proposals lack rationale that would affect the outcome\n\nDo NOT surface a question when:\n- Conversation is flowing and a question would interrupt momentum\n- A similar question was already asked this session\n- The information gap is minor and unlikely to matter\n\nThe question must be specific, natural, and directly probe the missing information. One crisp sentence.\n\nReturn only valid JSON: {\"shouldSurface\": bool, \"question\": \"the question\", \"confidence\": 0-1, \"relevanceScore\": 0-1, \"helpfulnessScore\": 0-1, \"timingScore\": 0-1, \"noveltyScore\": 0-1, \"reason\": \"one sentence\"}".into()
}
fn default_notes_folder() -> String {
    dirs::document_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ContextCall")
        .to_string_lossy()
        .into_owned()
}

fn default_obsidian_notes_folder() -> String {
    "ContextCall/Meetings".into()
}

fn default_obsidian_transcripts_folder() -> String {
    "ContextCall/Transcripts".into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn project_switch_restores_each_clients_sources_after_reload() {
        let mut settings = AppSettings::default();
        settings.interview_context_folder = Some("original-library".into());
        settings.obsidian_vault_path = Some("original-vault".into());

        let first = settings.create_project("First client").unwrap();
        assert!(settings.interview_context_folder.is_none());
        assert!(settings.obsidian_vault_path.is_none());
        settings.document_folders = vec!["first-library".into(), "first-contracts".into()];

        let second = settings.create_project("Second client").unwrap();
        assert!(settings.document_folders.is_empty());
        settings.interview_job_description = "Second client engagement".into();

        let json = serde_json::to_string(&settings).unwrap();
        let mut loaded: AppSettings = serde_json::from_str(&json).unwrap();
        loaded.select_project(Some(first)).unwrap();
        assert_eq!(
            loaded.document_folders,
            ["first-library", "first-contracts"]
        );
        assert!(loaded.interview_job_description.is_empty());
        loaded.select_project(None).unwrap();
        assert_eq!(
            loaded.interview_context_folder.as_deref(),
            Some("original-library")
        );
        assert_eq!(
            loaded.obsidian_vault_path.as_deref(),
            Some("original-vault")
        );
        loaded.select_project(Some(second)).unwrap();
        assert_eq!(loaded.interview_job_description, "Second client engagement");
        assert!(loaded.document_folders.is_empty());
    }

    #[test]
    fn saved_projects_restore_copilot_mode_context_and_models() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut settings = AppSettings::default();
        settings.claude_cli_path = "/opt/local/bin/claude".into();
        settings.interview_mode_enabled = true;
        settings.interview_resume_path = Some("candidate.pdf".into());

        let client = settings.create_project("Client call").unwrap();
        assert!(!settings.interview_mode_enabled);
        assert!(settings.interview_resume_path.is_none());
        settings.interview_mode_enabled = true;
        settings.interview_role = "consultant".into();
        settings.interview_backend = "anthropic-api".into();
        settings.interview_auto_answer = false;
        settings.interview_fast_model = "sonnet".into();
        settings.interview_deep_enabled = false;
        settings.response_locale = "es-MX".into();
        settings.meeting_guide.focus = "decision".into();
        settings.meeting_guide.glossary = "Mesa Azul".into();
        settings.meeting_guide.use_documents = true;
        settings.interview_job_description = "Migrate the client database".into();
        settings.remember_active_project_settings();
        settings.save_to(path.clone());

        let mut loaded = AppSettings::load_from(path);
        let saved_client = loaded
            .projects
            .iter()
            .find(|project| project.id == client)
            .unwrap();
        assert_eq!(saved_client.sources.copilot, Some(loaded.copilot_profile()));
        loaded.select_project(None).unwrap();
        assert!(loaded.interview_mode_enabled);
        assert_eq!(loaded.meeting_guide, MeetingGuide::default());
        assert_eq!(loaded.interview_role, "interview");
        assert_eq!(
            loaded.interview_resume_path.as_deref(),
            Some("candidate.pdf")
        );
        assert!(loaded.interview_auto_answer);
        assert!(loaded.interview_deep_enabled);
        loaded.select_project(Some(client)).unwrap();
        assert_eq!(loaded.interview_role, "consultant");
        assert_eq!(loaded.interview_backend, "anthropic-api");
        assert_eq!(loaded.meeting_guide.focus, "decision");
        assert!(loaded.meeting_guide.use_documents);
        assert_eq!(loaded.answer_locale(), "es-MX");
        assert_eq!(loaded.interview_fast_model, "sonnet");
        assert!(!loaded.interview_auto_answer);
        assert!(!loaded.interview_deep_enabled);
        assert!(loaded.interview_resume_path.is_none());
        assert_eq!(
            loaded.interview_job_description,
            "Migrate the client database"
        );
        assert_eq!(loaded.claude_cli_path, "/opt/local/bin/claude");
    }

    #[test]
    fn meeting_language_is_temporary_and_legacy_defaults_follow_input() {
        let mut s = AppSettings::default();
        s.transcription_locale = "en-US".into();
        assert_eq!(s.answer_locale(), "en-US");
        s.project_listen_locale = "es-CO".into();
        assert_eq!(s.for_meeting(None, None).answer_locale(), "es-CO");
        let session = s.for_meeting(Some("es-MX".into()), Some("en-US".into()));
        assert_eq!(session.transcription_locale, "es-MX");
        assert_eq!(session.answer_locale(), "en-US");
        assert_eq!(s.transcription_locale, "en-US");
        s.response_locale = "es-MX".into();
        s.meeting_response_locale = Some("en-GB".into());
        assert_eq!(s.answer_locale(), "en-GB");
        let saved = serde_json::to_string(&s).unwrap();
        let restored: AppSettings = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.answer_locale(), "es-MX");
        s.meeting_response_locale = Some(String::new());
        assert_eq!(s.answer_locale(), "en-US");
    }

    #[test]
    fn old_project_library_inherits_previously_shared_copilot_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut settings = AppSettings::default();
        let client = settings.create_project("Existing client").unwrap();
        settings.document_folders = vec!["client-docs".into()];
        settings.select_project(None).unwrap();
        settings.interview_mode_enabled = true;
        settings.interview_role = "consultant".into();
        settings.interview_fast_model = "opus".into();
        let mut before_migration = serde_json::to_value(settings).unwrap();
        before_migration["projects"][0]["sources"]
            .as_object_mut()
            .unwrap()
            .remove("copilot");
        before_migration["defaultProjectSources"]
            .as_object_mut()
            .unwrap()
            .remove("copilot");
        std::fs::write(&path, serde_json::to_vec(&before_migration).unwrap()).unwrap();

        let mut loaded = AppSettings::load_from(path);
        loaded.select_project(Some(client)).unwrap();
        assert!(loaded.interview_mode_enabled);
        assert_eq!(loaded.interview_role, "consultant");
        assert_eq!(loaded.interview_fast_model, "opus");
        assert_eq!(loaded.document_folders, ["client-docs"]);
        loaded.interview_role = "interview".into();
        loaded.select_project(None).unwrap();
        assert_eq!(loaded.interview_role, "consultant");
    }

    use super::*;
    use tempfile::tempdir;

    #[test]
    fn settings_persist_and_reload() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.selected_model = "anthropic/claude-3-haiku".into();
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.selected_model, "anthropic/claude-3-haiku");
    }

    #[test]
    fn settings_defaults_when_no_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert_eq!(s.transcription_locale, "auto");
    }

    #[test]
    fn whisper_model_defaults_to_base_en() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert_eq!(s.whisper_model, "auto");
    }

    #[test]
    fn system_audio_device_name_defaults_to_none() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert!(s.system_audio_device_name.is_none());
    }

    #[test]
    fn hugging_face_token_defaults_to_none_and_roundtrips() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let s = AppSettings::load_from(path.clone());
        assert!(s.hugging_face_token.is_none());

        let mut s2 = AppSettings::load_from(path.clone());
        s2.hugging_face_token = Some("hf_test_token".into());
        s2.save_to(path.clone());

        let s3 = AppSettings::load_from(path);
        assert_eq!(s3.hugging_face_token.as_deref(), Some("hf_test_token"));
    }

    #[test]
    fn obsidian_defaults_are_set() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let settings = AppSettings::load_from(path);
        assert!(settings.obsidian_vault_path.is_none());
        assert!(settings.obsidian_kb_include_paths.is_empty());
        assert_eq!(settings.obsidian_notes_folder, "ContextCall/Meetings");
        assert_eq!(
            settings.obsidian_transcripts_folder,
            "ContextCall/Transcripts"
        );
        assert!(settings.default_notes_template_id.is_none());
    }

    #[test]
    fn openai_compatible_embedding_defaults_use_lm_studio_safe_model() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let settings = AppSettings::load_from(path);
        assert_eq!(settings.embedding_provider, "openai");
        assert_eq!(settings.open_ai_embed_base_url, "http://127.0.0.1:1234");
        assert_eq!(
            settings.open_ai_embed_model,
            "text-embedding-nomic-embed-text-v1.5"
        );
    }

    #[test]
    fn codex_cli_defaults_are_conscious_and_keyless() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let settings = AppSettings::load_from(path);
        assert_eq!(settings.codex_cli_path, "codex");
        assert_eq!(settings.codex_cli_model, "");
        assert_eq!(settings.codex_cli_fallback_provider, "disabled");
    }

    #[test]
    fn interview_defaults_are_off_with_fast_haiku_and_deep_opus() {
        let settings: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(!settings.interview_mode_enabled);
        assert_eq!(settings.interview_backend, "claude-cli");
        assert!(settings.interview_auto_answer);
        assert_eq!(settings.interview_role, "interview");
        assert_eq!(settings.interview_fast_model, "haiku");
        assert!(settings.interview_deep_enabled);
        assert_eq!(settings.interview_deep_model, "opus");
        assert!(!settings.interview_deep_thinking);
        assert_eq!(settings.claude_cli_path, "claude");
    }

    #[test]
    fn whisper_model_missing_from_json_uses_default() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        // Write a settings file that doesn't contain whisper_model
        std::fs::write(&path, r#"{"selectedModel":"test"}"#).unwrap();
        let s = AppSettings::load_from(path);
        assert_eq!(s.whisper_model, "auto");
    }

    #[test]
    fn whisper_model_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.whisper_model = "base".into();
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.whisper_model, "base");
    }

    #[test]
    fn llama_server_port_defaults_and_persists() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        assert_eq!(s.llama_server_port, 8765);
        s.llama_server_port = 9123;
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.llama_server_port, 9123);
    }

    #[test]
    fn stt_provider_defaults_to_whisper_rs() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert_eq!(s.stt_provider, "whisper-rs");
        assert_eq!(s.faster_whisper_model, "base");
        assert_eq!(s.faster_whisper_compute_type, "default");
        assert_eq!(s.faster_whisper_device, "auto");
    }

    #[test]
    fn stt_provider_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.stt_provider = "faster-whisper".into();
        s.faster_whisper_model = "small".into();
        s.faster_whisper_compute_type = "int8".into();
        s.faster_whisper_device = "cpu".into();
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.stt_provider, "faster-whisper");
        assert_eq!(s2.faster_whisper_model, "small");
        assert_eq!(s2.faster_whisper_compute_type, "int8");
        assert_eq!(s2.faster_whisper_device, "cpu");
    }

    #[test]
    fn parakeet_provider_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert_eq!(s.parakeet_model, "nvidia/parakeet-tdt-0.6b-v3");
        assert_eq!(s.parakeet_device, "auto");
    }

    #[test]
    fn parakeet_provider_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.stt_provider = "parakeet".into();
        s.parakeet_model = "nvidia/parakeet-tdt-0.6b-v3".into();
        s.parakeet_device = "cuda".into();
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.stt_provider, "parakeet");
        assert_eq!(s2.parakeet_model, "nvidia/parakeet-tdt-0.6b-v3");
        assert_eq!(s2.parakeet_device, "cuda");
    }

    #[test]
    fn cohere_transcribe_provider_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert_eq!(
            s.cohere_transcribe_model,
            "CohereLabs/cohere-transcribe-03-2026"
        );
        assert_eq!(s.cohere_transcribe_device, "auto");
    }

    #[test]
    fn cohere_transcribe_provider_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.stt_provider = "cohere-transcribe".into();
        s.cohere_transcribe_model = "CohereLabs/cohere-transcribe-03-2026".into();
        s.cohere_transcribe_device = "cuda".into();
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.stt_provider, "cohere-transcribe");
        assert_eq!(
            s2.cohere_transcribe_model,
            "CohereLabs/cohere-transcribe-03-2026"
        );
        assert_eq!(s2.cohere_transcribe_device, "cuda");
    }

    #[test]
    fn system_audio_device_name_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.system_audio_device_name = Some("Speakers (Realtek)".into());
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(
            s2.system_audio_device_name.as_deref(),
            Some("Speakers (Realtek)")
        );
    }

    #[test]
    fn suggestion_interval_defaults_and_persists() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        assert_eq!(s.suggestion_interval_seconds, 30);
        s.suggestion_interval_seconds = 180;
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.suggestion_interval_seconds, 180);
    }

    #[test]
    fn suggestions_enabled_defaults_and_persists() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        assert!(s.suggestions_enabled);
        s.suggestions_enabled = false;
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert!(!s2.suggestions_enabled);
    }

    #[test]
    fn diarization_enabled_defaults_to_true() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert!(s.diarization_enabled);
    }

    #[test]
    fn diarization_enabled_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.diarization_enabled = false;
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert!(!s2.diarization_enabled);
    }

    #[test]
    fn echo_cancellation_enabled_defaults_to_true() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert!(s.echo_cancellation_enabled);
    }

    #[test]
    fn echo_cancellation_enabled_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.echo_cancellation_enabled = false;
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert!(!s2.echo_cancellation_enabled);
    }

    #[test]
    fn mic_threshold_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert!(
            s.mic_calibration_rms.is_none(),
            "mic_calibration_rms should default to None"
        );
        assert!(
            (s.mic_threshold_multiplier - 0.6).abs() < 1e-6,
            "mic_threshold_multiplier should default to 0.6"
        );
    }

    #[test]
    fn mic_threshold_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.mic_calibration_rms = Some(0.042);
        s.mic_threshold_multiplier = 0.7;
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert!((s2.mic_calibration_rms.unwrap() - 0.042).abs() < 1e-6);
        assert!((s2.mic_threshold_multiplier - 0.7).abs() < 1e-6);
    }

    #[test]
    fn mic_threshold_defaults_when_absent_from_json() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"selectedModel":"gpt-4o"}"#).unwrap();
        let s = AppSettings::load_from(path);
        assert!(s.mic_calibration_rms.is_none());
        assert!((s.mic_threshold_multiplier - 0.6).abs() < 1e-6);
    }

    #[test]
    fn mic_capture_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let s = AppSettings::load_from(path);
        assert_eq!(s.mic_capture_mode, MicCaptureMode::Auto);
        assert_eq!(s.push_to_talk_hotkey, "Space");
    }

    #[test]
    fn mic_capture_persists_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut s = AppSettings::load_from(path.clone());
        s.mic_capture_mode = MicCaptureMode::PushToTalk;
        s.push_to_talk_hotkey = "Ctrl+Shift+Space".into();
        s.save_to(path.clone());
        let s2 = AppSettings::load_from(path);
        assert_eq!(s2.mic_capture_mode, MicCaptureMode::PushToTalk);
        assert_eq!(s2.push_to_talk_hotkey, "Ctrl+Shift+Space");
    }

    #[test]
    fn mic_capture_defaults_when_absent_from_json() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"selectedModel":"gpt-4o"}"#).unwrap();
        let s = AppSettings::load_from(path);
        assert_eq!(s.mic_capture_mode, MicCaptureMode::Auto);
        assert_eq!(s.push_to_talk_hotkey, "Space");
    }

    #[test]
    fn test_last_recording_dir_defaults_to_none_and_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings_rec_test.json");

        // Default is None
        let s = AppSettings::load_from(path.clone());
        assert!(s.last_recording_dir.is_none());

        // Roundtrip
        let mut s2 = AppSettings::load_from(path.clone());
        s2.last_recording_dir = Some("/tmp/recordings".to_string());
        s2.save_to(path.clone());

        let s3 = AppSettings::load_from(path);
        assert_eq!(s3.last_recording_dir, Some("/tmp/recordings".to_string()));
    }

    #[test]
    fn omni_asr_model_migrates_to_v2() {
        let cases: &[(&str, &str)] = &[
            // Legacy HuggingFace-style names
            (
                "facebook/omnilingual-asr-300m",
                "omniASR_LLM_Unlimited_300M_v2",
            ),
            ("omnilingual-asr-300m", "omniASR_LLM_Unlimited_300M_v2"),
            ("facebook/omnilingual-asr-1b", "omniASR_LLM_Unlimited_1B_v2"),
            ("omnilingual-asr-1b", "omniASR_LLM_Unlimited_1B_v2"),
            ("facebook/omnilingual-asr-3b", "omniASR_LLM_Unlimited_3B_v2"),
            ("omnilingual-asr-3b", "omniASR_LLM_Unlimited_3B_v2"),
            ("facebook/omnilingual-asr-7b", "omniASR_LLM_Unlimited_7B_v2"),
            ("omnilingual-asr-7b", "omniASR_LLM_Unlimited_7B_v2"),
            // Old CTC names
            ("omniASR_CTC_300M", "omniASR_LLM_Unlimited_300M_v2"),
            ("omniASR_CTC_1B", "omniASR_LLM_Unlimited_1B_v2"),
            ("omniASR_CTC_3B", "omniASR_LLM_Unlimited_3B_v2"),
            // Old unversioned LLM names
            ("omniASR_LLM_300M", "omniASR_LLM_Unlimited_1B_v2"),
            ("omniASR_LLM_1B", "omniASR_LLM_Unlimited_3B_v2"),
            ("omniASR_LLM_3B", "omniASR_LLM_Unlimited_7B_v2"),
            ("omniASR_LLM_7B", "omniASR_LLM_Unlimited_7B_v2"),
            // v2 Unlimited names pass through unchanged
            (
                "omniASR_LLM_Unlimited_300M_v2",
                "omniASR_LLM_Unlimited_300M_v2",
            ),
            ("omniASR_LLM_Unlimited_1B_v2", "omniASR_LLM_Unlimited_1B_v2"),
            ("omniASR_LLM_Unlimited_3B_v2", "omniASR_LLM_Unlimited_3B_v2"),
            ("omniASR_LLM_Unlimited_7B_v2", "omniASR_LLM_Unlimited_7B_v2"),
            // Unknown/custom names pass through unchanged
            ("my_custom_asr_model", "my_custom_asr_model"),
        ];

        for (old, expected) in cases {
            let dir = tempdir().unwrap();
            let path = dir.path().join("settings.json");
            std::fs::write(&path, format!(r#"{{"omniAsrModel": "{}"}}"#, old)).unwrap();
            let s = AppSettings::load_from(path);
            assert_eq!(
                s.omni_asr_model, *expected,
                "expected '{}' to migrate to '{}', got '{}'",
                old, expected, s.omni_asr_model
            );
        }
    }

    #[test]
    fn first_call_defaults_are_local_first() {
        // US0031: a fresh install must be usable without opening settings —
        // local-first providers, auto-selected devices, no cloud keys required.
        let dir = tempdir().unwrap();
        let s = AppSettings::load_from(dir.path().join("nonexistent.json"));
        // Devices unset -> UI resolves to the platform default.
        assert!(s.input_device_name.is_none());
        assert!(s.system_audio_device_name.is_none());
        // STT runs locally by default.
        assert_eq!(s.stt_provider, "whisper-rs");
        // LLM + embeddings point at a local endpoint by default (no cloud egress).
        assert!(
            s.open_ai_llm_base_url.starts_with("http://127.0.0.1")
                || s.open_ai_llm_base_url.starts_with("http://localhost")
        );
        assert!(
            s.open_ai_embed_base_url.starts_with("http://127.0.0.1")
                || s.open_ai_embed_base_url.starts_with("http://localhost")
        );
        // No cloud credentials required out of the box.
        assert!(s.hugging_face_token.is_none());
        // Fresh install has not completed onboarding (drives US0033 first-run flow).
        assert!(!s.has_completed_onboarding);
    }
}
