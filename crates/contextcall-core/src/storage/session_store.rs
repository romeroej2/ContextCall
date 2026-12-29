use crate::models::{
    EnhancedNotes, SessionIndex, SessionRecord, SessionSidecar, Speaker, SuggestionFeedbackEntry,
};
use chrono::{DateTime, Utc};
use serde_json;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

pub struct SessionStore {
    sessions_dir: PathBuf,
    current_id: Option<String>,
    current_file: Option<File>,
    current_utterance_count: usize,
}

impl SessionStore {
    pub fn new(sessions_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&sessions_dir);
        Self {
            sessions_dir,
            current_id: None,
            current_file: None,
            current_utterance_count: 0,
        }
    }

    pub fn with_default_path() -> Self {
        let dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ContextCall")
            .join("sessions");
        Self::new(dir)
    }

    pub fn start_session(&mut self) {
        self.start_session_for_project(None);
    }

    pub fn start_session_for_project(&mut self, project_id: Option<uuid::Uuid>) {
        let now: DateTime<Utc> = Utc::now();
        let id = format!("session_{}", now.format("%Y-%m-%d_%H-%M-%S"));
        let path = self.sessions_dir.join(format!("{}.jsonl", id));
        match File::create(&path) {
            Ok(f) => {
                self.current_id = Some(id.clone());
                self.current_file = Some(f);
                self.current_utterance_count = 0;
                let mut sidecar = Self::sidecar_stub(&id, now, 0, None);
                sidecar.project_id = project_id;
                self.write_sidecar(&sidecar);
            }
            Err(e) => log::error!("SessionStore: failed to create session file: {e}"),
        }
    }

    pub fn current_session_id(&self) -> Option<&str> {
        self.current_id.as_deref()
    }

    pub fn append_record(&mut self, record: &SessionRecord) -> Result<(), String> {
        let file = self.current_file.as_mut().ok_or("no active session")?;
        let mut json = serde_json::to_string(record).map_err(|e| e.to_string())?;
        json.push('\n');
        file.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
        self.current_utterance_count += 1;
        if let Some(session_id) = self.current_id.clone() {
            let mut sidecar = self.ensure_sidecar(&session_id);
            sidecar.index.utterance_count = self.current_utterance_count;
            self.write_sidecar(&sidecar);
        }
        Ok(())
    }

    /// Rewrites remote speaker labels in the active session after diarization
    /// re-clusters. `changes` holds (position among "them" records, participant id,
    /// participant label); other lines are kept byte for byte.
    pub fn relabel_them_records(
        &mut self,
        changes: &[(usize, String, String)],
    ) -> Result<(), String> {
        let id = self.current_id.clone().ok_or("no active session")?;
        let path = self.sessions_dir.join(format!("{}.jsonl", id));
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let mut out = String::with_capacity(text.len());
        let mut them = 0;
        for line in text.lines().filter(|l| !l.is_empty()) {
            let mut kept = line.to_string();
            if let Ok(mut record) = serde_json::from_str::<SessionRecord>(line) {
                if matches!(record.speaker, Speaker::Them) {
                    if let Some((_, pid, label)) = changes.iter().find(|c| c.0 == them) {
                        record.participant_id = Some(pid.clone());
                        record.participant_label = Some(label.clone());
                        kept = serde_json::to_string(&record).map_err(|e| e.to_string())?;
                    }
                    them += 1;
                }
            }
            out.push_str(&kept);
            out.push('\n');
        }
        let tmp = path.with_extension("jsonl.tmp");
        fs::write(&tmp, out).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        self.current_file = Some(
            fs::OpenOptions::new()
                .append(true)
                .open(&path)
                .map_err(|e| e.to_string())?,
        );
        Ok(())
    }

    pub fn end_session(&mut self) {
        if let Some(session_id) = self.current_id.clone() {
            let mut sidecar = self.ensure_sidecar(&session_id);
            sidecar.index.utterance_count = self.current_utterance_count;
            sidecar.index.ended_at = Some(Utc::now());
            self.write_sidecar(&sidecar);
        }
        self.current_file = None;
        self.current_id = None;
        self.current_utterance_count = 0;
    }

    pub fn write_sidecar(&self, sidecar: &SessionSidecar) {
        let path = self.sidecar_path(&sidecar.index.id);
        match serde_json::to_string_pretty(sidecar) {
            Ok(json) => {
                let _ = fs::write(path, json);
            }
            Err(e) => log::error!("SessionStore: sidecar write failed: {e}"),
        }
    }

    pub fn save_notes(&self, session_id: &str, notes: EnhancedNotes) {
        let mut sidecar = self.ensure_sidecar(session_id);
        sidecar.index.template_snapshot = Some(notes.template.clone());
        sidecar.notes = Some(notes);
        sidecar.index.has_notes = true;
        self.write_sidecar(&sidecar);
    }

    pub fn save_suggestion_feedback(
        &self,
        session_id: &str,
        feedback: SuggestionFeedbackEntry,
    ) -> Result<(), String> {
        if !session_id.starts_with("session_")
            || !session_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("Invalid session".into());
        }
        let mut sidecar = self
            .load_sidecar(session_id)
            .ok_or("Session metadata unavailable")?;
        sidecar
            .suggestion_feedback
            .retain(|f| f.suggestion_id != feedback.suggestion_id);
        sidecar.suggestion_feedback.push(feedback);
        let bytes = serde_json::to_vec_pretty(&sidecar).map_err(|e| e.to_string())?;
        let path = self.sidecar_path(session_id);
        let temp = path.with_extension("feedback.tmp");
        fs::write(&temp, bytes).map_err(|e| e.to_string())?;
        fs::rename(temp, path).map_err(|e| e.to_string())
    }

    fn sidecar_path(&self, session_id: &str) -> PathBuf {
        self.sessions_dir.join(format!("{}.meta.json", session_id))
    }

    fn sidecar_stub(
        session_id: &str,
        started_at: DateTime<Utc>,
        utterance_count: usize,
        ended_at: Option<DateTime<Utc>>,
    ) -> SessionSidecar {
        SessionSidecar {
            index: SessionIndex {
                id: session_id.to_string(),
                started_at,
                ended_at,
                template_snapshot: None,
                title: None,
                utterance_count,
                has_notes: false,
            },
            project_id: None,
            notes: None,
            suggestion_feedback: Vec::new(),
        }
    }

    fn ensure_sidecar(&self, session_id: &str) -> SessionSidecar {
        if let Some(sidecar) = self.load_sidecar(session_id) {
            return sidecar;
        }

        let utterance_count = if self.current_id.as_deref() == Some(session_id) {
            self.current_utterance_count
        } else {
            self.count_transcript_records(session_id)
        };
        let sidecar = Self::sidecar_stub(
            session_id,
            Self::parse_date_from_id(session_id),
            utterance_count,
            None,
        );
        self.write_sidecar(&sidecar);
        sidecar
    }

    pub fn load_sidecar(&self, session_id: &str) -> Option<SessionSidecar> {
        let path = self.sidecar_path(session_id);
        let data = fs::read_to_string(path).ok()?;
        serde_json::from_str::<SessionSidecar>(&data).ok()
    }

    pub fn load_notes(&self, session_id: &str) -> Option<EnhancedNotes> {
        self.load_sidecar(session_id)
            .and_then(|sidecar| sidecar.notes)
    }

    pub fn load_session_index(&self) -> Vec<SessionIndex> {
        let Ok(entries) = fs::read_dir(&self.sessions_dir) else {
            return vec![];
        };
        let entry_paths = entries
            .flatten()
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        let mut map: std::collections::HashMap<String, SessionIndex> =
            std::collections::HashMap::new();

        for path in &entry_paths {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            if name.ends_with(".meta.json") {
                let stem = name.trim_end_matches(".meta.json").to_string();
                if let Ok(data) = fs::read_to_string(&path) {
                    if let Ok(sidecar) = serde_json::from_str::<SessionSidecar>(&data) {
                        map.insert(stem, sidecar.index);
                    }
                }
            }
        }

        for path in entry_paths {
            if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                let stem = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if !map.contains_key(&stem) {
                    let sidecar = self.ensure_sidecar(&stem);
                    map.insert(stem, sidecar.index);
                }
            }
        }

        let mut sessions: Vec<SessionIndex> = map.into_values().collect();
        sessions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        sessions
    }

    pub fn load_transcript(&self, session_id: &str) -> Vec<SessionRecord> {
        let path = self.sessions_dir.join(format!("{}.jsonl", session_id));
        let Ok(file) = File::open(&path) else {
            return vec![];
        };
        BufReader::new(file)
            .lines()
            .flatten()
            .filter(|l| !l.is_empty())
            .filter_map(|line| serde_json::from_str::<SessionRecord>(&line).ok())
            .collect()
    }

    fn count_transcript_records(&self, session_id: &str) -> usize {
        let path = self.sessions_dir.join(format!("{}.jsonl", session_id));
        let Ok(file) = File::open(&path) else {
            return 0;
        };
        BufReader::new(file)
            .lines()
            .map_while(Result::ok)
            .filter(|line| !line.is_empty())
            .count()
    }

    fn parse_date_from_id(id: &str) -> DateTime<Utc> {
        let date_part = id.trim_start_matches("session_");
        chrono::NaiveDateTime::parse_from_str(date_part, "%Y-%m-%d_%H-%M-%S")
            .map(|dt| dt.and_utc())
            .unwrap_or_else(|_| Utc::now())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn feedback_replaces_a_rating_in_the_same_session() {
        let dir = tempdir().unwrap();
        let mut store = SessionStore::new(dir.path().to_owned());
        store.start_session();
        let id = store.current_session_id().unwrap();
        for reason in ["late", "useful"] {
            store
                .save_suggestion_feedback(
                    id,
                    SuggestionFeedbackEntry {
                        suggestion_id: "first".into(),
                        helpful: reason == "useful",
                        reason: Some(reason.into()),
                        created_at: Utc::now(),
                    },
                )
                .unwrap();
        }
        let saved = store.load_sidecar(id).unwrap();
        assert_eq!(saved.suggestion_feedback.len(), 1);
        assert!(saved.suggestion_feedback[0].helpful);
        assert_eq!(
            saved.suggestion_feedback[0].reason.as_deref(),
            Some("useful")
        );
    }

    #[test]
    fn start_writes_jsonl_file() {
        let dir = tempdir().unwrap();
        let mut store = SessionStore::new(dir.path().to_path_buf());
        store.start_session();
        assert!(store.current_session_id().is_some());
        let id = store.current_session_id().unwrap().to_string();
        let jsonl = dir.path().join(format!("{}.jsonl", id));
        let sidecar = dir.path().join(format!("{}.meta.json", id));
        assert!(jsonl.exists());
        assert!(sidecar.exists());
    }

    #[test]
    fn append_and_load_roundtrip() {
        let dir = tempdir().unwrap();
        let mut store = SessionStore::new(dir.path().to_path_buf());
        store.start_session();
        let record = SessionRecord {
            speaker: Speaker::You,
            participant_id: None,
            participant_label: None,
            text: "hello".into(),
            timestamp: Utc::now(),
            suggestions: None,
            kb_hits: None,
            suggestion_decision: None,
            surfaced_suggestion_text: None,
            continues: false,
            conversation_state_summary: None,
        };
        store.append_record(&record).unwrap();
        store.end_session();

        let sessions = store.load_session_index();
        assert_eq!(sessions.len(), 1);
        let records = store.load_transcript(&sessions[0].id);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].text, "hello");
        assert_eq!(sessions[0].utterance_count, 1);
        assert!(sessions[0].ended_at.is_some());
    }

    #[test]
    fn relabel_rewrites_only_the_named_them_records() {
        let dir = tempdir().unwrap();
        let mut store = SessionStore::new(dir.path().to_path_buf());
        store.start_session();
        let record = |speaker: Speaker, label: &str| SessionRecord {
            speaker,
            participant_id: Some(label.to_lowercase()),
            participant_label: Some(label.into()),
            text: "hi".into(),
            timestamp: Utc::now(),
            suggestions: None,
            kb_hits: None,
            suggestion_decision: None,
            surfaced_suggestion_text: None,
            continues: false,
            conversation_state_summary: None,
        };
        store
            .append_record(&record(Speaker::Them, "Speaker 1"))
            .unwrap();
        store.append_record(&record(Speaker::You, "You")).unwrap();
        store
            .append_record(&record(Speaker::Them, "Speaker 3"))
            .unwrap();
        store
            .relabel_them_records(&[(1, "speaker_0".into(), "Speaker 1".into())])
            .unwrap();
        // Appending still works after the rewrite.
        store
            .append_record(&record(Speaker::Them, "Speaker 2"))
            .unwrap();
        let id = store.current_session_id().unwrap().to_string();
        store.end_session();

        let labels: Vec<_> = store
            .load_transcript(&id)
            .into_iter()
            .map(|r| r.participant_label.unwrap())
            .collect();
        assert_eq!(labels, ["Speaker 1", "You", "Speaker 1", "Speaker 2"]);
    }

    #[test]
    fn append_updates_sidecar_utterance_count() {
        let dir = tempdir().unwrap();
        let mut store = SessionStore::new(dir.path().to_path_buf());
        store.start_session();
        let session_id = store.current_session_id().unwrap().to_string();

        let record = SessionRecord {
            speaker: Speaker::Them,
            participant_id: None,
            participant_label: None,
            text: "follow up".into(),
            timestamp: Utc::now(),
            suggestions: None,
            kb_hits: None,
            suggestion_decision: None,
            surfaced_suggestion_text: None,
            continues: false,
            conversation_state_summary: None,
        };

        store.append_record(&record).unwrap();

        let sidecar = store.load_sidecar(&session_id).unwrap();
        assert_eq!(sidecar.index.utterance_count, 1);
        assert!(sidecar.index.ended_at.is_none());
    }

    #[test]
    fn load_session_index_backfills_missing_sidecar() {
        let dir = tempdir().unwrap();
        let mut store = SessionStore::new(dir.path().to_path_buf());
        store.start_session();
        let session_id = store.current_session_id().unwrap().to_string();
        let record = SessionRecord {
            speaker: Speaker::You,
            participant_id: None,
            participant_label: None,
            text: "legacy".into(),
            timestamp: Utc::now(),
            suggestions: None,
            kb_hits: None,
            suggestion_decision: None,
            surfaced_suggestion_text: None,
            continues: false,
            conversation_state_summary: None,
        };
        store.append_record(&record).unwrap();
        store.end_session();

        fs::remove_file(dir.path().join(format!("{}.meta.json", session_id))).unwrap();

        let sessions = store.load_session_index();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].utterance_count, 1);

        let sidecar = store.load_sidecar(&session_id).unwrap();
        assert_eq!(sidecar.index.utterance_count, 1);
    }
}
