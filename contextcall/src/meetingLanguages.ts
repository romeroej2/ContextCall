import type { AppSettings } from "./types";

export interface MeetingOverrides {
  listenLocale?: string;
  answerLocale?: string;
}

export function meetingLanguages(settings: AppSettings | null, meeting: MeetingOverrides) {
  const projectListening = settings?.projectListenLocale || settings?.transcriptionLocale || "auto";
  const listening = meeting.listenLocale ?? projectListening;
  // An empty override explicitly follows the input, even with a fixed project language.
  const response = (meeting.answerLocale ?? settings?.responseLocale) || listening;
  return { projectListening, listening, response };
}
