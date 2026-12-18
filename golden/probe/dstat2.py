import glob,os
from passes import passes
from dec1 import decode
def mask(o):
    m=0
    for i,b in enumerate(o):
        if b>>4: m|=1<<(2*i)
        if b&15: m|=1<<(2*i+1)
    return m
import sys; files=sys.argv[1:]
for f in files:
    d=open(f,'rb').read()
    ps=passes(d)
    K={}; CMY={}; Kink={}
    for p in ps:
        fe=p['feed']//40
        for idx,e in enumerate(p['e']):
            if not e: continue
            r,q=divmod(idx,4); y=fe-420+2*r
            o=decode(d[e[0]+3:e[0]+3+e[1]])
            if q==3: K[y]=mask(o); Kink[y]=sum((b>>4)+(b&15) for b in o)
            else: CMY[y]=CMY.get(y,0)|mask(o)
    for p in ps:
        fe=p['feed']//40
        if not any(p['e'][4*r+3] for r in range(210)): continue
        ys=[fe-420+2*r for r in range(6,210)]
        ov=sum(bin(K[y]&CMY[y]).count('1') for y in ys if y in K and y in CMY)
        kk=sum(bin(K[y]).count('1') for y in ys if y in K)
        cc=sum(bin(CMY[y]).count('1') for y in ys if y in CMY)
        ki=sum(Kink[y] for y in ys if y in K)
        both=sum(1 for y in ys if y in K and y in CMY)
        print(p['D'],os.path.basename(f),fe,'ov',ov,'K',kk,'Kink',ki,'CMYu',cc,'bothrows',both)
