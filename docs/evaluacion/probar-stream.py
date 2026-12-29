"""Run the real FluidAudio VAD and question routing on synthetic meeting audio."""
from pathlib import Path
import os, subprocess, tempfile, array, wave
root = Path(__file__).resolve().parents[2]
helper = '/Applications/ContextCall.app/Contents/MacOS/contextcall-fluidaudio'
for lang, voice, turns in [
    ('es', 'Paulina', ['¿Cómo resolverías el problema de la migración si mañana se cae la base de datos?', '¿Para cuándo?', 'El contrato ya fue firmado.']),
    ('en', 'Samantha', ['How would you handle the migration if the production database went offline tomorrow?', 'How much?', 'The contract has been signed.']),
]:
    with tempfile.TemporaryDirectory() as folder:
        pcm = Path(folder)/'audio.f32'
        with pcm.open('wb') as out:
            for i, sentence in enumerate(turns):
                a, w = Path(folder)/f'{i}.aiff', Path(folder)/f'{i}.wav'
                subprocess.run(['say','-v',voice,'-r','165','-o',a,sentence],check=True)
                subprocess.run(['afconvert','-f','WAVE','-d','LEI16@16000','-c','1',a,w],check=True)
                with wave.open(str(w)) as f:
                    samples = array.array('h', f.readframes(f.getnframes()))
                assert max(samples)>0
                array.array('f',(x/32768 for x in samples)).tofile(out)
                out.write(bytes(16000*4*2))
        env = dict(os.environ, CONTEXTCALL_FLUIDAUDIO_HELPER=helper, CONTEXTCALL_FLUIDAUDIO_PCM=str(pcm),
                   CONTEXTCALL_FLUIDAUDIO_LANG=lang)
        output = subprocess.check_output(['cargo','test','--offline','-p','contextcall-core','--lib',
            'fluid_audio_live_stitching','--','--ignored','--nocapture'], cwd=root, env=env, text=True)
        rows = [row for row in output.splitlines() if 'continues=' in row]
        assert rows, output
        print(lang, *rows, sep='\n',flush=True)
