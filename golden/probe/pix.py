import sys
from passes import passes
from dec1 import decode
def pixels(path):
    d=open(path,'rb').read(); color='Color' in path
    res=[]
    for p in passes(d):
        f=p['feed']//40
        for idx,e in enumerate(p['e']):
            if not e: continue
            if color: r,q=divmod(idx,4); y=f-420+2*r
            else: r,q=idx,3; y=f-418+2*r
            o=decode(d[e[0]+3:e[0]+3+e[1]])
            for bi,b in enumerate(o):
                for j,v in ((0,b>>4),(1,b&15)):
                    if v: res.append(('CMYK'[q],2*bi+j,y,v,f))
    return res
if __name__=='__main__':
    for t in pixels(sys.argv[1]): print(*t)
