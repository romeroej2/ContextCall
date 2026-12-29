import { memo, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { KBResult, Suggestion } from "../types";
import { colors, radius, spacing, typography } from "../theme";
import { SuggestionControls } from "./SuggestionControls";

interface Props {
  sessionId?: string;
  suggestions: Suggestion[];
  isGenerating?: boolean;
  kbConnected?: boolean;
  consultant?: boolean;
  analysisError?: string | null;
  lastCheckedAt?: string | null;
  lastCheckSurfaced?: boolean | null;
  suggestionsEnabled?: boolean;
  suggestionIntervalSeconds?: number;
  onSuggestionsEnabledChange?: (enabled: boolean) => void;
  onSuggestionIntervalChange?: (seconds: number) => void;
  onDismiss?: (id: string) => void;
  onInjectTest?: (suggestion: {
    id: string;
    kind: Suggestion["kind"];
    text: string;
    kbHits: KBResult[];
  }) => void;
  compact?: boolean;
}

interface ParsedBullet {
  id: string;
  headline: string;
  detail?: string;
}

function formatRelativeTime(iso: string | null | undefined): string {
  if (!iso) return "Waiting for first analysis";

  const deltaSeconds = Math.max(0, Math.floor((Date.now() - new Date(iso).getTime()) / 1000));
  if (deltaSeconds < 5) return "Just now";
  if (deltaSeconds < 60) return `${deltaSeconds}s ago`;

  const minutes = Math.floor(deltaSeconds / 60);
  if (minutes < 60) return `${minutes}m ago`;

  const hours = Math.floor(minutes / 60);
  return `${hours}h ago`;
}

function parseBullets(text: string): ParsedBullet[] {
  const lines = text.split("\n");
  if (!lines.some((line) => /^\s*[•*-]\s+/.test(line))) return [];
  const bullets: ParsedBullet[] = [];
  let currentHeadline: string | null = null;
  let currentDetail: string | null = null;

  for (const line of lines) {
    const trimmed = line.trim();

    if (/^[•*-]\s+/.test(trimmed)) {
      if (currentHeadline) {
        bullets.push({
          id: `bullet-${bullets.length}`,
          headline: currentHeadline,
          detail: currentDetail || undefined,
        });
      }
      currentHeadline = trimmed.slice(1).trim();
      currentDetail = null;
    } else if (trimmed.startsWith(">")) {
      const detail = trimmed.slice(1).trim();
      if (detail) {
        currentDetail = currentDetail ? `${currentDetail} ${detail}` : detail;
      }
    } else if (trimmed) {
      if (currentHeadline) {
        currentDetail = currentDetail ? `${currentDetail} ${trimmed}` : trimmed;
      } else {
        bullets.push({ id: `bullet-${bullets.length}`, headline: trimmed });
      }
    }
  }

  if (currentHeadline) {
    bullets.push({
      id: `bullet-${bullets.length}`,
      headline: currentHeadline,
      detail: currentDetail || undefined,
    });
  }

  return bullets;
}

function EmptyState({
  kbConnected,
  lastCheckedAt,
  lastCheckSurfaced,
}: {
  kbConnected: boolean;
  lastCheckedAt?: string | null;
  lastCheckSurfaced?: boolean | null;
}) {
  return (
    <div
      style={{
        display: "flex",
        flexDirection: "column",
        gap: spacing[3],
        padding: `${spacing[4]}px`,
      }}
    >
      <div
        style={{
          padding: `${spacing[3]}px`,
          borderRadius: 22,
          border: `1px solid ${kbConnected ? `${colors.success}22` : colors.border}`,
          background: kbConnected ? `${colors.success}10` : colors.surface,
        }}
      >
        <div
          style={{
            fontSize: typography.xs,
            color: kbConnected ? colors.success : colors.textMuted,
            textTransform: "uppercase",
            letterSpacing: "0.1em",
            fontWeight: 700,
          }}
        >
          {kbConnected ? "Ready for context" : "Needs a knowledge source"}
        </div>
        <div
          style={{
            marginTop: spacing[2],
            fontSize: typography.lg,
            color: colors.text,
            fontWeight: 700,
            lineHeight: 1.25,
          }}
        >
          {kbConnected
            ? "Suggestions will appear when the conversation lines up with your knowledge base."
            : "Connect an Obsidian vault or knowledge folder to enable live talking points."}
        </div>
        <div
          style={{
            marginTop: spacing[2],
            fontSize: typography.sm,
            color: colors.textSecondary,
            lineHeight: 1.6,
          }}
        >
          {kbConnected
            ? `Last analysis ${formatRelativeTime(lastCheckedAt)}${lastCheckSurfaced ? " and it surfaced a suggestion." : "."}`
            : "Transcription and notes still work without it."}
        </div>
      </div>
    </div>
  );
}

function BulletRow({ bullet }: { bullet: ParsedBullet }) {
  const [expanded, setExpanded] = useState(false);
  const hasDetail = !!bullet.detail;

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: spacing[1] }}>
      <button
        type="button"
        onClick={() => hasDetail && setExpanded((current) => !current)}
        style={{
          display: "flex",
          alignItems: "flex-start",
          gap: spacing[2],
          padding: 0,
          background: "transparent",
          border: "none",
          color: colors.text,
          cursor: hasDetail ? "pointer" : "default",
          textAlign: "left",
        }}
      >
        <span
          style={{
            width: 20,
            height: 20,
            display: "inline-flex",
            alignItems: "center",
            justifyContent: "center",
            borderRadius: radius.full,
            background: colors.surfaceElevated,
            color: colors.textMuted,
            fontSize: typography.xs,
            fontWeight: 800,
            flexShrink: 0,
            marginTop: 1,
          }}
        >
          {hasDetail ? (expanded ? "-" : "+") : "."}
        </span>
        <span style={{ fontSize: typography.md, lineHeight: 1.5, fontWeight: 600 }}>
          {bullet.headline}
        </span>
      </button>

      {expanded && bullet.detail ? (
        <div
          style={{
            marginLeft: 28,
            fontSize: typography.sm,
            color: colors.textSecondary,
            lineHeight: 1.6,
          }}
        >
          {bullet.detail}
        </div>
      ) : null}
    </div>
  );
}

const SuggestionCard = memo(function SuggestionCard({
  sessionId,
  suggestion,
  isPrimary,
  onDismiss,
}: {
  sessionId?: string;
  suggestion: Suggestion;
  isPrimary: boolean;
  onDismiss: () => void;
}) {
  const [rating, setRating] = useState("");
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  async function rate(reason: string) {
    if (!sessionId || pending) return;
    setPending(true);
    setFailed(false);
    try {
      await invoke("suggestion_feedback", { sessionId, suggestionId: suggestion.id, reason, helpful: reason === "useful" });
      setRating(reason);
    } catch {
      setFailed(true);
    } finally {
      setPending(false);
    }
  }
  const bullets = useMemo(() => parseBullets(suggestion.text), [suggestion.text]);
  const isSmartQuestion = suggestion.kind === "smart_question";

  return (
    <article
      style={{
        padding: `${spacing[3]}px`,
        borderRadius: 22,
        border: `1px solid ${
          isSmartQuestion
            ? `${colors.them}28`
            : isPrimary
              ? `${colors.accent}28`
              : colors.border
        }`,
        background: isSmartQuestion
          ? `${colors.them}10`
          : isPrimary
            ? `${colors.accent}10`
            : colors.surface,
        display: "flex",
        flexDirection: "column",
        gap: spacing[3],
      }}
    >
      <div style={{ display: "flex", alignItems: "flex-start", justifyContent: "space-between", gap: spacing[2] }}>
        <div
          style={{
            display: "inline-flex",
            alignItems: "center",
            padding: `${spacing[1]}px ${spacing[2]}px`,
            borderRadius: radius.full,
            background: isSmartQuestion ? `${colors.them}15` : `${colors.accent}12`,
            color: isSmartQuestion ? colors.them : colors.accent,
            fontSize: typography.xs,
            fontWeight: 800,
            letterSpacing: "0.08em",
            textTransform: "uppercase",
          }}
        >
          {isSmartQuestion ? "Smart question" : suggestion.kind === "insight" ? "Insight" : "Talking point"}
          {" · "}{new Date(suggestion.timestamp).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
        </div>

        <button type="button" onClick={onDismiss} style={dismissButtonStyle}>
          Dismiss
        </button>
      </div>

        <div style={{ display: "flex", flexDirection: "column", gap: spacing[2] }}>
          {bullets.length > 0 ? (
            bullets.map((bullet) => (
              <BulletRow key={`${suggestion.id}-${bullet.id}`} bullet={bullet} />
            ))
          ) : (
          <div
            style={{
              fontSize: typography.md,
              color: colors.text,
              lineHeight: 1.6,
              whiteSpace: "pre-wrap",
              wordBreak: "break-word",
            }}
          >
            {suggestion.text}
          </div>
        )}
      </div>

      {suggestion.kbHits.slice(0, 3).map((hit) => (
        <details key={hit.id} style={{ fontSize: 12, color: colors.textSecondary, overflowWrap: "anywhere" }}>
          <summary style={{ cursor: "pointer", color: colors.accent, fontWeight: 600 }}>
            {suggestion.kind === "insight" ? "Verified quote" : "Source"} · {hit.sourceFile}
            {hit.headerContext && " · " + hit.headerContext}
          </summary>
          <blockquote style={{ margin: "8px 0", paddingLeft: 12, borderLeft: "2px solid " + colors.accent }}>{hit.text}</blockquote>
        </details>
      ))}
      {sessionId && <div role="group" aria-label="Rate this suggestion" style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
        {["useful", "late", "wrong", "repeated"].map((reason) => (
          <button key={reason} type="button" disabled={pending} aria-pressed={rating === reason}
            onClick={() => void rate(reason)}
            style={{ cursor: "pointer", border: "1px solid " + colors.border, background: rating === reason ? colors.accentMuted : colors.surface,
              color: colors.text, borderRadius: 10, padding: "6px 10px", fontSize: 12 }}>
            {reason[0].toUpperCase() + reason.slice(1)}
          </button>
        ))}
        {failed && <span role="alert">Could not save. Try again.</span>}
      </div>}
    </article>
  );
});

export function SuggestionsView({
  sessionId,
  suggestions,
  isGenerating = false,
  kbConnected = false,
  consultant = false,
  analysisError = null,
  lastCheckedAt = null,
  lastCheckSurfaced = null,
  suggestionsEnabled = true,
  suggestionIntervalSeconds = 30,
  onSuggestionsEnabledChange,
  onSuggestionIntervalChange,
  onDismiss,
  onInjectTest,
  compact = false,
}: Props) {
  const handleInjectTest = async () => {
    const fake: { id: string; kind: Suggestion["kind"]; text: string; kbHits: KBResult[] } = {
      id: crypto.randomUUID(),
      kind: consultant ? "insight" : "smart_question",
      text: consultant
        ? "Assign a rollback owner before locking the launch date."
        : "- Have you covered the decision timeline?\n> Knowing urgency helps you steer the next question.",
      kbHits: [],
    };
    onInjectTest?.(fake);
    await invoke("show_overlay_preview", { id: fake.id, text: fake.text }).catch(() => {});
  };

  return (
    <div
      style={{
        flex: 1,
        minHeight: 0,
        overflowY: "auto",
        background: colors.background,
      }}
    >
      <div style={{ display: "flex", flexDirection: "column", gap: spacing[3], padding: spacing[3] }}>
        {onSuggestionsEnabledChange && onSuggestionIntervalChange ? (
          <SuggestionControls
            consultant={consultant}
            suggestionsEnabled={suggestionsEnabled}
            suggestionIntervalSeconds={suggestionIntervalSeconds}
            onSuggestionsEnabledChange={onSuggestionsEnabledChange}
            onSuggestionIntervalChange={onSuggestionIntervalChange}
            compact={compact}
          />
        ) : null}

        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: spacing[2],
            flexWrap: "wrap",
            padding: `${spacing[2]}px ${spacing[3]}px`,
            borderRadius: 18,
            border: `1px solid ${colors.border}`,
            background: colors.surface,
            fontSize: typography.sm,
            color: colors.textSecondary,
          }}
        >
          <span>
            {isGenerating
              ? "Evaluating live conversation..."
              : lastCheckedAt
                ? `Last analysis ${formatRelativeTime(lastCheckedAt)}${lastCheckSurfaced ? " and it surfaced a suggestion." : "."}`
                : "Waiting for first analysis"}
          </span>
          {!sessionId && <button type="button" onClick={() => void handleInjectTest()} style={dismissButtonStyle}>
            Test overlay
          </button>}
        </div>

        {analysisError && !isGenerating && (
          <p role="alert" style={{ margin: 0, color: colors.error, overflowWrap: "anywhere" }}>
            {analysisError}
          </p>
        )}

        {suggestions.length > 0 ? (
          <div style={{ display: "flex", flexDirection: "column", gap: spacing[3] }}>
            {[...suggestions].reverse().map((suggestion, index) => (
              <SuggestionCard
                sessionId={sessionId}
                key={suggestion.id}
                suggestion={suggestion}
                isPrimary={index === 0}
                onDismiss={() => onDismiss?.(suggestion.id)}
              />
            ))}
          </div>
        ) : consultant ? (
          <p style={{ margin: 0, color: colors.textSecondary, padding: spacing[3] }}>
            Insights appear here when the live discussion reveals a useful risk, decision, or next step.
          </p>
        ) : (
          <EmptyState
            kbConnected={kbConnected}
            lastCheckedAt={lastCheckedAt}
            lastCheckSurfaced={lastCheckSurfaced}
          />
        )}
      </div>
    </div>
  );
}

const dismissButtonStyle: React.CSSProperties = {
  padding: `${spacing[1]}px ${spacing[2]}px`,
  borderRadius: radius.full,
  border: `1px solid ${colors.border}`,
  background: colors.surface,
  color: colors.textMuted,
  cursor: "pointer",
  fontSize: typography.xs,
  fontWeight: 700,
};
