from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
import sys; sys.path.insert(0, str(HERE))
import sys,glob,os
from passes import passes
from dec1 import decode, encode
from collections import Counter
bad=Counter(); tot=0; lens=Counter()
for f in sorted(glob.glob(str(ROOT / 'golden/out/*.prn'))):
    d=open(f,'rb').read()
    for p in passes(d):
        for e in p['e']:
            if not e: continue
            blk=d[e[0]+3:e[0]+3+e[1]]
            row=decode(blk); tot+=1; lens[(os.path.basename(f).split('-')[1],len(row))]+=1
            if not any(row): bad['allzero']+=1
            if encode(bytes(row))!=blk:
                bad[os.path.basename(f)]+=1
                if bad[os.path.basename(f)]==1:
                    enc=encode(bytes(row))
                    k=next(i for i in range(min(len(enc),len(blk))) if enc[i]!=blk[i]) if enc[:len(blk)]!=blk else len(blk)
                    print(os.path.basename(f), 'mismatch at',k, 'orig',blk[max(0,k-10):k+12].hex(' '),'mine',enc[max(0,k-10):k+12].hex(' '))
print('total G',tot,'bad',dict(bad),'lens',dict(lens))
