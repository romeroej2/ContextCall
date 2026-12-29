use crate::models::KBResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MeetingGuide {
    pub focus: String,
    pub objective: String,
    pub glossary: String,
    pub use_documents: bool,
}

impl MeetingGuide {
    pub fn strategy(&self) -> &'static str {
        match self.focus.as_str() {
            "discovery" => "Clarify the current process, missing evidence, measurable impact and exceptions. Ask one useful follow-up before proposing solutions.",
            "decision" => "Distinguish proposals from approved decisions. Check the owner, deadline, authority and open conditions. Retire resolved dependencies.",
            "technical" => "Separate facts from hypotheses. Look for untested assumptions, failure modes, validation and rollback criteria.",
            "negotiation" => "Detect objections and conditional commitments. Ask for clarification without promising dates, prices or concessions.",
            _ => "Prioritize the most useful actionable observation for this conversation.",
        }
    }

    // Match whole terms in the current conversation. Never silently rewrite the saved record.
    pub fn hints(&self, text: &str) -> Vec<String> {
        fn words(s: &str) -> Vec<String> {
            s.split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .map(str::to_lowercase)
                .collect()
        }
        let tokens = words(text);
        self.glossary
            .lines()
            .take(80)
            .filter_map(|line| {
                let (heard, intended) = line.split_once('=').unwrap_or((line, line));
                let alias = words(heard);
                let intended = intended.trim();
                if alias.is_empty() || intended.is_empty() || intended.len() > 100 {
                    return None;
                }
                tokens
                    .windows(alias.len())
                    .any(|slice| slice == alias)
                    .then(|| intended.to_owned())
            })
            .take(12)
            .collect()
    }

    pub fn query(&self, text: &str) -> String {
        let mut query = text.to_owned();
        for hint in self.hints(text) {
            query.push(' ');
            query.push_str(&hint);
        }
        query
    }
}

#[derive(Deserialize)]
pub struct Evidence {
    source: usize,
    quote: String,
}

impl Evidence {
    // Only a verbatim passage in the actual, bounded candidate list may be shown.
    pub fn validate(&self, candidates: &[KBResult]) -> Result<KBResult, String> {
        let quote = self.quote.trim();
        let mut hit = self
            .source
            .checked_sub(1)
            .and_then(|i| candidates.get(i))
            .filter(|hit| (8..=500).contains(&quote.chars().count()) && hit.text.contains(quote))
            .ok_or("Unverified document citation. Try asking about the document directly.")?
            .clone();
        hit.text = quote.to_owned();
        Ok(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_match_complete_project_terms() {
        let g = MeetingGuide {
            glossary: "main character = MainCharacter\nSAP\nméjico = México".into(),
            ..Default::default()
        };
        assert_eq!(
            g.hints("MAIN character, en Méjico"),
            ["MainCharacter", "México"]
        );
        assert!(g.hints("sapo, main characters").is_empty());
        assert!(MeetingGuide::default().hints("main character").is_empty());
    }
}
