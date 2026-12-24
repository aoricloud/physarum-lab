//! Aides communes aux tests de l'étape 3 : l'arène de l'article, les réglages des deux scénarios du dépôt, une série de
//! petites arènes, et le blob écrit **naïvement** d'après la seule doc de `habituation` (« Le blob, et comment il
//! avance », « Un pas, à la lettre »). Rien n'est emprunté au code jugé : ni ses distances, ni son mouvement, ni son
//! pas.
//!
//! Ce fichier n'est pas un test : il ne contient aucune fonction `#[test]`. Il est gelé avec les tests.
#![allow(dead_code)]

use physarum_lab::alea::Alea;
use physarum_lab::graphe::{Arete, Graphe, Grille, Noeud, Voisinage};
use physarum_lab::habituation::{Arene, Passage, Reglage, Repulsif, Substance};

/// Le sel de `scenarios/pont-sel.txt` : l'aversion et l'absorption sont calées sur les jours 1 et 2, la perte vient du
/// sodium (voir `references/etape-3-valeurs.md`).
pub const SEL: Substance = Substance { aversion: 0.642, absorption: 0.0655, perte: 0.00668 };
/// La quinine de `scenarios/pont-quinine.txt` : la même perte que le sel (une hypothèse).
pub const QUININE: Substance = Substance { aversion: 0.668, absorption: 0.036, perte: 0.00668 };
/// Le blob de l'expérience du sel : 13 cases de gélose en 130 pas d'une minute.
pub const BLOB_SEL: Reglage = Reglage { cases: 49, debit: 1.0, h: 0.1 };
/// Le blob de l'expérience de la quinine, une autre souche, plus rapide.
pub const BLOB_QUININE: Reglage = Reglage { cases: 49, debit: 1.74, h: 0.1 };
/// Le nombre de pas d'un jour : vingt-quatre heures, une minute par pas.
pub const JOUR: u32 = 1440;

/// Une grille dont les liens entre étages ont la longueur 1,5 et le coût 2.
pub fn grille(largeur: u32, hauteur: u32, etages: u32, voisinage: Voisinage) -> Grille {
    Grille { largeur, hauteur, etages, voisinage, longueur_verticale: 1.5, cout_vertical: 2.0 }
}

/// L'arène des deux scénarios du dépôt : 36 × 7 cases à huit voisins, le pont sur les colonnes 14 à 26 (13 cases), les
/// deux nourritures en `(4, 3)` et `(31, 3)`.
pub fn arene_de_l_article() -> Arene {
    let grille = grille(36, 7, 1, Voisinage::Huit);
    let graphe = grille.graphe().expect("grille valide");
    let pont = graphe.noeuds().iter().map(|n| (14..=26).contains(&n.x)).collect();
    Arene::new(graphe, pont, grille.indice(4, 3, 0), grille.indice(31, 3, 0)).expect("arène valide")
}

/// Un pont qui porte cette substance, à cette concentration.
pub fn porte(substance: usize, concentration: f64) -> Option<Repulsif> {
    Some(Repulsif { substance, concentration })
}

/// Un couloir de `longueur` cases sur une ligne (la case `i` est en `(i, 0)`), le pont de la case `debut` à la case
/// `fin` comprise, d'un bout à l'autre.
pub fn couloir(longueur: u32, debut: usize, fin: usize) -> Arene {
    let graphe = grille(longueur, 1, 1, Voisinage::Quatre).graphe().expect("grille valide");
    let pont = (0..longueur as usize).map(|i| debut <= i && i <= fin).collect();
    Arene::new(graphe, pont, 0, longueur as usize - 1).expect("arène valide")
}

/// Les pièces d'une arène, avant `Arene::new` : le graphe, le pont, les deux nourritures.
#[derive(Clone)]
pub struct Pieces {
    pub nom: String,
    pub graphe: Graphe,
    pub pont: Vec<bool>,
    pub depart: usize,
    pub arrivee: usize,
}

impl Pieces {
    pub fn arene(&self) -> Arene {
        Arene::new(self.graphe.clone(), self.pont.clone(), self.depart, self.arrivee)
            .unwrap_or_else(|e| panic!("{} : {e:?}", self.nom))
    }

    /// Les tailles de blob qui conviennent parmi `essais` : le matin, aucune case sur le pont (calculé ici).
    pub fn tailles(&self, essais: &[usize]) -> Vec<usize> {
        let convient = |&n: &usize| {
            matin_naif(&self.graphe, self.depart, n)
                .is_some_and(|occupe| (0..occupe.len()).all(|i| !(occupe[i] && self.pont[i])))
        };
        essais.iter().copied().filter(convient).collect()
    }
}

/// Une série d'arènes : un couloir, des grilles à quatre et à huit voisins (beaucoup d'égalités), deux étages, un pont
/// au milieu d'une grille trouée, et cinq graphes connexes tirés au hasard (des coûts quelconques), dont deux avec un
/// morceau hors d'atteinte.
pub fn serie() -> Vec<Pieces> {
    let mut serie = Vec::new();
    let mut ajouter =
        |nom: &str, graphe: Graphe, sur_le_pont: &dyn Fn(&Noeud) -> bool, depart: usize, arrivee: usize| {
            let pont = graphe.noeuds().iter().map(sur_le_pont).collect();
            serie.push(Pieces { nom: nom.to_string(), graphe, pont, depart, arrivee });
        };
    let g = grille(16, 1, 1, Voisinage::Quatre);
    ajouter("couloir", g.graphe().unwrap(), &|n| (6..=9).contains(&n.x), 0, 15);
    let g = grille(11, 5, 1, Voisinage::Quatre);
    ajouter("quatre voisins", g.graphe().unwrap(), &|n| (5..=7).contains(&n.x), g.indice(1, 2, 0), g.indice(9, 2, 0));
    let g = grille(12, 5, 1, Voisinage::Huit);
    ajouter("huit voisins", g.graphe().unwrap(), &|n| (6..=8).contains(&n.x), g.indice(2, 1, 0), g.indice(10, 4, 0));
    let g = grille(7, 3, 2, Voisinage::Quatre);
    ajouter("deux étages", g.graphe().unwrap(), &|n| n.etage == 1 && n.x >= 3, g.indice(0, 0, 0), g.indice(6, 2, 0));
    let g = grille(9, 6, 1, Voisinage::Huit);
    ajouter("pont à côté", g.graphe().unwrap(), &|n| n.y == 5 && n.x >= 4, g.indice(0, 0, 0), g.indice(8, 0, 0));
    serie.extend((1..=5).map(hasard));
    serie
}

/// Une arène tirée au hasard : 26 cases reliées, plus trois hors d'atteinte si la graine est paire ; le départ est la
/// case 0, l'arrivée la case 25, et le pont les cases à mi-chemin (entre 40 % et 80 % de la plus grande distance).
pub fn hasard(graine: u64) -> Pieces {
    let mut alea = Alea::new(graine);
    let graphe = au_hasard(&mut alea, 26, if graine.is_multiple_of(2) { 3 } else { 0 });
    let d = distances(&graphe, 0, &vec![true; graphe.nb_noeuds()]);
    let loin = (0..26).map(|i| d[i]).fold(0.0, f64::max);
    let pont = (0..graphe.nb_noeuds()).map(|i| i != 25 && d[i] > 0.4 * loin && d[i] < 0.8 * loin).collect();
    Pieces { nom: format!("au hasard {graine}"), graphe, pont, depart: 0, arrivee: 25 }
}

/// Un graphe de `n` cases reliées (un arbre au hasard et douze essais d'arêtes de plus, des coûts de 0,5 à 2), puis
/// `isoles` cases reliées entre elles seulement.
fn au_hasard(alea: &mut Alea, n: usize, isoles: usize) -> Graphe {
    let mut paires: Vec<(usize, usize)> = (1..n).map(|i| (alea.borne(i as u32) as usize, i)).collect();
    for _ in 0..12 {
        let (a, b) = (alea.borne(n as u32) as usize, alea.borne(n as u32) as usize);
        let paire = (a.min(b), a.max(b));
        if a != b && !paires.contains(&paire) {
            paires.push(paire);
        }
    }
    paires.extend((n + 1..n + isoles).map(|i| (i - 1, i)));
    let noeuds = (0..n + isoles).map(|i| Noeud { x: (i % 6) as i32, y: (i / 6) as i32, etage: 0 }).collect();
    let mut aretes = Vec::new();
    for (a, b) in paires {
        let cout = 0.5 + 1.5 * alea.suivant_f64();
        aretes.push(Arete { a, b, longueur: 1.0, cout });
    }
    Graphe::new(noeuds, aretes).expect("graphe valide")
}

/// Un graphe écrit à la main : `n` cases sur une ligne (la case `i` en `(i, 0)`), des arêtes `(a, b, coût)` de
/// longueur 1.
pub fn a_la_main(n: usize, aretes: &[(usize, usize, f64)]) -> Graphe {
    let noeuds = (0..n).map(|i| Noeud { x: i as i32, y: 0, etage: 0 }).collect();
    let aretes = aretes.iter().map(|&(a, b, cout)| Arete { a, b, longueur: 1.0, cout }).collect();
    Graphe::new(noeuds, aretes).expect("graphe valide")
}

// ---------------------------------------------------------------------------------------------------------------------
// Le blob naïf, d'après la doc seule.
// ---------------------------------------------------------------------------------------------------------------------

/// Les distances (la somme des coûts) depuis `depart` en ne passant que par les cases `permises` : on relâche toutes
/// les arêtes, dans les deux sens, tant que quelque chose change. `+inf` hors d'atteinte.
pub fn distances(graphe: &Graphe, depart: usize, permises: &[bool]) -> Vec<f64> {
    let mut d = vec![f64::INFINITY; graphe.nb_noeuds()];
    d[depart] = 0.0;
    loop {
        let mut change = false;
        for arete in graphe.aretes() {
            for (u, v) in [(arete.a, arete.b), (arete.b, arete.a)] {
                if permises[u] && permises[v] && d[u] + arete.cout < d[v] {
                    d[v] = d[u] + arete.cout;
                    change = true;
                }
            }
        }
        if !change {
            return d;
        }
    }
}

/// Les cases du matin : `cases` fois, la case libre de plus petite distance au départ, la première à égalité ; `None`
/// s'il n'y en a pas assez à distance finie.
pub fn matin_naif(graphe: &Graphe, depart: usize, cases: usize) -> Option<Vec<bool>> {
    let d = distances(graphe, depart, &vec![true; graphe.nb_noeuds()]);
    let mut occupe = vec![false; graphe.nb_noeuds()];
    for _ in 0..cases {
        let mut choix: Option<usize> = None;
        for i in 0..d.len() {
            if !occupe[i] && d[i].is_finite() && choix.is_none_or(|c| d[i] < d[c]) {
                choix = Some(i);
            }
        }
        occupe[choix?] = true;
    }
    Some(occupe)
}

/// Le blob naïf d'un jour.
#[derive(Clone, Debug)]
pub struct Naif {
    pub occupe: Vec<bool>,
    pub teneurs: Vec<f64>,
    pub avance: f64,
    pub temps: u32,
    pub entree: Option<u32>,
    pub sortie: Option<u32>,
    vers_arrivee: Vec<f64>,
}

impl Naif {
    pub fn au_matin(p: &Pieces, cases: usize, teneurs: &[f64]) -> Naif {
        Naif {
            occupe: matin_naif(&p.graphe, p.depart, cases).expect("assez de cases"),
            teneurs: teneurs.to_vec(),
            avance: 0.0,
            temps: 0,
            entree: None,
            sortie: None,
            vers_arrivee: distances(&p.graphe, p.arrivee, &vec![true; p.graphe.nb_noeuds()]),
        }
    }

    /// Les cases occupées, par indice croissant.
    pub fn cases(&self) -> Vec<usize> {
        (0..self.occupe.len()).filter(|&i| self.occupe[i]).collect()
    }

    /// Le mouvement `(neuve, pointe, arriere)`, recalculé en entier depuis les cases occupées.
    pub fn mouvement(&self, graphe: &Graphe) -> Option<(usize, usize, usize)> {
        let (d, occupe) = (&self.vers_arrivee, &self.occupe);
        let se_touchent =
            |i: usize, j: usize| graphe.aretes().iter().any(|e| (e.a, e.b) == (i, j) || (e.a, e.b) == (j, i));
        let toutes = 0..occupe.len();
        let mut neuve: Option<usize> = None;
        for i in toutes.clone().filter(|&i| !occupe[i]) {
            if toutes.clone().any(|j| occupe[j] && se_touchent(i, j)) && neuve.is_none_or(|x| d[i] < d[x]) {
                neuve = Some(i);
            }
        }
        let neuve = neuve?;
        let mut pointe: Option<usize> = None;
        for i in toutes.clone().filter(|&i| occupe[i] && se_touchent(i, neuve)) {
            if pointe.is_none_or(|x| d[i] < d[x]) {
                pointe = Some(i);
            }
        }
        let pointe = pointe?;
        let par_le_blob = distances(graphe, pointe, occupe);
        let mut arriere = pointe;
        for i in toutes.filter(|&i| occupe[i]) {
            if par_le_blob[i] >= par_le_blob[arriere] {
                arriere = i;
            }
        }
        if d[neuve] >= d[arriere] { None } else { Some((neuve, pointe, arriere)) }
    }

    /// Un pas, à la lettre de la doc.
    pub fn pas(&mut self, p: &Pieces, reglage: &Reglage, substances: &[Substance], repulsif: Option<Repulsif>) {
        let mouvement = self.mouvement(&p.graphe);
        let n = (0..self.occupe.len()).filter(|&i| self.occupe[i] && p.pont[i]).count() as f64;
        let grand_n = reglage.cases as f64;
        let h = reglage.h;
        if let Some((neuve, pointe, _)) = mouvement {
            let mut a = 0.0;
            if let Some(r) = repulsif
                && (p.pont[pointe] || p.pont[neuve])
            {
                a = (substances[r.substance].aversion * r.concentration) / (1.0 + self.teneurs[r.substance]);
            }
            self.avance += h * (reglage.debit * (1.0 - a));
        }
        for (s, substance) in substances.iter().enumerate() {
            let mut e = 0.0;
            if let Some(r) = repulsif
                && r.substance == s
            {
                e = (substance.absorption * r.concentration) * (n / grand_n);
            }
            let m = self.teneurs[s];
            self.teneurs[s] = m + h * (e - substance.perte * m);
        }
        self.temps += 1;
        if let Some((neuve, _, arriere)) = mouvement
            && self.avance >= 1.0
        {
            self.avance -= 1.0;
            self.occupe[arriere] = false;
            self.occupe[neuve] = true;
            if p.pont[neuve] && self.entree.is_none() {
                self.entree = Some(self.temps);
            }
            if !p.pont[neuve] && self.entree.is_some() && self.sortie.is_none() {
                self.sortie = Some(self.temps);
            }
        }
    }
}

/// Les bits de chaque nombre.
pub fn bits(valeurs: &[f64]) -> Vec<u64> {
    valeurs.iter().map(|v| v.to_bits()).collect()
}

/// Compare un passage au blob naïf : cases, avance et teneurs (bit pour bit), temps, mouvement, entrée, sortie, et le
/// nombre de cases sur le pont.
pub fn comparer(passage: &Passage, arene: &Arene, naif: &Naif, p: &Pieces, quoi: &str) {
    let quoi = format!("{}, {quoi}, après {} pas", p.nom, naif.temps);
    assert_eq!(passage.cases(), naif.cases(), "{quoi} : cases");
    assert_eq!(passage.temps(), naif.temps, "{quoi} : temps");
    assert_eq!(passage.avance().to_bits(), naif.avance.to_bits(), "{quoi} : avance");
    assert_eq!(bits(passage.teneurs()), bits(&naif.teneurs), "{quoi} : teneurs");
    let mouvement = passage.mouvement().map(|m| (m.neuve, m.pointe, m.arriere));
    assert_eq!(mouvement, naif.mouvement(&p.graphe), "{quoi} : mouvement (neuve, pointe, arrière)");
    let journee = passage.journee();
    assert_eq!((journee.entree, journee.sortie), (naif.entree, naif.sortie), "{quoi} : entrée et sortie");
    assert_eq!(bits(&journee.teneurs), bits(&naif.teneurs), "{quoi} : teneurs de la journée");
    let sur = naif.cases().iter().filter(|&&i| p.pont[i]).count();
    assert_eq!(passage.sur_le_pont(arene), sur, "{quoi} : cases sur le pont");
}
