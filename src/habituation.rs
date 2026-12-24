//! Le pont à franchir, la substance absorbée et l'aversion qui s'adoucit : le blob s'habitue (étape 3).
//!
//! Chaque jour, un blob posé sur sa nourriture doit passer un pont pour en atteindre une autre. Si le pont porte une
//! substance qu'il évite (du sel, de la quinine), il avance plus lentement. En passant, il en absorbe un peu, et **ce
//! qu'il en porte adoucit son aversion** : le lendemain il passe plus vite. S'il n'en rencontre plus, il la rejette et
//! redevient averse. Ce module simule un jour ([`Passage`]) et une suite de jours ([`Protocole`]). Ce que les tests
//! d'acceptation prouvent est dans `references/etape-3-valeurs.md` (identifiants `V-ARE-xx`, `V-PAS-xx`, `V-PRO-xx`,
//! `V-CRI-xx`, `V-PLA-xx`).
//!
//! # D'où cela vient, et ce qui est à nous
//!
//! - **L'expérience** : Boisseau, Vogel et Dussutour (Proc. R. Soc. B 283, 20160446, 2016 : quinine et caféine), puis
//!   Vogel et Dussutour (Proc. R. Soc. B 283, 20162382, 2016 : sel). Un pont de gélose de 13 mm, un passage par jour :
//!   cinq jours avec la substance, un test, deux jours de gélose simple, un dernier test.
//! - **Le mécanisme** : Boussard, Delescluse, Pérez-Escudero et Dussutour (Phil. Trans. R. Soc. B 374, 20180368, 2019).
//!   Le blob absorbe du sodium pendant l'entraînement et en rejette pendant le repos ; plus il en contient, moins il
//!   est averse ; forcé d'en absorber, un blob jamais entraîné devient moins averse. Les auteurs parlent d'une
//!   « mémoire qui circule » (« circulating memory »).
//! - **Ce qui est à nous** : la mise en équations. Un blob fait de cases qui se déplacent une à une ; l'aversion qui
//!   freine l'avance ; la forme `1 / (1 + teneur)` de l'adoucissement ; l'absorption proportionnelle au nombre de cases
//!   posées sur le pont ; une perte linéaire ; **une seule teneur pour tout le blob** (on suppose que le va-et-vient du
//!   cytoplasme la mélange).
//! - **Ce qui existe déjà** : Nishi, Tero, Nishigami et Nakagaki (prépublication bioRxiv, 2025,
//!   doi:10.1101/2025.09.15.675989) donnent un modèle à deux compartiments (l'avant et l'arrière) de la même
//!   expérience ; sa mémoire est un produit interne du blob, pas le répulsif absorbé. Rien n'en est repris ici.
//! - **Les tubes n'y sont pas.** Le débit est imposé, comme aux étapes 1 et 2 : ni l'épaisseur des tubes ni la forme du
//!   réseau ne changeraient un temps de passage. Ce module ne s'en sert donc pas.
//!
//! # Les unités
//!
//! Une case vaut un millimètre le long du pont. Une unité de temps vaut dix minutes : au débit 1, le blob avance d'une
//! case par unité de temps (à l'arrondi d'un pas près : dix fois `0.1` font un peu moins que 1) et passe 13 cases de
//! gélose en 130 minutes. Avec `h = 0.1`, un pas vaut une minute. Une avance de 1 fait une case, quels que soient la
//! longueur et le coût de l'arête franchie (une diagonale, un lien entre étages) : les coûts ne servent qu'à choisir le
//! chemin. La teneur se compte dans l'unité qui divise l'aversion par deux ; la concentration du pont, en fraction de
//! celle de l'article.
//!
//! # L'arène
//!
//! Une [`Arene`] est un [`Graphe`] (ses nœuds sont les **cases**), la liste des cases qui sont sur le **pont**,
//! l'ancienne nourriture (`depart`) et la nouvelle (`arrivee`). Deux distances y servent, celles de [`plus_courts`] (la
//! somme des coûts, bit pour bit) : `du_depart[i]`, depuis `depart`, et `d[i]`, depuis `arrivee`.
//!
//! # Le blob, et comment il avance
//!
//! Le blob est un ensemble de `cases` cases (toujours le même nombre), occupées ou non, sans tube ni épaisseur. **Au
//! matin**, il occupe les `cases` cases de plus petite distance `du_depart`, les égalités au plus petit indice.
//!
//! **Il rampe : sa case la plus en arrière passe devant.** Le mouvement en cours ([`Mouvement`]) est, à partir des
//! cases occupées :
//! 1. `neuve` : parmi les cases libres qui touchent le blob (une arête les relie à une case occupée), celle de plus
//!    petite distance `d` ; à égalité, le plus petit indice ;
//! 2. `pointe` : parmi les cases occupées qui touchent `neuve`, celle de plus petite distance `d` ; à égalité, le plus
//!    petit indice ;
//! 3. `arriere` : la case occupée la plus loin de `pointe` **par le blob** (la distance de [`plus_courts`] depuis
//!    `pointe` dans le graphe des seules cases occupées, rangées par indice croissant, avec les arêtes de l'arène qui
//!    les relient ; infinie pour une case que rien n'y relie) ; à égalité, le **plus grand** indice.
//!
//! Il n'y a pas de mouvement, et le blob est dit **rassemblé**, s'il n'existe aucune case `neuve` ou si
//! `d[neuve] >= d[arriere]`. Trois conséquences, que les tests vérifient : retirer la case la plus loin de la pointe ne
//! coupe jamais le blob en deux ; tant qu'`arrivee` n'est pas occupée, il y a toujours un mouvement (la case libre
//! suivante d'un plus court chemin est plus près de la nourriture que tout le blob) ; et chaque mouvement diminue la
//! somme des distances `d` des cases occupées. Le blob atteint donc toujours la nourriture, puis s'arrête près d'elle.
//! **Une limite** : les deux premières supposent que chaque coût compte dans la somme. Un coût si petit qu'il y
//! disparaît (`0.1 + 1e-20` vaut `0.1`) met deux cases à la même distance, et le blob du matin peut déjà être en deux
//! morceaux ; le calcul suit alors les mêmes règles, à la lettre.
//!
//! # Un pas, à la lettre
//!
//! Un pas de durée `h` fait ceci, dans cet ordre, une opération `f64` à la fois, avec ces parenthèses ; `I0` est le
//! débit, `N` le nombre de cases du blob, et pour la substance `s` : `alpha` son aversion, `u` son absorption, `k` sa
//! perte, `m` la teneur du blob.
//!
//! ```text
//! n = le nombre de cases du blob qui sont sur le pont                      (avant le pas)
//! si le blob n'est pas rassemblé :
//!     a = 0.0
//!     si le pont porte la substance s à la concentration C, et que pointe ou neuve est sur le pont :
//!         a = (alpha * C) / (1.0 + m)                                      (alpha, m : ceux de s)
//!     avance = avance + h * (I0 * (1.0 - a))
//! pour chaque substance s, par rang croissant :
//!     e = 0.0
//!     si le pont porte s à la concentration C :  e = (u * C) * (n / N)     (n et N convertis en f64)
//!     m = m + h * (e - k * m)
//! temps = temps + 1
//! si le blob n'est pas rassemblé et que avance >= 1.0 :
//!     avance = avance - 1.0
//!     la case arriere quitte le blob, la case neuve y entre
//!     si neuve est sur le pont et que entree est vide :                          entree = temps
//!     si neuve n'est pas sur le pont, que entree est pleine et sortie vide :     sortie = temps
//!     le mouvement en cours est recalculé
//! ```
//!
//! L'aversion d'un pas lit la teneur d'**avant** ce pas. Un blob rassemblé n'avance plus (`avance` ne bouge plus), mais
//! ses teneurs continuent d'évoluer. `entree` est donc le nombre de pas joués quand la première case du pont est
//! occupée, et `sortie` le même compte quand, une fois entré, le blob envahit sa première case hors du pont, **où
//! qu'elle soit** : la première d'après le pont s'il barre toute l'arène, comme dans les scénarios du dépôt ; une case
//! d'à côté si le blob peut le quitter par le bord. La **traversée** est leur différence : c'est le temps que mesurent
//! les articles, du premier contact avec le pont au premier contact avec la nourriture (dans leur montage, la
//! nourriture touche le pont).
//!
//! # Le protocole
//!
//! Un [`Protocole`] joue une suite de jours de même durée. **Rien ne passe d'un jour au suivant que les teneurs** : le
//! blob est reposé chaque matin autour de `depart`, avec les teneurs du soir d'avant (`0.0` le premier jour). C'est un
//! choix : dans l'expérience, le blob a quitté le pont et son ancienne nourriture, et on le transporte dans une arène
//! neuve.
//!
//! **La photo du jour** est l'état du passage juste avant son pas numéro `pas_par_jour / 6` (division entière ; les pas
//! sont numérotés à partir de 0) : toutes les photos sont prises à la même heure. Elle est prise quand ce pas se joue :
//! [`Protocole::photos`] la rend après lui, pas avant.
//!
//! # La planche
//!
//! [`Protocole::apercu`] dessine les photos l'une sous l'autre, de la première à la dernière : « la même heure, jour
//! après jour ». Avec `xmin`, `xmax`, `ymin`, `ymax` les bornes des positions de tous les nœuds de l'arène, `emax` le
//! plus grand étage, `w = xmax - xmin + 1` et `th = ymax - ymin + 1`, l'image fait `(emax + 1) * w + emax` points de
//! large et `J * th + (J - 1)` de haut pour `J` photos (une colonne de fond entre deux étages, une ligne de fond entre
//! deux photos). Le nœud `(x, y)` de l'étage `e` est, sur la photo `j`, au point de colonne `e * (w + 1) + (x - xmin)`
//! et de ligne `j * (th + 1) + (y - ymin)`. Tout est peint en `rendu::FOND`, puis, pour chaque photo, chaque nœud par
//! indice croissant (deux nœuds au même point : le dernier recouvre) reçoit la première couleur qui convient :
//!
//! - une case du blob : `melange(BLOB, CHARGE, niveau)`, avec `t` la somme des teneurs de la photo (de gauche à droite
//!   à partir de `0.0`), `niveau = ((t / (1.0 + t)) * 255.0).round()` (à l'entier le plus proche, les moitiés vers
//!   l'extérieur) et, par canal, en entiers non signés, `melange(a, b, n) = (a * (255 - n) + b * n + 127) / 255`
//!   (division entière) ;
//! - `depart` ou `arrivee` : [`NOURRITURE`] ;
//! - une case du pont : [`ENDUIT`] si le pont porte une substance ce jour-là, sinon [`GELOSE`] ;
//! - toute autre case : [`CASE`].
//!
//! Chaque point devient enfin un carré de `echelle × echelle` pixels, comme dans `rendu`.
//!
//! # Les vérifications, dans cet ordre
//!
//! [`Arene::new`] : `Taille` (`pont.len()` n'est pas le nombre de nœuds) ; `Noeud` (`depart` ou `arrivee` n'est pas un
//! nœud, ou c'est le même, ou l'un des deux est sur le pont, ou `arrivee` est à une distance infinie de `depart`).
//!
//! [`Passage::new`] :
//! 1. `Taille` : il n'y a pas une teneur par substance ;
//! 2. `Cases` : `cases < 2`, ou plus que le nombre de cases à distance finie de `depart` ;
//! 3. `Pas` : `h` n'est pas un nombre fini avec `0.0 < h < 1.0` ;
//! 4. `Debit` : `debit` n'est pas un nombre fini `> 0.0`, ou `h * debit > 1.0` (plus d'une case par pas) ;
//! 5. `Substance(i)` : le plus petit rang `i` dont l'aversion n'est pas dans `[0.0 ; 1.0[`, ou l'absorption pas dans
//!    `[0.0 ; ABSORPTION_MAX]`, ou la perte pas un nombre fini `>= 0.0`, ou dont `h * perte > 0.5` ;
//! 6. `Repulsif` : le rang de la substance du pont n'existe pas, ou sa concentration n'est pas dans `]0.0 ; 1.0]` ;
//! 7. `Teneur(i)` : le plus petit rang `i` d'une teneur qui n'est pas un nombre fini `>= 0.0` ;
//! 8. `BlobSurLePont` : une des cases du matin est sur le pont.
//!
//! [`Protocole::new`] : `Jours` (aucun jour, ou `pas_par_jour == 0`, ou plus de `u32::MAX` pas en tout) ; puis celles
//! de [`Passage::new`] pour le premier jour avec des teneurs nulles ; puis `Jour(j)`, le plus petit jour `j` (à partir
//! de 0) dont le répulsif serait refusé. (Si c'est celui du premier jour, l'erreur est donc `Repulsif`.) Les jours
//! suivants commencent avec les teneurs calculées, qui restent des nombres finis `>= 0.0` : ils ne peuvent plus
//! échouer.

use std::cmp::Ordering;

use crate::chemins::plus_courts;
use crate::graphe::{Arete, Graphe};
use crate::rendu::{self, Image};

/// La plus grande absorption permise.
pub const ABSORPTION_MAX: f64 = 100.0;

/// La couleur d'une case libre, hors du pont, dans [`Protocole::apercu`].
pub const CASE: [u8; 3] = [34, 40, 50];
/// La couleur d'une case libre d'un pont de gélose simple.
pub const GELOSE: [u8; 3] = [70, 86, 108];
/// La couleur d'une case libre d'un pont qui porte une substance.
pub const ENDUIT: [u8; 3] = [122, 58, 70];
/// La couleur des deux nourritures.
pub const NOURRITURE: [u8; 3] = [238, 228, 198];
/// La couleur du blob sans substance.
pub const BLOB: [u8; 3] = [221, 227, 90];
/// La couleur vers laquelle tend le blob quand sa teneur grandit.
pub const CHARGE: [u8; 3] = [232, 92, 48];

/// Une substance que le blob évite, et ce qu'il en fait (voir « Un pas, à la lettre »).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Substance {
    /// La part du débit que perd un blob sans aucune teneur, sur un pont à la concentration 1 : dans `[0.0 ; 1.0[`.
    pub aversion: f64,
    /// Ce que gagne la teneur par unité de temps si tout le blob est sur un pont à la concentration 1.
    pub absorption: f64,
    /// La part de la teneur rejetée par unité de temps : l'oubli.
    pub perte: f64,
}

/// Le réglage du blob et du temps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reglage {
    /// Le nombre de cases du blob, au moins 2.
    pub cases: usize,
    /// Le nombre de cases dont le blob avance par unité de temps quand rien ne le freine.
    pub debit: f64,
    /// La durée d'un pas.
    pub h: f64,
}

/// Ce que porte le pont un jour donné : une substance, par son rang, et sa concentration dans `]0.0 ; 1.0]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Repulsif {
    /// Le rang de la substance.
    pub substance: usize,
    /// La concentration, en fraction de celle de l'article.
    pub concentration: f64,
}

/// Pourquoi une arène, un passage ou un protocole est refusé (voir « Les vérifications »).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurPont {
    /// Une liste n'a pas la bonne longueur.
    Taille,
    /// Une des deux nourritures ne convient pas.
    Noeud,
    /// Le nombre de cases du blob ne convient pas à l'arène.
    Cases,
    /// Le pas `h` n'est pas dans `]0.0 ; 1.0[`.
    Pas,
    /// Le débit n'est pas un nombre fini `> 0.0`, ou fait plus d'une case par pas.
    Debit,
    /// La substance de ce rang (le plus petit fautif) est mal réglée.
    Substance(usize),
    /// Le répulsif du pont désigne une substance inconnue ou a une mauvaise concentration.
    Repulsif,
    /// La teneur de ce rang (le plus petit fautif) n'est pas un nombre fini `>= 0.0`.
    Teneur(usize),
    /// Au matin, une des cases du blob serait déjà sur le pont.
    BlobSurLePont,
    /// La suite de jours est vide, ou sa durée ne convient pas.
    Jours,
    /// Le répulsif de ce jour (le plus petit fautif, à partir de 0) ne convient pas.
    Jour(usize),
}

/// L'arène d'un jour : les cases, celles du pont, l'ancienne et la nouvelle nourriture (voir « L'arène »).
#[derive(Clone, Debug, PartialEq)]
pub struct Arene {
    graphe: Graphe,
    pont: Vec<bool>,
    depart: usize,
    arrivee: usize,
    du_depart: Vec<f64>,
    vers_arrivee: Vec<f64>,
}

impl Arene {
    /// Une arène : `pont[i]` dit si la case `i` est sur le pont.
    ///
    /// # Erreurs
    ///
    /// `Taille`, puis `Noeud` (voir « Les vérifications »).
    pub fn new(graphe: Graphe, pont: Vec<bool>, depart: usize, arrivee: usize) -> Result<Arene, ErreurPont> {
        let n = graphe.nb_noeuds();
        if pont.len() != n {
            return Err(ErreurPont::Taille);
        }
        if depart >= n || arrivee >= n || depart == arrivee || pont[depart] || pont[arrivee] {
            return Err(ErreurPont::Noeud);
        }
        let du_depart = plus_courts(&graphe, depart).distances;
        if !du_depart[arrivee].is_finite() {
            return Err(ErreurPont::Noeud);
        }
        let vers_arrivee = plus_courts(&graphe, arrivee).distances;
        Ok(Arene { graphe, pont, depart, arrivee, du_depart, vers_arrivee })
    }

    /// Les `cases` cases du matin : les plus petites distances `du_depart`, à égalité le plus petit indice.
    fn cases_du_matin(&self, cases: usize) -> Vec<usize> {
        let mut choix: Vec<usize> = (0..self.graphe.nb_noeuds()).filter(|&i| self.du_depart[i].is_finite()).collect();
        choix.sort_by(|&a, &b| {
            let (da, db) = (self.du_depart[a], self.du_depart[b]);
            if da < db {
                Ordering::Less
            } else if da > db {
                Ordering::Greater
            } else {
                a.cmp(&b)
            }
        });
        choix.truncate(cases);
        choix.sort_unstable();
        choix
    }

    /// Le graphe des cases.
    pub fn graphe(&self) -> &Graphe {
        &self.graphe
    }

    /// Pour chaque case, si elle est sur le pont.
    pub fn pont(&self) -> &[bool] {
        &self.pont
    }

    /// L'ancienne nourriture, où le blob est posé chaque matin.
    pub fn depart(&self) -> usize {
        self.depart
    }

    /// La nouvelle nourriture.
    pub fn arrivee(&self) -> usize {
        self.arrivee
    }
}

/// Le mouvement en cours : trois cases de l'arène (voir « Le blob, et comment il avance »).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mouvement {
    /// La case libre que le blob envahit.
    pub neuve: usize,
    /// La case occupée d'où il l'envahit.
    pub pointe: usize,
    /// La case occupée qu'il abandonne.
    pub arriere: usize,
}

/// Le mouvement en cours, recalculé depuis les cases occupées (triées par indice croissant).
fn calculer_mouvement(arene: &Arene, cases: &[usize]) -> Option<Mouvement> {
    let graphe = &arene.graphe;
    let n = graphe.nb_noeuds();
    let mut occupe = vec![false; n];
    for &c in cases {
        occupe[c] = true;
    }

    // 1. `neuve` : la case libre qui touche le blob, de plus petite distance `d`, à égalité le plus petit indice.
    let mut neuve: Option<usize> = None;
    for i in 0..n {
        if occupe[i] {
            continue;
        }
        let touche = graphe.incidentes(i).iter().any(|&e| {
            let arete = &graphe.aretes()[e];
            let autre = if arete.a == i { arete.b } else { arete.a };
            occupe[autre]
        });
        if touche && neuve.is_none_or(|x| arene.vers_arrivee[i] < arene.vers_arrivee[x]) {
            neuve = Some(i);
        }
    }
    let neuve = neuve?;

    // 2. `pointe` : la case occupée qui touche `neuve`, de plus petite distance `d`, à égalité le plus petit indice.
    let mut pointe: Option<usize> = None;
    for &e in graphe.incidentes(neuve) {
        let arete = &graphe.aretes()[e];
        let autre = if arete.a == neuve { arete.b } else { arete.a };
        if !occupe[autre] {
            continue;
        }
        let remplace = match pointe {
            None => true,
            Some(x) => {
                let (da, dx) = (arene.vers_arrivee[autre], arene.vers_arrivee[x]);
                da < dx || (da == dx && autre < x)
            }
        };
        if remplace {
            pointe = Some(autre);
        }
    }
    let pointe = pointe?;

    // 3. `arriere` : la case occupée la plus loin de `pointe` par le blob, à égalité le plus grand indice.
    let mut rang = vec![usize::MAX; n];
    for (k, &c) in cases.iter().enumerate() {
        rang[c] = k;
    }
    let noeuds = cases.iter().map(|&c| graphe.noeuds()[c]).collect();
    let mut aretes = Vec::new();
    for arete in graphe.aretes() {
        if occupe[arete.a] && occupe[arete.b] {
            aretes.push(Arete { a: rang[arete.a], b: rang[arete.b], longueur: arete.longueur, cout: arete.cout });
        }
    }
    let blob = Graphe::new(noeuds, aretes).expect("le graphe des cases occupées est valide");
    let distances = plus_courts(&blob, rang[pointe]).distances;
    let mut arriere = cases[0];
    let mut loin = distances[0];
    for k in 1..cases.len() {
        if distances[k] >= loin {
            loin = distances[k];
            arriere = cases[k];
        }
    }

    if arene.vers_arrivee[neuve] >= arene.vers_arrivee[arriere] {
        None
    } else {
        Some(Mouvement { neuve, pointe, arriere })
    }
}

/// Ce qu'un jour a donné.
#[derive(Clone, Debug, PartialEq)]
pub struct Journee {
    /// Le nombre de pas joués quand la première case du pont a été occupée ; `None` si aucune ne l'a été.
    pub entree: Option<u32>,
    /// Le nombre de pas joués quand, une fois entré, il a envahi sa première case hors du pont ; `None` s'il n'est pas
    /// encore sorti.
    pub sortie: Option<u32>,
    /// Les teneurs du soir, une par substance.
    pub teneurs: Vec<f64>,
}

impl Journee {
    /// La durée de la traversée, en pas : `sortie - entree` ; `None` si le pont n'a pas été passé.
    pub fn traversee(&self) -> Option<u32> {
        match (self.entree, self.sortie) {
            (Some(entree), Some(sortie)) => Some(sortie - entree),
            _ => None,
        }
    }
}

/// Un jour, joué pas à pas : le blob part de l'ancienne nourriture et va vers la nouvelle.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    reglage: Reglage,
    substances: Vec<Substance>,
    repulsif: Option<Repulsif>,
    cases: Vec<usize>,
    teneurs: Vec<f64>,
    avance: f64,
    temps: u32,
    mouvement: Option<Mouvement>,
    entree: Option<u32>,
    sortie: Option<u32>,
}

impl Passage {
    /// Le matin d'un jour : le blob posé autour de `depart`, avec ces teneurs, devant un pont qui porte `repulsif`
    /// (`None` : de la gélose simple).
    ///
    /// # Erreurs
    ///
    /// Celles de « Les vérifications », dans leur ordre.
    pub fn new(
        arene: &Arene,
        reglage: &Reglage,
        substances: &[Substance],
        repulsif: Option<Repulsif>,
        teneurs: &[f64],
    ) -> Result<Passage, ErreurPont> {
        if teneurs.len() != substances.len() {
            return Err(ErreurPont::Taille);
        }
        let atteintes = arene.du_depart.iter().filter(|d| d.is_finite()).count();
        if reglage.cases < 2 || reglage.cases > atteintes {
            return Err(ErreurPont::Cases);
        }
        let pas_ok = reglage.h.is_finite() && reglage.h > 0.0 && reglage.h < 1.0;
        if !pas_ok {
            return Err(ErreurPont::Pas);
        }
        let debit_ok = reglage.debit.is_finite() && reglage.debit > 0.0;
        if !debit_ok || reglage.h * reglage.debit > 1.0 {
            return Err(ErreurPont::Debit);
        }
        for (i, substance) in substances.iter().enumerate() {
            let aversion_ok = substance.aversion >= 0.0 && substance.aversion < 1.0;
            let absorption_ok = substance.absorption >= 0.0 && substance.absorption <= ABSORPTION_MAX;
            let perte_ok = substance.perte.is_finite() && substance.perte >= 0.0;
            let frein_ok = reglage.h * substance.perte <= 0.5;
            if !(aversion_ok && absorption_ok && perte_ok && frein_ok) {
                return Err(ErreurPont::Substance(i));
            }
        }
        if let Some(r) = repulsif {
            let accepte = r.substance < substances.len() && r.concentration > 0.0 && r.concentration <= 1.0;
            if !accepte {
                return Err(ErreurPont::Repulsif);
            }
        }
        for (i, &m) in teneurs.iter().enumerate() {
            let accepte = m.is_finite() && m >= 0.0;
            if !accepte {
                return Err(ErreurPont::Teneur(i));
            }
        }
        let matin = arene.cases_du_matin(reglage.cases);
        if matin.iter().any(|&c| arene.pont[c]) {
            return Err(ErreurPont::BlobSurLePont);
        }
        let mouvement = calculer_mouvement(arene, &matin);
        Ok(Passage {
            reglage: *reglage,
            substances: substances.to_vec(),
            repulsif,
            cases: matin,
            teneurs: teneurs.to_vec(),
            avance: 0.0,
            temps: 0,
            mouvement,
            entree: None,
            sortie: None,
        })
    }

    /// Joue un pas (voir « Un pas, à la lettre »). `arene` est celle du constructeur (avec une autre, le résultat n'est
    /// pas défini).
    pub fn avancer(&mut self, arene: &Arene) {
        let mouvement = self.mouvement;
        let n = self.cases.iter().filter(|&&c| arene.pont[c]).count() as f64;
        let grand_n = self.reglage.cases as f64;
        let h = self.reglage.h;

        if let Some(m) = mouvement {
            let mut a = 0.0;
            if let Some(r) = self.repulsif
                && (arene.pont[m.pointe] || arene.pont[m.neuve])
            {
                a = (self.substances[r.substance].aversion * r.concentration) / (1.0 + self.teneurs[r.substance]);
            }
            self.avance += h * (self.reglage.debit * (1.0 - a));
        }

        for (s, substance) in self.substances.iter().enumerate() {
            let mut e = 0.0;
            if let Some(r) = self.repulsif
                && r.substance == s
            {
                e = (substance.absorption * r.concentration) * (n / grand_n);
            }
            let m = self.teneurs[s];
            self.teneurs[s] = m + h * (e - substance.perte * m);
        }

        self.temps += 1;

        if let Some(m) = mouvement
            && self.avance >= 1.0
        {
            self.avance -= 1.0;
            let pos = self.cases.binary_search(&m.arriere).expect("la case arrière est occupée");
            self.cases.remove(pos);
            let pos = self.cases.partition_point(|&c| c < m.neuve);
            self.cases.insert(pos, m.neuve);
            if arene.pont[m.neuve] && self.entree.is_none() {
                self.entree = Some(self.temps);
            }
            if !arene.pont[m.neuve] && self.entree.is_some() && self.sortie.is_none() {
                self.sortie = Some(self.temps);
            }
            self.mouvement = calculer_mouvement(arene, &self.cases);
        }
    }

    /// Les cases occupées, par indice croissant.
    pub fn cases(&self) -> &[usize] {
        &self.cases
    }

    /// Les teneurs du blob, une par substance.
    pub fn teneurs(&self) -> &[f64] {
        &self.teneurs
    }

    /// Ce que le blob a déjà rempli de la case `neuve`, entre `0.0` et `1.0` ; une fois rassemblé, ce qu'il en restait.
    pub fn avance(&self) -> f64 {
        self.avance
    }

    /// Le nombre de pas joués.
    pub fn temps(&self) -> u32 {
        self.temps
    }

    /// Le mouvement en cours ; `None` si le blob est rassemblé.
    pub fn mouvement(&self) -> Option<Mouvement> {
        self.mouvement
    }

    /// Le nombre de cases du blob qui sont sur le pont.
    pub fn sur_le_pont(&self, arene: &Arene) -> usize {
        self.cases.iter().filter(|&&c| arene.pont[c]).count()
    }

    /// Ce que ce jour a donné jusqu'ici.
    pub fn journee(&self) -> Journee {
        Journee { entree: self.entree, sortie: self.sortie, teneurs: self.teneurs.clone() }
    }
}

/// La photo d'un jour : les cases occupées et les teneurs (voir « Le protocole »).
#[derive(Clone, Debug, PartialEq)]
pub struct Photo {
    /// Les cases occupées, par indice croissant.
    pub cases: Vec<usize>,
    /// Les teneurs du blob.
    pub teneurs: Vec<f64>,
}

/// Une suite de jours, jouée pas à pas (voir « Le protocole »).
#[derive(Clone, Debug, PartialEq)]
pub struct Protocole {
    arene: Arene,
    reglage: Reglage,
    substances: Vec<Substance>,
    jours: Vec<Option<Repulsif>>,
    pas_par_jour: u32,
    nombre: u32,
    temps: u32,
    passage: Passage,
    journees: Vec<Journee>,
    photos: Vec<Photo>,
}

impl Protocole {
    /// Un protocole au matin du premier jour, le blob sans aucune teneur : `jours[j]` est ce que porte le pont le jour
    /// `j` (`None` : de la gélose simple), et chaque jour dure `pas_par_jour` pas.
    ///
    /// # Erreurs
    ///
    /// Celles de « Les vérifications », dans leur ordre.
    pub fn new(
        arene: Arene,
        reglage: Reglage,
        substances: Vec<Substance>,
        jours: Vec<Option<Repulsif>>,
        pas_par_jour: u32,
    ) -> Result<Protocole, ErreurPont> {
        if jours.is_empty() || pas_par_jour == 0 {
            return Err(ErreurPont::Jours);
        }
        let Some(nombre) = u32::try_from(jours.len()).ok().and_then(|j| j.checked_mul(pas_par_jour)) else {
            return Err(ErreurPont::Jours);
        };
        let teneurs_nulles = vec![0.0; substances.len()];
        let passage = Passage::new(&arene, &reglage, &substances, jours[0], &teneurs_nulles)?;
        for (j, repulsif) in jours.iter().enumerate().skip(1) {
            if let Some(r) = *repulsif {
                let accepte = r.substance < substances.len() && r.concentration > 0.0 && r.concentration <= 1.0;
                if !accepte {
                    return Err(ErreurPont::Jour(j));
                }
            }
        }
        Ok(Protocole {
            arene,
            reglage,
            substances,
            jours,
            pas_par_jour,
            nombre,
            temps: 0,
            passage,
            journees: Vec::new(),
            photos: Vec::new(),
        })
    }

    /// Joue un pas du jour en cours : `true` s'il a été joué, `false` si le dernier jour était déjà fini (rien ne
    /// change alors). Au dernier pas d'un jour, sa [`Journee`] est rangée ; s'il reste un jour, son passage commence
    /// aussitôt.
    pub fn avancer(&mut self) -> bool {
        if self.temps >= self.nombre {
            return false;
        }
        let pas = self.passage.temps();
        if pas == self.pas_par_jour / 6 {
            self.photos.push(Photo { cases: self.passage.cases().to_vec(), teneurs: self.passage.teneurs().to_vec() });
        }
        self.passage.avancer(&self.arene);
        self.temps += 1;
        if self.passage.temps() == self.pas_par_jour {
            let journee = self.passage.journee();
            let teneurs = journee.teneurs.clone();
            self.journees.push(journee);
            if self.journees.len() < self.jours.len() {
                let repulsif = self.jours[self.journees.len()];
                let suivant = Passage::new(&self.arene, &self.reglage, &self.substances, repulsif, &teneurs)
                    .expect("un jour validé se lance");
                self.passage = suivant;
            }
        }
        true
    }

    /// Joue tous les pas qui restent et rend les journées.
    pub fn finir(mut self) -> Vec<Journee> {
        while self.avancer() {}
        self.journees
    }

    /// L'arène.
    pub fn arene(&self) -> &Arene {
        &self.arene
    }

    /// Le nombre de pas joués depuis le premier matin.
    pub fn temps(&self) -> u32 {
        self.temps
    }

    /// Le nombre de pas du protocole entier.
    pub fn nombre(&self) -> u32 {
        self.nombre
    }

    /// Le passage en cours ; après le dernier pas, celui du dernier jour, au soir.
    pub fn passage(&self) -> &Passage {
        &self.passage
    }

    /// Les journées finies, dans l'ordre.
    pub fn journees(&self) -> &[Journee] {
        &self.journees
    }

    /// Les photos déjà prises, dans l'ordre des jours.
    pub fn photos(&self) -> &[Photo] {
        &self.photos
    }

    /// La planche des photos déjà prises (voir « La planche »).
    ///
    /// # Panique
    ///
    /// Si `echelle` vaut 0 ou si aucune photo n'est encore prise.
    pub fn apercu(&self, echelle: u32) -> Image {
        assert!(echelle > 0, "l'échelle doit être strictement positive");
        assert!(!self.photos.is_empty(), "aucune photo n'est encore prise");
        let noeuds = self.arene.graphe().noeuds();
        let premier = noeuds[0];
        let mut xmin = i64::from(premier.x);
        let mut xmax = xmin;
        let mut ymin = i64::from(premier.y);
        let mut ymax = ymin;
        let mut emax = premier.etage;
        for noeud in &noeuds[1..] {
            let x = i64::from(noeud.x);
            let y = i64::from(noeud.y);
            xmin = xmin.min(x);
            xmax = xmax.max(x);
            ymin = ymin.min(y);
            ymax = ymax.max(y);
            emax = emax.max(noeud.etage);
        }
        let w = xmax - xmin + 1;
        let th = ymax - ymin + 1;
        let j_max = self.photos.len() as i64;
        let largeur = ((i64::from(emax) + 1) * w + i64::from(emax)) as usize;
        let hauteur = (j_max * th + (j_max - 1)) as usize;
        let mut points = vec![rendu::FOND; largeur * hauteur];
        let n = noeuds.len();
        for (j, photo) in self.photos.iter().enumerate() {
            let mut t = 0.0;
            for &teneur in &photo.teneurs {
                t += teneur;
            }
            let niveau = ((t / (1.0 + t)) * 255.0).round() as u32;
            let couleur_blob = melange(BLOB, CHARGE, niveau);
            let mut occupe = vec![false; n];
            for &c in &photo.cases {
                occupe[c] = true;
            }
            let enduit = self.jours[j].is_some();
            for (i, noeud) in noeuds.iter().enumerate() {
                let couleur = if occupe[i] {
                    couleur_blob
                } else if i == self.arene.depart || i == self.arene.arrivee {
                    NOURRITURE
                } else if self.arene.pont[i] {
                    if enduit { ENDUIT } else { GELOSE }
                } else {
                    CASE
                };
                let col = i64::from(noeud.etage) * (w + 1) + (i64::from(noeud.x) - xmin);
                let ligne = j as i64 * (th + 1) + (i64::from(noeud.y) - ymin);
                points[ligne as usize * largeur + col as usize] = couleur;
            }
        }
        let grand_largeur = largeur * echelle as usize;
        let grand_hauteur = hauteur * echelle as usize;
        let mut rvb = Vec::with_capacity(3 * grand_largeur * grand_hauteur);
        for ligne in 0..hauteur {
            let mut rangee = Vec::with_capacity(3 * grand_largeur);
            for &couleur in &points[ligne * largeur..(ligne + 1) * largeur] {
                for _ in 0..echelle {
                    rangee.extend_from_slice(&couleur);
                }
            }
            for _ in 0..echelle {
                rvb.extend_from_slice(&rangee);
            }
        }
        Image { largeur: grand_largeur as u32, hauteur: grand_hauteur as u32, rvb }
    }
}

/// Le mélange entier de deux couleurs, canal par canal, pour un niveau `n` dans `[0 ; 255]`.
fn melange(a: [u8; 3], b: [u8; 3], n: u32) -> [u8; 3] {
    let canal = |x: u8, y: u8| -> u8 { ((u32::from(x) * (255 - n) + u32::from(y) * n + 127) / 255) as u8 };
    [canal(a[0], b[0]), canal(a[1], b[1]), canal(a[2], b[2])]
}
