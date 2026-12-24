//! Lancer un scénario : ses sorties (empreinte, mesures, aperçu) (étape 0, puis chaque étape). Le binaire `physarum`
//! n'est qu'une coque autour de [`lancer`] : les tests appellent `lancer` sans lancer de processus.
//!
//! # Ce que fait l'étape 0
//!
//! La grille seule : le scénario donne une grille (`grille`, `voisinage`, `etages`) et rien d'autre. Il n'y a encore
//! rien à simuler : l'état est le graphe de la grille et la graine. Un scénario **sans aucune autre directive** est
//! lancé ainsi (voir [`crate::scenario::Scenario::directives`]) ; avec d'autres directives, voir plus bas (« Ce que
//! fait l'étape 1 »).
//!
//! Dans ce qui suit, `graphe` est `scenario.grille.graphe()` (il réussit toujours pour un scénario lu).
//!
//! # L'écriture canonique de l'état
//!
//! L'empreinte est le SHA-256 (`empreinte::sha256_hex`) de cette suite d'octets, dans cet ordre :
//!
//! ```text
//! 8 octets    l'étiquette ASCII "PHYSAR00"  (50 48 59 53 41 52 30 30)
//! ...         graphe.octets()               (voir « L'écriture canonique » de `crate::graphe`)
//! 16 octets   Alea::new(graine).octets()    (le générateur tout juste amorcé, sans aucun tirage)
//! ```
//!
//! Deux graines différentes, deux grilles différentes (largeur et hauteur échangées, un autre voisinage, un étage de
//! plus, un autre coût vertical) donnent des empreintes différentes.
//!
//! # Les mesures
//!
//! Le texte CSV `temps,noeuds,aretes,longueur\n0,<n>,<m>,<longueur>\n` : l'en-tête, puis une ligne. `<n>` et `<m>` sont
//! le nombre de nœuds et le nombre d'arêtes du graphe, en décimal sans zéro de tête ; `<longueur>` est
//! `graphe.longueur_totale()` écrit par `format!("{:.6}", …)` (six décimales, sans aucun arrondi à la main). Chaque
//! ligne, la dernière comprise, se termine par un seul `\n` (pas de `\r`).
//!
//! # L'aperçu
//!
//! Le PNG (`image::ecrire_png`) de `rendu::apercu_graphe(&graphe, echelle)`, où `echelle` vaut `512 / TL` (division
//! entière, `TL` étant la largeur du treillis, `rendu::treillis(&graphe).0`), ramené entre 1 et 8 (`clamp(1, 8)` : un
//! quotient nul devient 1) : une petite grille est agrandie huit fois, une grande ne l'est pas.
//!
//! # Ce que fait l'étape 1 : les tubes
//!
//! Un scénario qui porte les directives des tubes est **simulé**. Les trois directives viennent **toutes les trois ou
//! aucune** (chacune une fois, dans n'importe quel ordre, parmi les autres lignes) :
//!
//! ```text
//! source <x> <y> <etage>     le nœud d'où le flux entre
//! puits <x> <y> <etage>      le nœud par où il sort (la masse du solveur)
//! pas <nombre> <h>           <nombre> pas de temps, chacun de longueur <h>
//! ```
//!
//! `x`, `y`, `etage` et `nombre` sont des entiers en chiffres décimaux ASCII seulement (`Directive::entier` : ni signe
//! ni point ; les zéros de tête sont permis) ; `h` est un flottant décimal (`Directive::flottant` : ni exposant ni
//! `+`). `source` et `puits` désignent le nœud `grille.indice(x, y, etage)` : il faut `x < largeur`, `y < hauteur`,
//! `etage < etages`, et les deux nœuds doivent être **différents**. `nombre` va de 0 à 100000 (bornes comprises) et `h`
//! vérifie `0 < h < 1`.
//!
//! **Les murs et les étages (étape 1, partie 1L).** Deux directives de plus, facultatives, en autant d'exemplaires
//! qu'on veut pour la première et au plus un par étage pour la seconde (elles ne servent qu'avec les trois directives
//! des tubes ; voir `crate::labyrinthe`) :
//!
//! ```text
//! mur <x0> <y0> <x1> <y1> <etage>     un rectangle de cellules murées, bornes comprises
//! cout_etage <etage> <facteur>        le coût des arêtes de cet étage est multiplié par <facteur>
//! ```
//!
//! Tous les arguments de `mur` sont des entiers (comme ci-dessus) avec `x0 <= x1 < largeur`, `y0 <= y1 < hauteur` et
//! `etage < etages` ; deux murs qui se recouvrent sont permis (l'union des cellules). Pour `cout_etage`, `etage <
//! etages` et `<facteur>` est un flottant décimal (`Directive::flottant`) dans `[0,1 ; 10]`, **bornes comprises**
//! (`0.1` et `10` passent, `0.09` et `10.01` non) ; un étage n'a qu'un `cout_etage`. `lancer` construit le graphe avec
//! `labyrinthe::construire(grille, murs, couts, source, puits)`, les murs et les coûts **dans l'ordre du fichier** : la
//! simulation, l'empreinte, les mesures et l'aperçu portent sur le **graphe du plan** (les cellules murées ou séparées
//! du puits n'y sont plus). Dans l'écriture canonique, la source et le puits sont leurs indices **dans ce graphe** ;
//! sans mur, ce sont ceux de la grille. Un scénario sans `mur` ni `cout_etage` est simulé exactement comme avant.
//!
//! **Les erreurs.** Celles des directives sont `ErreurLancer::DirectiveInconnue(ligne)`, rendue avant tout calcul
//! (l'autre erreur, `Calcul`, est dite plus bas : « Un calcul qui s'arrête »). Une directive est
//! **fautive** si son nom n'est ni `source`, ni `puits`, ni `pas`, ni `mur`, ni `cout_etage` ; ou si elle n'a pas le
//! bon nombre d'arguments ou un argument mal écrit ou hors bornes (y compris un `mur` ou un `cout_etage` hors de la
//! grille, un `mur` dont `x0 > x1` ou `y0 > y1`, un facteur hors de `[0,1 ; 10]`) ; ou si c'est la **seconde**
//! `source`, `puits` ou `pas` du fichier, ou le **second** `cout_etage` d'un même étage (même si ses arguments sont
//! bons). La ligne rendue est, dans cet ordre de priorité :
//! 1. la ligne de la **première directive fautive** dans l'ordre du fichier ;
//! 2. sinon, si `source` et `puits` désignent le même nœud, la ligne de celle des deux qui vient **en second** dans le
//!    fichier ;
//! 3. sinon, s'il manque l'une des trois directives des tubes, la ligne de la **première directive restante** du
//!    fichier (celle qui ouvre la liste de `scenario.directives`) : un `mur` ou un `cout_etage` sans les trois
//!    directives des tubes n'est pas ignoré, c'est cette erreur ;
//! 4. sinon, les erreurs de `labyrinthe::construire` : le puits sous un mur (`PuitsMure`) rend la ligne de `puits` ; la
//!    source sous un mur (`SourceMuree`) ou séparée du puits par les murs (`SourceCoupee`) rend la ligne de `source`.
//!    Ses autres erreurs (`Grille`, `Mur`, `Facteur`, `Noeud`) ne peuvent pas venir d'un scénario lu : les points 1 et
//!    2 les ont déjà rendues ; si l'une venait quand même, `lancer` rendrait la ligne de `source`.
//!
//! Sans aucune directive restante, c'est l'étape 0 (rien à simuler).
//!
//! **La simulation.** Avec `alea = Alea::new(graine)`, les tubes de départ sont `Tubes::au_hasard(&graphe, &mut alea)`
//! (`graphe` est le graphe du plan ; aucun autre tirage n'est fait ensuite). Puis `nombre` fois `tubes.avancer(&graphe,
//! source, puits, 1.0, h)` : le débit vaut toujours 1. Le résultat de chaque pas est celui de la doc de `crate::tubes`,
//! bit pour bit.
//!
//! **Un calcul qui s'arrête.** Les pas sont numérotés à partir de 0 : le pas numéro `t` est celui qui donne la ligne
//! `t` des mesures. Si `avancer` rend une erreur au pas numéro `t` (le solveur s'arrête sur un pivot nul quand les
//! conductances sont trop étalées : par exemple avec un lien entre étages d'un coût de `10^16`, voir « Ce que le
//! solveur ne garantit pas » dans `crate::solveur`), `lancer` s'arrête là et rend `ErreurLancer::Calcul(t)`, sans
//! aucune sortie. `lancer` ne panique pour aucun scénario lu. Avec `pas 0 <h>`, aucun pas n'est fait : il ne peut pas
//! y avoir d'erreur de calcul.
//!
//! **L'écriture canonique de l'état avec tubes.** L'empreinte est le SHA-256 de cette suite d'octets (tous les entiers
//! en petit-boutiste), après les `nombre` pas :
//!
//! ```text
//! 8 octets          l'étiquette ASCII "PHYSAR01"  (50 48 59 53 41 52 30 31)
//! ...               graphe.octets()  (le graphe du plan : murs et coûts d'étage compris)
//! 4 octets          l'indice du nœud source (dans le graphe du plan), en u32
//! 4 octets          l'indice du nœud puits (dans le graphe du plan), en u32
//! 4 octets          nombre, en u32
//! 8 octets          h.to_bits(), en u64
//! 8 octets × m      la conductivité finale de chaque arête dans l'ordre des indices : to_bits(), en u64
//! 16 octets         alea.octets(), l'état du générateur APRÈS les tirages de Tubes::au_hasard
//! ```
//!
//! soit `8 + L + 12 + 8 + 8 m + 16 = L + 44 + 8 m` octets, `L` étant la longueur de l'écriture du graphe et `m` le
//! nombre d'arêtes. L'étiquette reste `PHYSAR01` : la forme ne change pas, le graphe y est écrit en entier. Une graine
//! ou un `h` ou un nombre de pas ou une source différents donnent des empreintes différentes.
//!
//! **Les mesures avec tubes.** Un en-tête, puis **une ligne par pas** : `nombre` lignes, aucune si `nombre` vaut 0.
//!
//! ```text
//! temps,pression,vifs,longueur\n
//! <t>,<pression>,<vifs>,<longueur>\n          pour t = 0, 1, …, nombre - 1
//! ```
//!
//! La ligne `t` décrit l'état après `t` pas, c'est-à-dire les conductivités telles qu'elles sont **juste avant** le pas
//! numéro `t` (les pas sont numérotés à partir de 0 : voir « Un calcul qui s'arrête »). `<t>` est en décimal, sans
//! zéro de tête. `<vifs>` et `<longueur>` sont les deux nombres rendus par `mesures::tubes_vifs(&graphe,
//! conductivités, 0.5)` sur ces conductivités, donc **avant** d'appeler `avancer` (voir `crate::mesures` : un tube
//! est **vif** à partir de `0.5`, la moitié du débit, la borne comprise ; la longueur est la somme des `longueur` des
//! tubes vifs, pas de leurs coûts) ; `<vifs>` s'écrit en décimal et `<longueur>` par `format!("{:.6}", …)`.
//! `<pression>` est `etat.pressions[source]` de l'`Etat` que rend le pas numéro `t` (cet appel d'`avancer` la calcule
//! avec ces mêmes conductivités, avant de les mettre à jour), écrite par `format!("{:.9}", …)`. La dernière ligne se
//! termine par un seul `\n`. L'état après les `nombre` pas n'est pas dans le CSV (il est dans l'empreinte et dans
//! l'aperçu).
//!
//! **L'aperçu avec tubes.** Le PNG de `tubes::apercu(&graphe, tubes.conductivites(), 1.0, echelle)` avec les
//! conductivités finales, la référence `1.0` (le débit) et la même règle d'échelle que ci-dessus. Avec des murs,
//! `graphe` est celui du plan et **le cadre du treillis se calcule sur ses nœuds** (`rendu::treillis(&graphe)`) : un
//! mur y est un trou, et si les murs retirent toute la première ou la dernière colonne, la première ou la dernière
//! ligne, ou tout un étage extrême, l'image rétrécit d'autant (le treillis de `rendu` lui-même ne change pas).
//!
//! # Ce que fait l'étape 1, partie « les réseaux » : plusieurs sources de nourriture
//!
//! Un scénario peut porter, à la place de `source` et `puits`, les directives des **réseaux** (voir `crate::reseaux`) :
//!
//! ```text
//! nourriture <x> <y> <etage>     un nœud de nourriture (de deux à seize fois, nœuds différents)
//! debit <I0>                     le débit I0, une fois
//! loi lineaire|sigmoide          la loi de renforcement, une fois
//! pas <nombre> <h>               comme plus haut
//! ```
//!
//! Il faut **les quatre sortes** (au moins deux `nourriture`) ; `mur` et `cout_etage` (partie 1L) restent permis. Un
//! scénario qui a au moins une directive `nourriture`, `debit` ou `loi` est un scénario de **réseau** : il ne doit
//! avoir ni `source` ni `puits`. Les entiers, `pas` et `mur` se lisent comme plus haut. `nourriture` désigne le nœud
//! `grille.indice(x, y, etage)` (dans la grille, comme `source`) ; le **rang** d'une nourriture est sa place parmi les
//! `nourriture` du fichier (0, 1, 2…). `debit` est un flottant décimal (`Directive::flottant`) dans `[0,05 ; 20]`,
//! **bornes comprises** (`0.05` et `20` passent, `0.04` et `20.01` non) ; `loi` a exactement un argument, `lineaire` ou
//! `sigmoide` (en minuscules, rien d'autre).
//!
//! **Les erreurs des réseaux** sont aussi `ErreurLancer::DirectiveInconnue(ligne)`, rendues avant tout calcul. Sont
//! **fautives**, en plus de ce qui est dit plus haut : une `nourriture`, un `debit` ou une `loi` au mauvais nombre
//! d'arguments, mal écrit ou hors bornes (une `nourriture` hors de la grille) ; un second `debit`, une seconde `loi` ;
//! une `nourriture` dont le nœud a déjà été donné par une `nourriture` plus haut dans le fichier ; une dix-septième
//! `nourriture`. La ligne rendue, dans cet ordre de priorité :
//! 1. la ligne de la **première directive fautive** dans l'ordre du fichier (la règle plus haut, étendue aux
//!    directives des réseaux ; un `pas` en double, un `mur` fautif, etc. comptent) ;
//! 2. sinon, si le fichier a une directive de réseau **et** une directive `source` ou `puits` (bien écrite : une
//!    `source` mal écrite est déjà fautive au point 1) : la ligne de la **première** `source` ou `puits` du fichier ;
//! 3. sinon, pour un réseau, s'il manque `debit`, `loi` ou `pas`, ou s'il y a moins de deux `nourriture` : la ligne de
//!    la **première directive restante** du fichier (la première de `scenario.directives`, quelle qu'elle soit) ;
//! 4. sinon, `labyrinthe::construire(grille, murs, couts, n1, n2)` est appelée avec `n1` et `n2` les nœuds de la
//!    1re et de la 2e `nourriture` : `PuitsMure` rend la ligne de la **2e** `nourriture`, les autres erreurs la ligne
//!    de la **1re** ; puis la première des autres nourritures (3e, 4e…), dans l'ordre du fichier, qui n'est pas un
//!    nœud du plan (murée, ou séparée de la 2e par les murs) rend sa propre ligne.
//!
//! (Un scénario sans directive de réseau suit les règles plus haut, inchangées : les points 2 et 3 d'avant.)
//!
//! **La simulation d'un réseau.** Soit `graphe` le graphe du plan (comme plus haut), `v_0, …, v_{k-1}` les nœuds du
//! plan des nourritures par rang. Avec `alea = Alea::new(graine)`, `reseau = Reseau::au_hasard(&graphe, &mut alea,
//! vec![v_0, …], debit, loi)` (les conductivités de départ : `Tubes::au_hasard`), puis `nombre` fois
//! `reseau.avancer(&graphe, &mut alea, h)` : le même `alea` sert aux conductivités de départ puis aux tirages des
//! paires, dans cet ordre. Une erreur d'`avancer` au pas numéro `t` rend `ErreurLancer::Calcul(t)` (comme plus haut).
//!
//! **L'écriture canonique de l'état d'un réseau.** L'empreinte est le SHA-256 de cette suite d'octets (tous les entiers
//! en petit-boutiste), après les `nombre` pas :
//!
//! ```text
//! 8 octets          l'étiquette ASCII "PHYSAR02"  (50 48 59 53 41 52 30 32)
//! ...               graphe.octets()  (le graphe du plan)
//! 4 octets          k, le nombre de nourritures, en u32
//! 4 octets × k      le nœud du plan de chaque nourriture, par rang, en u32
//! 8 octets          debit.to_bits(), en u64
//! 1 octet           la loi : 0 pour lineaire, 1 pour sigmoide
//! 4 octets          nombre, en u32
//! 8 octets          h.to_bits(), en u64
//! 8 octets × m      la conductivité finale de chaque arête dans l'ordre des indices : to_bits(), en u64
//! 16 octets         alea.octets(), l'état du générateur APRÈS tous les tirages (départ et pas)
//! ```
//!
//! soit `L + 49 + 4 k + 8 m` octets, `L` étant la longueur de l'écriture du graphe et `m` le nombre d'arêtes. Les
//! états d'un scénario de tubes (`PHYSAR01`) et de l'étape 0 (`PHYSAR00`) ne changent pas : leurs empreintes non plus.
//!
//! **Les mesures d'un réseau.** Un en-tête, puis **une ligne par pas** (`nombre` lignes, aucune si `nombre` vaut 0) :
//!
//! ```text
//! temps,source,puits,pression,vifs,longueur\n
//! <t>,<i>,<j>,<pression>,<vifs>,<longueur>\n          pour t = 0, 1, …, nombre - 1
//! ```
//!
//! La ligne `t` décrit les conductivités **juste avant** le pas numéro `t`. `<i>` et `<j>` sont les rangs (décimal) de
//! la nourriture source et de la nourriture puits tirées au pas `t` ; `<pression>` est la pression de la source dans
//! l'`Etat` de ce pas, par `format!("{:.9}", …)` ; `<vifs>` et `<longueur>` sont les deux nombres de
//! `mesures::tubes_vifs(&graphe, conductivités, reseaux::SEUIL_VIF)` sur ces conductivités (avant le pas) :
//! `<longueur>` est TL, par `format!("{:.6}", …)`.
//!
//! **L'aperçu d'un réseau.** Le PNG de `reseaux::apercu(&graphe, conductivités_finales, &nourritures_du_plan,
//! reference, echelle)`, avec `reference = loi.valeur(debit)` (ce qu'un tube qui porte tout le débit tend à valoir) et
//! la même règle d'échelle que plus haut.
//!
//! # Ce que fait l'étape 2, partie 2M : l'agent et les stimuli
//!
//! Un scénario de tubes (`source`, `puits`, `pas`) ou de réseau (`nourriture`, `debit`, `loi`, `pas`) peut porter, en
//! plus, les directives de la **mémoire** (voir `crate::souvenir`, « La mémoire dans la forme »). Un scénario qui a au
//! moins une directive `agent` ou `stimulus` est un scénario **avec agent** ; il lui faut alors **toutes** les
//! directives de sa famille, **une** `agent` et, au choix, zéro à seize `stimulus` (sans stimulus, l'agent reste à zéro
//! : c'est le témoin) :
//!
//! ```text
//! agent <alpha> <c0> <kappa> <k>                      le couplage (α, c_0) et le transport de l'agent (κ, k)
//! stimulus <x> <y> <etage> <debit> <debut> <fin>      un apport de <debit> d'agent au nœud (x, y, etage)
//! ```
//!
//! `agent` a quatre flottants décimaux (`Directive::flottant`) dans ces bornes, **bornes comprises** : `alpha` dans `[0
//! ; 100]`, `c0` dans `[0,001 ; 1000]`, `kappa` dans `[0 ; 10]`, `k` dans `[0 ; 10]` (`-0` est lu `-0.0`, accepté, et
//! son signe compte dans l'empreinte). `stimulus` a six arguments : `x`, `y` et `etage` désignent un nœud de la grille
//! (comme `source` : `x < largeur`, `y < hauteur`, `etage < etages`), `debit` est un flottant décimal avec `0 < debit
//! <= 100`, `debut` et `fin` sont des entiers avec `debut < fin <= 100000` : le stimulus apporte `debit` d'agent à ce
//! nœud à chaque pas numéro `t` tel que `debut <= t < fin` (le pas numéro `t` est le `t`-ième, à partir de 0 ; un
//! stimulus peut finir après le dernier pas). Deux stimuli peuvent viser le même nœud : leurs apports s'ajoutent, dans
//! l'ordre du fichier.
//!
//! **Les erreurs** sont toujours `ErreurLancer::DirectiveInconnue(ligne)`, rendues avant tout calcul. Sont
//! **fautives**, en plus de ce qui est dit plus haut : un `agent` ou un `stimulus` au mauvais nombre d'arguments, mal
//! écrit ou hors bornes (un nœud hors de la grille, `debut >= fin`, `fin > 100000`, un `debit` nul ou négatif) ; un
//! second `agent` ; un dix-septième `stimulus`. La ligne rendue suit l'ordre de priorité des tubes et des réseaux,
//! **avec trois ajouts** :
//! 1. la première directive fautive dans l'ordre du fichier compte aussi les `agent` et `stimulus` ;
//! 2. quand tout le reste est bon mais qu'il y a au moins un `stimulus` **sans** `agent` : la ligne de la **première
//!    directive restante** du fichier (la première de `scenario.directives`), comme pour une directive manquante (ce
//!    point vient après ceux des tubes et des réseaux : un scénario à qui il manque `pas` rend la même ligne, la
//!    première ; et **avant** le point 3 : sans `agent`, un `stimulus` hors du plan rend aussi la première) ;
//! 3. après toutes les erreurs de `labyrinthe::construire` (et, pour un réseau, des autres nourritures) : le premier
//!    `stimulus` du fichier dont le nœud n'est pas dans le plan (muré, ou séparé du puits ou de la 2e nourriture par
//!    les murs) rend sa propre ligne.
//!
//! **La simulation avec agent.** Soit `graphe` le graphe du plan (comme plus haut). Avec `alea = Alea::new(graine)`,
//! `memoire = Memoire::au_hasard(&graphe, &mut alea)` (les conductivités de départ sont celles de `Tubes::au_hasard`,
//! l'agent est à zéro) ; les stimuli sont placés sur les nœuds du plan. Puis, pour `t = 0, 1, …, nombre - 1`, avec
//! `apports` la liste `(nœud du plan, debit)` des stimuli tels que `debut <= t < fin`, dans l'ordre du fichier (vide
//! s'il n'y en a pas) :
//! - **tubes** : `memoire.avancer(&graphe, source, puits, 1.0, Loi::Lineaire, &Couplage { force: alpha, saturation: c0
//!   }, &Transport { diffusion: kappa, perte: k }, &apports, h)` : le débit vaut 1, la loi est la linéaire (une famille
//!   de tubes n'a pas de `loi` : ni `debit` ni `loi` ne sont permis avec `source` et `puits`) ;
//! - **réseau** : d'abord le tirage `(i, j) = reseaux::tirer_paire(&mut alea, k)` (le même `alea` que celui des
//!   conductivités de départ, après elles), puis `memoire.avancer(&graphe, nourriture_i, nourriture_j, debit, loi, …)`
//!   avec la même paire `(Couplage, Transport)`.
//!
//! Une erreur d'`avancer` au pas numéro `t` rend `ErreurLancer::Calcul(t)`, sans aucune sortie (comme plus haut). Avec
//! `pas 0 <h>`, aucun pas n'est fait. **Sans agent, un scénario est simulé exactement comme avant** (mêmes empreintes,
//! mêmes mesures, même aperçu).
//!
//! **L'écriture canonique de l'état avec agent.** L'empreinte est le SHA-256 de cette suite d'octets (tous les entiers
//! en petit-boutiste), après les `nombre` pas ; `a` est le nombre de nœuds d'alimentation (2 pour des tubes : la
//! source, puis le puits ; `k_n` nourritures pour un réseau), `s` le nombre de stimuli, `m` le nombre d'arêtes et `n`
//! le nombre de nœuds du plan :
//!
//! ```text
//! 8 octets          l'étiquette ASCII "PHYSAR03"  (50 48 59 53 41 52 30 33)
//! ...               graphe.octets()  (le graphe du plan)
//! 1 octet           la famille : 0 pour des tubes (source et puits), 1 pour un réseau (nourritures)
//! 4 octets          a, en u32
//! 4 octets × a      les nœuds d'alimentation dans le plan, en u32 (tubes : source, puits ; réseau : par rang)
//! 8 octets          le débit, to_bits(), en u64 (1.0 pour des tubes)
//! 1 octet           la loi : 0 pour lineaire, 1 pour sigmoide (0 pour des tubes)
//! 4 octets          nombre, en u32
//! 8 octets          h.to_bits(), en u64
//! 8 octets × 4      alpha, c0, kappa, k : to_bits() de chacun, en u64, dans cet ordre
//! 4 octets          s, en u32
//! 20 octets × s     par stimulus, dans l'ordre du fichier : nœud du plan (u32), debit.to_bits() (u64), debut (u32),
//!                   fin (u32)
//! 8 octets × m      la conductivité finale de chaque arête dans l'ordre des indices : to_bits(), en u64
//! 8 octets × n      la concentration finale de chaque nœud dans l'ordre des indices : to_bits(), en u64
//! 16 octets         alea.octets(), l'état du générateur APRÈS tous les tirages (départ et, pour un réseau, les paires)
//! ```
//!
//! soit `L + 8 + 1 + 4 + 4 a + 8 + 1 + 4 + 8 + 32 + 4 + 20 s + 8 m + 8 n + 16` octets, `L` étant la longueur de
//! l'écriture du graphe. Les états des étapes précédentes (`PHYSAR00` à `PHYSAR02`) ne changent pas, leurs empreintes
//! non plus.
//!
//! **Les mesures avec agent.** Un en-tête, puis **une ligne par pas** (`nombre` lignes, aucune si `nombre` vaut 0),
//! comme pour les tubes ou le réseau, avec **une colonne de plus à la fin**, `masse` :
//!
//! ```text
//! temps,pression,vifs,longueur,masse\n                      tubes
//! <t>,<pression>,<vifs>,<longueur>,<masse>\n
//! temps,source,puits,pression,vifs,longueur,masse\n         réseau
//! <t>,<i>,<j>,<pression>,<vifs>,<longueur>,<masse>\n
//! ```
//!
//! Les colonnes d'avant se lisent comme plus haut (la ligne `t` décrit les conductivités **juste avant** le pas `t` ;
//! seuil des tubes vifs `0.5` pour des tubes, `reseaux::SEUIL_VIF` pour un réseau ; `<pression>` est celle de la source
//! dans l'`Etat` du pas, par `{:.9}`). `<masse>` est `memoire.agent().masse()` **juste avant** le pas `t`, par `{:.9}`.
//!
//! **L'aperçu avec agent.** Le PNG de `souvenir::apercu(&graphe, conductivités_finales, concentrations_finales,
//! reference_tubes, reference_agent, echelle)` : `reference_tubes` est `1.0` pour des tubes et `loi.valeur(debit)` pour
//! un réseau (comme plus haut), `reference_agent` la plus grande concentration finale (comparaisons `>` à partir de
//! `0.0`) si elle est `> 0.0`, sinon `1.0` ; `echelle` la même règle que plus haut. C'est la tache d'agent sur les
//! tubes.
//!
//! # Ce que fait l'étape 3 : le pont
//!
//! Un scénario peut décrire un blob qui passe un pont, jour après jour (voir `crate::habituation`). Un scénario qui a
//! au moins une directive `pont`, `blob`, `substance` ou `jour` est un scénario **de pont**. Il lui faut ces
//! directives, dans n'importe quel ordre (mais les `jour` se jouent dans l'ordre du fichier) :
//!
//! ```text
//! source <x> <y> <etage>                            l'ancienne nourriture, où le blob est posé chaque matin (une fois)
//! puits <x> <y> <etage>                             la nouvelle nourriture (une fois)
//! pas <nombre> <h>                                  <nombre> pas PAR JOUR, chacun de durée <h> (une fois)
//! pont <x0> <y0> <x1> <y1> <etage>                  le rectangle des cases du pont, bornes comprises (une fois)
//! blob <cases> <debit>                              le nombre de cases du blob et son débit (une fois)
//! substance <nom> <aversion> <absorption> <perte>   une substance (de zéro à huit fois, noms différents)
//! jour <nom> <concentration>                        un jour dont le pont porte cette substance
//! jour gelose                                       un jour dont le pont est de gélose simple
//! ```
//!
//! Il faut au moins un `jour`, et il en faut au plus 64. `mur` et `cout_etage` restent permis. Les entiers et les
//! flottants se lisent comme plus haut (`Directive::entier`, `Directive::flottant`) ; `source`, `puits` et `pas` ont
//! leurs règles habituelles, `pont` celles de `mur` ; `cases` est un entier de 2 à 65536 ; un `<nom>` est fait de 1 à
//! 16 lettres minuscules ASCII (`a` à `z`), et n'est pas `gelose`. Les bornes, **comprises** sauf mention : `debit`
//! dans `]0 ; 100]` (0 exclu), `aversion` dans `[0 ; 0,99]`, `absorption` dans `[0 ; 100]`, `perte` dans `[0 ; 10]`,
//! `concentration` dans `]0 ; 1]` (0 exclu). Là où 0 est permis, `-0` l'est aussi : il est lu `-0.0` et son signe
//! compte dans l'empreinte (comme pour `agent`).
//!
//! **Les erreurs** sont toujours `ErreurLancer::DirectiveInconnue(ligne)`, rendues avant tout calcul. La ligne rendue,
//! dans cet ordre de priorité :
//! 1. la **première directive fautive** dans l'ordre du fichier : une directive inconnue, au mauvais nombre
//!    d'arguments, mal écrite ou hors bornes ; le second `source`, `puits`, `pas`, `pont` ou `blob` ; la seconde
//!    `substance` d'un même nom ; une neuvième `substance` ; un soixante-cinquième `jour` ; et les directives des
//!    autres familles, chacune selon ses propres règles plus haut (ses arguments, ses bornes, ses doublons, son
//!    nombre), sans celles qui mêlent deux familles (le point 2 les remplace). Un `jour` dont le nom n'est celui
//!    d'aucune `substance` n'est pas fautif ici : voir le point 5 ;
//! 2. sinon, la première directive d'une autre famille : `nourriture`, `debit`, `loi`, `agent` ou `stimulus` ;
//! 3. sinon, si `source` et `puits` désignent le même nœud, la ligne de celle des deux qui vient **en second** ;
//! 4. sinon, s'il manque `source`, `puits`, `pas`, `pont`, `blob` ou tout `jour` : la **première directive restante**
//!    du fichier (la première de `scenario.directives`) ;
//! 5. sinon, le premier `jour` dont le nom n'est celui d'aucune `substance` du fichier (avant ou après lui) ;
//! 6. sinon, les erreurs de `labyrinthe::construire`, comme pour des tubes : `PuitsMure` rend la ligne de `puits`, les
//!    autres celle de `source` ;
//! 7. sinon, celles de `habituation` : `Arene::new` (une des deux nourritures est sur le pont) rend la ligne de
//!    `pont` ; `Protocole::new` rend celle de la `substance` de rang `i` pour `Substance(i)` (la première du fichier a
//!    le rang 0), celle de `pas` pour `Jours` (zéro pas par jour), et celle de `blob` pour toute autre (le blob plus
//!    grand que l'arène, déjà sur le pont au matin, ou trop rapide).
//!
//! **La simulation.** `graphe` est le graphe du plan ; une case du plan est sur le pont si elle est dans le rectangle.
//! `Protocole::new(Arene::new(graphe, pont, source, puits)?, Reglage { cases, debit, h }, substances, jours, nombre)`,
//! puis `avancer` jusqu'au bout : `nombre` pas par jour, donc `nombre × (nombre de jours)` pas en tout. **Aucun
//! tirage** : `alea = Alea::new(graine)` reste tel quel, la graine n'entre que dans l'empreinte. Aucun pas ne peut
//! échouer.
//!
//! **L'écriture canonique de l'état d'un pont.** L'empreinte est le SHA-256 de cette suite d'octets (tous les entiers
//! en petit-boutiste) ; `p` est le nombre de cases du plan qui sont sur le pont, `s` le nombre de substances, `j` le
//! nombre de jours, `f` le nombre de jours finis, `c` le nombre de cases du blob. Un `entree` ou un `sortie` vide
//! s'écrit `u32::MAX`.
//!
//! ```text
//! 8 octets          l'étiquette ASCII "PHYSAR04"  (50 48 59 53 41 52 30 34)
//! ...               graphe.octets()  (le graphe du plan)
//! 4 + 4 octets      les nœuds source et puits dans le plan, en u32
//! 4 octets          p, en u32 ; puis 4 octets × p : les cases du pont, par indice croissant, en u32
//! 4 + 8 octets      c, en u32 ; debit.to_bits(), en u64
//! 4 + 8 octets      les pas par jour (le <nombre> de la directive `pas`), en u32 ; h.to_bits(), en u64
//! 4 octets          s, en u32 ; puis 24 octets × s : aversion, absorption, perte, to_bits() en u64, dans l'ordre du
//!                   fichier
//! 4 octets          j, en u32 ; puis 12 octets × j : le rang de la substance du jour, en u32 (u32::MAX pour la
//!                   gélose), et sa concentration, to_bits() en u64 (0.0 pour la gélose)
//! 4 octets          f, en u32 ; puis (8 + 8 s) octets × f : entree et sortie de la journée, en u32, et ses teneurs du
//!                   soir, to_bits() en u64
//! 4 + 8 octets      du passage en cours : son temps, en u32 ; son avance, to_bits() en u64
//! 4 + 4 octets      son entree et sa sortie, en u32
//! 4 octets × c      ses cases, par indice croissant, en u32
//! 8 octets × s      ses teneurs, to_bits() en u64
//! 16 octets         alea.octets(), le générateur tout juste amorcé
//! ```
//!
//! Le passage en cours est `Protocole::passage()` : au bout, celui du dernier jour, au soir. Les noms des substances
//! n'y sont pas. Les états des autres familles (`PHYSAR00` à `PHYSAR03`) ne changent pas, leurs empreintes non plus.
//!
//! **Les mesures d'un pont.** Un en-tête, puis **une ligne par jour fini**, écrite à son dernier pas :
//!
//! ```text
//! jour,pont,concentration,entree,traversee,teneur_<nom de la 1re substance>,teneur_<nom de la 2e>…\n
//! <j>,<nom>,<concentration>,<entree>,<traversee>,<teneur>,<teneur>…\n          pour j = 1, 2, …
//! ```
//!
//! `<j>` compte les jours à partir de 1 ; `<nom>` est celui de la substance du jour, ou `gelose` ; `<concentration>`
//! par `format!("{:.6}", …)` (`0.000000` pour la gélose) ; `<entree>` et `<traversee>` (`Journee::traversee`) en
//! décimal, ou rien (deux virgules qui se suivent) si le blob n'est pas entré ou n'est pas sorti ; chaque `<teneur>`
//! est celle du soir, par `format!("{:.9}", …)`. Sans substance, l'en-tête finit après `traversee`, et chaque ligne
//! après `<traversee>`.
//!
//! **L'aperçu d'un pont.** Le PNG de `Protocole::apercu(echelle)` : une photo par jour, toutes prises à la même heure ;
//! `echelle` suit la même règle que plus haut (`TL` est la largeur de `rendu::treillis(&graphe)`). La planche a un
//! point par case quand le treillis en a deux : l'image est donc environ deux fois plus étroite que celles des autres
//! familles, et plus haute, avec un jour sous l'autre.
//!
//! # Le déroulé pas à pas (étape 5)
//!
//! [`lancer`] mène un [`Deroule`] au bout : `Deroule::new(scenario, graine)`, puis `avancer()` jusqu'à ce qu'il rende
//! `Ok(false)`, puis `sortie()`. Il n'y a qu'un seul code de simulation, celui du déroulé : un lancer et un déroulé
//! mené au bout donnent la même sortie, octet pour octet. Le déroulé sert à qui veut voir l'état **entre deux pas**
//! (la vitrine, `crate::vitrine`) : la géométrie, les conductivités, les pressions et les flux du dernier pas, les
//! concentrations de l'agent.
//!
//! - `Deroule::new(scenario, graine)` fait tout ce que [`lancer`] fait **avant** le premier pas, dans le même ordre, et
//!   rend les mêmes erreurs `ErreurLancer::DirectiveInconnue(ligne)` (voir « Les erreurs ») : la lecture des
//!   directives, le plan, les stimuli, puis le générateur `Alea::new(graine)` et l'état de départ : avec un `agent`,
//!   la mémoire seule au hasard (`Memoire::au_hasard`) ; sinon les tubes (`Tubes::au_hasard`) ou le réseau
//!   (`Reseau::au_hasard`) ; pour un pont, le protocole à son premier matin. Un scénario sans directive (l'étape 0)
//!   donne un déroulé de **zéro** pas.
//! - `avancer()` joue le pas numéro `temps()` exactement comme [`lancer`] le joue (la ligne de mesures d'avant le pas,
//!   le tirage de la paire pour un réseau, les apports des stimuli ; pour un pont, la ligne d'un jour s'écrit après
//!   son dernier pas), puis `temps()` grandit de 1 : il rend `Ok(true)`.
//!   Quand `temps() == nombre()`, il ne fait rien et rend `Ok(false)`. Si le pas `t` échoue, il rend
//!   `Err(ErreurLancer::Calcul(t))` et **tout** reste celui d'avant ce pas, le générateur compris (même si la paire
//!   d'un réseau était déjà tirée) : les conductivités, les concentrations, les mesures, le dernier pas et
//!   l'empreinte ne bougent pas. Le déroulé est alors **arrêté** : chaque appel suivant rend la même erreur, sans rien
//!   changer.
//! - `temps()` (de 0 à `nombre()`), `nombre()` (le `nombre` de la directive `pas`, 0 pour la grille seule, et pour un
//!   pont ce nombre fois celui des jours), `grille()` (la grille du scénario), `graphe()` (le graphe du **plan** : les
//!   murs retirés, seule la composante du puits gardée (pour un réseau, celle de la 2e nourriture), ses nœuds
//!   renumérotés ; pour la grille seule, `grille.graphe()`), `murs()` (les murs du scénario, dans l'ordre du fichier),
//!   `nourritures()` (des indices de nœud du plan : `[source, puits]` pour des tubes ou un pont, les nourritures par
//!   rang pour un réseau, rien pour la grille seule) et `arret()` (`Some(ErreurLancer::Calcul(t))` une fois arrêté,
//!   sinon `None`).
//! - `conductivites()` : les conductivités actuelles, une par arête (vide pour la grille seule et pour un pont, qui n'a
//!   pas de tubes). `concentrations()` : celles de l'agent, une par nœud, `None` sans agent. `dernier_pas()` : la
//!   source, le puits et l'`Etat` (pressions et flux, calculés avec les conductivités **d'avant** le pas) du dernier
//!   pas joué, `None` avant le premier, et toujours `None` pour un pont. `protocole()` : le protocole d'un pont, `None`
//!   pour les autres familles.
//! - `empreinte()` : le SHA-256 de l'écriture canonique de l'état **actuel**, écrite comme plus haut pour sa famille
//!   (`PHYSAR00` à `PHYSAR04` ; pour les familles qui les écrivent, le `nombre` et le `h` du scénario, quel que soit
//!   `temps()`). Quand `temps() == nombre()`, c'est l'empreinte de [`lancer`].
//! - `sortie()` : la [`Sortie`] de [`lancer`] (empreinte, mesures, aperçu) quand le déroulé est au bout
//!   (`temps() == nombre()`, sans arrêt), sinon `None`.
//!
//! # Le binaire `physarum`
//!
//! `physarum lancer <scénario> --graine <n> --sortie <dossier>` (voir `src/main.rs`) lit le fichier de scénario,
//! appelle [`lancer`] et écrit `empreinte.txt` (l'empreinte puis `\n`), `mesures.csv` et `apercu.png` dans le dossier.

use crate::alea::Alea;
use crate::empreinte::sha256_hex;
use crate::graphe::{Graphe, Grille};
use crate::habituation::{Arene, ErreurPont, Protocole, Reglage, Repulsif, Substance as SubstancePont};
use crate::image::ecrire_png;
use crate::labyrinthe::{CoutEtage, ErreurLabyrinthe, FACTEUR_MAX, FACTEUR_MIN, Mur, Plan, construire};
use crate::mesures::tubes_vifs;
use crate::rendu::{apercu_graphe, treillis};
use crate::reseaux::{Loi, Reseau, SEUIL_VIF, apercu as apercu_reseau, tirer_paire};
use crate::scenario::{Directive, Scenario};
use crate::souvenir::{Couplage, Memoire, Transport, apercu as apercu_souvenir};
use crate::tubes::{Tubes, apercu as apercu_tubes};

/// Ce que produit un lancer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct Sortie {
    /// L'empreinte de l'état : 64 chiffres hexadécimaux minuscules (voir la documentation du module).
    pub empreinte: String,
    /// Les mesures, en CSV (voir la documentation du module).
    pub mesures: String,
    /// L'aperçu, un fichier PNG complet (voir la documentation du module).
    pub apercu: Vec<u8>,
}

/// Pourquoi un scénario n'a pas pu être lancé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurLancer {
    /// Le scénario contient une directive que ce lancer ne comprend pas, ou mal écrite, en double, ou dont il manque
    /// les compagnes ; le numéro de sa ligne (voir « Les erreurs » dans la documentation du module).
    DirectiveInconnue(usize),
    /// Le calcul des tubes s'est arrêté : le numéro du pas (compté à partir de 0) où `Tubes::avancer` a rendu une
    /// erreur (voir « Un calcul qui s'arrête » dans la documentation du module).
    Calcul(u32),
}

/// Lance le scénario avec cette graine (voir la documentation du module). Pour le même scénario et la même graine, le
/// résultat est toujours le même, octet pour octet, sur toutes les machines.
///
/// # Erreurs
///
/// `ErreurLancer::DirectiveInconnue(ligne)` pour une directive fautive (voir « Les erreurs » dans la documentation du
/// module) : rien d'autre n'est calculé alors. `ErreurLancer::Calcul(t)` si le pas numéro `t` des tubes échoue (voir «
/// Un calcul qui s'arrête »). Dans les deux cas, aucune sortie.
pub fn lancer(scenario: &Scenario, graine: u64) -> Result<Sortie, ErreurLancer> {
    // Un seul code de simulation : celui du déroulé, mené au bout.
    let mut deroule = Deroule::new(scenario, graine)?;
    while deroule.avancer()? {}
    Ok(deroule.sortie().expect("un déroulé mené au bout, sans arrêt, a une sortie"))
}

/// Les valeurs des trois directives des tubes, une fois vérifiées.
struct TubesDemandes {
    /// L'indice de la source dans la grille, et la ligne de sa directive.
    source: usize,
    ligne_source: usize,
    /// L'indice du puits dans la grille, et la ligne de sa directive.
    puits: usize,
    ligne_puits: usize,
    nombre: u32,
    h: f64,
    /// Les murs et les coûts d'étage, dans l'ordre du fichier.
    murs: Vec<Mur>,
    couts: Vec<CoutEtage>,
    /// Le réglage de l'agent, `None` pour un scénario sans `agent`.
    agent: Option<AgentReglage>,
    /// Les stimuli, dans l'ordre du fichier.
    stimuli: Vec<Stimulus>,
}

/// Les valeurs des directives d'un réseau, une fois vérifiées.
struct ReseauDemande {
    /// Les nourritures par rang : la ligne de la directive et l'indice du nœud dans la grille.
    nourritures: Vec<(usize, usize)>,
    debit: f64,
    loi: Loi,
    nombre: u32,
    h: f64,
    /// Les murs et les coûts d'étage, dans l'ordre du fichier.
    murs: Vec<Mur>,
    couts: Vec<CoutEtage>,
    /// Le réglage de l'agent, `None` pour un scénario sans `agent`.
    agent: Option<AgentReglage>,
    /// Les stimuli, dans l'ordre du fichier.
    stimuli: Vec<Stimulus>,
}

/// Le réglage de l'agent : les quatre flottants de la directive `agent`.
struct AgentReglage {
    alpha: f64,
    c0: f64,
    kappa: f64,
    k: f64,
}

/// Un stimulus lu dans la grille : son nœud, son débit et sa fenêtre de pas.
struct Stimulus {
    /// La ligne de la directive (pour les erreurs).
    ligne: usize,
    /// L'indice du nœud dans la **grille** (le plan le renumérote).
    indice: usize,
    debit: f64,
    debut: u32,
    fin: u32,
}

/// Un stimulus placé sur un nœud du **plan**.
struct StimPlan {
    noeud: usize,
    debit: f64,
    debut: u32,
    fin: u32,
}

/// Le réglage d'un blob : le nombre de cases et le débit de la directive `blob`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BlobReglage {
    cases: usize,
    debit: f64,
}

/// Une substance lue dans une directive `substance`, avec sa ligne.
struct SubstanceDemande {
    ligne: usize,
    nom: String,
    substance: SubstancePont,
}

/// Un jour lu dans une directive `jour`, avec sa ligne ; `substance` vaut `None` pour la gélose.
struct JourDemande {
    ligne: usize,
    substance: Option<(String, f64)>,
}

/// Les valeurs des directives d'un pont, une fois vérifiées.
struct PontDemande {
    /// L'indice de la source dans la grille, et la ligne de sa directive.
    source: usize,
    ligne_source: usize,
    /// L'indice du puits dans la grille, et la ligne de sa directive.
    puits: usize,
    ligne_puits: usize,
    /// Le nombre de pas par jour, le pas de temps, et la ligne de `pas`.
    nombre: u32,
    h: f64,
    ligne_pas: usize,
    /// Les murs et les coûts d'étage, dans l'ordre du fichier.
    murs: Vec<Mur>,
    couts: Vec<CoutEtage>,
    /// Le rectangle du pont, et la ligne de sa directive.
    pont: Mur,
    ligne_pont: usize,
    /// Le réglage du blob, et la ligne de sa directive.
    blob: BlobReglage,
    ligne_blob: usize,
    /// Les substances, dans l'ordre du fichier.
    substances: Vec<SubstanceDemande>,
    /// Les jours, dans l'ordre du fichier.
    jours: Vec<JourDemande>,
}

/// Ce que demande un scénario simulé : des tubes, un réseau, ou un pont.
enum Demande {
    Tubes(TubesDemandes),
    Reseau(ReseauDemande),
    Pont(PontDemande),
}

/// Le nombre de nourritures permis.
const NOURRITURES_MAX: usize = 16;

/// Le nombre de stimuli permis.
const STIMULI_MAX: usize = 16;

/// Le nombre de substances permis.
const SUBSTANCES_MAX: usize = 8;

/// Le nombre de jours permis.
const JOURS_MAX: usize = 64;

/// Le débit d'un réseau : un flottant décimal dans `[0.05 ; 20]`, bornes comprises, ou `None`.
fn debit(directive: &Directive) -> Option<f64> {
    if directive.args.len() != 1 {
        return None;
    }
    let valeur = directive.flottant(0).ok()?;
    if !(0.05..=20.0).contains(&valeur) {
        return None;
    }
    Some(valeur)
}

/// La loi d'un réseau : `lineaire` ou `sigmoide`, rien d'autre, ou `None`.
fn loi(directive: &Directive) -> Option<Loi> {
    if directive.args.len() != 1 {
        return None;
    }
    match directive.args[0].as_str() {
        "lineaire" => Some(Loi::Lineaire),
        "sigmoide" => Some(Loi::Sigmoide),
        _ => None,
    }
}

/// Vérifie les directives des tubes, des réseaux ou d'un pont et rend leurs valeurs (voir « Les erreurs », « Les
/// erreurs des réseaux » et « Ce que fait l'étape 3 : le pont » dans la documentation du module).
///
/// La ligne rendue suit cet ordre : la première directive fautive dans l'ordre du fichier ; pour un réseau, la première
/// `source` ou `puits` s'il y en a, puis la première directive restante quand il manque une directive ; pour des tubes,
/// la seconde de `source` et `puits` quand elles désignent le même nœud, puis la première directive restante quand il
/// en manque une ; pour un pont, la première directive d'une autre famille, puis la seconde de `source` et `puits`
/// quand elles désignent le même nœud, la première directive restante quand il manque une directive, et le premier
/// `jour` dont le nom n'est celui d'aucune `substance`.
fn lire_directives(directives: &[Directive], grille: &Grille) -> Result<Demande, ErreurLancer> {
    let mut source: Option<(usize, usize)> = None; // (ligne, indice du nœud)
    let mut puits: Option<(usize, usize)> = None;
    let mut pas: Option<(u32, f64)> = None;
    let mut pas_ligne: Option<usize> = None;
    let mut murs: Vec<Mur> = Vec::new();
    let mut couts: Vec<CoutEtage> = Vec::new();
    let mut nourritures: Vec<(usize, usize)> = Vec::new(); // (ligne, indice du nœud)
    let mut debit_lu: Option<f64> = None;
    let mut loi_lue: Option<Loi> = None;
    let mut agent_lu: Option<AgentReglage> = None;
    let mut stimuli: Vec<Stimulus> = Vec::new();
    let mut pont: Option<(usize, Mur)> = None;
    let mut blob_lu: Option<(usize, BlobReglage)> = None;
    let mut substances: Vec<SubstanceDemande> = Vec::new();
    let mut jours: Vec<JourDemande> = Vec::new();
    let mut reseau = false;
    let mut pont_famille = false;
    let mut premiere_autre_famille: Option<usize> = None;
    let mut premiere_source_ou_puits: Option<usize> = None;
    let mut fautive: Option<usize> = None;
    for directive in directives {
        if matches!(directive.nom.as_str(), "source" | "puits") && premiere_source_ou_puits.is_none() {
            premiere_source_ou_puits = Some(directive.ligne);
        }
        if matches!(directive.nom.as_str(), "nourriture" | "debit" | "loi") {
            reseau = true;
        }
        if matches!(directive.nom.as_str(), "pont" | "blob" | "substance" | "jour") {
            pont_famille = true;
        }
        if matches!(directive.nom.as_str(), "nourriture" | "debit" | "loi" | "agent" | "stimulus")
            && premiere_autre_famille.is_none()
        {
            premiere_autre_famille = Some(directive.ligne);
        }
        let faute = match directive.nom.as_str() {
            "nourriture" => match noeud(directive, grille) {
                Some(indice)
                    if nourritures.len() < NOURRITURES_MAX && !nourritures.iter().any(|&(_, n)| n == indice) =>
                {
                    nourritures.push((directive.ligne, indice));
                    None
                }
                _ => Some(directive.ligne),
            },
            "debit" => {
                if debit_lu.is_some() {
                    Some(directive.ligne)
                } else {
                    match debit(directive) {
                        Some(valeur) => {
                            debit_lu = Some(valeur);
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "loi" => {
                if loi_lue.is_some() {
                    Some(directive.ligne)
                } else {
                    match loi(directive) {
                        Some(valeur) => {
                            loi_lue = Some(valeur);
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "source" => {
                if source.is_some() {
                    Some(directive.ligne)
                } else {
                    match noeud(directive, grille) {
                        Some(indice) => {
                            source = Some((directive.ligne, indice));
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "puits" => {
                if puits.is_some() {
                    Some(directive.ligne)
                } else {
                    match noeud(directive, grille) {
                        Some(indice) => {
                            puits = Some((directive.ligne, indice));
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "pas" => {
                if pas.is_some() {
                    Some(directive.ligne)
                } else {
                    match nombre_et_h(directive) {
                        Some(valeur) => {
                            pas = Some(valeur);
                            pas_ligne = Some(directive.ligne);
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "mur" => match mur(directive, grille) {
                Some(valeur) => {
                    murs.push(valeur);
                    None
                }
                None => Some(directive.ligne),
            },
            "cout_etage" => match cout_etage(directive, grille) {
                Some(valeur) if !couts.iter().any(|cout| cout.etage == valeur.etage) => {
                    couts.push(valeur);
                    None
                }
                _ => Some(directive.ligne),
            },
            "agent" => {
                if agent_lu.is_some() {
                    Some(directive.ligne)
                } else {
                    match agent(directive) {
                        Some(valeur) => {
                            agent_lu = Some(valeur);
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "stimulus" => match stimulus(directive, grille) {
                Some(valeur) if stimuli.len() < STIMULI_MAX => {
                    stimuli.push(valeur);
                    None
                }
                _ => Some(directive.ligne),
            },
            "pont" => {
                if pont.is_some() {
                    Some(directive.ligne)
                } else {
                    match mur(directive, grille) {
                        Some(valeur) => {
                            pont = Some((directive.ligne, valeur));
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "blob" => {
                if blob_lu.is_some() {
                    Some(directive.ligne)
                } else {
                    match blob(directive) {
                        Some(valeur) => {
                            blob_lu = Some((directive.ligne, valeur));
                            None
                        }
                        None => Some(directive.ligne),
                    }
                }
            }
            "substance" => match substance(directive) {
                Some(valeur)
                    if substances.len() < SUBSTANCES_MAX && !substances.iter().any(|s| s.nom == valeur.nom) =>
                {
                    substances.push(valeur);
                    None
                }
                _ => Some(directive.ligne),
            },
            "jour" => match jour(directive) {
                Some(valeur) if jours.len() < JOURS_MAX => {
                    jours.push(valeur);
                    None
                }
                _ => Some(directive.ligne),
            },
            _ => Some(directive.ligne),
        };
        if fautive.is_none() {
            fautive = faute;
        }
    }
    if let Some(ligne) = fautive {
        return Err(ErreurLancer::DirectiveInconnue(ligne));
    }

    if pont_famille {
        // Une directive d'une autre famille : la ligne de la première dans le fichier.
        if let Some(ligne) = premiere_autre_famille {
            return Err(ErreurLancer::DirectiveInconnue(ligne));
        }
        // Deux nœuds différents : la ligne de celle des deux directives qui vient en second.
        if let (Some((ligne_source, indice_source)), Some((ligne_puits, indice_puits))) = (source, puits)
            && indice_source == indice_puits
        {
            return Err(ErreurLancer::DirectiveInconnue(ligne_source.max(ligne_puits)));
        }
        // Il manque une directive, ou il n'y a aucun jour : la ligne de la première directive restante du fichier.
        let (
            Some((ligne_source, source)),
            Some((ligne_puits, puits)),
            Some((nombre, h)),
            Some(ligne_pas),
            Some((ligne_pont, pont)),
            Some((ligne_blob, blob)),
            false,
        ) = (source, puits, pas, pas_ligne, pont, blob_lu, jours.is_empty())
        else {
            let premiere = directives.first().expect("la liste des directives n'est pas vide");
            return Err(ErreurLancer::DirectiveInconnue(premiere.ligne));
        };
        // Un jour dont le nom n'est celui d'aucune substance : la ligne de ce jour.
        for jour in &jours {
            if let Some((nom, _)) = &jour.substance
                && !substances.iter().any(|s| &s.nom == nom)
            {
                return Err(ErreurLancer::DirectiveInconnue(jour.ligne));
            }
        }
        return Ok(Demande::Pont(PontDemande {
            source,
            ligne_source,
            puits,
            ligne_puits,
            nombre,
            h,
            ligne_pas,
            murs,
            couts,
            pont,
            ligne_pont,
            blob,
            ligne_blob,
            substances,
            jours,
        }));
    }

    if reseau {
        // Un réseau avec une `source` ou un `puits` : la ligne de la première des deux dans le fichier.
        if let Some(ligne) = premiere_source_ou_puits {
            return Err(ErreurLancer::DirectiveInconnue(ligne));
        }
        // Il manque `debit`, `loi`, `pas` ou des nourritures : la ligne de la première directive restante.
        let (Some(debit), Some(loi), Some((nombre, h)), true) = (debit_lu, loi_lue, pas, nourritures.len() >= 2) else {
            let premiere = directives.first().expect("la liste des directives n'est pas vide");
            return Err(ErreurLancer::DirectiveInconnue(premiere.ligne));
        };
        return Ok(Demande::Reseau(ReseauDemande {
            nourritures,
            debit,
            loi,
            nombre,
            h,
            murs,
            couts,
            agent: agent_lu,
            stimuli,
        }));
    }

    // Deux nœuds différents : la ligne de celle des deux directives qui vient en second.
    if let (Some((ligne_source, indice_source)), Some((ligne_puits, indice_puits))) = (source, puits)
        && indice_source == indice_puits
    {
        return Err(ErreurLancer::DirectiveInconnue(ligne_source.max(ligne_puits)));
    }

    // Il manque une directive : la ligne de la première directive restante du fichier.
    let (Some((ligne_source, source)), Some((ligne_puits, puits)), Some((nombre, h))) = (source, puits, pas) else {
        let premiere = directives.first().expect("la liste des directives n'est pas vide");
        return Err(ErreurLancer::DirectiveInconnue(premiere.ligne));
    };

    Ok(Demande::Tubes(TubesDemandes {
        source,
        ligne_source,
        puits,
        ligne_puits,
        nombre,
        h,
        murs,
        couts,
        agent: agent_lu,
        stimuli,
    }))
}

/// Le nœud d'une directive `source` ou `puits`, ou `None` si elle est fautive (arguments, forme ou bornes).
fn noeud(directive: &Directive, grille: &Grille) -> Option<usize> {
    if directive.args.len() != 3 {
        return None;
    }
    let (x, y, etage) = (directive.entier(0).ok()?, directive.entier(1).ok()?, directive.entier(2).ok()?);
    // Comparaison en `u64`, avant toute conversion.
    if x >= u64::from(grille.largeur) || y >= u64::from(grille.hauteur) || etage >= u64::from(grille.etages) {
        return None;
    }
    Some(grille.indice(x as u32, y as u32, etage as u32))
}

/// Le mur d'une directive `mur`, ou `None` si elle est fautive (arguments, forme ou bornes).
fn mur(directive: &Directive, grille: &Grille) -> Option<Mur> {
    if directive.args.len() != 5 {
        return None;
    }
    let x0 = directive.entier(0).ok()?;
    let y0 = directive.entier(1).ok()?;
    let x1 = directive.entier(2).ok()?;
    let y1 = directive.entier(3).ok()?;
    let etage = directive.entier(4).ok()?;
    // Comparaisons en `u64`, avant toute conversion.
    if x0 > x1
        || y0 > y1
        || x1 >= u64::from(grille.largeur)
        || y1 >= u64::from(grille.hauteur)
        || etage >= u64::from(grille.etages)
    {
        return None;
    }
    Some(Mur { x0: x0 as u32, y0: y0 as u32, x1: x1 as u32, y1: y1 as u32, etage: etage as u32 })
}

/// Le coût d'étage d'une directive `cout_etage`, ou `None` si elle est fautive (arguments, forme ou bornes).
fn cout_etage(directive: &Directive, grille: &Grille) -> Option<CoutEtage> {
    if directive.args.len() != 2 {
        return None;
    }
    let etage = directive.entier(0).ok()?;
    if etage >= u64::from(grille.etages) {
        return None;
    }
    let facteur = directive.flottant(1).ok()?;
    if !(FACTEUR_MIN..=FACTEUR_MAX).contains(&facteur) {
        return None;
    }
    Some(CoutEtage { etage: etage as u32, facteur })
}

/// Le nombre de pas et le pas de temps d'une directive `pas`, ou `None` si elle est fautive (arguments, forme ou
/// bornes).
fn nombre_et_h(directive: &Directive) -> Option<(u32, f64)> {
    if directive.args.len() != 2 {
        return None;
    }
    let nombre = directive.entier(0).ok()?;
    if nombre > 100_000 {
        return None;
    }
    let h = directive.flottant(1).ok()?;
    if h <= 0.0 || h >= 1.0 {
        return None;
    }
    Some((nombre as u32, h))
}

/// Le réglage d'une directive `agent`, ou `None` si elle est fautive (arguments, forme ou bornes ; bornes comprises).
fn agent(directive: &Directive) -> Option<AgentReglage> {
    if directive.args.len() != 4 {
        return None;
    }
    let alpha = directive.flottant(0).ok()?;
    let c0 = directive.flottant(1).ok()?;
    let kappa = directive.flottant(2).ok()?;
    let k = directive.flottant(3).ok()?;
    if !(0.0..=100.0).contains(&alpha)
        || !(0.001..=1000.0).contains(&c0)
        || !(0.0..=10.0).contains(&kappa)
        || !(0.0..=10.0).contains(&k)
    {
        return None;
    }
    Some(AgentReglage { alpha, c0, kappa, k })
}

/// Un stimulus d'une directive `stimulus`, ou `None` si elle est fautive (arguments, forme ou bornes ; bornes
/// comprises).
fn stimulus(directive: &Directive, grille: &Grille) -> Option<Stimulus> {
    if directive.args.len() != 6 {
        return None;
    }
    let x = directive.entier(0).ok()?;
    let y = directive.entier(1).ok()?;
    let etage = directive.entier(2).ok()?;
    if x >= u64::from(grille.largeur) || y >= u64::from(grille.hauteur) || etage >= u64::from(grille.etages) {
        return None;
    }
    let debit = directive.flottant(3).ok()?;
    if !(debit > 0.0 && debit <= 100.0) {
        return None;
    }
    let debut = directive.entier(4).ok()?;
    let fin = directive.entier(5).ok()?;
    if !(debut < fin && fin <= 100_000) {
        return None;
    }
    Some(Stimulus {
        ligne: directive.ligne,
        indice: grille.indice(x as u32, y as u32, etage as u32),
        debit,
        debut: debut as u32,
        fin: fin as u32,
    })
}

/// Un nom de substance : de 1 à 16 lettres minuscules ASCII, autre que `gelose`.
fn nom_valide(nom: &str) -> bool {
    !nom.is_empty() && nom.len() <= 16 && nom != "gelose" && nom.bytes().all(|octet| octet.is_ascii_lowercase())
}

/// Le réglage d'un blob d'une directive `blob`, ou `None` si elle est fautive (arguments, forme ou bornes ; bornes
/// comprises).
fn blob(directive: &Directive) -> Option<BlobReglage> {
    if directive.args.len() != 2 {
        return None;
    }
    let cases = directive.entier(0).ok()?;
    if !(2..=65536).contains(&cases) {
        return None;
    }
    let debit = directive.flottant(1).ok()?;
    if !(debit > 0.0 && debit <= 100.0) {
        return None;
    }
    Some(BlobReglage { cases: cases as usize, debit })
}

/// Une substance d'une directive `substance`, ou `None` si elle est fautive (arguments, nom, forme ou bornes ; bornes
/// comprises).
fn substance(directive: &Directive) -> Option<SubstanceDemande> {
    if directive.args.len() != 4 {
        return None;
    }
    let nom = &directive.args[0];
    if !nom_valide(nom) {
        return None;
    }
    let aversion = directive.flottant(1).ok()?;
    let absorption = directive.flottant(2).ok()?;
    let perte = directive.flottant(3).ok()?;
    if !(0.0..=0.99).contains(&aversion) || !(0.0..=100.0).contains(&absorption) || !(0.0..=10.0).contains(&perte) {
        return None;
    }
    Some(SubstanceDemande {
        ligne: directive.ligne,
        nom: nom.clone(),
        substance: SubstancePont { aversion, absorption, perte },
    })
}

/// Un jour d'une directive `jour`, ou `None` si elle est fautive (arguments, nom, forme ou bornes ; bornes comprises).
fn jour(directive: &Directive) -> Option<JourDemande> {
    if directive.args.len() == 1 && directive.args[0] == "gelose" {
        return Some(JourDemande { ligne: directive.ligne, substance: None });
    }
    if directive.args.len() != 2 {
        return None;
    }
    let nom = &directive.args[0];
    if !nom_valide(nom) {
        return None;
    }
    let concentration = directive.flottant(1).ok()?;
    if !(concentration > 0.0 && concentration <= 1.0) {
        return None;
    }
    Some(JourDemande { ligne: directive.ligne, substance: Some((nom.clone(), concentration)) })
}

/// La ligne de la première directive restante du fichier (voir « Les erreurs » dans la documentation du module).
fn premiere_ligne(scenario: &Scenario) -> usize {
    scenario.directives.first().expect("un scénario lancé a au moins une directive restante").ligne
}

/// Place les stimuli sur les nœuds du plan ; le premier stimulus hors du plan rend sa propre ligne (voir « Les
/// erreurs » dans la documentation du module).
fn placer_stimuli(plan: &Plan, stimuli: &[Stimulus]) -> Result<Vec<StimPlan>, ErreurLancer> {
    let mut places = Vec::with_capacity(stimuli.len());
    for stimulus in stimuli {
        match plan.noeuds[stimulus.indice] {
            Some(noeud) => {
                places.push(StimPlan { noeud, debit: stimulus.debit, debut: stimulus.debut, fin: stimulus.fin })
            }
            None => return Err(ErreurLancer::DirectiveInconnue(stimulus.ligne)),
        }
    }
    Ok(places)
}

/// La référence de l'agent pour l'aperçu : la plus grande concentration finale (comparaisons `>` à partir de `0.0`) si
/// elle est `> 0.0`, sinon `1.0` (voir « L'aperçu avec agent » dans la documentation du module).
fn reference_agent(concentrations: &[f64]) -> f64 {
    let mut max = 0.0;
    for &concentration in concentrations {
        if concentration > max {
            max = concentration;
        }
    }
    if max > 0.0 { max } else { 1.0 }
}

/// Les apports d'agent du pas `t` : les stimuli tels que `debut <= t < fin`, dans l'ordre du fichier.
fn apports(stimuli: &[StimPlan], t: u32) -> Vec<(usize, f64)> {
    stimuli
        .iter()
        .filter(|stimulus| stimulus.debut <= t && t < stimulus.fin)
        .map(|stimulus| (stimulus.noeud, stimulus.debit))
        .collect()
}

// Étape 5 : le déroulé pas à pas

/// Ce qu'un pont garde en plus de son protocole pour écrire son état et ses mesures.
struct PontMoteur {
    protocole: Protocole,
    /// Les substances, dans l'ordre du fichier.
    substances: Vec<SubstancePont>,
    /// Les noms des substances, dans l'ordre du fichier.
    noms: Vec<String>,
    /// Ce que porte le pont chaque jour (`None` : de la gélose).
    jours: Vec<Option<Repulsif>>,
    reglage: Reglage,
    pas_par_jour: u32,
}

/// Ce que simule un déroulé : rien (la grille seule), des tubes, un réseau, l'un des deux avec un agent, ou un pont.
enum Moteur {
    /// La grille seule : zéro pas.
    Grille,
    /// Des tubes entre la source et le puits (`nourritures()[0]` et `nourritures()[1]`), au débit 1.
    Tubes(Tubes),
    /// Un réseau entre ses nourritures, sa paire tirée à chaque pas.
    Reseau { reseau: Reseau, debit: f64, loi: Loi },
    /// Des tubes (`reseau == false`, débit 1, loi linéaire) ou un réseau, avec l'agent de la directive `agent` et les
    /// stimuli placés sur le plan.
    Memoire { memoire: Memoire, reseau: bool, debit: f64, loi: Loi, reglage: AgentReglage, stimuli: Vec<StimPlan> },
    /// Un pont jour après jour, son protocole et ce qu'il faut pour écrire son état et ses mesures.
    Pont(Box<PontMoteur>),
}

/// La ligne de mesures du jour fini de rang `indice` (voir « Les mesures d'un pont » dans la documentation du module).
fn ligne_journee(moteur: &PontMoteur, indice: usize) -> String {
    let journee = &moteur.protocole.journees()[indice];
    let (nom, concentration) = match moteur.jours[indice] {
        Some(repulsif) => (moteur.noms[repulsif.substance].as_str(), repulsif.concentration),
        None => ("gelose", 0.0),
    };
    let mut ligne = format!("{},{nom},{concentration:.6},", indice + 1);
    if let Some(entree) = journee.entree {
        ligne.push_str(&entree.to_string());
    }
    ligne.push(',');
    if let Some(traversee) = journee.traversee() {
        ligne.push_str(&traversee.to_string());
    }
    for &teneur in &journee.teneurs {
        ligne.push_str(&format!(",{teneur:.9}"));
    }
    ligne.push('\n');
    ligne
}

/// Un lancer joué pas à pas (voir « Le déroulé pas à pas » dans la documentation du module) : le même calcul que
/// [`lancer`], arrêté entre deux pas pour qu'on le regarde.
pub struct Deroule {
    grille: Grille,
    graphe: Graphe,
    murs: Vec<Mur>,
    nourritures: Vec<usize>,
    nombre: u32,
    h: f64,
    temps: u32,
    alea: Alea,
    mesures: String,
    moteur: Moteur,
    dernier: Option<(usize, usize, crate::tubes::Etat)>,
    arret: Option<ErreurLancer>,
}

impl Deroule {
    /// Prépare le lancer de ce scénario avec cette graine, sans jouer aucun pas (voir « Le déroulé pas à pas »).
    ///
    /// # Erreurs
    ///
    /// Celles de [`lancer`] avant le premier pas : `ErreurLancer::DirectiveInconnue(ligne)` (voir « Les erreurs »).
    pub fn new(scenario: &Scenario, graine: u64) -> Result<Deroule, ErreurLancer> {
        let grille = scenario.grille;

        // Sans aucune directive restante, c'est l'étape 0 : la grille seule, rien à simuler.
        if scenario.directives.is_empty() {
            let graphe = grille.graphe().expect("la grille d'un scénario lu donne toujours un graphe");
            let mesures = format!(
                "temps,noeuds,aretes,longueur\n0,{},{},{:.6}\n",
                graphe.nb_noeuds(),
                graphe.nb_aretes(),
                graphe.longueur_totale()
            );
            return Ok(Deroule {
                grille,
                graphe,
                murs: Vec::new(),
                nourritures: Vec::new(),
                nombre: 0,
                h: 0.0,
                temps: 0,
                alea: Alea::new(graine),
                mesures,
                moteur: Moteur::Grille,
                dernier: None,
                arret: None,
            });
        }

        // Les directives des tubes ou celles d'un réseau, vérifiées avant tout calcul.
        match lire_directives(&scenario.directives, &grille)? {
            Demande::Tubes(demande) => {
                // Le graphe du plan : les murs retirés, la composante du puits gardée, les coûts d'étage appliqués.
                let plan = construire(&grille, &demande.murs, &demande.couts, demande.source, demande.puits).map_err(
                    |erreur| match erreur {
                        ErreurLabyrinthe::PuitsMure => ErreurLancer::DirectiveInconnue(demande.ligne_puits),
                        _ => ErreurLancer::DirectiveInconnue(demande.ligne_source),
                    },
                )?;
                // La mémoire : un `stimulus` sans `agent` (après les erreurs du plan), puis un `stimulus` hors du plan.
                if !demande.stimuli.is_empty() && demande.agent.is_none() {
                    return Err(ErreurLancer::DirectiveInconnue(premiere_ligne(scenario)));
                }
                let stimuli = placer_stimuli(&plan, &demande.stimuli)?;
                let nourritures = vec![plan.source, plan.puits];
                let graphe = plan.graphe;

                let mut alea = Alea::new(graine);
                let (moteur, entete) = match demande.agent {
                    Some(reglage) => (
                        Moteur::Memoire {
                            memoire: Memoire::au_hasard(&graphe, &mut alea),
                            reseau: false,
                            debit: 1.0,
                            loi: Loi::Lineaire,
                            reglage,
                            stimuli,
                        },
                        "temps,pression,vifs,longueur,masse\n",
                    ),
                    None => (Moteur::Tubes(Tubes::au_hasard(&graphe, &mut alea)), "temps,pression,vifs,longueur\n"),
                };
                Ok(Deroule {
                    grille,
                    graphe,
                    murs: demande.murs,
                    nourritures,
                    nombre: demande.nombre,
                    h: demande.h,
                    temps: 0,
                    alea,
                    mesures: String::from(entete),
                    moteur,
                    dernier: None,
                    arret: None,
                })
            }
            Demande::Reseau(demande) => {
                // Le graphe du plan, construit entre la 1re et la 2e nourriture.
                let (premiere, deuxieme) = (demande.nourritures[0], demande.nourritures[1]);
                let plan =
                    construire(&grille, &demande.murs, &demande.couts, premiere.1, deuxieme.1).map_err(|erreur| {
                        match erreur {
                            ErreurLabyrinthe::PuitsMure => ErreurLancer::DirectiveInconnue(deuxieme.0),
                            _ => ErreurLancer::DirectiveInconnue(premiere.0),
                        }
                    })?;
                // Les autres nourritures : la première qui n'est pas un nœud du plan rend sa propre ligne.
                let mut du_plan: Vec<usize> = Vec::with_capacity(demande.nourritures.len());
                for &(ligne, indice) in &demande.nourritures {
                    match plan.noeuds[indice] {
                        Some(noeud) => du_plan.push(noeud),
                        None => return Err(ErreurLancer::DirectiveInconnue(ligne)),
                    }
                }
                // La mémoire : un `stimulus` sans `agent` (après les erreurs du plan et des nourritures), puis un
                // `stimulus` hors du plan.
                if !demande.stimuli.is_empty() && demande.agent.is_none() {
                    return Err(ErreurLancer::DirectiveInconnue(premiere_ligne(scenario)));
                }
                let stimuli = placer_stimuli(&plan, &demande.stimuli)?;
                let graphe = plan.graphe;

                let mut alea = Alea::new(graine);
                let (moteur, entete) = match demande.agent {
                    Some(reglage) => (
                        Moteur::Memoire {
                            memoire: Memoire::au_hasard(&graphe, &mut alea),
                            reseau: true,
                            debit: demande.debit,
                            loi: demande.loi,
                            reglage,
                            stimuli,
                        },
                        "temps,source,puits,pression,vifs,longueur,masse\n",
                    ),
                    None => (
                        Moteur::Reseau {
                            reseau: Reseau::au_hasard(&graphe, &mut alea, du_plan.clone(), demande.debit, demande.loi)
                                .expect("les nourritures et le débit d'un plan vérifié sont valides"),
                            debit: demande.debit,
                            loi: demande.loi,
                        },
                        "temps,source,puits,pression,vifs,longueur\n",
                    ),
                };
                Ok(Deroule {
                    grille,
                    graphe,
                    murs: demande.murs,
                    nourritures: du_plan,
                    nombre: demande.nombre,
                    h: demande.h,
                    temps: 0,
                    alea,
                    mesures: String::from(entete),
                    moteur,
                    dernier: None,
                    arret: None,
                })
            }
            Demande::Pont(demande) => {
                // Le graphe du plan, construit entre la source et le puits.
                let plan = construire(&grille, &demande.murs, &demande.couts, demande.source, demande.puits).map_err(
                    |erreur| match erreur {
                        ErreurLabyrinthe::PuitsMure => ErreurLancer::DirectiveInconnue(demande.ligne_puits),
                        _ => ErreurLancer::DirectiveInconnue(demande.ligne_source),
                    },
                )?;
                let Plan { graphe, source: depart, puits: arrivee, .. } = plan;
                // Une case du plan est sur le pont si elle est dans le rectangle, au bon étage.
                let rect = demande.pont;
                let mut sur_le_pont = vec![false; graphe.nb_noeuds()];
                for (indice, noeud) in graphe.noeuds().iter().enumerate() {
                    let (x, y) = (i64::from(noeud.x), i64::from(noeud.y));
                    if noeud.etage == rect.etage
                        && x >= i64::from(rect.x0)
                        && x <= i64::from(rect.x1)
                        && y >= i64::from(rect.y0)
                        && y <= i64::from(rect.y1)
                    {
                        sur_le_pont[indice] = true;
                    }
                }
                let arene = Arene::new(graphe.clone(), sur_le_pont, depart, arrivee)
                    .map_err(|_| ErreurLancer::DirectiveInconnue(demande.ligne_pont))?;
                let noms: Vec<String> = demande.substances.iter().map(|s| s.nom.clone()).collect();
                let substances: Vec<SubstancePont> = demande.substances.iter().map(|s| s.substance).collect();
                let jours: Vec<Option<Repulsif>> = demande
                    .jours
                    .iter()
                    .map(|jour| {
                        let Some((nom, concentration)) = &jour.substance else {
                            return None;
                        };
                        let substance = demande
                            .substances
                            .iter()
                            .position(|s| &s.nom == nom)
                            .expect("le nom d'un jour a été vérifié parmi les substances");
                        Some(Repulsif { substance, concentration: *concentration })
                    })
                    .collect();
                let reglage = Reglage { cases: demande.blob.cases, debit: demande.blob.debit, h: demande.h };
                let pas_par_jour = demande.nombre;
                let protocole = Protocole::new(arene, reglage, substances.clone(), jours.clone(), pas_par_jour)
                    .map_err(|erreur| match erreur {
                        ErreurPont::Substance(i) => ErreurLancer::DirectiveInconnue(demande.substances[i].ligne),
                        ErreurPont::Jours => ErreurLancer::DirectiveInconnue(demande.ligne_pas),
                        _ => ErreurLancer::DirectiveInconnue(demande.ligne_blob),
                    })?;
                let mut mesures = String::from("jour,pont,concentration,entree,traversee");
                for nom in &noms {
                    mesures.push_str(",teneur_");
                    mesures.push_str(nom);
                }
                mesures.push('\n');
                let nombre = protocole.nombre();
                Ok(Deroule {
                    grille,
                    graphe,
                    murs: demande.murs,
                    nourritures: vec![depart, arrivee],
                    nombre,
                    h: demande.h,
                    temps: 0,
                    alea: Alea::new(graine),
                    mesures,
                    moteur: Moteur::Pont(Box::new(PontMoteur {
                        protocole,
                        substances,
                        noms,
                        jours,
                        reglage,
                        pas_par_jour,
                    })),
                    dernier: None,
                    arret: None,
                })
            }
        }
    }

    /// Joue un pas (voir « Le déroulé pas à pas ») : `Ok(true)` s'il a été joué, `Ok(false)` si le déroulé était déjà
    /// au bout (rien n'a changé).
    ///
    /// # Erreurs
    ///
    /// `ErreurLancer::Calcul(t)` si le pas `t` échoue : tout reste celui d'avant ce pas (le générateur compris), et
    /// chaque appel suivant rend la même erreur.
    pub fn avancer(&mut self) -> Result<bool, ErreurLancer> {
        if let Some(erreur) = self.arret {
            return Err(erreur);
        }
        let t = self.temps;
        if t >= self.nombre {
            return Ok(false);
        }
        let echec = ErreurLancer::Calcul(t);
        let h = self.h;
        let graphe = &self.graphe;
        let (ligne, pas) = match &mut self.moteur {
            Moteur::Grille => return Ok(false),
            Moteur::Tubes(tubes) => {
                // La ligne `t` décrit l'état juste avant le pas `t` ; sa pression est celle que ce pas calcule.
                let (vifs, longueur) = tubes_vifs(graphe, tubes.conductivites(), 0.5);
                let (source, puits) = (self.nourritures[0], self.nourritures[1]);
                let etat = tubes.avancer(graphe, source, puits, 1.0, h).map_err(|_| echec);
                match etat {
                    Ok(etat) => {
                        let pression = etat.pressions[source];
                        (format!("{t},{pression:.9},{vifs},{longueur:.6}\n"), Some((source, puits, etat)))
                    }
                    Err(erreur) => {
                        self.arret = Some(erreur);
                        return Err(erreur);
                    }
                }
            }
            Moteur::Reseau { reseau, .. } => {
                // La ligne `t` décrit les conductivités juste avant le pas `t`.
                let (vifs, longueur) = tubes_vifs(graphe, reseau.conductivites(), SEUIL_VIF);
                // `Reseau::avancer` ne touche à `alea` que si le pas réussit.
                match reseau.avancer(graphe, &mut self.alea, h) {
                    Ok(pas) => {
                        let nourritures = &self.nourritures;
                        let rang = |noeud: usize| nourritures.iter().position(|&n| n == noeud).expect("une nourriture");
                        let (i, j) = (rang(pas.source), rang(pas.puits));
                        let pression = pas.etat.pressions[pas.source];
                        (
                            format!("{t},{i},{j},{pression:.9},{vifs},{longueur:.6}\n"),
                            Some((pas.source, pas.puits, pas.etat)),
                        )
                    }
                    Err(_) => {
                        self.arret = Some(echec);
                        return Err(echec);
                    }
                }
            }
            Moteur::Memoire { memoire, reseau, debit, loi, reglage, stimuli } => {
                let couplage = Couplage { force: reglage.alpha, saturation: reglage.c0 };
                let transport = Transport { diffusion: reglage.kappa, perte: reglage.k };
                let seuil = if *reseau { SEUIL_VIF } else { 0.5 };
                // La ligne `t` décrit l'état juste avant le pas `t`.
                let (vifs, longueur) = tubes_vifs(graphe, memoire.conductivites(), seuil);
                let masse = memoire.agent().masse();
                // Un réseau tire sa paire avant `avancer`, sur une copie : recopiée seulement si le pas réussit.
                let mut copie = self.alea.clone();
                let (i, j) = if *reseau { tirer_paire(&mut copie, self.nourritures.len()) } else { (0, 1) };
                let (source, puits) = (self.nourritures[i], self.nourritures[j]);
                let resultat = memoire.avancer(
                    graphe,
                    source,
                    puits,
                    *debit,
                    *loi,
                    &couplage,
                    &transport,
                    &apports(stimuli, t),
                    h,
                );
                match resultat {
                    Ok(pas) => {
                        self.alea = copie;
                        let pression = pas.etat.pressions[source];
                        let ligne = if *reseau {
                            format!("{t},{i},{j},{pression:.9},{vifs},{longueur:.6},{masse:.9}\n")
                        } else {
                            format!("{t},{pression:.9},{vifs},{longueur:.6},{masse:.9}\n")
                        };
                        (ligne, Some((source, puits, pas.etat)))
                    }
                    Err(_) => {
                        self.arret = Some(echec);
                        return Err(echec);
                    }
                }
            }
            Moteur::Pont(moteur) => {
                // La ligne d'un jour s'écrit après son dernier pas.
                let avant = moteur.protocole.journees().len();
                if !moteur.protocole.avancer() {
                    return Ok(false);
                }
                let apres = moteur.protocole.journees().len();
                let ligne = if apres > avant { ligne_journee(moteur, apres - 1) } else { String::new() };
                (ligne, None)
            }
        };
        self.mesures.push_str(&ligne);
        if let Some(pas) = pas {
            self.dernier = Some(pas);
        }
        self.temps = t + 1;
        Ok(true)
    }

    /// Le nombre de pas déjà joués, de 0 à [`Deroule::nombre`].
    pub fn temps(&self) -> u32 {
        self.temps
    }

    /// Le nombre de pas du scénario (0 pour la grille seule).
    pub fn nombre(&self) -> u32 {
        self.nombre
    }

    /// La grille du scénario.
    pub fn grille(&self) -> &Grille {
        &self.grille
    }

    /// Le graphe du plan (pour la grille seule : `grille.graphe()`).
    pub fn graphe(&self) -> &Graphe {
        &self.graphe
    }

    /// Les murs du scénario, dans l'ordre du fichier.
    pub fn murs(&self) -> &[Mur] {
        &self.murs
    }

    /// Les nourritures, des indices de nœud du plan : `[source, puits]` pour des tubes ou un pont, par rang pour un
    /// réseau, rien pour la grille seule.
    pub fn nourritures(&self) -> &[usize] {
        &self.nourritures
    }

    /// Le protocole d'un pont, à son pas actuel ; `None` pour les autres familles.
    pub fn protocole(&self) -> Option<&Protocole> {
        match &self.moteur {
            Moteur::Pont(moteur) => Some(&moteur.protocole),
            _ => None,
        }
    }

    /// Les conductivités actuelles, une par arête du plan (vide pour la grille seule et pour un pont).
    pub fn conductivites(&self) -> &[f64] {
        match &self.moteur {
            Moteur::Grille => &[],
            Moteur::Tubes(tubes) => tubes.conductivites(),
            Moteur::Reseau { reseau, .. } => reseau.conductivites(),
            Moteur::Memoire { memoire, .. } => memoire.conductivites(),
            Moteur::Pont(_) => &[],
        }
    }

    /// Les concentrations actuelles de l'agent, une par nœud du plan ; `None` sans agent.
    pub fn concentrations(&self) -> Option<&[f64]> {
        match &self.moteur {
            Moteur::Memoire { memoire, .. } => Some(memoire.agent().concentrations()),
            _ => None,
        }
    }

    /// Le dernier pas joué : sa source, son puits et son `Etat` (pressions et flux calculés avec les conductivités
    /// d'avant le pas) ; `None` avant le premier pas, et toujours `None` pour un pont.
    pub fn dernier_pas(&self) -> Option<(usize, usize, &crate::tubes::Etat)> {
        self.dernier.as_ref().map(|(source, puits, etat)| (*source, *puits, etat))
    }

    /// `Some(ErreurLancer::Calcul(t))` une fois le déroulé arrêté par le pas `t`, sinon `None`.
    pub fn arret(&self) -> Option<ErreurLancer> {
        self.arret
    }

    /// L'empreinte de l'état actuel : 64 chiffres hexadécimaux minuscules (voir « Le déroulé pas à pas »).
    pub fn empreinte(&self) -> String {
        let mut octets = Vec::new();
        match &self.moteur {
            Moteur::Grille => {
                octets.extend_from_slice(b"PHYSAR00");
                octets.extend_from_slice(&self.graphe.octets());
            }
            Moteur::Tubes(tubes) => {
                octets.extend_from_slice(b"PHYSAR01");
                octets.extend_from_slice(&self.graphe.octets());
                octets.extend_from_slice(&(self.nourritures[0] as u32).to_le_bytes());
                octets.extend_from_slice(&(self.nourritures[1] as u32).to_le_bytes());
                octets.extend_from_slice(&self.nombre.to_le_bytes());
                octets.extend_from_slice(&self.h.to_bits().to_le_bytes());
                for &conductivite in tubes.conductivites() {
                    octets.extend_from_slice(&conductivite.to_bits().to_le_bytes());
                }
            }
            Moteur::Reseau { reseau, debit, loi } => {
                octets.extend_from_slice(b"PHYSAR02");
                octets.extend_from_slice(&self.graphe.octets());
                octets.extend_from_slice(&(self.nourritures.len() as u32).to_le_bytes());
                for &noeud in &self.nourritures {
                    octets.extend_from_slice(&(noeud as u32).to_le_bytes());
                }
                octets.extend_from_slice(&debit.to_bits().to_le_bytes());
                octets.push(match loi {
                    Loi::Lineaire => 0,
                    Loi::Sigmoide => 1,
                });
                octets.extend_from_slice(&self.nombre.to_le_bytes());
                octets.extend_from_slice(&self.h.to_bits().to_le_bytes());
                for &conductivite in reseau.conductivites() {
                    octets.extend_from_slice(&conductivite.to_bits().to_le_bytes());
                }
            }
            Moteur::Memoire { memoire, reseau, debit, loi, reglage, stimuli } => {
                octets.extend_from_slice(b"PHYSAR03");
                octets.extend_from_slice(&self.graphe.octets());
                octets.push(u8::from(*reseau)); // la famille : 0 pour des tubes, 1 pour un réseau
                octets.extend_from_slice(&(self.nourritures.len() as u32).to_le_bytes());
                for &noeud in &self.nourritures {
                    octets.extend_from_slice(&(noeud as u32).to_le_bytes());
                }
                octets.extend_from_slice(&debit.to_bits().to_le_bytes());
                octets.push(match loi {
                    Loi::Lineaire => 0,
                    Loi::Sigmoide => 1,
                });
                octets.extend_from_slice(&self.nombre.to_le_bytes());
                octets.extend_from_slice(&self.h.to_bits().to_le_bytes());
                for valeur in [reglage.alpha, reglage.c0, reglage.kappa, reglage.k] {
                    octets.extend_from_slice(&valeur.to_bits().to_le_bytes());
                }
                octets.extend_from_slice(&(stimuli.len() as u32).to_le_bytes());
                for stimulus in stimuli {
                    octets.extend_from_slice(&(stimulus.noeud as u32).to_le_bytes());
                    octets.extend_from_slice(&stimulus.debit.to_bits().to_le_bytes());
                    octets.extend_from_slice(&stimulus.debut.to_le_bytes());
                    octets.extend_from_slice(&stimulus.fin.to_le_bytes());
                }
                for &conductivite in memoire.conductivites() {
                    octets.extend_from_slice(&conductivite.to_bits().to_le_bytes());
                }
                for &concentration in memoire.agent().concentrations() {
                    octets.extend_from_slice(&concentration.to_bits().to_le_bytes());
                }
            }
            Moteur::Pont(moteur) => {
                octets.extend_from_slice(b"PHYSAR04");
                octets.extend_from_slice(&self.graphe.octets());
                octets.extend_from_slice(&(self.nourritures[0] as u32).to_le_bytes());
                octets.extend_from_slice(&(self.nourritures[1] as u32).to_le_bytes());
                let cases_pont: Vec<usize> = moteur
                    .protocole
                    .arene()
                    .pont()
                    .iter()
                    .enumerate()
                    .filter_map(|(indice, &sur_le_pont)| sur_le_pont.then_some(indice))
                    .collect();
                octets.extend_from_slice(&(cases_pont.len() as u32).to_le_bytes());
                for &indice in &cases_pont {
                    octets.extend_from_slice(&(indice as u32).to_le_bytes());
                }
                octets.extend_from_slice(&(moteur.reglage.cases as u32).to_le_bytes());
                octets.extend_from_slice(&moteur.reglage.debit.to_bits().to_le_bytes());
                octets.extend_from_slice(&moteur.pas_par_jour.to_le_bytes());
                octets.extend_from_slice(&moteur.reglage.h.to_bits().to_le_bytes());
                octets.extend_from_slice(&(moteur.substances.len() as u32).to_le_bytes());
                for substance in &moteur.substances {
                    for valeur in [substance.aversion, substance.absorption, substance.perte] {
                        octets.extend_from_slice(&valeur.to_bits().to_le_bytes());
                    }
                }
                octets.extend_from_slice(&(moteur.jours.len() as u32).to_le_bytes());
                for jour in &moteur.jours {
                    match jour {
                        Some(repulsif) => {
                            octets.extend_from_slice(&(repulsif.substance as u32).to_le_bytes());
                            octets.extend_from_slice(&repulsif.concentration.to_bits().to_le_bytes());
                        }
                        None => {
                            octets.extend_from_slice(&u32::MAX.to_le_bytes());
                            octets.extend_from_slice(&0.0_f64.to_bits().to_le_bytes());
                        }
                    }
                }
                let journees = moteur.protocole.journees();
                octets.extend_from_slice(&(journees.len() as u32).to_le_bytes());
                for journee in journees {
                    octets.extend_from_slice(&journee.entree.unwrap_or(u32::MAX).to_le_bytes());
                    octets.extend_from_slice(&journee.sortie.unwrap_or(u32::MAX).to_le_bytes());
                    for &teneur in &journee.teneurs {
                        octets.extend_from_slice(&teneur.to_bits().to_le_bytes());
                    }
                }
                let passage = moteur.protocole.passage();
                let etat = passage.journee();
                octets.extend_from_slice(&passage.temps().to_le_bytes());
                octets.extend_from_slice(&passage.avance().to_bits().to_le_bytes());
                octets.extend_from_slice(&etat.entree.unwrap_or(u32::MAX).to_le_bytes());
                octets.extend_from_slice(&etat.sortie.unwrap_or(u32::MAX).to_le_bytes());
                for &case in passage.cases() {
                    octets.extend_from_slice(&(case as u32).to_le_bytes());
                }
                for &teneur in passage.teneurs() {
                    octets.extend_from_slice(&teneur.to_bits().to_le_bytes());
                }
            }
        }
        octets.extend_from_slice(&self.alea.octets());
        sha256_hex(&octets)
    }

    /// La sortie de [`lancer`] quand le déroulé est au bout (`temps() == nombre()`, sans arrêt) ; sinon `None`.
    pub fn sortie(&self) -> Option<Sortie> {
        if self.arret.is_some() || self.temps < self.nombre {
            return None;
        }
        // L'aperçu : l'échelle `512 / TL` ramenée entre 1 et 8 (division entière).
        let graphe = &self.graphe;
        let (tl, _th) = treillis(graphe);
        let echelle = (512 / tl).clamp(1, 8);
        let image = match &self.moteur {
            Moteur::Grille => apercu_graphe(graphe, echelle),
            Moteur::Tubes(tubes) => apercu_tubes(graphe, tubes.conductivites(), 1.0, echelle),
            Moteur::Reseau { reseau, debit, loi } => {
                apercu_reseau(graphe, reseau.conductivites(), &self.nourritures, loi.valeur(*debit), echelle)
            }
            Moteur::Memoire { memoire, reseau, debit, loi, .. } => {
                let reference_tubes = if *reseau { loi.valeur(*debit) } else { 1.0 };
                let concentrations = memoire.agent().concentrations();
                let reference = reference_agent(concentrations);
                apercu_souvenir(graphe, memoire.conductivites(), concentrations, reference_tubes, reference, echelle)
            }
            Moteur::Pont(moteur) => moteur.protocole.apercu(echelle),
        };
        let apercu = ecrire_png(image.largeur, image.hauteur, &image.rvb);
        Some(Sortie { empreinte: self.empreinte(), mesures: self.mesures.clone(), apercu })
    }
}
