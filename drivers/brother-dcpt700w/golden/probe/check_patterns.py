"""Decode every golden file (via verify_all.parse) and compare decoded planes with the source pattern geometry."""
from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
import sys; sys.path.insert(0, str(HERE))
import glob, os
from verify_all import parse, WIDTH, HEIGHT
def stats(raster):
    S = {}
    for (p, y), row in raster.items():
        s = S.setdefault(p, {'n': 0, 'x0': 10**9, 'x1': -1, 'y0': 10**9, 'y1': -1, 'rows': 0})
        nz = [2*i+j for i, b in enumerate(row) for j, v in ((0, b >> 4), (1, b & 15)) if v]
        if not nz: continue
        s['rows'] += 1; s['n'] += len(nz)
        s['x0'] = min(s['x0'], nz[0]); s['x1'] = max(s['x1'], nz[-1]); s['y0'] = min(s['y0'], y); s['y1'] = max(s['y1'], y)
    return {p: s for p, s in S.items() if s['n']}
EXP_PLANES = {'white': '', 'black': 'K', 'cyan': 'C', 'magenta': 'M', 'yellow': 'Y', 'red': 'MY', 'green': 'CY', 'blue': 'CM',
              'grayramp': 'CMYK', 'dot': 'K', 'rect': 'K', 'hline': 'K'}
fails = 0
for f in sorted(glob.glob(str(ROOT / 'golden/out/*.prn'))):
    pat, paper, mode = os.path.basename(f)[:-4].split('-')
    W, H = WIDTH[paper], HEIGHT[paper]
    st = stats(parse(open(f, 'rb').read(), paper, mode)[0]['raster'])
    planes = ''.join(sorted(st, key='CMYK'.index))
    # main planes = planes carrying >5% of the dots of the busiest plane
    mx = max([s['n'] for s in st.values()] or [0])
    main = ''.join(p for p in planes if st[p]['n'] > 0.15 * mx)
    exp = EXP_PLANES[pat] if mode == 'Color' else ('' if pat == 'white' else 'K')
    ok = main == exp
    K = st.get('K')
    if pat == 'dot': ok &= K['x0'] == K['x1'] == 100 and 198 <= K['y0'] <= K['y1'] <= 202
    if pat == 'hline': ok &= K['x0'] <= 2 and K['x1'] >= W-3 and 298 <= K['y0'] <= K['y1'] <= 302
    if pat == 'rect': ok &= K['x0'] == 600 and K['x1'] == 1199 and 1198 <= K['y0'] <= 1200 and 1798 <= K['y1'] <= 1802
    if pat in ('black', 'cyan', 'magenta', 'yellow'):
        s = st[exp if mode == 'Color' else 'K']
        ok &= s['x0'] == 0 and s['x1'] == W-1 and s['y0'] == 0 and s['y1'] == H-2 and s['rows'] == H//2
    fails += not ok
    print('%-26s %s planes=%-5s main=%-4s %s' % (os.path.basename(f), 'OK ' if ok else 'BAD', planes, main,
          ' '.join('%s:x%d-%d,y%d-%d,rows%d,dots%d' % (p, s['x0'], s['x1'], s['y0'], s['y1'], s['rows'], s['n']) for p, s in st.items() if pat not in ('red','green','blue','grayramp') or True)[:150]))
print('pattern mismatches:', fails)
