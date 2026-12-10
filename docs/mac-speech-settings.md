# ContextCall speech settings on Apple Silicon

## Current configuration

These speech settings were verified on the M4 Mac mini running ContextCall 1.3.0.

| Setting | Value |
|---|---|
| Transcription provider | Parakeet on Neural Engine (macOS) |
| Model | Parakeet TDT 0.6B v3 |
| Transcription language | English (US) |
| Speaker diarization | Enabled |

## Spanish calls

For predominantly Spanish calls, select Parakeet Ultra and the appropriate Spanish locale in **Settings → Engines**. Ultra scored 9.0% word error on the Latin American Spanish streaming replay, compared with 15.3% for v3. Both models use the same FluidAudio speaker diarizer on macOS. The Spanish diarization comparison used synthetic voices, so it does not establish accuracy on real Spanish calls.
