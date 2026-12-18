import sys
# command table: letter -> fixed param length (None = special)
FIXED={b'F':2,b'D':1,b'i':4,b'g':6}
def tokens(d, start=None):
    i=0
    while i<len(d) and d[i]==0: i+=1
    yield ('PAD',0,i)
    while i<len(d):
        c=d[i]
        if c==0x1b:
            if d[i+1]==0x7c: yield ('ESC|',i,d[i:i+5].hex()); i+=5; continue
            if d[i+1]==0x40: yield ('ESC@',i,''); i+=2; continue
        if c==0x52 and d[i+1:i+3]==b'\x02\x01' and i<5000:  # header
            j=d.index(b'X\x00\x00I',i)+4
            yield('HDR',i,d[i:j+1].hex(' ')); i=j+1; continue
        ch=bytes([c])
        if ch==b'F': yield('F',i,int.from_bytes(d[i+1:i+3],'little')); i+=3; continue
        if ch==b'D': yield('D',i,d[i+1]); i+=2; continue
        if ch==b'i': yield('i',i,d[i+1:i+5].hex()); i+=5; continue
        if ch==b'Z':
            j=i
            while j<len(d) and d[j]==0x5a: j+=1
            yield('Z*',i,j-i); i=j; continue
        if ch==b'G':
            L=int.from_bytes(d[i+1:i+3],'little'); yield('G',i,L); i+=3+L; continue
        if ch==b'g': yield('g',i,(d[i+1],d[i+2],int.from_bytes(d[i+3:i+7],'little'))); i+=7; continue
        if c==0x0c: yield('FF',i,''); i+=1; continue
        yield('?',i,d[i:i+12].hex(' ')); i+=1
