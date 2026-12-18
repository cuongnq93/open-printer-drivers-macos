import gzip,sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
(HERE / 'in5').mkdir(exist_ok=True)
from mkprobe import page, W, K
g=(128,128,128); C=(0,255,255)
r=[]
for k,h in enumerate([60,70,80,90,56,64],start=1):
    r.append((0,408*k,W,408*k+h,g))
r.append((0,408*8,W,408*8+250,K)); r.append((0,408*8+260,W,408*8+300,C))
r.append((0,408*10,W,408*10+250,K)); r.append((0,408*10+260,W,408*10+400,C))
with gzip.open(HERE / 'in5' / 'dthr2-A4.ppm.gz','wb',compresslevel=1) as f: f.write(page(r))
