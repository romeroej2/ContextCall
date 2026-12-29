//! Offline routing replay. No model calls and no transcript in the output.
use contextcall_core::{intelligence::interview_engine::InterviewTracker, models::SessionRecord};
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut tracker = InterviewTracker::new();
    let mut pending = None;
    for (index, line) in io::stdin().lock().lines().enumerate() {
        let record: SessionRecord = serde_json::from_str(&line?)?;
        if pending.is_some_and(|deadline| record.timestamp >= deadline) {
            if let Some(t) = tracker.finish_question() {
                println!("fallback,{:?}", t.signal);
                tracker.take_context(&t.question);
            }
        }
        pending = record
            .continues
            .then(|| record.timestamp + chrono::Duration::milliseconds(3800));
        let trigger = tracker.on_segment(&record.speaker, &record.text, record.continues);
        let decision = match trigger {
            Some(t) => {
                tracker.take_context(&t.question);
                format!("{:?}", t.signal)
            }
            None if record.continues => "pending".into(),
            None => "silent".into(),
        };
        println!(
            "{},{},{},{}",
            index + 1,
            record.timestamp.timestamp_millis(),
            record.speaker.label(),
            decision
        );
    }
    Ok(())
}
