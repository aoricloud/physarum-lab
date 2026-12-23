# Étape 5, la page : les valeurs attendues, leur source, leur tolérance

Cette fiche dit, pour chaque valeur qu'un test de la page attend, d'où elle vient, avec quelle tolérance et quel
critère de réussite. Chaque identifiant (`V-PAG-01`…) est cité dans la doc du test qui l'emploie
(`tests/etape_5_page.rs`).

**La page n'ajoute aucun modèle et ne calcule rien de la simulation.** Elle charge le module de l'étape 5
(`docs/physarum.wasm`, inchangé) et le dessine. Ses valeurs attendues sont de trois sortes :

- **le même calcul, au bit près** : ce que `docs/lecture.js` lit dans le module est comparé au déroulé natif
  (`lancer::Deroule`, construit dans le test), jamais à une valeur figée de notre code ;
- **le guide des vitrines** (`vitrines-guide.md` du fonds commun de l'atelier, § 3 et 5, d'après les choix d'André du
  12/11/2026) : le seuil d'un tube « au-dessus de 0,1 », les points du rythme de l'ouverture, l'épaisseur
  `D^(1/4)`, la légende ; ce sont des choix de dessin, dits tels, pas des valeurs publiées ;
- **la forme** : des promesses de la page lues dans son texte (ses identifiants, ses phrases, rien de chargé du
  dehors, `lecture.js` sans DOM, les seules fonctions du module, un poids borné). Ces tests sont des **régressions de
  forme**, jamais une preuve de ce que la page montre.

## Ce que `lecture.js` lit (`juste`)

**L'interface que les tests appellent** (`tests/etape_5_page/lecture-page.mjs` l'importe seule, sous Node) :
`lecture.js` est un module ES sans aucune importation, qui exporte `EMPREINTES_NATIVES` (un objet : les clés sont les
graines 1, 2 et 3, les valeurs leurs empreintes), `SEUIL_DES_TUBES` (un nombre), `COURBE_DE_L_OUVERTURE` (un tableau de
paires `[secondes, pas]`), et les fonctions `lireGeometrie(m)`, `lireEmpreinte(m)`, `lireConductivites(m)`,
`lireFlux(m)` (où `m` est `instance.exports` du module, sa `memory` comprise), `compterTubes(conductivites, seuil)`,
`pasAuTemps(secondes)`, `rayon(avant, apres, t)` et `lireGraine(texte)`. `lireGeometrie` rend un objet aux champs
`largeur`, `hauteur`, `etages` (des nombres) et `noeuds`, `aretes`, `nourritures`, `murs` (des `Uint32Array`). Une
empreinte s'écrit en 64 chiffres hexadécimaux **minuscules**. Les tests de forme lisent le code sans ses commentaires :
une expression régulière littérale n'y contient ni guillemet, ni apostrophe, ni accent grave, ni `//`, ni `/*`.

- **V-PAG-01** : `lecture.js`, sous Node, sur le module commité. `lireGeometrie(m)` rend l'objet `{ largeur, hauteur,
  etages, noeuds, aretes, nourritures, murs }` : les trois nombres de `physarum_largeur`, `physarum_hauteur` et
  `physarum_etages`, puis quatre `Uint32Array` à plat, lus un par un dans l'ordre des indices : les nœuds en triplets
  `x, y, étage`, les arêtes en paires `a, b`, les nourritures, les murs en quintuplets `x0, y0, x1, y1, étage` (`k` de
  0 à 4). Puis, après chaque morceau de pas, `lireEmpreinte(m)` (les huit mots de `physarum_empreinte_mot(0…7)`, lus
  non signés, chacun en 8 chiffres hexadécimaux minuscules, mis bout à bout : 64 chiffres), `lireConductivites(m)` et
  `lireFlux(m)` (les `physarum_nb_aretes()` nombres lus d'un bloc à l'adresse que rend `physarum_copier_conductivites`
  ou `physarum_copier_flux`, recopiés dans un `Float64Array` à eux, dont le tampon n'est pas la mémoire du module ; une
  adresse 0, comme celle des flux avant le premier pas, donne un `Float64Array` vide) et
  `compterTubes(conductivités, SEUIL_DES_TUBES)` (le nombre de valeurs strictement plus grandes) : égaux au déroulé
  natif, bit pour bit (les tableaux par le SHA-256 de leurs bits). Cas : le labyrinthe, graines 1, 2 et 3 (la tournée
  de la page), aux pas 0, 1, 3, 4, 22, 193 et 500 (autour des pas où le nombre de tubes au-dessus de 0,1 change pour
  la graine 1,
  d'après le relevé du pilote du 11/11 : de 343 à 333 au pas 3, 326 au pas 4, 244 au pas 22, 154 au pas 193 ; le test
  ne fige pas ces nombres, il les compare au natif) ; `chemin`,
  graine 1, pas 0, 5, 600 ; `reseau`, graine 1, pas 0, 1, 400 ; `souvenir`, graine `2^32 + 7`, pas 0, 100, 400 ;
  `etages`, graine 1, pas 0 et 1 : la page ne le propose pas, mais les scénarios sur deux étages sont les seuls dont des
  nœuds sont hors de l'étage 0 (sans lui, la colonne de l'étage ne vaut que 0, et un étage mal lu passerait). L'étage
  d'un mur ne se vérifie pas : aucun mur des huit scénarios n'est hors de l'étage 0. Tolérance : aucune.
- **V-PAG-02** : les constantes de `lecture.js`. `SEUIL_DES_TUBES` = `0.1` (source : le guide, § 5, la légende « 154
  tubes au-dessus de 0,1 » ; « au-dessus » se lit strictement : `c > 0,1`). `COURBE_DE_L_OUVERTURE` : un tableau des
  six paires `[secondes, pas]` de V-PAG-03, dans l'ordre. `EMPREINTES_NATIVES` : un objet dont les clés sont les
  graines 1, 2 et 3 (des nombres) et les valeurs l'empreinte du labyrinthe au bout (500 pas), 64 chiffres
  hexadécimaux minuscules, égale à celle du déroulé natif ; celle de la graine 1 est aussi
  `references/labyrinthe-graine-1.empreinte` (figée à l'étape 1L, avant la page). Tolérance : aucune.

## Ce que la page calcule pour dessiner (`juste`)

- **V-PAG-03** : `pasAuTemps(t)`, le pas montré à `t` secondes de l'ouverture : la ligne brisée par les points
  `(0 ; 0)`, `(0,6 ; 0)`, `(2,6 ; 24)`, `(3,6 ; 60)`, `(7,4 ; 200)`, `(9 ; 500)`, tenue à 500 après 9 s ; 0 pour un
  temps négatif, nul, ou `NaN`. Un nombre à virgule (le pas montré entre deux pas entiers). Source : le guide, § 5
  (« au rythme de la courbe (secondes → pas) »),
  **avec un écart dit ici** : le guide finit à `(9 ; 499)` parce que la maquette rejouait un enregistrement d'une image
  tous les deux pas ; la page va jusqu'au pas 500, la fin du scénario, dont l'empreinte est celle du binaire
  (V-PAG-02). Cas : `t` = −1, 0, 0,3, 0,6, 1, 1,6, 2,6, 3,1, 3,3, 3,6, 5,5, 6, 7,4, 8,2, 8,5, 9, 12 et `NaN` : les
  points, le milieu de chaque segment, et sur chaque segment qui monte un temps où le pas n'est pas entier (1 → 4,8 ;
  3,3 → 49,2 ; 6 → 148,42… ; 8,5 → 406,25), pour qu'un pas arrondi échoue (la page interpole entre deux pas : elle a
  besoin de la partie fractionnaire). Tolérance : `1e-9` (un autre ordre des mêmes opérations peut changer le dernier
  bit ; le pas montré n'entre dans aucun calcul du modèle). Mesuré sur le prototype : au plus `1,7e-13` de la valeur
  exacte (à `t = 8,2`).
- **V-PAG-04** : `rayon(avant, apres, t)`, le rayon dessiné d'un tube entre deux pas : `k = D^(1/4)` sur
  l'interpolation linéaire du log10 de la conductivité, soit `avant^((1 − t)/4) · apres^(t/4)`. Source : le guide, § 5
  (« Entre deux pas, la page interpole linéairement le log10 de la conductivité » ; « `k = D^(1/4)` »). Valeurs
  exactes vérifiées : `t = 0` donne `√√avant`, `t = 1` donne `√√apres`, `t = 1/2` donne `√√√(avant · apres)` ;
  `rayon` ne borne rien (le cas `√√2,5 ≈ 1,257` est au-dessus de 1 et du plafond du dessin, que `app.js` applique
  lui-même) ; une conductivité nulle, négative ou qui n'est pas un nombre, avant comme après, donne 0 (rien à dessiner).
  Tolérance : `1e-12` en relatif (`Math.log10` et `Math.pow` du navigateur ne sont pas exacts ; le dessin n'entre dans
  aucun calcul). Mesuré sur le prototype : au plus `1,4e-16` en relatif de la valeur exacte.
- **V-PAG-05** : `lireGraine(texte)` : le texte sans ses blancs de début et de fin (`trim()` de JavaScript), fait
  seulement de chiffres décimaux ASCII `0` à `9` (au moins un ; zéros de tête permis), de valeur au plus 4294967295 :
  rend ce nombre (un `number`) ; sinon `null`. Source : la
  convention de la page (la graine est la moitié basse d'une graine de 64 bits, la moitié haute valant 0), écrite
  ici ; elle reprend celle de Givre Lab. Cas : `"1"`, `" 42 "`, `"0"`, `"007"`, `"4294967295"` lus ; `"4294967296"`,
  `""`, `"   "`, `"-1"`, `"+3"`, `"1.5"`, `"1e3"`, `"0x10"`, `"12a"`, `"4 2"` (une espace au milieu) et le chiffre
  pleine chasse `"１"` refusés.
- **V-PAG-14** : `compterTubes(conductivites, seuil)` : le nombre de valeurs **strictement** plus grandes que le seuil
  passé (V-PAG-02 : « au-dessus » se lit `c > 0,1`). Cas : les valeurs `0,1`, `0,10000000000000002` (le voisin du
  dessus), `0,09999999999999999` (le voisin du dessous), 1, 0, −1, `NaN` et l'infini, en `Float64Array`, avec les seuils
  0,1, 0,5 et 1 ; et un tableau vide (0). Le compte attendu est fait dans le test, par `c > seuil`. Raison : aucune
  conductivité des cas de V-PAG-01 ne tombe exactement sur 0,1, où un `>=` passerait ; et le seuil doit être celui
  passé, pas 0,1 écrit en dur. Tolérance : aucune.

## La forme de la page (`régression`)

- **V-PAG-06** : le squelette de `index.html` : `lang="fr"`, un `<title>`, un viewport `width=device-width`, le
  `<canvas id="specimen">`, un seul script, `<script type="module" src="app.js">`, les feuilles `polices.css` puis
  `page.css`, et chacun de ces identifiants une fois : `scene`, `specimen`, `message`, `legende-fig`, `pas`, `duree`,
  `tubes`, `graine-lue`, `legende-modele`, `trait`, `ouvrir-reglages`, `comment-on-le-sait`, `preuve-graine`,
  `preuve-pas`, `empreinte`, `empreinte-native`, `verdict`, `voile`, `tiroir`, `fermer-reglages`, `r-scenario`,
  `r-graine`, `r-vitesse`, `recommencer`, `jusquau-bout`, `mot` (la ligne du tiroir où `app.js` dit qu'une graine est
  refusée). Le choix du scénario propose les numéros du module 0
  (labyrinthe), 1 (chemin), 2 (réseau), 3 (souvenir), dans cet ordre ; la vitesse est un curseur de 1 à 8. Source : le
  guide, § 2 (la scène, le tiroir, « Comment on le sait ») ; les scénarios sur plusieurs étages et la grille seule
  ne sont pas proposés (le dessin est celui d'un seul étage).
- **V-PAG-07** : les phrases d'honnêteté : la légende du labyrinthe du guide, § 5, mot pour mot (« Labyrinthe de
  Nakagaki, Yamada et Tóth (<i>Nature</i>, 2000), sur notre grille de 41 × 29 cases ; un flocon d'avoine à chaque
  sortie. ») ; « Calculé en direct, dans ce navigateur, par le module du dépôt » (§ 3) ; le lien « Comment on le sait »
  vers la section de ce nom ; le sceau « Built under Lydite » une seule fois ; l'empreinte de
  `references/labyrinthe-graine-1.empreinte` écrite dans la section. Le nombre de pull requests du sceau n'est pas
  testé (il change avec chaque PR) : le pilote le recompte avant chaque vague de la page.
- **V-PAG-08** : rien n'est chargé du dehors : les `src` et les `href` des `<link>` sont des noms de fichiers relatifs
  (ni `//` ni `:`) ; aucune `@import`, et chaque `url(` est une adresse `data:`, dans les feuilles comme dans
  `index.html` (un `<style>` ou un attribut `style`) ; ni `http:`, ni `https:`, ni `//` (une adresse sans protocole)
  dans
  le code de `app.js` et de `lecture.js` (sans commentaires), ni `import(` ni `importScripts` ; `app.js` a une seule
  importation (le mot `import` une fois), de `"./lecture.js"`, et `lecture.js` aucune ; un seul `fetch`, de
  `"physarum.wasm"` (écrit ainsi, entre guillemets droits). Source : le guide, § 1 (les polices hébergées dans la
  page) ; la barre des vitrines (« le vrai calcul », par le module du dépôt). Les liens `<a href>` vers GitHub et les
  balises `<meta>` ne chargent rien et sont permis.
- **V-PAG-09** : `lecture.js` sans DOM : ni `document`, ni `window`, ni `navigator`, ni `requestAnimationFrame`, ni
  `getContext`, ni `performance` dans son code. Source : la séparation de la page (Node doit pouvoir le charger seul,
  V-PAG-01).
- **V-PAG-10** : la page n'appelle que le module : chaque nom `physarum_…` du code est une des trente-trois fonctions
  de la vitrine (`tests/common/vitrine_5.rs`, `FONCTIONS`), appelée avec son nombre de paramètres ; `lecture.js`
  emploie les dix-sept fonctions de lecture de V-PAG-01 ; `app.js` emploie `physarum_demarrer` et `physarum_avancer`,
  et n'appelle du module que ses commandes (`physarum_nb_scenarios`, `physarum_demarrer`, `physarum_avancer`,
  `physarum_etat`, `physarum_pas_arret`, `physarum_temps`, `physarum_duree`) : la géométrie, les conductivités, les
  flux et l'empreinte, il les lit par `lecture.js` seulement ; il importe et emploie (comme mot entier) les dix noms de
  `lecture.js` : `EMPREINTES_NATIVES`, `SEUIL_DES_TUBES`, `compterTubes`, `lireConductivites`, `lireEmpreinte`,
  `lireFlux`, `lireGeometrie`, `lireGraine`, `pasAuTemps`, `rayon`, et appelle chacune des huit fonctions, chaque fois
  avec son nombre de paramètres (`rayon` 3, `compterTubes` 2, les autres 1). Source : la doc de `vitrine` ; « la page
  ne calcule rien du modèle » (le guide, § 5) ; `AGENTS.md`, règle 14 (« la page ne lit le module que par
  `docs/lecture.js` »).
- **V-PAG-11** : le poids : `index.html`, `app.js`, `lecture.js`, `page.css` et `polices.css` pèsent ensemble au plus
  200 Kio (204 800 octets), le module à part. Source : le guide, § 1 (« un budget de 200 Kio »). Les polices : trois
  `@font-face` en `data:font/woff2;base64,` (Inter, JetBrains Mono, EB Garamond italique : les sous-ensembles latins de
  la page de Lydite), et leurs trois licences SIL Open Font License 1.1 dans `docs/polices/`.
- **V-PAG-12** : l'or `#E8B931` n'est écrit qu'une fois, dans la variable de `page.css` : la couleur du seul sceau de
  Lydite. Source : le guide, § 1 (« Or `#E8B931` : Lydite seule, une fois par page »).

- **V-PAG-13** : toutes les phrases de la page sont dans `index.html` : un `<template id="textes">` porte la légende de
  chacun des quatre scénarios (`data-legende` 0 à 3, avec `data-modele`) et les phrases `identiques`, `differentes`,
  `sans-reference`, `en-attente`, `en-cours`, `natif-absent`, `chargement`, `refus`, `graine-refusee`, `graine`
  (`data-texte`) ; le code de `app.js` nomme chacune de ces clés (entre guillemets droits) ; le code de `app.js` et
  celui de `lecture.js` (sans commentaires) sont en ASCII, et aucune de leurs chaînes n'a trois mots de suite séparés
  par une espace (une phrase, même sans accent ou en anglais ; deux mots restent permis, comme `JetBrains Mono` ou
  `(prefers-reduced-motion: reduce)`) : le message d'une erreur que lance `lecture.js` finit dans la page, par le
  message de chargement de `app.js`. Source : la règle de l'atelier qui veut qu'un texte public soit relu avant de
  partir : `index.html` est posé tel quel, relu ; `app.js` et `lecture.js`, écrits par des mains, n'écrivent aucune
  phrase.

## Ce qui n'est pas testé ici, et pourquoi

- **Le dessin** (les couleurs, l'épaisseur, la lueur, les grains du courant, la rotation au téléphone), **le rythme
  réel** d'un navigateur, **le tiroir** : ils ne tournent que dans un navigateur, que la CI n'a pas. Ils sont jugés à
  l'œil, sur des captures (le guide, § 10).
- **La comparaison faite par la page elle-même** (« Comment on le sait ») : la page compare l'empreinte que le
  navigateur a calculée à `EMPREINTES_NATIVES` (V-PAG-02). Que cette comparaison soit juste dans un navigateur donné
  est constaté par le pilote, pas par un test.
