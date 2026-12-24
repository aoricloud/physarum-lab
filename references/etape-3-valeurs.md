# Étape 3 (il apprend) : les valeurs attendues, leur source, leur tolérance

Cette fiche dit, pour chaque valeur qu'un test de l'étape 3 attend, d'où elle vient, avec quelle tolérance et quel
critère de réussite. Chaque identifiant (`V-ARE-01`, `V-PAS-01`, `V-PRO-01`, `V-CRI-01`, `V-PLA-01`, `V-LPO-01`…) est
cité dans la doc du test qui l'emploie (`tests/etape_3_*.rs`). Elle est séparée des résultats figés de notre propre code
(`references/pont-*.empreinte`, étiquetés « régression ») : **aucune valeur attendue ne vient de notre code**. Une
valeur y vient d'une publication lue, d'un calcul à la main écrit dans le test, d'un blob naïf écrit dans les tests,
d'un modèle Python indépendant, ou d'une convention que la doc d'un module fixe (dite telle). Les réglages, eux, sont
calés : voir « Ce qui est calé ».

**Le modèle est le nôtre** : le mécanisme (le blob absorbe la substance, ce qu'il en porte adoucit son aversion, il la
rejette quand il n'en rencontre plus) est celui de Boussard et al. (2019) ; sa mise en équations n'est dans aucun
article. La question de l'étape pouvait recevoir un non.

## La question, et le critère écrit avant toute mesure

**Une mémoire faite de la seule substance absorbée, qui s'oublie à la vitesse mesurée par la chimie, suffit-elle à
donner les temps de passage publiés, jour après jour ?** « Donner les temps » se lit en **rapport au témoin du même
jour** ; les minutes elles-mêmes ne sont pas visées (voir « En minutes », plus bas).

Le critère a été écrit le 24/12/2026 à 01h09 UTC, avant la première ligne du prototype, et n'a plus changé : c'est
`references/etape-3-critere.md`, tel quel (SHA-256 `9fa02a7d76d4601dbd9d96c21cf81ece5dd595882cca6a2351443cdac6bbb51a`).
Tout doit être vrai :

- **K1, il apprend** : les rapports prédits des jours 3, 4, 5 et 6 sont chacun à 15 % près de ceux publiés, pour le sel
  et pour la quinine ; pendant l'entraînement, le temps ne remonte jamais d'un jour à l'autre ;
- **K2, il oublie** : le rapport prédit du jour 9 est à 15 % près de celui publié, pour les deux, et le temps du jour 9
  a regagné au moins la moitié de ce que l'entraînement avait fait perdre entre les jours 1 et 6 ;
- **K3, la gélose n'en sait rien** : les jours 7 et 8, l'entraîné et le témoin passent en des temps égaux à 5 % près ;
- **K4, il ne confond pas** : entraîné à une substance, il passe un pont de l'autre comme un blob jamais entraîné, à 5 %
  près ;
- **K5, la mémoire est la substance** : vidé de sa substance, un entraîné repasse comme un naïf ; chargé de la même
  quantité, un naïf passe comme un entraîné, à 1 % près ;
- **K6, deux autres expériences, sans rien recaler** : la part de l'aversion qui reste est d'au plus 0,20 après six
  jours posé sur une nourriture à 50 mM (publié 0,08), et entre 0,15 et 0,65 après deux heures d'absorption forcée à 100
  mM (publié 0,37 et 0,56) ;
- **K7, le critère sait dire non** : le même modèle sans oubli, recalé de la même façon, échoue à K2.

**Trois choses sont fausses dans le critère figé**, sans effet sur un nombre visé ; elles sont dites ici plutôt que
corrigées là-bas : l'accélération des témoins et l'incertitude des rapports (juste après), et une borne mal lue (le
témoin du sel au jour 4 : 121 à 138 minutes, pas 122 à 142). `MESURES.md`, qu'il cite, n'est pas dans le dépôt : ce
qu'il disait est repris dans cette fiche et dans `MODELE.md`.

**Pourquoi 15 %** : les intervalles publiés à 95 % de chaque groupe, combinés, donnent aux rapports prédits une
incertitude de 7 à 10 % pour le sel et de 7 à 14 % pour la quinine (notre calcul ; le critère figé dit « de 8 à
11 % ») ; le seul modèle publié de cette expérience (Nishi et al., prépublication, 2025) s'écarte jusqu'à 17 % d'un de
ses points (jour 4 de la quinine, lu sur leur figure 5). 15 % est un peu plus large que l'incertitude des mesures, pas
plus. **On compare des rapports au témoin du même jour** : dans l'étude du sel, le témoin accélère lui aussi au fil des
jours (de 201 à 132 minutes), ce que le modèle n'explique pas et ne vise pas. Dans celle de la quinine, non : 78 minutes
au jour 1, 74 au jour 5, 81 au jour 9 (le critère figé dit « dans les deux études » : c'est une erreur, qui ne change
aucun nombre visé).

## Les nombres publiés

Lus au pixel sur les figures en ligne, le 24/12/2026 ; l'erreur de lecture est d'environ 1 %. Entre parenthèses,
l'intervalle publié à 95 %.

**Le sel** : Vogel et Dussutour (2016), Proc. R. Soc. B 283, 20162382, figure 2
(`https://pmc.ncbi.nlm.nih.gov/articles/PMC5204175/`). NaCl 150 mM, pont de 13 mm, 120 blobs H (exposés chaque jour) et
120 U (témoins sur gélose) ; les jours 6 et 9, tous passent un pont salé, les jours 7 et 8, tous de la gélose.

| Jour | H, min | U, min | Rapport visé |
|---|---|---|---|
| 1 | 494 (466 à 521) | 201 (188 à 215) | 2,45 (calé) |
| 2 | 254 (234 à 274) | 155 (147 à 165) | 1,63 (calé) |
| 3 | 234 (220 à 246) | 149 (141 à 157) | 1,57 |
| 4 | 209 (195 à 223) | 132 (121 à 138) | 1,58 |
| 5 | 205 (188 à 221) | 132 (122 à 139) | 1,55 |
| 6 | | | 0,558 (indice d'habituation 0,442 ; 0,40 à 0,48) |
| 7 et 8 | 130,1 ± 3,6 (texte) | 136,7 ± 4,6 (texte) | 0,95 |
| 9 | | | 0,981 (indice 0,019 ; −0,06 à 0,10) |

**La quinine** : Boisseau, Vogel et Dussutour (2016), Proc. R. Soc. B 283, 20160446, figure 2
(`https://pmc.ncbi.nlm.nih.gov/articles/PMC4855389/`). Quinine 4 mM, même pont, autre souche, 140 blobs Q et 200 témoins
C ; les jours 6 et 9, la moitié des témoins passe un pont de quinine ou de caféine, l'autre moitié de la gélose.

| Jour | Q, min | C, min | Rapport visé |
|---|---|---|---|
| 1 | 220 (196 à 245) | 78, gélose | 2,82 (calé) |
| 2 | 162 (152 à 172) | 77, gélose | 2,11 (calé) |
| 3 | 142 (135 à 149) | 68, gélose | 2,10 |
| 4 | 152 (142 à 161) | 73, gélose | 2,09 |
| 5 | 145 (136 à 155) | 74, gélose | 1,97 |
| 6 | 117 (112 à 121) | 180 (164 à 195), quinine pour la première fois | 0,648 |
| 9 | 175 (156 à 191) | 186 (168 à 205), quinine | 0,939 |

**Le mécanisme et l'oubli** : Boussard, Delescluse, Pérez-Escudero et Dussutour (2019), Phil. Trans. R. Soc. B 374,
20180368 (`https://pmc.ncbi.nlm.nih.gov/articles/PMC6553583/`). Figure 2d, sodium en % du poids frais : entraînés 0,0777
au jour 6, 0,02376 au jour 8, 0,02397 au jour 9 ; témoins 0,01379, 0,01444, 0,01357. L'excès des entraînés passe de
0,0639 à 0,0093 en deux jours : **il en reste 14,6 %** (et 16,3 % au troisième jour), à cinq points près d'après les
barres d'erreur de la figure. Figure 2a, indice d'aversion au jour 6, pont à 100 mM après six jours sur une nourriture à
50 mM : 0,44 (entraînés) contre 5,80. Figure 5, deux heures d'absorption forcée (50 µl à 100 mM) puis une arène à 100
mM : vitesse d'expansion, indice 0,455 contre 1,24 ; premier pseudopode, 0,585 contre 1,05 (écart non significatif
d'après l'article). Cet indice est un écart réduit, (moyenne sur le sel - moyenne sur la gélose) / écart-type sur la
gélose ; il porte sur le temps jusqu'à la nourriture (figure 2a), sur une vitesse et sur un temps (figure 5).

**Ce qui n'a pas été lu** : les suppléments des trois articles, les données brutes (Dryad 10.5061/dryad.51j89 et
10.5061/dryad.p3720), les figures 3 et 4 de Boisseau et al. (la forme du pseudopode).

## Ce qui est calé, et rien d'autre

1. **L'échelle de temps** : 13 cases de gélose en 130 minutes (sel, débit 1) et en 75 (quinine, débit 1,74 ; publié :
   74,6 en moyenne sur les neuf jours des témoins).
2. **L'oubli** : la perte `0.00668` par unité de dix minutes laisse 14,6 % de la teneur après deux jours. **La même pour
   la quinine** : une hypothèse ; nous n'avons trouvé aucune mesure de sa teneur dans le blob.
3. **Deux nombres par substance**, l'aversion et l'absorption, choisis pour que les rapports des jours 1 et 2 soient
   ceux publiés à 1 % près : sel `0.642` et `0.0655`, quinine `0.668` et `0.036`.

Le blob a 49 cases (la galette de l'expérience, 18 mm de diamètre, en ferait environ 254) et le pont 13 de long : de 25
à 61 cases, la taille du blob ne fait pas le résultat (V-CRI-12). Deux variantes du modèle ont été essayées avant de
retenir celle-ci ; les deux tiennent le critère. La première donnait à chaque case sa propre teneur, qui circulait de
case en case : une vitesse de circulation de 1 à 40 ne changeait aucun rapport de 0,5 %. La seconde, plus simple, a une
seule teneur par blob.

## Ce que le modèle donne

Ces nombres viennent de notre code : ce sont des résultats, pas des valeurs attendues. Les tests ne vérifient que le
critère.

| Jour | Sel, publié | Sel, modèle | Écart | Quinine, publié | Quinine, modèle | Écart |
|---|---|---|---|---|---|---|
| 1 (calé) | 2,45 | 2,446 | −0,2 % | 2,82 | 2,813 | −0,2 % |
| 2 (calé) | 1,63 | 1,623 | −0,4 % | 2,11 | 2,107 | −0,2 % |
| 3 | 1,57 | 1,531 | −2,5 % | 2,10 | 1,987 | −5,4 % |
| 4 | 1,58 | 1,508 | −4,6 % | 2,09 | 1,933 | −7,5 % |
| 5 | 1,55 | 1,492 | −3,7 % | 1,97 | 1,920 | −2,5 % |
| 6 | 0,558 | 0,610 | +9,3 % | 0,648 | 0,682 | +5,3 % |
| 9 | 0,981 | 0,962 | −1,9 % | 0,939 | 0,975 | +3,8 % |

Le jour 9 a regagné 69 % (sel) et 76 % (quinine) de ce que l'entraînement avait fait perdre. K3, K4 et K5 sont tenus
exactement (à la minute). K6 : 0,165 après six jours (**de peu** : 0,20 permis, et deux fois le publié) ; 0,571 après
deux heures. K7 : sans oubli, le jour 9 est à −27 % (sel) et −30 % (quinine), et rien n'est regagné. Recalé à chaque
fois, le modèle ne tient K1 et K2 que s'il reste entre 5 % et 22 % environ de la substance après deux jours pour le sel,
entre 1 % et 30 % pour la quinine : les 14,6 % de la chimie sont dedans, sans avoir servi à tracer cette fenêtre.

**En minutes, le modèle n'est pas juste, et ce n'est pas visé.** Seul l'écart au témoin l'est :

| Jour | Sel, publié | Sel, modèle | Écart | Quinine, publié | Quinine, modèle | Écart |
|---|---|---|---|---|---|---|
| 1 | 494 | 318 | −36 % | 220 | 211 | −4 % |
| 2 | 254 | 211 | −17 % | 162 | 158 | −2 % |
| 3 | 234 | 199 | −15 % | 142 | 149 | +5 % |
| 4 | 209 | 196 | −6 % | 152 | 145 | −5 % |
| 5 | 205 | 194 | −5 % | 145 | 144 | −1 % |
| 6 | non relevé | 194 | | 117 | 144 | +23 % |
| 9 | non relevé | 279 | | 175 | 195 | +11 % |

Les témoins du sel accélèrent au fil des jours (201 minutes puis 132 sur la gélose) ; ceux du modèle mettent 130 minutes
chaque jour. Ceux de la quinine n'accélèrent pas (78 puis 74).

## Les outils indépendants

- **`ref_pont.py`** (Python 3.13, flottants IEEE 754, `hashlib`), écrit par un autre agent d'après la seule doc de
  `habituation` et de `lancer`, sans voir aucun code du pont : le graphe, le plan, le générateur, le pas, le protocole,
  l'écriture canonique, les mesures, la planche et son PNG. Il a donné toutes les sorties de `tests/etape_3/corpus.txt`.
- **Un second code Rust**, écrit par un troisième agent d'après la même doc, sans voir ni le premier ni le modèle
  Python : les trois codes donnent les mêmes octets sur les vingt-deux scénarios (graines 1 et 2) et rendent la même
  ligne sur les cent dix-neuf scénarios refusés. Il n'est pas dans le dépôt.
- **Un quatrième modèle**, en Python, écrit par le juge des tests d'après la même doc : les mêmes octets et les mêmes
  lignes. Il n'est pas dans le dépôt.
- **Le blob naïf** de `tests/common/pont_3.rs` : il recalcule tout à chaque pas depuis les cases occupées, avec un
  Bellman-Ford.

Leurs doutes ont précisé la doc avant le gel : ce qu'est la sortie quand le pont ne barre pas toute l'arène, le moment
de la photo, la limite des trois « conséquences » du mouvement quand un coût disparaît dans une somme.

---

## L'arène et le mouvement (`etape_3_arene.rs`)

Source : la doc de `habituation` (« L'arène », « Le blob, et comment il avance »). Aucune tolérance.

- **V-ARE-01** : neuf petits graphes suivis à la main (un couloir, un losange, une étoile, deux bras, un détour, deux
  queues ; deux où des distances ne diffèrent que du dernier bit, `0.1 + 0.2` et `0.3` ; un blob en deux morceaux, la
  limite que dit la doc) : les cases du matin et chaque mouvement (case neuve, pointe, arrière), dessinés dans le test.
  Chaque graphe sépare une règle de sa voisine : le plus petit indice pour la case neuve et la pointe, le plus grand
  pour l'arrière, la distance par le blob et non par l'arène, les coûts et non le nombre d'arêtes, la plus petite
  distance avant l'indice.
- **V-ARE-02** : une grille de 4 × 4 cases à quatre voisins, à la main : trois cases neuves à égalité, puis deux ; le
  blob s'arrête sur `{11, 14, 15}`.
- **V-ARE-03** : dix arènes, cinq tailles, jusqu'au repos : chaque état est celui du blob naïf.
- **V-ARE-04** : cinquante graphes, cinq tailles : le blob garde son nombre de cases, n'est jamais coupé, approche à
  chaque mouvement, occupe la nourriture avant de s'arrêter (les trois conséquences écrites dans la doc).
- **V-ARE-05** : un blob rassemblé, ou qui remplit l'arène, ne bouge plus ; le temps passe.
- **V-ARE-06** : les erreurs d'`Arene::new` et leur ordre, un pont vide permis, les accesseurs.
- **V-ARE-07** : sans pont, un blob a de 2 cases à toutes celles à distance finie ; chaque taille contre un tri naïf.

## Un jour (`etape_3_passage.rs`)

Source : la doc (« Un pas, à la lettre », « Les vérifications »). Aucune tolérance, sauf mention.

- **V-PAS-01** : sur la gélose, avec `h × I0` une puissance de deux, l'entrée est au mouvement `p - N + 1` et la
  traversée dure `L / (h × I0)` pas : quarante-cinq cas exacts.
- **V-PAS-02** : une aversion constante, comptée en 512ᵉ de case (des entiers) : vingt et un cas ; une aversion de 0,5
  double la traversée (20 puis 40 pas), 0,75 la quadruple.
- **V-PAS-03** : la teneur à la main : 0, 1/16, 11/64, 81/256, 499/1024, puis `(3 m + 1) / 4`.
- **V-PAS-04** : l'ordre d'un pas, à la main : l'aversion lit la teneur d'avant, l'absorption compte les cases d'avant.
- **V-PAS-05** : pas à pas contre le blob naïf, bit pour bit : dix arènes, trois tailles, quatre réglages, 260 pas.
- **V-PAS-06** : loin de la substance, la teneur est multipliée par `1 - h k` : écart relatif `1e-12` (les deux
  écritures n'arrondissent pas pareil ; quatre cents pas à `2,2e-16` font au plus `1e-13`).
- **V-PAS-07** : sans perte, la teneur est l'absorption fois la concentration fois le contact cumulé ; `1e-12` (même
  raison, 1440 pas) ; la queue du blob absorbe encore après la sortie de la tête.
- **V-PAS-08** : deux substances ne se mélangent pas : bits d'un blob à une seule.
- **V-PAS-09** : plus de teneur ou moins de concentration, un passage strictement plus court ; à teneur énorme, celui de
  la gélose.
- **V-PAS-10** : un blob rassemblé absorbe encore, vers `u C (3/4) / k = 7,5` (à `1e-9`).
- **V-PAS-11** : la première entrée et la première sortie d'un pont en deux morceaux (pas 3 et 5) ; un pont jamais
  touché.
- **V-PAS-12** : l'avance garde son reste d'une case à l'autre, bit pour bit ; exactement 1 suffit.
- **V-PAS-13** : chaque borne de `Passage::new` des deux côtés (`-0` vaut 0), et l'ordre des huit erreurs.
- **V-PAS-14** : la durée d'une traversée : la différence si le blob est entré et sorti, rien sinon.

## Une suite de jours (`etape_3_protocole.rs`)

Source : la doc (« Le protocole », « Les vérifications »). Aucune tolérance.

- **V-PRO-01** : un protocole de six jours est, pas à pas et bit pour bit, une suite de `Passage` qui ne se passent que
  les teneurs ; dix arènes, des jours courts et longs.
- **V-PRO-02** : la photo est l'état juste avant le pas `pas_par_jour / 6`, rendue dès que ce pas est joué ; neuf durées
  de jour, de 1 à 1500 pas.
- **V-PRO-03** : au bout, `avancer` rend `false` sans rien changer ; `finir` rend les mêmes journées d'où qu'on
  l'appelle.
- **V-PRO-04** : les erreurs de `Protocole::new` et leur ordre ; `u32::MAX` pas tout juste permis.

## Le critère (`etape_3_critere.rs`)

Source : les nombres publiés et le critère ci-dessus.

- **V-CRI-01** : il reste 14,6 % de la teneur après deux jours de gélose, à 0,1 point près (la perte a trois chiffres).
- **V-CRI-02** : la gélose en 130 et 74,6 minutes, les rapports des jours 1 et 2, à 1 % près.
- **V-CRI-03** à **V-CRI-09** : K1 à K7. Deux gardes en plus, contre un modèle qui ne bougerait presque pas : au jour 6,
  le temps est sous 0,75 fois celui du jour 1 (publié, en minutes : 117 contre 220, soit 0,53, pour la quinine ; pour le
  sel, le jour 6 n'est pas relevé en minutes, et le jour 5 est à 205 contre 494, soit 0,41) ; un blob entraîné passe sa
  substance en moins de 0,8 fois le temps d'un naïf (publié : 0,56 et 0,65). Pour K7, les réglages sans oubli recalés
  sont `0.6193`, `0.03231` (sel) et `0.6590`, `0.01792` (quinine) ; le test vérifie lui-même qu'ils sont calés à 1 %.
  **K6 compare des grandeurs voisines, pas les mêmes** : le test compte partout l'excès de temps de la traversée, quand
  l'indice publié à 0,37 porte sur une vitesse d'expansion. Comptée en perte de vitesse dans une arène toute salée,
  l'aversion qui reste au modèle après deux heures est de 0,69 (sur une heure) à 0,80 (sur dix) : hors de la bande.
- **V-CRI-10** : la fenêtre d'oubli, sur le sel : le modèle recalé tient K1 et K2 s'il reste 10 % ou 20 % après deux
  jours, rate K1 à 2 % et K2 à 40 %. Les réglages sont dans le test, qui vérifie leur calage.
- **V-CRI-11** : le temps d'entrée baisse avec l'entraînement et remonte après le repos (figure 1 de Boisseau et al. :
  154,6 minutes au jour 1, 60,0 au jour 6, 87,5 au jour 9). **Ses valeurs ne sont pas visées** : le modèle ne le fait
  baisser que de 77 à 65 minutes (sel) et de 46 à 40 (quinine).
- **V-CRI-12** : avec 25 et 61 cases, recalé, K1 et K2 tiennent pour les deux substances.

## La planche (`etape_3_planche.rs`)

Source : la doc (« La planche »). Aucune tolérance.

- **V-PLA-01** : trois jours sur 8 × 3 cases, dessinés en caractères à la main, aux échelles 1 et 3.
- **V-PLA-02** : deux étages côte à côte, à la main.
- **V-PLA-03** : la couleur du blob : teneur 1, niveau `arrondi(127,5) = 128`, couleur `(227, 159, 69)` à la main ;
  teneur 5, niveau `arrondi(212,5) = 213`, couleur `(230, 114, 55)` à la main (une moitié va vers le haut, pas vers le
  pair) ; puis la somme des teneurs de deux substances, refaite dans le test.
- **V-PLA-04** : des positions négatives, un étage sans nœud, deux cases au même point ; le même graphe loin de
  l'origine donne le même dessin.
- **V-PLA-05** : les deux paniques de la doc.

## Le lancer (`etape_3_lancer.rs`)

Source : la doc de `lancer` (« Ce que fait l'étape 3 : le pont », « Le déroulé pas à pas ») et `ref_pont.py`. Aucune
tolérance.

- **V-LPO-01** : l'état `PHYSAR04` écrit octet par octet à la main, à quatre instants d'un petit scénario à deux
  substances, avec deux graines (468 octets, plus 24 par jour fini).
- **V-LPO-02** : `tests/etape_3/corpus.txt` : vingt-deux scénarios, graines 1 et 2 : l'empreinte à dix instants au plus,
  les mesures, le PNG.
- **V-LPO-03** : les mesures d'un petit scénario, écrites à la main ; sans substance ; un jour trop court.
- **V-LPO-04** : `tests/etape_3/fautifs.txt` : cent dix-neuf scénarios refusés, la ligne comptée à la main ; une
  directive d'une autre famille suit chaque faute de lecture, pour qu'une faute vue trop tard rende une autre ligne.
- **V-LPO-05** : l'ordre des directives ne compte pas, sauf celui des jours et des substances ; chaque nombre et la
  graine changent l'empreinte ; pas les noms.
- **V-LPO-06** : le déroulé d'un pont : `nombre` compte tous les jours (jusqu'à 6 400 000 pas), les murs et la grille du
  plan, `protocole()` suit chaque pas, ni tubes ni agent.
- **V-LPO-07** : `scenarios/pont-sel.txt` et `scenarios/pont-quinine.txt` sont, bit pour bit, les protocoles que le
  critère juge.
- **V-LPO-08** : le binaire.
- **V-LPO-09** (régression) : `references/pont-sel-graine-1.empreinte` et `references/pont-quinine-graine-1.empreinte`.

## Ce que ces tests ne vérifient pas

- **Que le modèle soit celui d'un vrai blob.** Il tient les moyennes publiées de deux expériences ; un autre mécanisme
  les tiendrait peut-être aussi (celui de Nishi et al. le fait à sa façon).
- **Que la loi soit la bonne** : recalés de la même façon, trois autres adoucissements (`exp(-m)`, `max(0, 1 - m)`, `1 /
  (1 + m)²`) tiennent K1, K2 et K6, et manquent K2 sans oubli. Ce sont V-PAS-05 et le corpus qui fixent la loi dans le
  code, pas le critère.
- **Que les jours 3, 4, 5 et 9 prouvent beaucoup** : une règle toute bête (tout s'apprend le premier jour, tout s'oublie
  en deux jours) les donne déjà à 7 % près. Seul le jour 6 la fait tomber : +19 % pour le sel, +15,5 % pour la quinine.
  Le jour 9, lui, montre qu'il faut un oubli (K7).
- La caféine, dont l'aversion se voit au bord du pont et qui ne s'efface presque pas en deux jours ; les temps d'entrée
  publiés ; la forme et la taille du pseudopode ; la dispersion entre les blobs ; la dormance d'un mois.
- La transmission par fusion : c'est l'étape 4.
- La page et le module web : le pont n'y est pas.
