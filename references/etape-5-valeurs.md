# Étape 5, le module (la vitrine) : les valeurs attendues, leur source, leur tolérance

Cette fiche dit, pour chaque valeur qu'un test du module de l'étape 5 attend, d'où elle vient, avec quelle tolérance
et quel critère de réussite. Chaque identifiant (`V-DER-01`, `V-VIT-01`, `V-MOD-01`…) est cité dans la doc du test qui
l'emploie (`tests/etape_5_*.rs`).

**Cette partie n'ajoute aucun modèle.** Elle ouvre le calcul des étapes 0 à 2 pas à pas (`lancer::Deroule`) et le met à
la disposition d'une page web par un module WebAssembly (`vitrine`). Ses valeurs attendues sont donc d'une seule sorte :
**le même calcul, au bit près**. Aucune tolérance nulle part : deux `f64` se comparent par leurs bits (`to_bits`), deux
tableaux par leurs bits un à un ou par le SHA-256 de leurs bits. Les sources sont :

- **la doc** de `lancer` (« Le déroulé pas à pas ») et de `vitrine` : les conventions (les codes, les valeurs hors de
  portée, l'ordre des scénarios, la graine en deux mots, l'écriture canonique), dites telles ;
- **les pièces de la bibliothèque déjà éprouvées** par les étapes 1 et 2 (`Tubes::avancer`, `Reseau::avancer`,
  `Memoire::avancer`, `labyrinthe::construire`, `tirer_paire`, `Alea`), assemblées **dans le test** d'après la doc,
  sans `lancer` ni `Deroule` : le pas à pas naïf ;
- **`lancer`**, qui est désormais le déroulé mené au bout : un déroulé mené au bout doit lui être égal, ce qui ne
  prouve pas le calcul à soi seul ; ce qui l'ancre, ce sont les tests des étapes 0 à 2, laissés tels quels, qui
  tournent sur ce `lancer`-là (empreintes de référence, mesures et aperçus) ;
- **les empreintes de référence du dépôt** (`references/*-graine-1.empreinte`), figées aux étapes 0 à 2 : elles
  ancrent le calcul du module WebAssembly sur des valeurs écrites avant lui.

Rien n'est tiré de la vitrine. Les attendus du déroulé (V-DER-02 à 07, 10 et 11) viennent de la doc, des références
du dépôt ou d'un calcul refait dans le test ; ceux de la vitrine et du module sont lus sur `Deroule`, que ces tests
éprouvent à part.

## Le déroulé pas à pas (`tests/etape_5_deroule.rs`)

- **V-DER-01** : les huit scénarios du dépôt, graines 1, 2, 3, 42 et `u64::MAX` : un déroulé mené au bout rend
  `Ok(true)` exactement `nombre` fois et sa `sortie()` est celle de `lancer`, octet pour octet (empreinte, mesures,
  aperçu). Source : la doc (« Le déroulé pas à pas » : un seul code de simulation). Comme `lancer` est ce déroulé
  mené au bout, ce test garde le nombre de pas et l'égalité de `sortie()` ; le calcul lui-même est ancré par
  V-DER-02 et par les tests des étapes 0 à 2.
- **V-DER-02** : graine 1, au bout : `labyrinthe`, `chemin`, `reseau`, `souvenir`, `grille` donnent les empreintes de
  `references/<nom>-graine-1.empreinte`. Source : les références figées des étapes 0 à 2.
- **V-DER-03** : le labyrinthe : `temps` 0 puis 1 à 250 pas à pas, `nombre` 500 ; pas de sortie aux pas 0 et 250 ; au
  bout, `avancer` rend `Ok(false)` trois fois sans rien changer ; la grille seule : 0 pas, `Ok(false)`, sa sortie tout
  de suite (celle de `lancer`). Source : la doc.
- **V-DER-04** : le labyrinthe, graines 1 et 7, 60 pas, rejoué à part (le plan construit depuis les directives `mur`,
  `source`, `puits` ; `Alea::new(graine)` ; `Tubes::au_hasard` ; `Tubes::avancer(source, puits, 1.0, 0.5)`) : après
  chaque pas, la source, le puits, les pressions et les flux du dernier pas, et les conductivités, bit pour bit ; aucun
  dernier pas avant le premier ; pas d'agent.
- **V-DER-05** : `reseau.txt`, graine 5, 40 pas, rejoué à part (`Reseau::au_hasard` sur les nourritures du plan, débit
  3, loi sigmoïde, `Reseau::avancer(h = 0.1)`) : les nourritures par rang, puis à chaque pas la paire tirée et les bits.
- **V-DER-06** : `souvenir.txt`, graine 1, 120 pas, rejoué à part (`Memoire::au_hasard`, `tirer_paire`,
  `Memoire::avancer` avec débit 3, sigmoïde, `Couplage { 8.0, 1.0 }`, `Transport { 0.1, 0.2 }`, le stimulus au nœud du
  plan de la case `(7, 2, 0)`, débit 2 pour `0 <= t < 100`, `h = 0.1`) : paires, bits, concentrations ; 120 pas pour
  passer l'extinction du stimulus au pas 100.
- **V-DER-07** : le labyrinthe, graine 3 : l'empreinte du déroulé aux pas 0, 1 et 37 est le SHA-256 de l'écriture
  `PHYSAR01` écrite dans le test sur l'état rejoué à part (l'étiquette, la source, le puits, `nombre` 500 et `h` 0.5 du
  scénario quel que soit le pas, et les conductivités ; le graphe et le générateur par `graphe.octets()` et
  `alea.octets()`, éprouvés aux étapes 0 et 1) ; elle change à chaque pas de 0 à 37. Source : la doc de `lancer` («
  L'écriture canonique »).
- **V-DER-08** : le scénario de V-CAM-06 (étape 2M : `grille 3 1`, `etages 2 1.0 10^16`, puits `(2, 0, 1)`, `h = 0.5`,
  sept pas), avec et sans `agent 0.0 1.0 0.1 0.1` : cinq pas passent, puis `Calcul(5)` trois fois ; `temps` reste 5,
  l'empreinte, la source, le puits et les flux du dernier pas ne bougent pas ; `arret()` vaut `Some(Calcul(5))` ; aucune
  sortie ; `lancer` rend la même erreur. Source : V-CAM-06 (le pas numéro 5 échoue, mesuré à l'étape 2M) et la doc du
  déroulé.
- **V-DER-11** : un réseau de deux nourritures `(0, 0, 0)` et `(2, 0, 1)` sur deux étages reliés par un lien de
  `10^16` (`grille 3 1`, débit 1, loi linéaire, `h = 0.5`, sept pas), avec et sans `agent 0.0 1.0 0.1 0.1` : quatre
  pas passent, puis `Calcul(4)` trois fois ; l'empreinte (qui écrit le générateur), les conductivités, les
  concentrations et le dernier pas restent ceux d'après le quatrième pas ; `lancer` rend la même erreur. Source : la
  doc du déroulé (« tout reste celui d'avant ce pas, le générateur compris ») ; le pas numéro 4 qui échoue est
  constaté avec le binaire de l'étape 2, avant ce code.
- **V-DER-09** : sept scénarios fautifs, chacun avec la ligne que `lancer` rend (vérifiée dans le test) : une directive
  inconnue (ligne 5), un puits muré (4), un `stimulus` sans `agent` (2), une 3e nourriture coupée par un mur (5), la 2e
  nourriture murée (4), la 1re murée (3), un `agent` à trois nombres (5). `Deroule::new` rend la même erreur. Source :
  la doc (`new` fait tout ce que `lancer` fait avant le premier pas) et les « Les erreurs » de `lancer`.
- **V-DER-10** : le labyrinthe : le graphe est celui du plan construit à part ; les murs sont ceux du fichier, dans son
  ordre (52, le premier `0 0 40 0 0`, lus dans `scenarios/labyrinthe.txt`) ; les nourritures `[source, puits]` du plan.
  La grille seule : le graphe de sa grille, ni mur, ni nourriture, ni conductivité, ni agent, ni dernier pas, ni arrêt.

## Les fonctions de la vitrine, en natif (`tests/etape_5_vide.rs`, `tests/etape_5_vitrine.rs`)

Presque chaque attendu est lu sur un déroulé natif construit par le test (`vitrine_5::natif`), jamais par la vitrine ;
font exception V-VIT-01 (les valeurs de la doc), les nombres de pas de V-VIT-04 et l'empreinte de `lancer` (V-VIT-04 et
08).

- **V-VIT-01** : avant tout démarrage (un binaire de test à lui seul) : `nb_scenarios` 8, `etat` 0, `avancer(10)` 0,
  chaque nombre 0, chaque accès entier `u32::MAX`, chaque valeur `NaN`, chaque copie 0, chaque mot d'empreinte 0 ;
  `demarrer(8, 0, 1)` rend 1 et ne démarre rien. Source : la doc de `vitrine`.
- **V-VIT-02** : `demarrer` rend 0 pour les huit scénarios (l'état lu est celui du pas 0) ; 1 pour 8, 9 et `u32::MAX`
  sans rien changer (le temps reste 3) ; redémarrer oublie l'état d'avant. Source : la doc.
- **V-VIT-03** : le labyrinthe, les graines 0, 1, `2^32`, `2^32 + 5` et `u64::MAX`, coupées en deux mots : après 25
  pas, l'état lu est celui du déroulé natif de cette graine. Source : la doc (`graine_haute * 2^32 + graine_basse`).
- **V-VIT-04** : le labyrinthe, graine 2 : `avancer(0)` 0, `avancer(10)` 10, `avancer(10 000)` 490, puis 0 ; `etat` 1
  puis 2 ; au bout, l'empreinte de `lancer`. `reseau.txt`, graine 4 : `avancer(1)` 37 fois et `avancer(37)` donnent
  la même empreinte. La grille seule : `etat` 2, durée 0, `avancer(3)` 0. Source : la doc.
- **V-VIT-05** : les huit scénarios : la grille, les nœuds (colonne, ligne, étage), les arêtes (bouts, longueur bit pour
  bit), les nourritures, les murs (les cinq nombres) ; l'indice qui suit le dernier, et `k = 5` pour un mur, sont hors
  de portée. Source : la doc et le déroulé natif.
- **V-VIT-06** : les huit scénarios, graine 3, aux pas 0, 1, 2, 17 et au bout : temps, durée, empreinte, chaque
  conductivité, chaque flux et chaque pression du dernier pas, la source et le puits du pas, chaque concentration, bit
  pour bit ; `NaN` avant le premier pas, sans agent et hors de portée. Source : la doc et le déroulé natif.
- **V-VIT-07** : les copies d'un bloc rendent 0 sans rien à copier (flux et pressions avant le premier pas,
  concentrations sans agent, conductivités de la grille seule) et une adresse non nulle sinon. Source : la doc (« D'un
  bloc »).
- **V-VIT-08** : au bout, graine 1, les huit scénarios : les mots lus sont l'empreinte de `lancer` ; les mots 8, 9 et
  `u32::MAX` valent 0. Source : la doc (« L'empreinte »).

## Le module WebAssembly (`tests/etape_5_module.rs`, `tests/etape_5/etat-wasm.mjs`)

- **V-MOD-01** : `docs/physarum.wasm` : `\0asm` version 1 ; aucune importation ; les exportations sont exactement les
  trente-trois fonctions de la doc et `memory` (genre 2) ; chaque fonction a sa signature : de zéro à trois paramètres
  `i32` (un `u32` de Rust), et un résultat `i32`, sauf `longueur`, `conductivite`, `flux`, `pression` et
  `concentration`, qui rendent un `f64` ; moins de `2^20` octets. Source : la doc de `vitrine` (« Le module WebAssembly
  ») ; le format binaire de WebAssembly 1.0 (sections 1 types, 2 importations, 3 fonctions, 7 exportations).
- **V-MOD-02** : le script Node joue le module comme une page (`vide`, `refus`, `demarre`, `geometrie`, puis une ligne
  `pas` par morceau) ; chaque ligne est égale, caractère pour caractère, à celle que le test écrit d'après le déroulé
  natif : les SHA-256 des bits des tableaux lus un par un **et** d'un bloc dans la mémoire du module. Les cas : le
  labyrinthe, graines 1, 2 et 3 (la tournée de la vitrine), morceaux `0,1,4,17,78,400,10` ; `chemin`, graine
  `u64::MAX`, `0,3,600` ; `reseau`, graine 1, `0,1,50,400` ; `souvenir`, graine 1, `0,1,99,2,400` ; `etages`, graine
  7 ; `etages-pont`, graine `2^32 + 1` ; `etages-cher`, graine 1, chacun `0,300` ; la grille seule, `0,5`. Source : la
  doc et le déroulé natif. Le calcul n'emploie que des opérations exactes de `f64` (`AGENTS.md`, règle 2) : le moteur
  WebAssembly de Node doit rendre les mêmes bits.
- **V-MOD-03** : dans le module, graine 1, au bout : `labyrinthe`, `chemin`, `reseau`, `souvenir`, `grille` atteignent
  les empreintes de `references/<nom>-graine-1.empreinte`. Source : les références figées des étapes 0 à 2.

Node est cherché sur le poste ; s'il manque, les tests V-MOD-02 et V-MOD-03 échouent quand la variable `CI` est
définie, et passent avec une note sinon (un poste sans Node ne bloque pas le travail ; la CI doit fournir Node, sinon
ces tests échouent).

## La campagne de fautes (`tests/etape_5_campagne.rs`, `…_campagne_vitrine.rs`, `…_campagne_module.rs`)

Ajoutés par le juge après la campagne de fautes (des fautes plausibles posées une à une dans `Deroule` et `vitrine`) :
V-CAM-01, 02 et 04 ferment chacun une faiblesse qu'elle a trouvée ; V-CAM-03 fixe le fait qui rend trois valeurs de la
vitrine hors d'atteinte. Trois fichiers, un par partie : le déroulé seul (aucune fonction
`physarum_*`), la vitrine native, le module commité avec Node. Aucune tolérance.

- **V-CAM-01** (`etape_5_campagne.rs`) : `grille 5 4`, la case `(2, 2, 0)` murée, un `stimulus` sur cette case. Sans
  `agent` : la ligne de la première directive restante (le `mur`, ligne 2), pour des tubes, pour un réseau, et avec un
  stimulus du plan devant le stimulus muré. Avec `agent 1.0 1.0 0.1 0.1` : la ligne du stimulus (7 pour les tubes, 9
  pour le réseau). Les erreurs du plan d'abord : le puits muré (4), une 3e nourriture coupée par un mur (5).
  `lancer` et `Deroule::new` rendent la même erreur. Source : la doc de `lancer` (étape 2M, « Les erreurs », ajouts 2
  et 3 : l'ajout 2 passe avant l'ajout 3) ; les sept lignes ont été constatées à part, par le juge, sur le binaire de
  l'étape 2 (avant le déroulé) lancé sur les mêmes textes.
- **V-CAM-02** (`etape_5_campagne.rs`) : `sortie()` vaut `None` à chaque pas d'avant le bout, le dernier compris : des
  tubes (`grille 5 4`, source `(0, 0, 0)`, puits `(4, 3, 0)`, `h = 0.5`) de un, deux et trois pas, regardés à chaque
  pas, puis la sortie de `lancer` au bout ; les sept scénarios simulés du dépôt, graine 1, à `nombre - 1` pas : `None`,
  puis une sortie après le dernier pas. Source : la doc (« Le déroulé pas à pas » : `sortie()`).
- **V-CAM-03** (`etape_5_campagne_vitrine.rs`) : les huit scénarios, graines 1, 2 et 3 : `demarrer` rend 0 ; la durée
  est celle de la directive `pas` du fichier (500, 600, 400, 400, 300, 300, 300, et 0 pour la grille seule, écrites à la
  main) ; `avancer(u32::MAX)` la joue toute, puis `avancer(1)` rend 0 ; `etat` vaut 1 au départ (2 pour la grille
  seule), 2 au bout et après (il n'est lu qu'en ces points) ; `pas_arret` vaut `u32::MAX` en ces mêmes points. Source :
  la doc de `vitrine` (aucun des huit scénarios ne s'arrête) et `scenarios/`. C'est le fait qui rend hors d'atteinte,
  par les huit scénarios, le code 2 de `demarrer`, l'état 3 et un `pas_arret` qui donne un numéro : aucun test de la
  vitrine ne les éprouve (le déroulé arrêté l'est à part, V-DER-08 et V-DER-11).
- **V-CAM-04** (`etape_5_campagne_module.rs`, `tests/etape_5/tampons-wasm.mjs`) : dans le module, le script Node
  demande les quatre copies d'un bloc à la suite (conductivités, flux, pressions, concentrations) **avant** d'en lire
  une : chaque tampon montre son tableau et les quatre ne se recouvrent pas (ligne `copie`) ; après d'autres pas, sans
  nouvelle copie, les mêmes adresses montrent encore les valeurs d'avant ces pas (ligne `garde`) ; puis les quatre
  copies redemandées dans l'ordre inverse (seconde ligne `copie`). Chaque ligne est égale, caractère pour caractère, à
  celle que le test écrit d'après le déroulé natif (SHA-256 des bits). Les cas : le labyrinthe, graine 1, un pas puis
  trois ; `reseau`, graine `2^32 + 1`, un pas puis quatre ; `souvenir` (avec agent), graine 1, deux pas puis cinq.
  Source : la doc de `vitrine` (« D'un bloc » : chaque genre a son tampon, valable jusqu'à l'appel suivant de sa
  fonction) et le déroulé natif. Node : la même règle que V-MOD-02 (exigé quand `CI` est définie, sinon une note).

## Ce qui est fixé, et ce qui est seulement mesuré

Fixé : l'égalité au bit près partout (aucune tolérance) ; la liste des trente-trois fonctions et leurs valeurs hors de
portée ; l'ordre des huit scénarios ; les graines 1, 2 et 3 du labyrinthe (la tournée de la vitrine). Mesuré, pour
information seulement (aucun test ne le vérifie) : dans Node 20, le module du prototype joue un pas du labyrinthe en
0,15 ms environ et copie ses 343 conductivités d'un bloc en 1 µs environ ; il pèse environ 160 Ko (163 225 octets).
Ses octets changent avec `src/` : un module construit d'un autre code a sa propre taille, et seule la limite d'un
mébioctet est vérifiée (V-MOD-01).

## Ce qui n'a pas été mesuré

Un navigateur (Chrome, Firefox, Safari) : seul le moteur de Node a fait tourner le module (la version 20 sur la
machine du banc ; les tests ne fixent pas de version). Une page : aucune n'est dans le dépôt.
