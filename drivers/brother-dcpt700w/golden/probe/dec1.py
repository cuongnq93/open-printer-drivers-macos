def decode(b):
    out=bytearray(); i=0
    while i<len(b):
        c=b[i]; i+=1
        n=c>>5; s=c&31
        out+=bytes(s)
        out+=b[i:i+n]; i+=n
    return out

def encode(row, zmax_strict=True):
    out=bytearray(); i=0; n=len(row)
    while i<n:
        z=0
        while i<n and row[i]==0: z+=1; i+=1
        while z>=31: out.append(0x1f); z-=31
        lit=bytearray()
        while i<n and row[i]!=0 and len(lit)<7: lit.append(row[i]); i+=1
        if lit or z: out.append((len(lit)<<5)|z); out+=lit
    return bytes(out)
