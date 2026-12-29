import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { AppSettings } from "../types";
import { colors } from "../theme";
import { invoke } from "@tauri-apps/api/core";
import { meetingFocusOptions, transcriptionLocaleOptions } from "./settings/settingsOptions";
import { meetingLanguages, type MeetingOverrides } from "../meetingLanguages";

type Props = {
  settings: AppSettings;
  meeting: MeetingOverrides;
  onChange: (value: MeetingOverrides) => void;
  running: boolean;
  starting: boolean;
  openProfile: () => void;
  locked: boolean;
};

type Trace = { at: number; event: string; elapsedMs?: number; id?: string };
const control = { fontSize: 12, color: colors.text, background: colors.surface,
  border: '1px solid ' + colors.border, borderRadius: 6, padding: '4px 6px', maxWidth: 148 };

export function MeetingControls({ settings, meeting, onChange, running, starting, locked, openProfile }: Props) {
  const [editing, setEditing] = useState(false);
  const trace = useRef<Trace[]>([]);
  const [hasCapture, setHasCapture] = useState(running);
  if (running && !hasCapture) setHasCapture(true);
  const [notice, setNotice] = useState("");
  const project = settings.projects.find((item) => item.id === settings.activeProjectId)?.name ?? "Default";
  const { projectListening, listening, response } = meetingLanguages(settings, meeting);
  const mode = !settings.interviewModeEnabled ? "Live Ideas" :
    settings.interviewRole === "consultant" ? "Consultant" : "Interview";

  useEffect(() => {
    if (!running) return;
    const rows: Trace[] = [{ at: Date.now(), event: [mode, listening, response].join("/") }];
    trace.current = rows;
    const seen = new Set<string>();
    const handlers = [
      listen<string>("copilot-trace", ({ payload }) => rows.push({ at: Date.now(), event: payload })),
      listen("suggestion-check-started", () => rows.push({ at: Date.now(), event: "analysis-start" })),
      listen<{ id: string; manual: boolean }>("interview-question", ({ payload }) => {
        rows.push({ at: Date.now(), event: payload.manual ? "manual" : "automatic", id: payload.id });
      }),
      listen<{ id: string; kind: string; tier: string; elapsedMs: number }>("interview-answer", ({ payload }) => {
        const { id, kind, tier, elapsedMs } = payload;
        const key = id + tier;
        if (kind === "delta" && seen.has(key)) return;
        if (kind === "delta") seen.add(key);
        rows.push({ at: Date.now(), event: tier + "-" + (kind === "delta" ? "first-text" : kind), elapsedMs, id });
      }),
    ];
    return () => { handlers.forEach((p) => { void p.then((unsubscribe) => unsubscribe()); }); };
  }, [running, mode, listening, response]);

  const options = transcriptionLocaleOptions.map(({ value, label }) =>
    <option key={value} value={value}>{label}</option>);
  const focus = meetingFocusOptions.find((option) => option.value === settings.meetingGuide?.focus);
  const engine = settings.sttProvider === "fluidaudio"
    ? "Parakeet " + (settings.fluidAudioModel === "ultra" ? "Ultra" : settings.fluidAudioModel)
    : settings.sttProvider;
  const action = { ...control, borderRadius: 10, padding: "7px 11px", cursor: "pointer", maxWidth: "none" };
  return (
    <section aria-label="Meeting setup" style={{ padding: "0 8px", color: colors.textSecondary, fontSize: 12 }}>
      <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
        <button type="button" style={{ ...action, textAlign: "left", minWidth: 0, maxWidth: "100%",
          background: colors.accentMuted, borderColor: "transparent", color: "#195b58", fontWeight: 600,
          cursor: locked ? "default" : "pointer", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}
          aria-disabled={locked} onClick={locked ? undefined : openProfile} title="Edit project and copilot profile">
          {project} · {mode}{mode === "Consultant" && focus?.value ? " / " + focus.label : ""}{!locked && "  ›"}
        </button>
        <span>{engine}</span>
        <span style={{ flex: 1 }} />
        {starting && <span role="status">Starting…</span>}
        <button type="button" aria-disabled={locked} title="Listening language → Response language" style={{ ...action, cursor: locked ? "default" : "pointer" }}
          aria-expanded={!running && editing} onClick={locked ? undefined : () => setEditing(!editing)}>
          {listening} → {response}{!running && (editing ? "  ▴" : "  ▾")}
        </button>
        {running && <button type="button" style={action} onClick={async () => {
          trace.current.push({ at: Date.now(), event: "user-flag" });
          try {
            await invoke("suggestion_feedback", { suggestionId: crypto.randomUUID(), reason: "missed", helpful: false });
            setNotice("Marked " + new Date().toLocaleTimeString());
          } catch { setNotice("Marked in diagnostics only"); }
        }}>Flag missed help</button>}
        {hasCapture && !running && <button style={action} type="button" title="Copy timings and decisions without conversation text"
          onClick={async () => {
            try {
              await navigator.clipboard.writeText(JSON.stringify(trace.current));
              setNotice("Timings copied");
            } catch { setNotice("Clipboard unavailable"); }
          }}>Copy diagnostics</button>}
      </div>
      {mode === "Consultant" && settings.meetingGuide?.objective &&
        <div title={settings.meetingGuide.objective} style={{ marginTop: 6, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
          <b>Goal</b> · {settings.meetingGuide.objective}
        </div>}
      {!running && editing && (
        <div style={{ display: "flex", gap: 10, flexWrap: "wrap", alignItems: "center", marginTop: 8 }}>
          <label>Listen <select disabled={locked} style={control} value={meeting.listenLocale ?? "default"}
            onChange={(e) => onChange({ ...meeting, listenLocale: e.target.value === "default" ? undefined : e.target.value })}>
            <option value="default">Project ({projectListening})</option>{options}
          </select></label>
          <label>Reply <select disabled={locked} style={control} value={meeting.answerLocale ?? "default"}
            onChange={(e) => onChange({ ...meeting, answerLocale: e.target.value === "default" ? undefined : e.target.value })}>
            <option value="default">Project ({settings.responseLocale || listening})</option>
            <option value="">Use listening language</option>{options}
          </select></label>
          <span>This meeting only</span>
          {settings.sttProvider === "fluidaudio" && listening.startsWith("es") && settings.fluidAudioModel !== "ultra" &&
            <span>For Spanish, try Ultra in Settings → Engines.</span>}
        </div>
      )}
      <span role="status">{notice}</span>
    </section>
  );
}
