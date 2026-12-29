import csv, math, statistics, re, unicodedata, random
from rapidfuzz.distance import Levenshtein
from pathlib import Path
def words(s):return re.findall(r'\w+',unicodedata.normalize("NFC",s).casefold())
def p95(v):return sorted(v)[math.ceil(.95*len(v))-1]
def ratio(x,y):return round(100*x/y,3)
groups={}
with open('resumen.csv','w') as out:
 w=csv.writer(out)
 w.writerow('modelo idioma frases audio_s palabras errores WER_pct frases_sin_cifras WER_sin_cifras_pct actualizaciones mediana_ms p95_ms max_ms RTF actualizaciones_1x p95_1x_ms p95_fin_con_cola_ms revisiones_pct supera_3s'.split())
 for path in ['v3','ultra','cohere-transcribe-2.0-nano','cohere-transcribe-2.0']:
  if not Path(path+'.csv').exists():continue
  data=list(csv.DictReader(open(path+'.csv')))
  for lang in ['en','es']:
   d=[r for r in data if r['lang']==lang]
   finals={r['clip']:r for r in d if r['final']=='1'}
   if len(finals)!=40:continue
   groups[path,lang]=finals
   n=sum(int(r['words']) for r in finals.values())
   err=sum(int(r['errors']) for r in finals.values())
   subset=[r for r in finals.values() if not re.search(r'\d',r['ref'])]
   nofig=ratio(sum(int(r['errors']) for r in subset),sum(int(r['words']) for r in subset))
   seconds=sum(float(r['audio_s']) for r in finals.values())
   cost=[float(r['compute_ms']) for r in d]
   paced=[float(r['lag_ms']) for r in d if r['paced']=='1']
   unstable=total=0
   for r in d:
    if r['final']=='1':continue
    prefix=words(r['hyp']);final=words(finals[r['clip']]['hyp'])
    total+=len(prefix)
    unstable+=min(Levenshtein.distance(prefix,final[:j]) for j in range(len(final)+1))
   w.writerow([path,lang,len(finals),n and round(seconds,2),n,err,ratio(err,n),len(subset),nofig,len(cost),round(statistics.median(cost),1),round(p95(cost),1),round(max(cost),1),round(sum(cost)/1000/seconds,4),len(paced),round(p95(paced),1),round(p95([float(r['lag_ms']) for r in finals.values()]),1),ratio(unstable,total),sum(x>3000 for x in cost)])
with open('intervalos.csv','w') as out:
 w=csv.writer(out)
 w.writerow(['idioma','modelo','referencia','delta_WER_pp','p2.5','p97.5'])
 for (model,l),a in groups.items():
  for other,lang in groups:
   if l!=lang or list(groups).index((other,l))>=list(groups).index((model,l)):continue
   b=groups[other,l]
   assert a.keys()==b.keys() and all(a[k]['ref']==b[k]['ref'] for k in a)
   diff=[(int(a[k]['errors'])-int(b[k]['errors']),int(a[k]['words'])) for k in a]
   rng=random.Random(23)
   samples=[]
   for _ in range(5000):
    x,y=zip(*rng.choices(diff,k=len(diff)))
    samples.append(100*sum(x)/sum(y))
   x,y=zip(*diff)
   w.writerow([l,model,other,ratio(sum(x),sum(y)),round(sorted(samples)[125],2),round(sorted(samples)[4874],2)])
