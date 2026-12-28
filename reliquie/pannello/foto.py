import zlib,struct,sys
def ppm(p):
    d=open(p,'rb').read();i=d.index(b'\n');w,h,_=map(int,d[2:i].split());return w,h,d[i+1:]
for a in sys.argv[1:]:
    p,o=a.split('=');w,h,b=ppm(p);r=b''.join(b'\0'+b[y*w*3:(y+1)*w*3] for y in range(h));c=lambda t,x:struct.pack('>I',len(x))+t+x+struct.pack('>I',zlib.crc32(t+x))
    open(o,'wb').write(b'\x89PNG\r\n\x1a\n'+c(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+c(b'IDAT',zlib.compress(r,6))+c(b'IEND',b''))
