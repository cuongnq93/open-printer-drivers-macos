import gzip,sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
(HERE / 'in4').mkdir(exist_ok=True)
from mkprobe import page, W
g=(128,128,128)
r=[]
for k,h in enumerate([50,100,150,200,250,300,350,400],start=1):
    r.append((0,408*k,W,408*k+h,g))
r.append((0,408*10,W,408*10+400,(200,200,200)))
r.append((0,408*11,W,408*11+400,(64,64,64)))
r.append((0,408*12,W//2,408*12+400,g))
r.append((0,408*13,W//4,408*13+400,g))
r.append((0,408*14,W,408*14+400,(0,0,0)))   # pure K for comparison
r.append((0,408*15,W,408*15+400,(250,250,250)))
with gzip.open(HERE / 'in4' / 'dthr-A4.ppm.gz','wb',compresslevel=1) as f: f.write(page(r))
