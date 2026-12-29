"""Download only public data and official weights. No meeting data is needed."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import hashlib,json,subprocess
def fetch(url,path):
 path=Path(path)
 path.parent.mkdir(parents=True,exist_ok=True)
 if not path.exists():
  temp=path.with_suffix(path.suffix+'.partial')
  subprocess.run(['curl','--fail','-sSL','--retry','4',url,'-o',str(temp)],check=True)
  temp.rename(path)
 return path
def check(path,sha):
 with path.open('rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()==sha,path
for lang in ['en_us','es_419']:
 base='https://huggingface.co/datasets/FluidInference/fleurs/resolve/main/'+lang+'/'
 samples=json.loads(fetch(base+lang+'.json',lang+'.json').read_text())['samples']
 names=[r['id']+'.wav' for r in samples if r['duration']<=14][:41]
 assert all(Path(n).name==n for n in names)
 with ThreadPoolExecutor(4) as ex:list(ex.map(lambda n:fetch(base+n,lang+'/'+n),names))
if Path('audio.sha256').exists():
 for row in Path('audio.sha256').read_text().splitlines():
  digest,name=row.split()
  check(Path(name),digest)
for model,rev,sha in [('cohere-transcribe-2.0-nano','d99838e261282b5198596c33d7a106ca66230ff0','4b59b6cec716eb988ac7e2e519293d42c5ddd6c615f58914849508f6d2bedc14'),('cohere-transcribe-2.0','e7a14c47621a0b2f905fe22e42f601ac0e218201','fa297096a0ca09110b7d21c89a8987ed5e8bfbd377809221dd45f0da11319e30')]:
 for name in 'model.safetensors config.json generation_config.json tokenizer.json tokenizer_config.json processor_config.json special_tokens_map.json chat_template.jinja'.split():
  path=fetch(f'https://huggingface.co/CohereLabs/{model}/resolve/{rev}/{name}',model+'/'+name)
  if name=='model.safetensors':check(path,sha)
