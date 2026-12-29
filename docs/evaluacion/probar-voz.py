"""macOS, installed ContextCall helper, cached models and system voices. No meeting data."""
import array, base64, csv, json, re, subprocess, sys, tempfile, time, wave
from pathlib import Path

helper = '/Applications/ContextCall.app/Contents/MacOS/contextcall-fluidaudio'
phrases = [
    '¿Por qué?', '¿Cuánto cuesta?', '¿Quién autoriza?', '¿Para cuándo?',
    'No hemos aprobado el cambio de alcance.',
    'El monto bajó de quince a trece millones de pesos.',
    'Lucía confirmó que la entrega queda para el jueves.',
    'Me podrías explicar cómo resolvieron la migración.',
    'El proveedor todavía no ha firmado el contrato.',
    'Necesitamos hacer el rollback antes del release.',
    'El equipo de backend está revisando el pipeline.',
    '¿Podemos mover el sprint al viernes sin afectar el presupuesto?',
]

voices = ['Paulina','Mónica']
if '--english' in sys.argv:
    voices = ['Samantha','Daniel']
    phrases = [
        'Why?', 'How much?', 'Who approves?', 'By when?',
        'We have not approved the scope change.',
        'The amount dropped from fifteen to thirteen million pesos.',
        'Lucy confirmed that delivery is scheduled for Thursday.',
        'Could you explain how you handled the migration?',
        'The vendor has not signed the contract yet.',
        'We need to roll back before the release.',
        'The backend team is reviewing the pipeline.',
        'Can we move the sprint to Friday without affecting the budget?',
    ]

def tokens(s):
    return re.findall(r'\w+', s.casefold())

def distance(a,b):
    d = list(range(len(b)+1))
    for i,x in enumerate(a,1):
        row = [i]
        for j,y in enumerate(b,1):
            row.append(min(row[-1]+1,d[j]+1,d[j-1]+(x!=y)))
        d = row
    return d[-1]

def synth(voice, phrase):
    with tempfile.TemporaryDirectory() as d:
        a, w = Path(d)/'a.aiff', Path(d)/'a.wav'
        subprocess.run(['say','-v',voice,'-r','175','-o',a,phrase], check=True)
        subprocess.run(['afconvert','-f','WAVE','-d','LEI16@16000','-c','1',a,w],check=True)
        with wave.open(str(w)) as f:
            pcm = array.array('h', f.readframes(f.getnframes()))
        assert len(pcm)>1000 and max(pcm)>0
        return base64.b64encode(array.array('f',(x/32768 for x in pcm))).decode(), len(pcm)/16000

def call(command,**args):
    worker.stdin.write(json.dumps(dict(command=command,**args))+'\n')
    worker.stdin.flush()
    response = json.loads(worker.stdout.readline())
    if not response['ok']:
        raise RuntimeError(response)
    return response['result']

clips = [(v,i,s,*synth(v,s)) for v in voices for i,s in enumerate(phrases)]
writer = csv.writer(sys.stdout,lineterminator='\n')
writer.writerow('modelo pista voz grupo segundos ms errores palabras referencia texto'.split())
if '--whisper' in sys.argv:
    hint = 'en' if '--english' in sys.argv else 'es'
    model_file = Path.home() / 'Library/Application Support/ContextCall/stt/whisper-rs/ggml-base.bin'
    binary = Path(__file__).resolve().parents[2]/'target/release/examples/whisper_replay'
    with tempfile.TemporaryDirectory() as d:
        paths = []
        for idx, clip in enumerate(clips):
            path = Path(d)/f'{idx}.pcm'
            path.write_bytes(base64.b64decode(clip[3]))
            paths.append(path)
        rows = subprocess.check_output([binary,model_file,hint,*paths],text=True).splitlines()
        assert len(rows) == len(clips)
        for (v,i,s,_,secs),row in zip(clips,rows):
            response = json.loads(row)
            result = response['text'].strip()
            group = 'breve' if i<4 else ('technical' if hint=='en' else 'mixto') if i>=9 else 'negocio'
            writer.writerow(['whisper-base',hint,v,group,round(secs,3),round(response['ms'],2),
                             distance(tokens(s),tokens(result)),len(tokens(s)),s,result])
    sys.exit(0)

for model in ['v3','ultra']:
    with subprocess.Popen([helper],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) as worker:
        try:
            call('ensure_model',model=model,asr=True,diarization=False)
            call('transcribe',samples_b64=clips[0][3],language='es')
            for hint in ['es','en']:
                for v,i,s,data,secs in clips:
                    t = time.perf_counter()
                    result = call('transcribe',samples_b64=data,language=hint)['text']
                    ms = (time.perf_counter()-t)*1000
                    group = 'breve' if i<4 else ('technical' if '--english' in sys.argv else 'mixto') if i>=9 else 'negocio'
                    writer.writerow([model,hint,v,group,round(secs,3),round(ms,2),
                                     distance(tokens(s),tokens(result)),len(tokens(s)),s,result])
        finally:
            worker.stdin.close()
