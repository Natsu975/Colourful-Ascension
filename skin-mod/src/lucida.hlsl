// Cambia quanto e' lucido ogni punto di una texture dei rilievi (BC7). La lucidita' sta nel canale blu: di ogni blocco 4x4 si riscrivono
// solo gli estremi del blu, cosi' i rilievi restano identici al bit e non serve ricomprimere niente.
ByteAddressBuffer mappa : register(t1); // 512x512, un byte per punto: 0 opaco, 128 com'era, 255 lucido
RWByteAddressBuffer blocchi : register(u0); // la texture originale, gia' copiata qui
cbuffer Dati : register(b0) { uint mip, larg, alt, inizio, passo; };

// Per ogni modo del BC7: dove comincia il blu, quanti bit ha ogni estremo, quanti estremi, dove stanno i bit in piu' in comune con gli altri canali.
static const uint4 MODI[8] = { uint4(53, 4, 6, 77), uint4(56, 6, 4, 80), uint4(69, 5, 6, 0), uint4(66, 7, 4, 94), uint4(28, 5, 2, 0), uint4(36, 7, 2, 0), uint4(35, 7, 2, 63), uint4(54, 5, 4, 94) };

static uint b[4]; // il blocco su cui si lavora

uint prendi(uint da, uint n) {
    uint w = da >> 5, s = da & 31, v = b[w] >> s;
    [branch] if (s + n > 32) v |= b[w + 1] << (32 - s);
    return v & ((1u << n) - 1);
}
void metti(uint da, uint n, uint v) {
    uint w = da >> 5, s = da & 31, m = (1u << n) - 1;
    b[w] = b[w] & ~(m << s) | v << s;
    [branch] if (s + n > 32) b[w + 1] = b[w + 1] & ~(m >> (32 - s)) | v >> (32 - s);
}
// Verso l'opaco scende tutto a zero; verso il lucido sale ma resta diverso da punto a punto: graffi e usura si vedono ancora.
float lucido(float v, float s) { return s < 0 ? v * (1 + s) : lerp(v, 0.7 + 0.28 * v, s); }

[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= uint2((larg + 3) / 4, (alt + 3) / 4))) return;
    // nei livelli piccoli un blocco copre tanti punti della mappa: se ne fa la media
    float2 lato = float2(larg, alt), da = id.xy * 4 / lato * 512, a = min((id.xy * 4 + 4) / lato, 1) * 512;
    uint2 n = clamp((uint2)ceil(a - da - 0.01), 1, 8);
    float s = 0;
    for (uint y = 0; y < n.y; y++) for (uint x = 0; x < n.x; x++) {
        uint2 p = min((uint2)(da + (float2(x, y) + 0.5) / n * (a - da)), 511);
        uint k = p.y * 512 + p.x;
        s += mappa.Load(k & ~3) >> (8 * (k & 3)) & 255;
    }
    s = (s / (n.x * n.y) - 128) / 127;
    if (abs(s) < 0.004) return;
    uint dove = inizio + id.y * passo + id.x * 16;
    uint4 letto = blocchi.Load4(dove);
    b[0] = letto.x; b[1] = letto.y; b[2] = letto.z; b[3] = letto.w;
    uint modo = firstbitlow(letto.x);
    if (modo > 7) return; // blocco nero: non ha niente da cambiare
    uint4 t = MODI[modo];
    // nei modi 4 e 5 un canale puo' essere scambiato con la trasparenza: quando e' il blu sta li'
    if (modo == 4 && prendi(5, 2) == 3) t = uint4(38, 6, 2, 0);
    if (modo == 5 && prendi(6, 2) == 3) t = uint4(50, 8, 2, 0);
    float tutto = (float)((1u << (t.y + (t.w > 0 ? 1 : 0))) - 1);
    [loop] for (uint i = 0; i < t.z; i++) {
        uint q = prendi(t.x + i * t.y, t.y), piu = 0;
        if (t.w > 0) { piu = prendi(t.w + (modo == 1 ? i / 2 : i), 1); q = q * 2 + piu; }
        float v = lucido(q / tutto, s) * tutto;
        if (t.w > 0) v = (v - piu) / 2;
        metti(t.x + i * t.y, t.y, (uint)clamp(round(v), 0, (float)((1u << t.y) - 1)));
    }
    blocchi.Store4(dove, uint4(b[0], b[1], b[2], b[3]));
}
