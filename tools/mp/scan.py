# Busca la posicion del jugador en la memoria de victory.exe.
# Uso: python scan.py snap A   (quieto)  -> caminar unos metros ->
#      python scan.py snap B   -> quedarse quieto -> python scan.py snap C
#      python scan.py find     -> lista direcciones (x,y,z) que se movieron en A->B y no en B->C
import ctypes as C, ctypes.wintypes as W, numpy as np, os, sys, glob, json

DIR = r"F:\victory-data\mp\snaps"
k = C.WinDLL("kernel32", use_last_error=True)
class MBI(C.Structure):
    _fields_ = [("Base", C.c_void_p), ("AllocBase", C.c_void_p), ("AllocProtect", W.DWORD), ("Part", W.WORD),
                ("Size", C.c_size_t), ("State", W.DWORD), ("Protect", W.DWORD), ("Type", W.DWORD)]

def pid():
    import subprocess
    out = subprocess.check_output('tasklist /fi "imagename eq victory.exe" /fo csv /nh', text=True)
    return int(out.split('","')[1])

def open_game():
    h = k.OpenProcess(0x0410, False, pid())
    if not h:
        sys.exit("No puedo leer la memoria del juego (error %d): abri PowerShell como administrador." % C.get_last_error())
    return h

def regions(h):
    a, m = 0, MBI()
    while k.VirtualQueryEx(h, C.c_void_p(a), C.byref(m), C.sizeof(m)):
        # Commit, privado o mapeado, lectura/escritura, hasta 512 MB (el heap del juego, no las copias de GPU gigantes)
        if m.State == 0x1000 and m.Protect in (0x04, 0x40) and m.Size <= 512 << 20:
            yield m.Base, m.Size
        a = (m.Base or 0) + m.Size

def snap(name):
    os.makedirs(os.path.join(DIR, name), exist_ok=True)
    h = open_game()
    idx, total = [], 0
    for base, size in regions(h):
        buf = (C.c_char * size)(); got = C.c_size_t()
        if k.ReadProcessMemory(h, C.c_void_p(base), buf, size, C.byref(got)) and got.value == size:
            open(os.path.join(DIR, name, f"{base:x}.bin"), "wb").write(buf.raw)
            idx.append([base, size]); total += size
    json.dump(idx, open(os.path.join(DIR, name, "idx.json"), "w"))
    print(f"{name}: {len(idx)} regiones, {total >> 20} MB")

def find():
    # C se lee en vivo (sin guardarla): el disco no da para tres fotos.
    h = open_game()
    hits = []
    for base, size in json.load(open(os.path.join(DIR, "B", "idx.json"))):
        f = lambda n: np.fromfile(os.path.join(DIR, n, f"{base:x}.bin"), np.float32) if os.path.exists(os.path.join(DIR, n, f"{base:x}.bin")) else None
        A, B = f("A"), f("B")
        buf = (C.c_char * size)(); got = C.c_size_t()
        if not (k.ReadProcessMemory(h, C.c_void_p(base), buf, size, C.byref(got)) and got.value == size): continue
        Cc = np.frombuffer(buf.raw, np.float32)
        if A is None or B is None or len(A) != len(B) or len(B) != len(Cc): continue
        with np.errstate(all="ignore"):
            d1, d2 = np.abs(B - A), np.abs(Cc - B)
            ok = np.isfinite(A) & np.isfinite(B) & (np.abs(B) < 20000) & (d2 < 0.001)
            moved = ok & (d1 > 0.5) & (d1 < 500)
            stay = ok & (d1 < 0.001) & (np.abs(B) > 0.01)
        # x e y se movieron, z (siguiente) casi igual o movido poco: triple consecutivo
        m = moved[:-2] & moved[1:-1] & ok[2:]
        for i in np.nonzero(m)[0][:200]:
            hits.append((base + 4 * int(i), B[i:i + 3].tolist(), float(np.hypot(d1[i], d1[i + 1]))))
    hits.sort(key=lambda t: t[0])
    for adr, v, dist in hits[:300]:
        print(f"{adr:#x}  {v[0]:10.2f} {v[1]:10.2f} {v[2]:9.2f}  movio {dist:6.1f} m")
    print(len(hits), "candidatos")

if __name__ == "__main__":
    snap(sys.argv[2]) if sys.argv[1] == "snap" else find()
