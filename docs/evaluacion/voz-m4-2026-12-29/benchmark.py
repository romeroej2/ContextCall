"""Run from data directory. Python 3.12 with mlx-audio, soundfile and rapidfuzz."""
import base64, csv, json, re, sys, time, subprocess, unicodedata
import soundfile as sf
from rapidfuzz.distance import Levenshtein
from pathlib import Path
clock=time.perf_counter
model=sys.argv[1]
def words(s):
 return re.findall(r"\w+",unicodedata.normalize('NFC',s).casefold())
def call(command,**kwargs):
 worker.stdin.write(json.dumps(dict(command=command,**kwargs))+'\n')
 worker.stdin.flush()
 reply=json.loads(worker.stdout.readline())
 if not reply['ok']:raise RuntimeError(reply)
 return reply['result']
if model in ['v3','ultra']:
 worker=subprocess.Popen(['/Applications/ContextCall.app/Contents/MacOS/contextcall-fluidaudio'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 call('ensure_model',model=model,asr=True,diarization=False)
 def infer(samples,lang):
  return call('transcribe',samples_b64=base64.b64encode(samples).decode(),language=lang)['text']
else:
 from mlx_audio.stt import load
 net=load(str(Path(model).resolve()))
 def infer(samples,lang):
  return net.generate(samples,language=lang,transcript_mode='verbatim',word_timestamps=False,max_tokens=192).text
with open(model+'.csv','w',newline='') as out:
 writer=csv.writer(out)
 writer.writerow('model lang clip paced final audio_s window_s compute_ms lag_ms errors words ref hyp'.split())
 for locale in ['en_us','es_419']:
  lang=locale[:2]
  records=[r for r in json.load(open(locale+'.json'))['samples'] if r['duration']<=14][:41]
  assert len(records)==41
  for n,r in enumerate(records):
   key=r['id']
   a,sr=sf.read(f'{locale}/{key}.wav',dtype='float32')
   assert sr==16000 and a.ndim==1 and len(a)==r['num_frames']
   if not n:
    print('warmup',lang,infer(a[:48000],lang),infer(a,lang),flush=True)
    continue
   paced=n<=6
   start=clock()
   available=0
   for end in [*range(48000,len(a),48000),len(a)]:
    due=end/sr
    if paced:time.sleep(max(0,start+due-clock()))
    t=clock()
    hyp=infer(a[:end],lang)
    stop=clock()
    cost=stop-t
    available=stop-start if paced else max(available,due)+cost
    final=end==len(a)
    ref=r['transcription'] if final else ''
    err=Levenshtein.distance(words(ref),words(hyp)) if final else ''
    writer.writerow([model,lang,key,int(paced),int(final),len(a)/sr,due,round(cost*1000,3),round((available-due)*1000,3),err,len(words(ref)),ref,hyp])
    out.flush()
   if n%10==0: print(lang,n,hyp,flush=True)
if model in ['v3','ultra']: worker.stdin.close();worker.wait(timeout=15)
