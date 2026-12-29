"""Copia dal gioco aperto le tabelle e i testi che servono alle prove della mod. Legge soltanto: nel gioco non cambia niente.
uso: copia_tabelle.py cartella      poi le prove si lanciano con TABELLE=cartella
La cartella resta fuori dal progetto: sono dati del gioco."""
import ctypes as C, ctypes.wintypes as W, os, struct, subprocess, sys
TABELLE = {0x88: 0x244, 0x1a8: 0x64, 0x478: 0x18, 0x4c0: 0x340, 0x1828: 0x1c, 0x2cf8: 0x30, 0x3490: 0x2c, 0x34d8: 0xc, 0x3520: 0xc, 0x3568: 0xc, 0x3ef8: 0x18}
# categoria dei testi: quella della versione con l'espansione, che viene prima (0xe5bfd0)
TESTI = {14: 0x19f, 25: 0x1ac, 28: 0x1a0, 42: 0x196, 45: 0x197, 51: 0x1a3, 52: 0x1a4}
k = C.WinDLL('kernel32'); ps = C.WinDLL('psapi')
k.OpenProcess.restype = W.HANDLE
k.ReadProcessMemory.argtypes = [W.HANDLE, C.c_void_p, C.c_void_p, C.c_size_t, C.POINTER(C.c_size_t)]
ps.EnumProcessModulesEx.argtypes = [W.HANDLE, C.c_void_p, W.DWORD, C.POINTER(W.DWORD), W.DWORD]
righe = subprocess.check_output(['tasklist', '/fi', 'imagename eq nightreign.exe', '/fo', 'csv', '/nh'], text=True).split('","')
if len(righe) < 2: sys.exit('il gioco non è aperto')
H = k.OpenProcess(0x410, False, int(righe[1])); m = (C.c_uint64 * 4)(); n = W.DWORD()
if not H or not ps.EnumProcessModulesEx(H, m, C.sizeof(m), C.byref(n), 3): sys.exit('il gioco non si lascia leggere')
def leggi(a, n):
    s = C.create_string_buffer(n); g = C.c_size_t(); k.ReadProcessMemory(H, a, s, n, C.byref(g)); return s.raw[:g.value]
u64 = lambda a: struct.unpack('<Q', leggi(a, 8).ljust(8, b'\0'))[0]
u32 = lambda a: struct.unpack('<I', leggi(a, 4).ljust(4, b'\0'))[0]
fuori = sys.argv[1]; os.makedirs(fuori, exist_ok=True)
for quale, lunga in TABELLE.items():
    a = u64(u64(u64(u64(m[0] + 0x3c28880) + quale) + 0x80) + 0x80); d = leggi(a, u32(a - 16)); q = struct.unpack_from('<H', d, 10)[0]
    v = [struct.unpack_from('<qq', d, 0x40 + 24 * i) for i in range(q)]
    open(f'{fuori}/{quale:x}.tab', 'wb').write(struct.pack('<i', lunga) + b''.join(struct.pack('<i', C.c_int32(i).value) + d[o:o + lunga] for i, o in v))
    print(f'{quale:#x}: {q} righe')
def testi(cat):
    """Un file di testi in memoria: gruppi di numeri di fila, poi le posizioni delle scritte."""
    f = u64(u64(u64(u64(m[0] + 0x3c246a8) + 8)) + 8 * cat); d = leggi(f, u32(f + 4)) if f else b''
    if not d: return {}
    q, dove = struct.unpack_from('<i', d, 12)[0], struct.unpack_from('<Q', d, 24)[0]; dove -= f if dove > f else 0; r = {}
    for i in range(q):
        primo, da, a, _ = struct.unpack_from('<4i', d, 0x28 + 16 * i)
        for j in range(a - da + 1):
            p = struct.unpack_from('<Q', d, dove + 8 * (primo + j))[0]
            if p:
                p -= f if p > f else 0; e = p
                while d[e:e + 2] != b'\0\0': e += 2
                r[da + j] = d[p:e].decode('utf-16le')
    return r
with open(fuori + '/testi.txt', 'w', encoding='utf-8', newline='\n') as f:
    for cat, prima in TESTI.items():
        t = {**testi(cat), **{i: x for i, x in testi(prima).items() if x}}; print(f'testi {cat}: {len(t)}')
        f.writelines(f'{cat}\t{i}\t' + x.replace('\r', '').replace('\n', '\\n') + '\n' for i, x in sorted(t.items()) if x)
