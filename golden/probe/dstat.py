from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
import sys; sys.path.insert(0, str(HERE))
import glob,os,sys
from passes import passes
from dec1 import decode
rows=[]
files=sorted(glob.glob(str(ROOT / 'golden/out/*-Color.prn')))+sorted(glob.glob(str(HERE / 'out*/*-Color.prn')))
for f in files:
    if 'multi' in f: continue
    d=open(f,'rb').read()
    for p in passes(d):
        cnt=[[0]*5 for _ in range(4)]
        for idx,e in enumerate(p['e']):
            if not e: continue
            q=idx%4
            for b in decode(d[e[0]+3:e[0]+3+e[1]]):
                cnt[q][b>>4]+=1; cnt[q][b&15]+=1
        nz=[sum(c[1:]) for c in cnt]
        ink=[sum(k*c[k] for k in range(5)) for c in cnt]
        rows.append((p['D'],os.path.basename(f),p['feed']//40,nz,ink))
for r in rows:
    if r[3][3] and sum(r[3][:3]): print(*r)
