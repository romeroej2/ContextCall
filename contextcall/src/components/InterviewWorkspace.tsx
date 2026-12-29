import { useLiveSessionStore } from "../hooks/useLiveSessionStore";
import { colors } from "../theme";
import { InterviewView } from "./InterviewView";
import { TranscriptWorkspace } from "./TranscriptWorkspace";

interface InterviewWorkspaceProps {
  currentSessionId?: string;
  isRecording: boolean;
  consultant: boolean;
  automatic: boolean;
  spanish: boolean;
  onShowInsights: () => void;
}

/** Interview mode main pane: answers take the primary (left) column, live transcript sits on the right. */
export function InterviewWorkspace({ currentSessionId, isRecording, consultant, automatic, spanish, onShowInsights }: InterviewWorkspaceProps) {
  const latest = useLiveSessionStore((state) => state.suggestions.at(-1));
  const heardRemote = useLiveSessionStore((state) => state.utterances.some((u) => u.speaker === "them"));
  const interviewAnswers = useLiveSessionStore((state) => state.interviewAnswers);
  const interviewStatus = useLiveSessionStore((state) => state.interviewStatus);

  return (
    <div style={{ flex: 1, minHeight: 0, display: "flex" }}>
      <div style={{ flex: 1, minWidth: 0, minHeight: 0, display: "flex", flexDirection: "column" }}>
        {consultant && latest?.kind === "insight" && (
          <button type="button" onClick={onShowInsights} style={{ margin: "12px 12px 0", padding: "12px 14px",
            textAlign: "left", borderRadius: 14, border: "1px solid #c1dfdb", background: "#eff9f7", cursor: "pointer" }}>
            <span style={{ display: "flex", alignItems: "center", justifyContent: "space-between", color: "#1a6563", fontSize: 12, fontWeight: 700 }}>
              Latest insight <span>{latest.kbHits.length ? "View source ›" : "Review ›"}</span>
            </span>
            <span style={{ display: "-webkit-box", WebkitLineClamp: 3, WebkitBoxOrient: "vertical", overflow: "hidden",
              marginTop: 6, fontSize: 14, lineHeight: 1.5, color: colors.text }}>{latest.text}</span>
          </button>
        )}
        <InterviewView spanish={spanish} heardRemote={heardRemote} automatic={automatic} answers={interviewAnswers} status={interviewStatus} isRecording={isRecording} consultant={consultant} />
      </div>
      <div
        style={{
          flex: "0 0 clamp(260px, 36%, 420px)",
          minWidth: 0,
          minHeight: 0,
          display: "flex",
          flexDirection: "column",
          borderLeft: `1px solid ${colors.border}`,
        }}
      >
        <TranscriptWorkspace currentSessionId={currentSessionId} isRecording={isRecording} />
      </div>
    </div>
  );
}
