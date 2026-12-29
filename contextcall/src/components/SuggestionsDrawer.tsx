import { useCallback } from "react";
import type { KBResult, Suggestion } from "../types";
import { liveSessionStore, useLiveSessionStore } from "../hooks/useLiveSessionStore";
import { SuggestionsView } from "./SuggestionsView";

interface SuggestionsDrawerProps {
  currentSessionId?: string;
  kbConnected: boolean;
  consultant: boolean;
  suggestionsEnabled: boolean;
  suggestionIntervalSeconds: number;
  onSuggestionsEnabledChange: (enabled: boolean) => void;
  onSuggestionIntervalChange: (seconds: number) => void;
}

export function SuggestionsDrawer({
  currentSessionId,
  kbConnected,
  consultant,
  suggestionsEnabled,
  suggestionIntervalSeconds,
  onSuggestionsEnabledChange,
  onSuggestionIntervalChange,
}: SuggestionsDrawerProps) {
  const suggestions = useLiveSessionStore((state) => state.suggestions);
  const suggestionStatus = useLiveSessionStore((state) => state.suggestionStatus);

  const handleDismiss = useCallback(
    (id: string) => {
      liveSessionStore.dismissSuggestion(id);
    },
    [],
  );

  const handleInjectTest = useCallback(
    (suggestion: {
      id: string;
      kind: Suggestion["kind"];
      text: string;
      kbHits: KBResult[];
    }) => {
      liveSessionStore.injectSuggestion(suggestion);
    },
    [],
  );

  return (
    <SuggestionsView
      sessionId={currentSessionId}
      compact
      suggestions={suggestions}
      isGenerating={suggestionStatus.isGenerating}
      kbConnected={kbConnected}
      consultant={consultant}
      analysisError={suggestionStatus.error}
      lastCheckedAt={suggestionStatus.lastCheckedAt}
      lastCheckSurfaced={suggestionStatus.lastCheckSurfaced}
      suggestionsEnabled={suggestionsEnabled}
      suggestionIntervalSeconds={suggestionIntervalSeconds}
      onSuggestionsEnabledChange={onSuggestionsEnabledChange}
      onSuggestionIntervalChange={onSuggestionIntervalChange}
      onDismiss={handleDismiss}
      onInjectTest={handleInjectTest}
    />
  );
}
