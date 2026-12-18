"""Parser + re-generator for the DCP-T700W command stream, following docs/protocol.md.
parse(): tokenizes the whole file per the documented grammar (fails on any unknown byte).
regen(): rebuilds the byte stream from the decoded raster using the documented
scheduling / compression rules (D flags are taken from the parsed file).
"""
import sys, glob, os
PAD = 4608
HDR = {
 ('A4','Color'):     bytes.fromhex('5202014941 4d08 4400 4e0400 4e0500 508000d1 5403 7301 534a00490049004900 7900 555304000201 00 51 590000 580000 4941'.replace(' ','')),
}
def hdr(paper, mode):
    b = bytearray(bytes.fromhex('520201') + bytes([0x49, 0x41 if mode=='Color' else 0x40]) +
        bytes.fromhex('4d08' '4400' '4e0400' '4e0500') + bytes([0x50,0x80,0x00 if mode=='Color' else 0x01,0xd1]) +
        bytes.fromhex('5403') + bytes([0x73, 1 if paper=='A4' else 0]) +
        (bytes.fromhex('534a00490049004900') if paper=='A4' else bytes.fromhex('534a004b004a004b00')) +
        bytes.fromhex('7900' '55530400020100' '51' '590000' '580000') + bytes([0x49, 0x41 if mode=='Color' else 0x40]))
    return bytes(b)
WIDTH = {'A4':4808, 'Letter':4952}
HEIGHT = {'A4':6868, 'Letter':6452}

def decode_row(b):
    out = bytearray(); i = 0
    while i < len(b):
        c = b[i]; i += 1
        n, z = c >> 5, c & 31
        out += bytes(z); out += b[i:i+n]
        assert len(b[i:i+n]) == n, 'literal overrun'
        i += n
    return bytes(out)

def encode_row(row):
    out = bytearray(); i = 0; n = len(row)
    while i < n:
        z = 0
        while i < n and row[i] == 0: z += 1; i += 1
        while z >= 31: out.append(0x1f); z -= 31
        lit = bytearray()
        while i < n and row[i] != 0 and len(lit) < 7: lit.append(row[i]); i += 1
        if lit or z: out.append((len(lit) << 5) | z); out += lit
    return bytes(out)

class ParseError(Exception): pass

def parse(d, paper, mode):
    """returns list of pages; page = dict(raster={(plane,y):row}, D=[...])"""
    W = WIDTH[paper]; color = mode == 'Color'
    if d[:PAD] != bytes(PAD): raise ParseError('pad')
    i = PAD
    def expect(b):
        nonlocal i
        if d[i:i+len(b)] != b: raise ParseError('expected %s at %d got %s' % (b.hex(), i, d[i:i+len(b)].hex()))
        i += len(b)
    expect(b'\x1b\x7c\x01\x00\x0e\x1b\x40')
    pages = []
    while d[i:i+2] != b'\x1b\x40':
        expect(b'\x1b\x7c\x01\x00\x0e'); expect(hdr(paper, mode))
        feed = 0; raster = {}; Ds = []; feeds = []
        while True:
            c = d[i]
            if c == 0x0c: i += 1; break
            if c == 0x46:   # F
                v = int.from_bytes(d[i+1:i+3], 'little')
                if not (0 < v <= 0x7fff): raise ParseError('F value %d' % v)
                feed += v; feeds.append(v); i += 3; continue
            # a pass
            Dv = None
            if color:
                expect(b'D'); Dv = d[i]; i += 1
            expect(b'i\x76\x54\x32\x01')
            gs = []
            ng = 20 if color else 5
            for _ in range(ng):
                expect(b'g'); gs.append((d[i], d[i+1], int.from_bytes(d[i+2:i+6], 'little'))); i += 6
            if feed % 40: raise ParseError('feed not multiple of 40')
            f = feed // 40
            nent = 840 if color else 209
            for k in range(nent):
                if d[i] == 0x5a: i += 1; continue
                expect(b'G'); L = int.from_bytes(d[i:i+2], 'little'); i += 2
                row = decode_row(d[i:i+L]); i += L
                if len(row) != W // 2: raise ParseError('row len %d' % len(row))
                if color: r, q = divmod(k, 4); y = f - 420 + 2*r
                else: r, q = k, 3; y = f - 418 + 2*r
                key = ('CMYK'[q], y)
                if key in raster: raise ParseError('row %s printed twice' % (key,))
                raster[key] = row
            Ds.append(Dv)
        pages.append({'raster': raster, 'D': Ds, 'feeds': feeds})
    expect(b'\x1b\x40')
    if i != len(d): raise ParseError('trailing %d bytes' % (len(d) - i))
    return pages

def feeds_bytes(lines):
    u = lines * 40; out = bytearray()
    while u > 0:
        v = min(u, 0x7fff); out += b'F' + v.to_bytes(2, 'little'); u -= v
    return bytes(out)

def hist(rows, W):
    h = [0]*5
    for row in rows:
        if row is None: h[0] += W; continue
        for b in row: h[b >> 4] += 1; h[b & 15] += 1
    return h

def entry(row):
    if row is None or not any(row): return b'Z'
    e = encode_row(row); return b'G' + len(e).to_bytes(2, 'little') + e

def regen_page(paper, mode, page):
    W = WIDTH[paper]; H = HEIGHT[paper]; R = page['raster']; Ds = list(page['D'])
    out = bytearray(b'\x1b\x7c\x01\x00\x0e' + hdr(paper, mode))
    if mode == 'Mono':
        ys = sorted(y for (p, y) in R if p == 'K' and any(R[(p, y)]))
        pos = 0; nxt = 0; last_y0 = None
        for y in ys:
            if y < nxt: continue
            y0 = y; f = y0 + 418
            out += feeds_bytes(f - pos); pos = f
            rows = [R.get(('K', y0 + 2*r)) for r in range(209)]
            h = hist(rows, W)
            out += b'i\x76\x54\x32\x01'
            for k in range(5): out += b'g\x00' + bytes([k]) + h[k].to_bytes(4, 'little')
            for row in rows: out += entry(row)
            nxt = y0 + 418; last_y0 = y0
        if last_y0 is None or last_y0 + 418 < H:
            out += feeds_bytes(H + 418 - pos)
    else:
        last = H - 2
        ntrip = -(-(last - 402) // 408) + 1
        pos = 0
        def emit_feed(lines):
            nonlocal pos
            out.extend(b'F' + (lines*40).to_bytes(2, 'little')); pos += lines
        emit_feed(12)
        for t in range(ntrip):
            fA = 404 + 408*t
            for s, (off, own_cmy) in enumerate([(0, range(6, 208, 3)), (8, range(3, 205, 3)), (16, range(0, 202, 3))]):
                if s == 0: emit_feed(392)
                else: emit_feed(8)
                f = fA + off
                ycoord = lambda r: f - 420 + 2*r
                ent = [[None]*4 for _ in range(210)]
                for r in range(210):
                    y = ycoord(r)
                    if not (0 <= y <= last): continue
                    if r in own_cmy:
                        for q, p in enumerate('CMY'): ent[r][q] = R.get((p, y))
                    if s == 0 and r >= 6: ent[r][3] = R.get(('K', y))
                if not any(x is not None and any(x) for e in ent for x in e): continue
                own_all = range(6, 210) if s == 0 else own_cmy
                lastown = max(r for r in own_all if ycoord(r) <= last)
                pad0 = W * (209 - lastown)
                out += b'D' + bytes([Ds.pop(0)]) + b'i\x76\x54\x32\x01'
                for pid in (2, 3, 1, 0):
                    for k in range(5): out += b'g' + bytes([pid, k]) + (pad0 if k == 0 else 0).to_bytes(4, 'little')
                for r in range(210):
                    for q in range(4): out += entry(ent[r][q])
        # first emitted feed was 12 then 392 => remove nothing
    out += b'\x0c'
    return bytes(out)

def regen(paper, mode, pages):
    out = bytearray(bytes(PAD) + b'\x1b\x7c\x01\x00\x0e\x1b\x40')
    for p in pages: out += regen_page(paper, mode, p)
    out += b'\x1b\x40'
    return bytes(out)

if __name__ == '__main__':
    files = sys.argv[1:]
    ok = 0
    for f in files:
        b = os.path.basename(f)[:-4].split('-')
        paper, mode = b[-2], b[-1]
        d = open(f, 'rb').read()
        try:
            pages = parse(d, paper, mode)
        except ParseError as e:
            print('PARSE FAIL', f, e); continue
        g = regen(paper, mode, pages)
        same = g == d
        if not same:
            k = next((j for j in range(min(len(g), len(d))) if g[j] != d[j]), min(len(g), len(d)))
            print('REGEN DIFF', os.path.basename(f), 'at', k, 'orig', d[k-8:k+16].hex(' '), 'regen', g[k-8:k+16].hex(' '))
        else:
            ok += 1
        Dset = sorted(set(x for p in pages for x in p['D'] if x is not None))
        print('%-28s %9d B pages=%d passes=%d D=%s unparsed=0 regen=%s' % (os.path.basename(f), len(d), len(pages), sum(len(p['D']) for p in pages), Dset, 'OK' if same else 'DIFF'))
    print('files', len(files), 'byte-exact', ok)
