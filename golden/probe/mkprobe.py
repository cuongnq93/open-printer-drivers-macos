import sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
(HERE / 'in').mkdir(exist_ok=True)
import gzip
W,H=4808,6868
def page(rects, w=W, h=H):
    # rects: list of (x0,y0,x1,y1,(r,g,b))
    rows=[]
    white=bytes([255])*(w*3)
    buf=bytearray(white*h)
    for x0,y0,x1,y1,c in rects:
        for y in range(y0,y1):
            base=y*w*3
            buf[base+x0*3:base+x1*3]=bytes(c)*(x1-x0)
    return b'P6\n%d %d\n255\n'%(w,h)+bytes(buf)
K=(0,0,0); C=(0,255,255); R=(255,0,0)
def dot(x,y): return (x,y,x+1,y+1,K)
pages={
 'dots-A4':[dot(101,1001),dot(103,2002),dot(4807,3001),dot(0,4000),dot(2000,0),dot(2001,6867),dot(1000,5001),dot(1002,5002)],
 'gaps-A4':[(100,100,4000,110,K),(100,1500,4000,1510,K),(100,1700,4000,1710,K),(100,5000,4000,5004,K)],
 'mix-A4':[(0,500,1000,520,C),(0,1000,1000,1020,K),(0,2000,1000,2020,C),(2000,2000,3000,2020,K),(0,3000,1000,3010,R)],
}
for n,r in pages.items():
    with gzip.open(HERE / 'in' / ('%s.ppm.gz'%n),'wb',compresslevel=1) as f: f.write(page(r))
with gzip.open(HERE / 'in' / 'multi-A4.ppm.gz','wb',compresslevel=1) as f:
    f.write(page([])); f.write(page([dot(100,200)]))
