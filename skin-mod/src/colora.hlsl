// Legge la texture originale, cambia colore e la ricomprime (BC7 modo 6 oppure BC1), un blocco 4x4 per volta.
Texture2D<float4> orig : register(t0);
// Skin: 16 zone, ognuna con cinque tinte (pezzo e quattro dettagli, a = 0: non scelta), poi i loro colori di partenza
// (a = 0: non c'e', 2 e oltre: finche' non si sceglie segue il pezzo o uno dei primi due dettagli), tutti in OKLab, poi la mappa delle zone 512x512, un byte per punto.
ByteAddressBuffer zone : register(t1);
RWByteAddressBuffer uscita : register(u0);
cbuffer Dati : register(b0) { uint mip, larg, alt, inizio, passo, bc1, pad0, blu; float4 tinta; uint4 salva[5]; uint4 amici[4]; uint4 colori; };

float luce(float3 c) { return lerp(dot(c, float3(0.299, 0.587, 0.114)), max(c.r, max(c.g, c.b)), 0.5); }
float gradino(float a, float b, float x) { return smoothstep(a, b, x); }
// OKLab: le distanze fra i colori sono quelle che si vedono, sul chiaro come sullo scuro.
float3 lineare(float3 c) { return c <= 0.04045 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4); }
float3 lab(float3 c) {
    c = lineare(c);
    float3 m = pow(max(float3(dot(c, float3(0.4122214708, 0.5363325363, 0.0514459929)), dot(c, float3(0.2119034982, 0.6806995451, 0.1073969566)), dot(c, float3(0.0883024619, 0.2817188376, 0.6299787005))), 0), 1 / 3.0);
    return float3(dot(m, float3(0.2104542553, 0.7936177850, -0.0040720468)), dot(m, float3(1.9779984951, -2.4285922050, 0.4505937099)), dot(m, float3(0.0259040371, 0.7827717662, -0.8086757660)));
}
float3 luci(float3 c) {
    float3 m = float3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
    m = m * m * m;
    return float3(dot(m, float3(4.0767416621, -3.3077115913, 0.2309699292)), dot(m, float3(-1.2684380046, 2.6097574011, -0.3413193965)), dot(m, float3(-0.0041960863, -0.7034186147, 1.7076147010)));
}
// Se il colore non esiste sullo schermo ne toglie un po' di tinta, non di luce.
float3 da_lab(float3 c) {
    float a = 0, b = 1;
    float3 v = luci(c);
    [branch] if (any(v < -0.0005) || any(v > 1.0005)) {
        for (uint i = 0; i < 6; i++) {
            float m = (a + b) / 2;
            v = luci(float3(c.x, c.yz * m));
            if (any(v < -0.0005) || any(v > 1.0005)) b = m; else a = m;
        }
        v = luci(float3(c.x, c.yz * a));
    }
    v = saturate(v);
    return v <= 0.0031308 ? v * 12.92 : 1.055 * pow(v, 1 / 2.4) - 0.055;
}
// Il colore che domina la zona (b) diventa quello scelto (t, a = fin dove si schiarisce senza sbiadire).
// Pieghe, usura e sporco restano visibili quasi quanto prima: contarli in proporzione li farebbe diventare macchie,
// quando su una stoffa scura si mette un colore chiaro.
// Su stoffa e cuoio la tinta prende solo dove c'era quella di prima: fili chiari, ricami, bordi consumati e sporco restano com'erano.
float tinto(float3 c, float3 b) {
    float s = dot(b.yz, b.yz), k = gradino(0.00014, 0.0005, s); // piu' grigia di cosi' non si puo' dire dove la stoffa era tinta
    float q = dot(c.yz, b.yz) / max(s, 1e-6) * b.x / max(c.x, 0.08);
    return lerp(1, gradino(0.1, 0.55, q), k) * (1 - 0.8 * gradino(0.16, 0.34, c.x - b.x));
}
float3 colora(float3 c, float4 t, float3 b, bool stoffa) {
    t.x = max(t.x, 0.02);
    float d = (c.x - b.x) * pow(t.x / max(b.x, 0.02), t.x < b.x ? 0.7 : 0.3);
    float posto = d > 0 ? max(lerp(t.a, 1, 0.3) - t.x, 0.02) : t.x;
    float l = t.x + sign(d) * posto * (1 - exp(-abs(d) / posto));
    float2 nuova = t.yz * l / t.x + 0.2 * (c.yz - b.yz); // appena un'ombra della tinta di prima: di piu' farebbe macchie
    // di quello che non prende la tinta resta il colore suo, senza la tinta della stoffa di prima
    float2 suo = c.yz - b.yz * max(dot(c.yz, b.yz), 0) / max(dot(b.yz, b.yz), 1e-6);
    return float3(l, stoffa ? lerp(suo, nuova, tinto(c, b)) : nuova);
}
// Ogni punto segue il colore di partenza a cui somiglia: cosi' i dettagli non prendono la tinta del pezzo.
float4 colora_zona(float4 c, uint z, float3 media) {
    float3 v = lab(c.rgb), somma = 0;
    float4 suo[3], sua[3]; // pezzo e primi due dettagli: colore di partenza e tinta
    suo[0] = suo[1] = suo[2] = sua[0] = sua[1] = sua[2] = 0;
    float tot = 0, cambia = 0;
    for (uint j = 0; j < 5; j++) {
        uint q = (z * 5 + j) * 16;
        float4 t = asfloat(zone.Load4(q)), b = asfloat(zone.Load4(1280 + q));
        if (b.a <= 0) { if (j > 0) continue; b = float4(media, 1); }
        float3 d = v - b.xyz;
        float p = d.x * d.x + 9 * dot(d.yz, d.yz); // la tinta conta piu' della luce
        p = 1 / (p * p * p + 1e-9);
        bool stoffa = frac(b.a) > 0.1;
        if (b.a > 1.5) { uint k = min((uint)(b.a - 1.5), 2); t = sua[k]; b.xyz = suo[k].xyz; }
        if (j < 3) { suo[j] = b; sua[j] = t; }
        somma += (t.a > 0 ? colora(v, t, b.xyz, stoffa) : v) * p;
        cambia += (t.a > 0) * p;
        tot += p;
    }
    return cambia > 0 ? float4(da_lab(somma / tot), c.a) : c;
}
// Zone senza bordo netto (la bestia): quanto conta la zona z in questo punto, leggendo in mezzo ai quattro punti vicini del disegno.
float peso(uint z, float2 u) {
    float2 p = u * 512 - 0.5, f = frac(p);
    int2 a = (int2)floor(p);
    float v[4];
    for (uint i = 0; i < 4; i++) {
        uint2 q = (uint2)clamp(a + int2(i & 1, i >> 1), 0, 511);
        uint b = 2560 + z * 262144 + q.y * 512 + q.x;
        v[i] = zone.Load(b & ~3) >> (8 * (b & 3)) & 255;
    }
    return lerp(lerp(v[0], v[1], f.x), lerp(v[2], v[3], f.x), f.y) / 255;
}
// Come colora, ma i chiari e gli scuri restano in proporzione: solchi, venature e ciocche tengono la forma che avevano.
float3 con_forma(float3 c, float4 t, float3 b) {
    t.x = max(t.x, 0.02);
    float r = c.x / max(b.x, 0.02), posto = max(lerp(t.a, 1, 0.3) - t.x, 0.02);
    float l = r < 1 ? t.x * pow(r, 0.9) : t.x + posto * (1 - exp(-t.x * (r - 1) / posto));
    return float3(l, t.yz * l / t.x + 0.06 * (c.yz - b.yz));
}
float4 sfumata(float4 c, float2 u) {
    float3 v = lab(c.rgb), somma = 0;
    float tot = 0, cambia = 0;
    for (uint z = 0; z < colori.w; z++) {
        float p = peso(z, u);
        if (p <= 0) continue;
        float4 t = asfloat(zone.Load4(z * 80)), b = asfloat(zone.Load4(1280 + z * 80));
        somma += (t.a > 0 ? con_forma(v, t, b.xyz) : v) * p;
        cambia += (t.a > 0) * p;
        tot += p;
    }
    somma += v * max(1 - tot, 0);
    return cambia > 0 ? float4(da_lab(somma / max(tot, 1)), c.a) : c;
}
// Sangue schizzato sopra la skin: non e' un pezzo a parte, copre un po' di tutti. Si riconosce da quanto un punto tira al rosso
// in proporzione alla luce: cosi' le ombre scure restano della stoffa e ai bordi le macchie sfumano.
float sangue(float3 v) { return gradino(0.05, 0.11, (v.y - 0.3 * max(v.z, 0)) / max(v.x, 0.12)); }
float4 macchiata(float4 pulito, float4 c, uint z) {
    float3 v = lab(c.rgb);
    float s = sangue(v);
    if (s <= 0) return pulito;
    float4 t = asfloat(zone.Load4(z * 80)), b = asfloat(zone.Load4(1280 + z * 80));
    return float4(da_lab(lerp(lab(pulito.rgb), t.a > 0 ? con_forma(v, t, b.xyz) : v, s)), c.a);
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
    // nell'interfaccia il colore conta quanto si vede: dove il foglio e' trasparente deve restarlo, perche' sugli sfondi quasi neri
    // anche 1 su 255 di opacita' disegna un riquadro (l'aquila dei caricamenti)
    float4 conta = float4((blu == 1 ? e.a / 255 : 1).xxx, 1);
    d0 *= conta; d1 *= conta;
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
    media = lab(media);
    float4 p[16];
    for (uint i = 0; i < 16; i++) {
        uint2 xy = min(id.xy * 4 + uint2(i & 3, i >> 2), uint2(larg, alt) - 1);
        float4 c = orig.Load(int3(xy, mip));
        bool fermo = false; // zone da lasciare com'erano
        for (uint k = 0; k < 5; k++) fermo = fermo || (all(xy * (1u << mip) >= salva[k].xy) && all(xy * (1u << mip) < salva[k].zw));
        bool amico = false;
        for (uint j = 0; j < 4; j++) amico = amico || (all(xy * (1u << mip) >= amici[j].xy) && all(xy * (1u << mip) < amici[j].zw));
        if (blu == 1) {
            float h = tono(c.rgb);
            c = amico && (h < 2.75 || h > 4.7) ? dai_compagni(c) : fermo ? c : amico && colori.z ? dal_proprio(c) : dal_blu(c);
        }
        else if (blu == 3) c = luce_aquila(c, asfloat(zone.Load4(0)).rgb);
        else if (blu == 4) c = sfumata(c, (float2(xy) + 0.5) / float2(larg, alt));
        else {
            uint q = 0;
            [branch] if (blu == 2) {
                uint2 u = uint2((float2(xy) + 0.5) / float2(larg, alt) * 512);
                uint b = min(u.y, 511) * 512 + min(u.x, 511);
                q = min(zone.Load(2560 + (b & ~3)) >> (8 * (b & 3)) & 255, 15);
            }
            float4 prima = c;
            c = colora_zona(c, q, media);
            // mai con ?: che calcola tutti e due i casi: senza sangue leggerebbe fuori dai dati e la scheda video si blocca
            [branch] if (colori.w) c = macchiata(c, prima, max(colori.w, 1) - 1);
        }
        p[i] = c * 255;
    }
    uint dove = inizio + id.y * passo + id.x * (bc1 ? 8 : 16);
    if (bc1) uscita.Store2(dove, cod1(p)); else uscita.Store4(dove, bc7(p));
}
