// Legge la texture originale, cambia colore e la ricomprime (BC7 modo 6 oppure BC1), un blocco 4x4 per volta.
Texture2D<float4> orig : register(t0);
// Skin: 16 zone, ognuna con tre tinte (pezzo e due dettagli, a = quanto cambiare) e i tre colori di partenza (a = 0: non c'e'),
// poi la mappa delle zone 512x512, un byte per punto.
ByteAddressBuffer zone : register(t1);
RWByteAddressBuffer uscita : register(u0);
cbuffer Dati : register(b0) { uint mip, larg, alt, inizio, passo, bc1, pad0, blu; float4 tinta; uint4 salva[4]; uint4 amici[4]; uint4 colori; };

float luce(float3 c) { return lerp(dot(c, float3(0.299, 0.587, 0.114)), max(c.r, max(c.g, c.b)), 0.5); }
float gradino(float a, float b, float x) { return smoothstep(a, b, x); }
// Il colore che domina la zona diventa quello scelto; le altre tinte restano diverse come prima:
// quelle molto diverse (ricami d'oro su stoffa blu) sono i dettagli, con una tinta loro.
float4 colora(float4 c, float4 t, float3 base) {
    // Conta la luce rispetto a quella della zona: il colore scelto si vede uguale su stoffe chiare e scure, e restano pieghe e dettagli
    float l = luce(c.rgb), lb = max(luce(base), 0.04), r = l / lb;
    r = r < 1 ? pow(r, 0.8) : 1 + 0.5 * (1 - exp(1 - r)); // i punti molto chiari non diventano bianchi
    float3 n = t.rgb * r;
    n /= max(1, max(n.r, max(n.g, n.b)));
    float visibile = gradino(0.03, 0.14, l); // nel buio la tinta e' solo rumore
    float3 d = c.rgb / max(l, 0.04) - base / lb;
    n += d * min(l, lb) * 0.2 * visibile; // appena un'ombra della tinta di prima: di piu' farebbe macchie
    return float4(saturate(lerp(c.rgb, n, t.a)), c.a);
}
float4 caratteri(float3 c) { float l = luce(c); return float4(c / max(l, 0.04) * gradino(0.03, 0.14, l), log2(l + 0.05) * 0.12); }
// Ogni punto segue il colore di partenza a cui somiglia: cosi' i dettagli non prendono la tinta del pezzo.
float4 colora_zona(float4 c, uint z, float3 media) {
    float4 somma = 0, f = caratteri(c.rgb);
    float tot = 0;
    for (uint j = 0; j < 3; j++) {
        uint q = (z * 3 + j) * 16;
        float4 base = asfloat(zone.Load4(768 + q));
        if (base.a <= 0) { if (j > 0) continue; base = float4(media, 1); }
        float4 d = f - caratteri(base.rgb);
        float p = dot(d, d);
        p = 1 / (p * p * p + 1e-5);
        somma += colora(c, asfloat(zone.Load4(q)), base.rgb) * p;
        tot += p;
    }
    return somma / tot;
}
// Interfaccia: cambia solo le tinte blu, il resto (oro, bianco, rosso) rimane com'e'.
// Il grigio azzurrato dei testi e' poco saturo e cambia poco; tinta.a = quanto cambiare.
float tono(float3 c) { // 0 rosso, 2 verde, 4 blu
    float v = max(c.r, max(c.g, c.b)), d = v - min(c.r, min(c.g, c.b));
    if (d < 1e-4) return -1;
    float h = v == c.r ? (c.g - c.b) / d : v == c.g ? (c.b - c.r) / d + 2 : (c.r - c.g) / d + 4;
    return h < 0 ? h + 6 : h;
}
float4 sposta(float4 c, float3 t, float peso) {
    float v = max(c.r, max(c.g, c.b)), s = v > 0 ? 1 - min(c.r, min(c.g, c.b)) / v : 0;
    float tv = max(t.r, max(t.g, t.b));
    float3 puro = tv > 1e-4 ? t / tv : 1; // tinta alla massima luce
    float3 n = v * lerp(1, puro, saturate(s * 1.15)) * (0.2 + 0.8 * tv);
    return float4(saturate(lerp(c.rgb, n, peso)), c.a);
}
// Luce dell'aquila: cambia la tinta e resta la forza, altrimenti brillerebbe troppo o perderebbe i riflessi delle piume.
float4 luce_aquila(float4 c, float3 t) {
    float v = max(c.r, max(c.g, c.b)), s = v > 0 ? 1 - min(c.r, min(c.g, c.b)) / v : 0, tv = max(t.r, max(t.g, t.b));
    float3 puro = tv > 1e-4 ? t / tv : 1;
    return float4(v * lerp(1, puro, saturate(0.72 + s)) * (0.35 + 0.65 * tv), c.a);
}
float4 dal_blu(float4 c) {
    float h = tono(c.rgb);
    return sposta(c, tinta.rgb, smoothstep(2.75, 3.15, h) * (1 - smoothstep(4.35, 4.7, h)) * tinta.a);
}
// Segnalini dei compagni: verde e rosso nell'originale. colori: 0x1RRGGBB, 0 = non cambiare.
float4 dai_compagni(float4 c) {
    float h = tono(c.rgb), v = h < 0 ? 0 : smoothstep(1.1, 1.4, h) * (1 - smoothstep(2.6, 2.75, h)), r = h < 0 ? 0 : max(1 - smoothstep(0.8, 1.05, h), smoothstep(5.0, 5.3, h));
    float3 a = float3(colori.x >> 16 & 255, colori.x >> 8 & 255, colori.x & 255) / 255, b = float3(colori.y >> 16 & 255, colori.y >> 8 & 255, colori.y & 255) / 255;
    return v > r ? sposta(c, a, colori.x ? v : 0) : sposta(c, b, colori.y ? r : 0);
}
// Il proprio segnalino, blu nell'originale, quando ha un colore suo.
float4 dal_proprio(float4 c) {
    float h = tono(c.rgb);
    return sposta(c, float3(colori.z >> 16 & 255, colori.z >> 8 & 255, colori.z & 255) / 255, smoothstep(2.75, 3.15, h) * (1 - smoothstep(4.35, 4.7, h)));
}
void metti(inout uint4 b, inout uint pos, uint v, uint n) {
    uint w = pos >> 5, s = pos & 31;
    b[w] |= v << s;
    if (s + n > 32) b[w + 1] |= v >> (32 - s);
    pos += n;
}
void estremi(float4 p[16], out float4 a, out float4 b) {
    float4 m = 0, lo = 1e9, hi = -1e9;
    uint i;
    for (i = 0; i < 16; i++) { m += p[i]; lo = min(lo, p[i]); hi = max(hi, p[i]); }
    m /= 16;
    float4 asse = hi - lo;
    if (dot(asse, asse) < 1e-6) { a = b = m; return; }
    for (uint k = 0; k < 4; k++) {
        float4 r = 0;
        for (i = 0; i < 16; i++) { float4 d = p[i] - m; r += d * dot(d, asse); }
        float q = dot(r, r);
        if (q < 1e-9) break;
        asse = r / sqrt(q);
    }
    asse /= max(sqrt(dot(asse, asse)), 1e-6);
    float t0 = 1e9, t1 = -1e9;
    for (i = 0; i < 16; i++) { float t = dot(p[i] - m, asse); t0 = min(t0, t); t1 = max(t1, t); }
    a = clamp(m + asse * t0, 0, 255);
    b = clamp(m + asse * t1, 0, 255);
}
void quanto(float4 e, out uint4 q, out uint pb) {
    uint4 q0 = (uint4)clamp(round(e / 2), 0, 127), q1 = (uint4)clamp(round((e - 1) / 2), 0, 127);
    float4 d0 = e - (float4)(q0 * 2), d1 = e - (float4)(q1 * 2 + 1);
    if (dot(d0, d0) <= dot(d1, d1)) { q = q0; pb = 0; } else { q = q1; pb = 1; }
}
uint4 bc7(float4 p[16]) {
    float4 a, b; uint4 qa, qb; uint pa, pb;
    estremi(p, a, b); quanto(a, qa, pa); quanto(b, qb, pb);
    float4 ra = (float4)(qa * 2 + pa), rb = (float4)(qb * 2 + pb), d = rb - ra;
    float dd = max(dot(d, d), 1e-6);
    uint ix[16], i;
    for (i = 0; i < 16; i++) ix[i] = (uint)clamp(round(dot(p[i] - ra, d) / dd * 15), 0, 15);
    if (ix[0] > 7) {
        uint4 t = qa; qa = qb; qb = t; uint u = pa; pa = pb; pb = u;
        for (i = 0; i < 16; i++) ix[i] = 15 - ix[i];
    }
    uint4 o = 0; uint pos = 0;
    metti(o, pos, 64, 7);
    for (i = 0; i < 4; i++) { metti(o, pos, qa[i], 7); metti(o, pos, qb[i], 7); }
    metti(o, pos, pa, 1); metti(o, pos, pb, 1);
    metti(o, pos, ix[0], 3);
    for (i = 1; i < 16; i++) metti(o, pos, ix[i], 4);
    return o;
}
uint a565(float3 c) { uint3 q = (uint3)round(c / 255 * float3(31, 63, 31)); return q.r << 11 | q.g << 5 | q.b; }
float3 da565(uint c) { return float3((c >> 11) / 31.0, ((c >> 5) & 63) / 63.0, (c & 31) / 31.0) * 255; }
uint2 cod1(float4 p[16]) {
    float4 a, b; float4 z[16]; bool buco = false; uint i;
    for (i = 0; i < 16; i++) { z[i] = float4(p[i].rgb, 255); if (p[i].a < 128) buco = true; }
    estremi(z, a, b);
    uint c0 = a565(b.rgb), c1 = a565(a.rgb);
    if (buco ? c0 > c1 : c0 < c1) { uint t = c0; c0 = c1; c1 = t; }
    float3 r0 = da565(c0), r1 = da565(c1), d = r1 - r0; float dd = max(dot(d, d), 1e-6);
    uint bits = 0; static const uint m4[4] = {0, 2, 3, 1}; static const uint m3[3] = {0, 2, 1};
    for (i = 0; i < 16; i++) {
        float t = saturate(dot(p[i].rgb - r0, d) / dd); uint x;
        if (c0 == c1) x = 0; else if (buco) x = m3[(uint)round(t * 2)]; else x = m4[(uint)round(t * 3)];
        if (p[i].a < 128) x = 3;
        bits |= x << (2 * i);
    }
    return uint2(c0 | c1 << 16, bits);
}
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint2 nb = uint2((larg + 3) / 4, (alt + 3) / 4);
    if (id.x >= nb.x || id.y >= nb.y) return;
    // colore medio della texture, senza gli spazi vuoti fra i pezzi disegnati (quasi neri): contarli schiarirebbe troppo le armi
    float3 media = orig.Load(int3(0, 0, pad0)).rgb;
    [branch] if (blu != 1 && pad0 >= 5) {
        uint lw, lh, ln;
        orig.GetDimensions(pad0 - 4, lw, lh, ln);
        float4 s = 0;
        for (uint a = 0; a < min(lh, 16); a++) for (uint b = 0; b < min(lw, 16); b++) {
            float3 c = orig.Load(int3(b, a, pad0 - 4)).rgb;
            s += float4(c, 1) * step(0.06, max(c.r, max(c.g, c.b)));
        }
        if (s.w >= 8) media = s.rgb / s.w;
    }
    float4 p[16];
    for (uint i = 0; i < 16; i++) {
        uint2 xy = min(id.xy * 4 + uint2(i & 3, i >> 2), uint2(larg, alt) - 1);
        float4 c = orig.Load(int3(xy, mip));
        bool fermo = false; // zone da lasciare com'erano
        for (uint k = 0; k < 4; k++) fermo = fermo || (all(xy >= salva[k].xy) && all(xy < salva[k].zw));
        bool amico = false;
        for (uint j = 0; j < 4; j++) amico = amico || (all(xy * (1u << mip) >= amici[j].xy) && all(xy * (1u << mip) < amici[j].zw));
        if (blu == 1) {
            float h = tono(c.rgb);
            c = amico && (h < 2.75 || h > 4.7) ? dai_compagni(c) : fermo ? c : amico && colori.z ? dal_proprio(c) : dal_blu(c);
        }
        else if (blu == 3) c = luce_aquila(c, asfloat(zone.Load4(0)).rgb);
        else {
            uint q = 0;
            [branch] if (blu == 2) {
                uint2 u = uint2((float2(xy) + 0.5) / float2(larg, alt) * 512);
                uint b = min(u.y, 511) * 512 + min(u.x, 511);
                q = min(zone.Load(1536 + (b & ~3)) >> (8 * (b & 3)) & 255, 15);
            }
            c = colora_zona(c, q, media);
        }
        p[i] = c * 255;
    }
    uint dove = inizio + id.y * passo + id.x * (bc1 ? 8 : 16);
    if (bc1) uscita.Store2(dove, cod1(p)); else uscita.Store4(dove, bc7(p));
}
