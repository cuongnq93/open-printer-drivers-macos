import gzip,sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
(HERE / 'in2').mkdir(exist_ok=True)
from mkprobe import page, K
M=(255,0,255); Y=(255,255,0); C=(0,255,255)
P={
 'dkcyan-A4':[(0,1000,1000,1040,(0,100,100))],
 'kmag-A4':[(0,1000,1000,1040,K),(2000,1000,3000,1040,M)],
 'kyel-A4':[(0,1000,1000,1040,K),(2000,1000,3000,1040,Y)],
 'gray-A4':[(0,1000,1000,1040,(128,128,128))],
 'kcov-A4':[(0,1000,1000,1040,K),(500,1000,1500,1040,C)],
 'kcrow-A4':[(0,1000,1000,1002,K),(2000,1010,3000,1012,C)],
}
for n,r in P.items():
    with gzip.open(HERE / 'in2' / ('%s.ppm.gz'%n),'wb',compresslevel=1) as f: f.write(page(r))
