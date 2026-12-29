import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { colors, spacing } from "../../theme";
import type { AppSettings } from "../../types";
import type { SettingsStyles } from "./settingsStyles";
import { meetingFocusOptions, transcriptionLocaleOptions } from "./settingsOptions";
import { FieldHint, LabeledSelect } from "./fields";

export type CopilotDraft = Partial<Pick<AppSettings,
  | "meetingGuide" | "projectListenLocale" | "responseLocale" | "interviewModeEnabled" | "interviewRole" | "interviewAutoAnswer"
  | "interviewBackend" | "interviewFastModel" | "interviewDeepEnabled"
  | "interviewDeepModel" | "interviewDeepThinking" | "interviewDeepWebSearch"
  | "interviewResumePath" | "interviewContextFolder"
  | "interviewJobDescription" | "interviewExtraContext"
>>;

interface Props {
  settings: AppSettings;
  styles: SettingsStyles;
  draft: CopilotDraft;
  disabled: boolean;
  onChange: (update: CopilotDraft) => void;
  onSave: () => Promise<boolean>;
  onDiscard: () => void;
  onOpenAiSettings: () => void;
}

const MODES = [
  { value: "ideas", label: "Live Ideas" },
  { value: "interview", label: "Interview" },
  { value: "consultant", label: "Consultant" },
] as const;

const CONNECTIONS = [
  { value: "claude-cli", label: "Claude Code" },
  { value: "anthropic-api", label: "Anthropic API" },
] as const;

const MODELS = [
  { value: "haiku", label: "Haiku" },
  { value: "sonnet", label: "Sonnet" },
  { value: "opus", label: "Opus" },
] as const;

export function CopilotProfileSection({
  settings, styles, draft, disabled, onChange, onSave, onDiscard, onOpenAiSettings,
}: Props) {
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const [saveFailed, setSaveFailed] = useState(false);
  const [checking, setChecking] = useState(false);
  const [status, setStatus] = useState<{ ok: boolean; message: string } | null>(null);
  const profile = { ...settings, ...draft };
  const guide = profile.meetingGuide ?? { focus: "", objective: "", glossary: "", useDocuments: false };
  const dirty = Object.keys(draft).length > 0;
  const consultant = profile.interviewRole === "consultant";
  const mode = profile.interviewModeEnabled ? (consultant ? "consultant" : "interview") : "ideas";
  const cli = profile.interviewBackend === "claude-cli";

  function update(patch: CopilotDraft) {
    setSaved(false);
    setSaveFailed(false);
    onChange(patch);
  }

  async function chooseReference(kind: "resume" | "folder") {
    setChecking(true);
    setStatus(null);
    try {
      const path = await invoke<string | null>(kind === "resume" ? "choose_resume_file" : "choose_folder");
      if (!path) return;
      const message = await invoke<string>(
        kind === "resume" ? "check_interview_resume" : "check_interview_context_folder",
        { path },
      );
      update(kind === "resume" ? { interviewResumePath: path } : { interviewContextFolder: path });
      setStatus({ ok: true, message });
    } catch (err) {
      setStatus({ ok: false, message: String(err) });
    } finally {
      setChecking(false);
    }
  }

  async function checkConnection() {
    setChecking(true);
    setStatus(null);
    try {
      const message = await invoke<string>(
        cli ? "check_claude_cli" : "check_anthropic_api",
        cli ? { path: settings.claudeCliPath, model: profile.interviewFastModel } : {},
      );
      setStatus({ ok: true, message });
    } catch (err) {
      setStatus({ ok: false, message: String(err) });
    } finally {
      setChecking(false);
    }
  }

  const textareaStyle = { ...styles.inputStyle, minHeight: 84, resize: "vertical" as const };

  return (
    <form
      style={styles.section}
      onSubmit={(event) => {
        event.preventDefault();
        if (!dirty || saving || disabled || checking) return;
        setSaving(true);
        setSaveFailed(false);
        void onSave().then((success) => {
          setSaved(success);
          setSaveFailed(!success);
        }).finally(() => setSaving(false));
      }}
    >
      <h4 style={styles.sectionTitle}>Copilot profile</h4>
      <p style={styles.sectionDescription}>The mode, context, and answer settings are saved with this project.</p>
      <fieldset disabled={disabled || saving || checking} style={{ border: 0, margin: 0, padding: 0, minWidth: 0 }}>
        <LabeledSelect
          styles={styles}
          label="Session mode"
          value={mode}
          options={MODES}
          onChange={(value) => update(value === "ideas"
            ? { interviewModeEnabled: false }
            : { interviewModeEnabled: true, interviewRole: value })}
          hint={
            mode === "ideas" ? "Get occasional talking points and smart questions alongside the transcript."
              : consultant ? "Get answers framed for client calls, workshops, and technical discussions."
              : "Practice or answer as the candidate, using your résumé and the target role."
          }
        />

        {consultant && mode !== "ideas" && <>
          <LabeledSelect styles={styles} label="Meeting focus" value={guide.focus} options={meetingFocusOptions}
            onChange={(focus) => update({ meetingGuide: { ...guide, focus } })} />
          <div style={styles.fieldWrap}>
            <label style={styles.labelStyle} htmlFor="meeting-goal">What should this meeting achieve?</label>
            <input id="meeting-goal" style={styles.inputStyle} value={guide.objective} maxLength={320}
              placeholder="Agree on an owner and a delivery date"
              onChange={(e) => update({ meetingGuide: { ...guide, objective: e.target.value } })} />
          </div>
          <div style={styles.fieldWrap}>
            <label style={{ fontSize: 13, color: colors.text }}>
              <input type="checkbox" checked={guide.useDocuments}
                onChange={(e) => update({ meetingGuide: { ...guide, useDocuments: e.target.checked } })} />
              Use project documents for automatic insights
            </label>
            <FieldHint>Send up to two relevant text excerpts per check to the selected AI provider. Only verified quotes appear as sources. PDFs are excluded from automatic checks.</FieldHint>
          </div>
        </>}
        {mode !== "ideas" && <div style={styles.fieldWrap}>
          <label style={styles.labelStyle} htmlFor="meeting-glossary">Project glossary</label>
          <textarea id="meeting-glossary" style={textareaStyle} value={guide.glossary} maxLength={4000}
            placeholder={"Context Call = ContextCall\nMain Character = MainCharacter"}
            onChange={(e) => update({ meetingGuide: { ...guide, glossary: e.target.value } })} />
          <FieldHint>One term or spelling pair per line, up to 80. Matches guide the copilot and search. The original transcript stays intact.</FieldHint>
        </div>}
        <LabeledSelect
          styles={styles}
          label="Meeting listening language"
          value={profile.projectListenLocale}
          options={[{ value: "", label: "Use engine setting" }, ...transcriptionLocaleOptions]}
          onChange={(projectListenLocale) => update({ projectListenLocale })}
        />
        <LabeledSelect
          styles={styles}
          label="Copilot response language"
          value={profile.responseLocale}
          options={[{ value: "", label: "Use listening language" }, ...transcriptionLocaleOptions]}
          onChange={(responseLocale) => update({ responseLocale })}
          hint="Auto Detect follows the speaker. A fixed language applies to live answers and suggestions."
        />

        {mode !== "ideas" && (
          <>
            <LabeledSelect
              styles={styles}
              label="When to answer"
              value={profile.interviewAutoAnswer ? "automatic" : "on-demand"}
              options={[
                { value: "automatic", label: "When a question is detected" },
                { value: "on-demand", label: "Only when I ask" },
              ]}
              onChange={(value) => update({ interviewAutoAnswer: value === "automatic" })}
              hint="You can type a question in either setting."
            />
            <div style={styles.fieldWrap}>
              <label style={styles.labelStyle} htmlFor="copilot-reference">{consultant ? "Professional bio (optional)" : "Résumé (optional)"}</label>
              <div style={{ display: "flex", gap: spacing[2] }}>
                <input id="copilot-reference" readOnly value={profile.interviewResumePath ?? ""} placeholder="PDF, Markdown, or text file" style={{ ...styles.inputStyle, minWidth: 0 }} />
                <button type="button" style={styles.buttonSecondary} onClick={() => void chooseReference("resume")}>Choose…</button>
                {profile.interviewResumePath && <button type="button" style={styles.buttonSecondary} onClick={() => { update({ interviewResumePath: null }); setStatus(null); }}>Clear</button>}
              </div>
            </div>
            <div style={styles.fieldWrap}>
              <label style={styles.labelStyle} htmlFor="copilot-description">{consultant ? "Client and engagement" : "Target role and job description"}</label>
              <textarea
                id="copilot-description"
                style={textareaStyle}
                value={profile.interviewJobDescription}
                onChange={(event) => update({ interviewJobDescription: event.target.value })}
                placeholder={consultant ? "Client, project goal, constraints, and stack" : "Paste the job posting or summarize the role"}
              />
            </div>
            <div style={styles.fieldWrap}>
              <label style={styles.labelStyle} htmlFor="copilot-notes">Instructions for the copilot</label>
              <textarea
                id="copilot-notes"
                style={textareaStyle}
                value={profile.interviewExtraContext}
                onChange={(event) => update({ interviewExtraContext: event.target.value })}
                placeholder={consultant ? "What to emphasize or avoid in client-facing answers" : "Relevant experience, examples to emphasize, or topics to avoid"}
              />
            </div>

            <details>
              <summary style={{ ...styles.labelStyle, cursor: "pointer" }}>Connection and models</summary>
              <LabeledSelect
                styles={styles}
                label="Connection"
                value={profile.interviewBackend}
                options={CONNECTIONS}
                onChange={(value) => { update({ interviewBackend: value }); setStatus(null); }}
                hint={cli ? "Uses your Claude Code login." : "Uses the Anthropic API connection configured in AI settings."}
              />
              <LabeledSelect styles={styles} label="Quick answer model" value={profile.interviewFastModel} options={MODELS}
                onChange={(value) => update({ interviewFastModel: value })} />
              <label style={styles.checkboxStyle}>
                <input type="checkbox" checked={profile.interviewDeepEnabled} onChange={(event) => update({ interviewDeepEnabled: event.target.checked })} />
                <span style={styles.checkboxLabel}>Add a detailed answer</span>
              </label>
              {profile.interviewDeepEnabled && (
                <>
                  <LabeledSelect styles={styles} label="Detailed answer model" value={profile.interviewDeepModel} options={MODELS}
                    onChange={(value) => update({ interviewDeepModel: value })} />
                  {cli && (
                    <>
                      <label style={styles.checkboxStyle}>
                        <input type="checkbox" checked={profile.interviewDeepThinking} onChange={(event) => update({ interviewDeepThinking: event.target.checked })} />
                        <span style={styles.checkboxLabel}>Take more time to reason</span>
                      </label>
                      <label style={styles.checkboxStyle}>
                        <input type="checkbox" checked={profile.interviewDeepWebSearch} onChange={(event) => update({ interviewDeepWebSearch: event.target.checked })} />
                        <span style={styles.checkboxLabel}>Allow web search for detailed answers</span>
                      </label>
                    </>
                  )}
                </>
              )}
              <div style={{ display: "flex", flexWrap: "wrap", gap: spacing[2], marginTop: spacing[2] }}>
                <button type="button" style={styles.buttonSecondary} onClick={() => void checkConnection()}>Check connection</button>
                <button type="button" style={styles.buttonSecondary} onClick={onOpenAiSettings}>AI settings</button>
              </div>
            </details>
          </>
        )}

        {profile.interviewContextFolder && (
          <div style={{ ...styles.fieldWrap, marginTop: spacing[3] }}>
            <span style={styles.labelStyle}>Additional reference folder</span>
            <span style={{ overflowWrap: "anywhere" }}>{profile.interviewContextFolder}</span>
            <div style={{ display: "flex", gap: spacing[2], marginTop: spacing[2] }}>
              <button type="button" style={styles.buttonSecondary} onClick={() => void chooseReference("folder")}>Change folder…</button>
              <button type="button" style={styles.buttonSecondary} onClick={() => { update({ interviewContextFolder: null }); setStatus(null); }}>Clear</button>
            </div>
          </div>
        )}
        {status && <p role={status.ok ? "status" : "alert"} style={{ color: status.ok ? colors.success : colors.error }}>{status.message}</p>}
        <div style={{ display: "flex", gap: spacing[2], marginTop: spacing[3] }}>
          <button type="submit" style={styles.button} disabled={!dirty}>{saving ? "Saving…" : "Save profile"}</button>
          {dirty && <button type="button" style={styles.buttonSecondary} onClick={() => { onDiscard(); setSaved(false); setSaveFailed(false); setStatus(null); }}>Discard changes</button>}
        </div>
      </fieldset>
      {saved && !dirty && <span role="status"><FieldHint>Profile saved.</FieldHint></span>}
      {saveFailed && <p role="alert" style={{ color: colors.error }}>Your changes are still here. Try saving the profile again.</p>}

    </form>
  );
}
