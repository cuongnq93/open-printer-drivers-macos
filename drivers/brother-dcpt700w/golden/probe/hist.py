import sys
from passes import passes
from dec1 import decode
from collections import Counter
def plane_hist(path, nplanes):
    d=open(path,'rb').read()
    H=[Counter() for _ in range(nplanes)]
    for p in passes(d):
        for idx,e in enumerate(p['e']):
            if not e: continue
            off,L=e
            o=decode(d[off+3:off+3+L])
            q=idx%nplanes
            for b in o: H[q][b>>4]+=1; H[q][b&15]+=1
    return H
if __name__=='__main__':
    for f in sys.argv[1:]:
        n=4 if 'Color' in f else 1
        H=plane_hist(f,n)
        print(f.split('/')[-1], [dict(sorted((k,v) for k,v in h.items() if k)) for h in H])
