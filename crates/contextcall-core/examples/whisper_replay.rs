//! Local benchmark. Read 16 kHz mono PCM f32 files and emit JSON lines after warmup.
use contextcall_core::transcription::whisper::WhisperManager;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let model = args.next().ok_or("expected model")?;
    let lang = args.next().ok_or("expected language")?;
    let manager = WhisperManager::new(&model, &lang)?;
    let mut state = manager.create_state()?;
    for (i, file) in args.enumerate() {
        let bytes = std::fs::read(file)?;
        let samples: Vec<_> = bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        if i == 0 {
            WhisperManager::transcribe(&mut state, &samples, &lang);
        }
        let t = Instant::now();
        let text = WhisperManager::transcribe(&mut state, &samples, &lang);
        println!(
            "{}",
            serde_json::json!({"ms":t.elapsed().as_secs_f64()*1000.0,"text":text})
        );
    }
    Ok(())
}
