# Cataloghi senza Daybreak: cosa togliere
**Da:** natsu975 | **Urgenza:** bassa
## Problema
Dalla 2.0.0 la mod non usa più Daybreak, come deciso insieme. Nei cataloghi ci sono cose che nel gioco originale non esistono: 82 boss, 133 armi, 10 effetti delle armi, 191 effetti delle reliquie e 270 reliquie.

Non c'è fretta: la mod legge solo quello che il gioco ha davvero, il resto non compare. Questo messaggio serve per quando vorrai ripulire i file.
## Dove
`arena/catalogo.json`, `arena/LEGGIMI.md`, `reliquie/pannello/dati.inc`, `traduzione/`.
## Soluzione proposta
1. Togliere quello che è negli elenchi in fondo. Gli `id` degli altri restano uguali.
2. Togliere da tutti il segno `aggiunto_da_daybreak`: la mod non lo legge più.
3. Restano vuote le categorie Bloodborne e Sekiro, e questi tipi di arma: Scudi da duello, Lame rovesciate, Katane grandi, Spadoni leggeri, Arti marziali, Bottiglie di profumo, Artigli ferini.
4. L'effetto 8883300 resta, ma nel gioco originale non può uscire su: Arco albinauro.
5. `arena/LEGGIMI.md`: i boss ora sono 151, 133 al Colosseo e 18 nella loro arena. La cartella non è più `Italiano e reliquie/arena/` ma `arena/` dentro quella della mod.
6. `traduzione/`: l'installatore non porta più quei testi, perché quelli del gioco sono già in italiano. Decidi tu se tenere la cartella.

Cambiato da me: `strumenti/boss_arena.txt` ha solo i 133 + 18 boss del gioco, con scheda e mente originali. **I numeri corti che viaggiano nel gruppo sono cambiati**, quindi la versione del protocollo è passata da 14 a 15: chi ha la 1.17.0 e chi ha la 2.0.0 non si incontrano. La Boss Rush pesca fra 116 boss e gli invasori della torre sono 8.

`pannello_reliquie.dll` non è più nell'installatore: la finestra delle reliquie è già nella nostra dll.
## Verificato
- Confrontati i cataloghi con le tabelle del gioco originale.
- Scheda, mente, modelli, dialogo ed effetti di arena, Boss Rush e torre ci sono tutti nel gioco originale.
- Le prove automatiche passano.
- **Non ancora provato in gioco.**
## Elenchi
**Boss (82):** 904311007 Uomo-serpente; 904311008 Capi semiumani; 904311009 Cavaliere esule; 904311005 Cavalieri del Sacro Albero; 903800710 Cavaliere nero; 904502601 Drago di scintipietra; 903970314 Bestie umane scheletriche di Azula; 904340000 Teste di zucca folli; 903620001 Servitori della morte; 903620002 Vergini della notte; 903900001 Fattucchiere sanguidemone; 903900002 Sciamano ancestrale; 903400301 Duellante frenetico; 904978000 Cavaliere della missione; 904975000 Demone del fuoco; 904260307 Guardiano sepolcrale dell'Albero Madre; 904502600 Drago del lago di scintipietra; 904311001 Cavalieri vassalli; 904311003 Cavalieri esercito reale; 904311006 Cavalieri del mausoleo; 903700302 Carovana di profumieri; 903550542 Messaggeri di Mohgwyn; 904630320 Orso runico bianco; 904580620 Gladiatore scheletrico; 904130730 Servitore vuoto (tagliente); 904130720 Servitore vuoto (schiacciante); 904130740 Servitore vuoto (devastante); 903460600 Crociato della progenie; 903400302 Duellante putrido; 904976000 Cavaliere corvide; 903800700 Capitano dei cavalieri del fuoco; 905070000 Cavaliere della morte; 905081001 Branco di sanguidemoni; 905320001 Duo di inquisitrici; 903181400 Lupo rosso del campione; 903050900 Lord dell'antico ordine; 904973000 Armatura dell'Ammazzadraghi; 903800800 Santa del bocciolo; 904510603 Necrodrago; 904956000 Generale Flagello celeste; 904957000 Cavaliera della Luna gemella; 904975001 Vecchio Re demone; 904959000 Signore della Fiamma della frenesia; 904960000 Spirito ancestrale regale; 904503700 Drago di scintipietra lunare; 904972000 La Lama nera; 904974000 Padre dell'Abisso; 904964000 Cavaliere di cinghiali; 904965000 Madre di Dita; 904970000 Cavaliere schiavo; 904971000 Ricettacolo dell'anima oscura; 904967000 Messmer; 904968000 Regina del plenilunio; 904969000 Valchiria invitta; 904969010 Dea della marcescenza; 903050505 Samurai del Forte Ferreo; 903800712 Cavaliere nero (lama gemella); 903800711 Cavaliere nero (granmartello); 903800701 Saggio dei cavalieri del fuoco; 903800702 Anziano dei cavalieri del fuoco; 902500312 Cavaliere del Crogiolo (spada); 902500313 Cavaliere del Crogiolo (lancia); 902500314 Cavaliere del Crogiolo (martello); 904770002 Gargoyle tonante; 904770003 Gargoyle infuocato; 905250601 Il divino traditore; 907920001 Guardiano della Valle Boreale; 903251601 Demone custode; 903050501 Martire insanguinato; 907100301 Eroe di Zamor conquistatore di giganti; 904979000 Campione della Cenere; 902190000 Lord dell'Ordine aureo; 903050502 Belva oscura; 904979100 Presenza della luna; 903050504 Re d'Avorio bruciato; 904979200 Cacciatore Oscuro; 903050503 Cacciatore afflitto; 904979300 Peccatrice Perduta; 904978001 Cavalieri della missione; 904270602 Il Senzascaglie; 907020000 Demone dell'odio; 904969020 Scorpionessa della marcescenza.

**Armi (133):**
- Pugnali: 1510000 Pugnali da cavaliere del fuoco; 7240000 Pugnale raffinato della Duchessa; 11400000 Pugnale d'acquamarina; 63500000 Pugnale forgigrafato
- Spade dritte: 2120000 Spada dei cavalieri degli Anelli; 2130000 Spada spezzata; 2160000 Spada Sacra di Lothric; 2550000 Spada della luce; 2560000 Spada delle tenebre; 2570000 Spade doppie di Gotthard
- Spade da affondo: 2530000 Spada da stregone cariano; 5070000 Piume di corvo; 7290000 Spada perforante lucidata dell'Erudito
- Katane: 2590000 Onikiri e Ubadachi; 7280000 Lama arrotata del Giustiziere; 9090000 Lama consumata; 9100000 Katana della notte; 9110000 Spada ammantata di stelle
- Spadoni: 3120000 Spadone del Vincolo del Fuoco; 3520000 Spadone di Gael; 3530000 Spadone da Cavaliere del Lupo; 3550000 Spadone della solitudine; 3560000 Spadone dei principi gemelli; 3580000 Spadone sauriano; 7210000 Spadone affilato del Selvaggio
- Spade da affondo pesanti: 3500000 Spada ad asta; 6500000 Spadone di Queelign
- Spade colossali: 4090000 Spadone pesante della nebbia; 4120000 Spadone di Lorian; 4130000 Spadone da Cavaliere Nero; 4500000 Spadone di metallo meteoritico antico; 4520000 Spadone da cavaliere del fuoco; 4530000 Spadone di Radahn (lord); 4550000 Spadone di Radahn (luce); 4600000 Spadone di Farron; 16300000 Spadoni dei cavalieri degli Anelli
- Scudi da duello: 6250000 Scudo da duello; 6260000 Scudo da affondo cariano
- Lame rovesciate: 6450000 Lama rovesciata; 6460000 Chakram forgigrafato; 6470000 Chakram da Lama di sventura
- Katane grandi: 6650000 Katana gigante; 6660000 Katana gigante da caccia-draghi; 6670000 Katana gigante di Rakshasa
- Spadoni leggeri: 6750000 Milady; 6760000 Spada di Leda; 6770000 Lame accoppiate di Rellana
- Spade curve: 7090000 Lame da mercenario; 7130000 Sfregio demoniaco; 7500000 Spada spirituale; 7510000 Falx; 7520000 Lama danzante di Ranah; 7530000 Spada da guerriero con corna
- Alabarde: 7220000 Alabarda incisa del Guardiano; 18170000 Crocifisso del Re pazzo; 18180000 Alabarda di Gundyr; 18190000 Spadone Fendifoglia; 18500000 Falcione spirituale; 18510000 Lama ad asta del bocciolo
- Archi: 7230000 Arco accordato di Occhio di ferro; 40500000 Arco di ossa; 41080000 Arco lungo di Ansbach
- Armi colossali: 7250000 Ascia pesante temprata del Predone; 12220000 Martello pesante di Ledo; 12510000 Martello incudine; 12530000 Braccio di sanguidemone; 23500000 Martello di Devonia; 23510000 Bocciolo di girasole ombra; 23520000 Dito scrutatore
- Pugni: 7260000 Artigli consunti della Rediviva; 21500000 Ago nascosto di Thiollier; 21510000 Pata; 21540000 Pugno di golem
- Bastoni: 7270000 Bastone incantato della Reclusa; 33310000 Bastone materno; 33320000 Bastone del grande oltre
- Martelli: 7300000 Martello appesantito della Becchina; 11500000 Martello fiordipietra
- Spadoni curvi: 8090000 Spadone curvo di Harald; 8510000 Spadone di Freyja; 8520000 Spadone da guerriero con corna
- Asce pesanti: 8500000 Mannaia putrescente; 15150000 Ascia da Cavaliere Nero; 15500000 Ascia lunga del cavaliere della morte; 15900000 Cercaterra; 23160000 Ascia pesante dell'Ammazzadraghi; 23170000 Ascia pesante demoniaca
- Falci: 10180000 Falce di Friede; 19030000 Falce del Corvo; 19500000 Lamina di ossidiana
- Lame gemelle: 10500000 Euporia; 10510000 Lama gemella di acciaio nero
- Martelli pesanti: 12300000 Martello pesante di Vordt; 12400000 Martello scuotiroccia; 12500000 Granmartello forgigrafato; 12520000 Granmartello di acciaio nero
- Flagelli: 13500000 Flagello dei serpenti
- Asce: 14200000 Ascia dell'Ammazzadraghi; 14300000 Asce doppie da Cavaliere Alato; 14500000 Ascia forgigrafata; 14510000 Asce gemelle del cavaliere della morte; 14520000 Ascia da soldato di Messmer
- Lance: 16200000 Lancia dei cavalieri degli Anelli; 16210000 Lancia ardente del gargoyle; 16500000 Lancia forgigrafata; 16520000 Lancia celere; 16540000 Forcone del sanguidemone; 16560000 Lancia dell'Ammazzadraghi
- Lance pesanti: 16550000 Lancia sacra del sanguidemone; 17040000 Lancia dell'Impalatore; 17080000 Lancia da soldato di Messmer; 17520000 Lancia-bastone spinata
- Fruste: 20500000 Frusta dentata
- Scudi piccoli: 21550000 Scudo della notte; 30510000 Scudo forgigrafato
- Arti marziali: 21800000 Arti Fogliamorta; 21900000 Passi di Dane
- Artigli: 22500000 Artigli della notte; 22600000 Artigli di corvo
- Torce: 24500000 Torcia di Nanaya
- Sigilli: 34100000 Sigillo dei Fogliamorta; 34110000 Sigillo da cavaliere del fuoco; 34120000 Sigillo dello spiralbero
- Balestre: 43090000 Balestra a ripetizione; 43100000 Balestra a ventaglio
- Baliste: 44500000 Cannone di Rabbath
- Bottiglie di profumo: 61500000 Bottiglia di profumo scintifuoco; 61510000 Bottiglia di profumo glaciale; 61520000 Bottiglia di profumo frenetica; 61530000 Bottiglia di profumo folgorante; 61540000 Bottiglia di profumo mortale
- Artigli ferini: 68500000 Artiglio ferino; 68510000 Artiglio di Orso rosso

**Effetti delle armi (10):** 8330110 Stregonerie e incantesimi migliorati; 8330111 Stregonerie e incantesimi migliorati; 8330112 Stregonerie e incantesimi migliorati; 8330120 Le magie consumano più PA ma sono più potenti; 8330121 Le magie consumano più PA ma sono più potenti; 8330122 Le magie consumano più PA ma sono più potenti; 8810201 PV massimi rallentano ind. arte; 8813101 Vigore basso riduce l'attacco; 8813152 Esaurire il vigore ne riduce il recupero; 8821200 Accumulo sanguinamento con attacchi a segno.

**Effetti delle reliquie (191):** 320901-320913, 321601, 340702, 6030902-6030903, 6035101, 6160001, 6260002, 6260402, 6610701-6610702, 6633300, 6633400, 6633500, 6633600, 6633700, 6850600-6850602, 6851000-6851002, 6851010-6851012, 6851100, 6851500-6851502, 6851701-6851703, 7000803-7000804, 7000903-7000904, 7001003-7001004, 7006002-7006003, 7006102-7006103, 7006501-7006505, 7006601-7006602, 7006701, 7011100-7011101, 7011300-7011301, 7011400-7011401, 7012301-7012302, 7031400-7031401, 7031500-7031501, 7032201-7032202, 7032500-7032501, 7033000-7033001, 7033100-7033101, 7033300-7033301, 7033500-7033501, 7034200-7034201, 7034300-7034301, 7034800-7034801, 7034900-7034901, 7035801, 7036010, 7036600-7036601, 7036700-7036701, 7036710, 7037200-7037201, 7037400-7037401, 7037500-7037501, 7040001-7040002, 7040202, 7083000, 7083100, 7083200, 7083300, 7220100-7220101, 7220200-7220201, 7220210-7220211, 7280100-7280101, 7332500, 7332600, 7332700, 7342500, 7342600, 7342700, 7342800, 7352500, 7352600, 7352700, 7352800, 7360700, 7360800, 7370901, 7371600, 7371700, 8330110-8330112, 8330120-8330122, 8810201, 8810251, 8813101, 8813151-8813152, 8821200, 8850051, 8989010, 9031410, 9040600-9040609, 9040700, 9040900, 9041300, 9041400, 9041500-9041501, 9130301, 9130310, 9130320, 9130330-9130335, 9330901, 9430000, 9510000, 9520000, 9530000, 9540000, 9550000, 9560000, 9570000, 9580000, 9590000, 9600000-9600001.

**Reliquie (270):** 136, 10003-10004, 10006-10010, 11015-11016, 12018-12019, 13010, 13013, 14013-14014, 15011, 15013, 16010, 16013-16014, 17010, 17013, 18011, 18013, 19012-19014, 19062-19063, 2004000-2004002, 2004010-2004012, 2004020-2004022, 2004030-2004032, 2004100-2004102, 2004110-2004112, 2004120-2004122, 2004130-2004132, 2004200-2004202, 2004210-2004212, 2004220-2004222, 2004230-2004232, 2004300-2004302, 2004310-2004312, 2004320-2004322, 2004330-2004332, 2005000-2005002, 2005010-2005012, 2005020-2005022, 2005030-2005032, 2005100-2005102, 2005110-2005112, 2005120-2005122, 2005130-2005132, 2005200-2005202, 2005210-2005212, 2005220-2005222, 2005230-2005232, 2005300-2005302, 2005310-2005312, 2005320-2005322, 2005330-2005332, 2006000-2006002, 2006010-2006012, 2006020-2006022, 2006030-2006032, 2006100-2006102, 2006110-2006112, 2006120-2006122, 2006130-2006132, 2006200-2006202, 2006210-2006212, 2006220-2006222, 2006230-2006232, 2006300-2006302, 2006310-2006312, 2006320-2006322, 2006330-2006332, 2007000-2007002, 2007010-2007012, 2007020-2007022, 2007030-2007032, 2007100-2007102, 2007110-2007112, 2007120-2007122, 2007130-2007132, 2007200-2007202, 2007210-2007212, 2007220-2007222, 2007230-2007232, 2007300-2007302, 2007310-2007312, 2007320-2007322, 2007330-2007332, 2008000-2008002, 2008010-2008012, 2008020-2008022, 2008030-2008032, 2008100-2008102, 2008110-2008112, 2008120-2008122, 2008130-2008132, 2008200-2008202, 2008210-2008212, 2008220-2008222, 2008230-2008232, 2008300-2008302, 2008310-2008312, 2008320-2008322, 2008330-2008332.
