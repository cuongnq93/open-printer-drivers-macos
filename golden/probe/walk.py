"""Walk a file byte-by-byte per docs/protocol.md, print each command with offset; assert contiguity."""
import sys, os
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from verify_all import hdr, decode_row
def walk(path):
    d = open(path, 'rb').read()
    paper, mode = os.path.basename(path)[:-4].split('-')[-2:]
    color = mode == 'Color'; i = 0; out = []
    def em(name, n, info=''):
        nonlocal i; out.append('%08x %-6s len=%-5d %s' % (i, name, n, info)); i += n
    n = len(d) - len(d.lstrip(b'\0')); em('PAD', n)
    assert d[i:i+7] == b'\x1b|\x01\x00\x0e\x1b@'; em('ESC|', 5, '01 00 0e (job)'); em('ESC@', 2)
    while d[i:i+2] != b'\x1b@':
        assert d[i:i+5] == b'\x1b|\x01\x00\x0e'; em('ESC|', 5, '01 00 0e (page)')
        h = hdr(paper, mode); assert d[i:i+len(h)] == h; em('HDR', len(h), h.hex(' '))
        while d[i] != 0x0c:
            c = d[i]
            if c == 0x46: em('F', 3, str(int.from_bytes(d[i+1:i+3], 'little')))
            elif c == 0x44: em('D', 2, '%02x' % d[i+1])
            elif c == 0x69: assert d[i+1:i+5] == b'\x76\x54\x32\x01'; em('i', 5)
            elif c == 0x67: em('g', 7, 'id=%d k=%d n=%d' % (d[i+1], d[i+2], int.from_bytes(d[i+3:i+7], 'little')))
            elif c == 0x5a:
                j = i
                while d[j] == 0x5a: j += 1
                em('Z', j - i, '(x%d)' % (j - i))
            elif c == 0x47:
                L = int.from_bytes(d[i+1:i+3], 'little'); row = decode_row(d[i+3:i+3+L])
                em('G', 3 + L, 'payload=%d decoded=%d' % (L, len(row)))
            else: raise SystemExit('UNPARSED byte %02x at %x' % (c, i))
        em('FF', 1)
    em('ESC@', 2)
    assert i == len(d)
    return out
if __name__ == '__main__':
    for p in sys.argv[1:]:
        o = walk(p)
        name = os.path.basename(p)[:-4]
        (HERE / 'out-walk').mkdir(exist_ok=True)
        open(HERE / 'out-walk' / ('walk-%s.txt' % name), 'w').write('\n'.join(o) + '\n')
        print(name, 'commands', len(o), 'bytes covered', 'ALL', 'unparsed 0')
