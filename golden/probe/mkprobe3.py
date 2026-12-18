import gzip,sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
(HERE / 'in3').mkdir(exist_ok=True)
from mkprobe import page, K, W, H
C=(0,255,255)
def ramp_band(y0,y1,x0=0,x1=W):
    hdr=b'P6\n%d %d\n255\n'%(W,H)
    buf=bytearray(b'\xff'*(W*H*3))
    row=bytearray()
    for x in range(W):
        v=255-min(255,x*256//W); row+=bytes([v,v,v])
    for y in range(y0,y1):
        buf[y*W*3+x0*3:y*W*3+x1*3]=row[x0*3:x1*3]
    return hdr+bytes(buf)
P={
 'fgray-A4':page([(0,0,W,H,(128,128,128))]),
 'wgray-A4':page([(0,1000,W,1040,(128,128,128))]),
 'rampband-A4':ramp_band(1000,1040),
 'ramphalf-A4':ramp_band(1000,1040,0,2404),
 'kcfull-A4':page([(0,1000,W,1040,K),(0,1050,W,1090,C)]),
}
for n,b in P.items():
    with gzip.open(HERE / 'in3' / ('%s.ppm.gz'%n),'wb',compresslevel=1) as f: f.write(b)
