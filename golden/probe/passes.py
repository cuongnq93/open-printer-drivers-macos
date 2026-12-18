import sys
from tok import tokens
def passes(d):
    feed=0; out=[]; cur=None; pend={}
    for t in tokens(d):
        k=t[0]
        if k=='F': feed+=t[2]; cur=None
        elif k=='D': pend['D']=t[2]
        elif k=='i': cur={'feed':feed,'g':[],'e':[],'D':pend.pop('D',None),'off':t[1]}; out.append(cur)
        elif k=='g': cur['g'].append(t[2])
        elif k=='Z*': cur['e']+=[None]*t[2]
        elif k=='G': cur['e'].append((t[1],t[2]))
        elif k=='?': print('UNPARSED',t)
    return out
if __name__=='__main__':
    d=open(sys.argv[1],'rb').read()
    np_=int(sys.argv[2]) if len(sys.argv)>2 else 4
    for p in passes(d):
        e=p['e']; 
        if np_==4:
            planes=[[r for r in range(len(e)//4) if e[4*r+q]] for q in range(4)]
            desc=' '.join('p%d:%s'%(q,('%d-%d(%d)'%(pl[0],pl[-1],len(pl)) if pl else '-')) for q,pl in enumerate(planes))
        else:
            nz=[r for r,x in enumerate(e) if x]; desc='%d-%d(%d)'%(nz[0],nz[-1],len(nz)) if nz else '-'
        gs=[x for x in p['g'] if x[2]]
        print('feed %5d D=%s n=%d %s g=%s'%(p['feed']//40 if p['feed']%40==0 else -p['feed'],p['D'],len(e),desc,gs))
