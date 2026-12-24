//! Étape 3 : la planche (`Protocole::apercu`) : une photo par jour, l'une sous l'autre, toutes prises à la même heure.
//! Valeurs attendues : `references/etape-3-valeurs.md`, identifiants `V-PLA-xx`.
//!
//! La source est la doc de `habituation` (« La planche ») : les dessins sont faits ici à la main, en caractères, les
//! couleurs par des entiers. Une image est pour l'œil : ces tests disent qu'elle est celle de la doc, pas qu'elle est
//! belle.

#[path = "common/pont_3.rs"]
mod pont_3;

use physarum_lab::graphe::{Arete, Graphe, Noeud, Voisinage};
use physarum_lab::habituation::{Arene, Protocole, Reglage, Repulsif, Substance};
use physarum_lab::rendu::Image;
use pont_3::{couloir, grille, porte};

/// Les couleurs de la doc, écrites ici : le fond, une case, un pont de gélose, un pont enduit, une nourriture, le blob
/// sans substance.
const PALETTE: [(char, [u8; 3]); 6] = [
    (' ', [12, 16, 24]),
    ('.', [34, 40, 50]),
    ('-', [70, 86, 108]),
    ('=', [122, 58, 70]),
    ('o', [238, 228, 198]),
    ('#', [221, 227, 90]),
];

/// Une substance qui ne freine pas et n'entre pas : le blob garde sa couleur, et avance d'une case par pas.
const TEINTE: Substance = Substance { aversion: 0.0, absorption: 0.0, perte: 0.0 };

fn une_case_par_pas(cases: usize) -> Reglage {
    Reglage { cases, debit: 2.0, h: 0.5 }
}

/// Le protocole joué jusqu'au bout, sans perdre ses photos.
fn joue(mut protocole: Protocole) -> Protocole {
    while protocole.avancer() {}
    protocole
}

/// La couleur du point `(colonne, ligne)` d'une image à l'échelle `echelle`, après avoir vérifié que tout le carré a la
/// même.
fn point(image: &Image, echelle: u32, colonne: u32, ligne: u32) -> [u8; 3] {
    let pixel = |px: u32, py: u32| {
        let debut = 3 * (py as usize * image.largeur as usize + px as usize);
        [image.rvb[debut], image.rvb[debut + 1], image.rvb[debut + 2]]
    };
    let couleur = pixel(colonne * echelle, ligne * echelle);
    for py in 0..echelle {
        for px in 0..echelle {
            let ici = pixel(colonne * echelle + px, ligne * echelle + py);
            assert_eq!(ici, couleur, "le carré du point ({colonne}, {ligne}) n'est pas uni");
        }
    }
    couleur
}

/// L'image relue en caractères, un par point ; `?` pour une couleur hors de la palette.
fn dessin(image: &Image, echelle: u32) -> Vec<String> {
    assert_eq!((image.largeur % echelle, image.hauteur % echelle), (0, 0));
    assert_eq!(image.rvb.len(), 3 * image.largeur as usize * image.hauteur as usize);
    let lettre = |couleur| PALETTE.iter().find(|(_, c)| *c == couleur).map_or('?', |(l, _)| *l);
    (0..image.hauteur / echelle)
        .map(|y| (0..image.largeur / echelle).map(|x| lettre(point(image, echelle, x, y))).collect())
        .collect()
}

/// juste : trois jours sur une grille de 8 × 3 cases, dessinés à la main (V-PLA-01). Un blob de trois cases part de
/// `(1, 1)` ; la photo est prise après deux mouvements (12 pas par jour) : il occupe `(1, 1)`, `(2, 1)` et `(3, 1)`,
/// donc la première case du pont. Le pont (colonnes 3 et 4) est enduit les jours 1 et 3, de gélose le jour 2 ;
/// l'ancienne nourriture est sous le blob ; une ligne de fond sépare deux photos. Avant la dernière photo, la planche
/// est plus courte. L'échelle 3 fait de chaque point un carré de 3 × 3 pixels.
///
/// Ne couvre pas : la couleur d'un blob chargé (V-PLA-03).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn trois_jours_a_la_main() {
    let g = grille(8, 3, 1, Voisinage::Quatre);
    let graphe = g.graphe().unwrap();
    let pont = graphe.noeuds().iter().map(|n| n.x == 3 || n.x == 4).collect();
    let arene = Arene::new(graphe, pont, g.indice(1, 1, 0), g.indice(6, 1, 0)).unwrap();
    let jours = vec![porte(0, 1.0), None, porte(0, 0.5)];
    let neuf = || Protocole::new(arene.clone(), une_case_par_pas(3), vec![TEINTE], jours.clone(), 12).unwrap();
    let attendu = [
        "...==...", ".###=.o.", "...==...", "        ", "...--...", ".###-.o.", "...--...", "        ", "...==...",
        ".###=.o.", "...==...",
    ];
    let fini = joue(neuf());
    for echelle in [1, 3] {
        let image = fini.apercu(echelle);
        assert_eq!((image.largeur, image.hauteur), (8 * echelle, 11 * echelle));
        assert_eq!(dessin(&image, echelle), attendu, "échelle {echelle}");
    }
    let mut en_route = neuf();
    (0..12 + 3).for_each(|_| assert!(en_route.avancer()));
    assert_eq!(dessin(&en_route.apercu(1), 1), attendu[..7], "deux photos seulement");
}

/// juste : deux étages côte à côte, dessinés à la main (V-PLA-02) : une grille de 5 × 2 cases à deux étages, une
/// colonne de fond entre les deux. L'ancienne nourriture est en bas à gauche de l'étage 0, la nouvelle à l'étage 1 ; le
/// pont est la colonne 3 de l'étage 1. Au matin (cinq pas par jour : la photo est au pas 0), le blob de deux cases
/// occupe `(0, 1)` et `(0, 0)` de l'étage 0 : la première à la distance 0, la seconde à 1, avant `(1, 1)` par l'indice.
///
/// Ne couvre pas : des positions qui ne commencent pas à zéro (V-PLA-04).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn deux_etages_a_la_main() {
    let g = grille(5, 2, 2, Voisinage::Quatre);
    let graphe = g.graphe().unwrap();
    let pont = graphe.noeuds().iter().map(|n| n.etage == 1 && n.x == 3).collect();
    let arene = Arene::new(graphe, pont, g.indice(0, 1, 0), g.indice(4, 1, 1)).unwrap();
    let jours = vec![None, porte(0, 1.0)];
    let fini = joue(Protocole::new(arene, une_case_par_pas(2), vec![TEINTE], jours, 5).unwrap());
    let attendu = ["#.... ...-.", "#.... ...-o", "           ", "#.... ...=.", "#.... ...=o"];
    assert_eq!(dessin(&fini.apercu(2), 2), attendu);
}

/// La couleur du blob d'après la doc, écrite ici : `t` la somme des teneurs, `niveau = arrondi(255 t / (1 + t))` (les
/// moitiés vers le haut : tout est positif), puis le mélange entier de `BLOB` vers `CHARGE`.
fn couleur_du_blob(teneurs: &[f64]) -> [u8; 3] {
    let mut t = 0.0;
    for teneur in teneurs {
        t += teneur;
    }
    let n = ((t / (1.0 + t)) * 255.0 + 0.5).floor() as u32;
    let mut couleur = [0; 3];
    for (canal, (a, b)) in couleur.iter_mut().zip([(221_u32, 232_u32), (227, 92), (90, 48)]) {
        *canal = ((a * (255 - n) + b * n + 127) / 255) as u8;
    }
    couleur
}

/// juste : la couleur du blob dit ce qu'il porte (V-PLA-03). Un couloir, deux cases, le pont dès la troisième, sans
/// perte : à la photo (après deux pas), la teneur vaut le quart de l'absorption. Absorption 4 : teneur 1, niveau
/// `arrondi(127,5) = 128`, couleur `(227, 159, 69)` calculée à la main ; absorption 20 : teneur 5, niveau
/// `arrondi(212,5) = 213` (et non 212, le pair), couleur `(230, 114, 55)` à la main ; absorption 12 : teneur 3, niveau
/// 191 ; nulle : la couleur `BLOB`. Puis, sur six jours à deux substances, chaque photo a la couleur de la **somme**
/// des teneurs, refaite ici.
///
/// Ne couvre pas : ce que l'œil en voit.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_couleur_dit_ce_qu_il_porte() {
    let arene = couloir(12, 2, 8);
    let photo = |absorption: f64| {
        let s = Substance { aversion: 0.0, absorption, perte: 0.0 };
        let jours = vec![porte(0, 1.0)];
        let fini = joue(Protocole::new(arene.clone(), une_case_par_pas(2), vec![s], jours, 12).unwrap());
        assert_eq!(fini.photos()[0].teneurs, [absorption / 4.0]);
        point(&fini.apercu(1), 1, 3, 0)
    };
    assert_eq!(couleur_du_blob(&[1.0]), [227, 159, 69], "le calcul du test, vérifié à la main");
    for (absorption, attendue) in
        [(0.0, [221, 227, 90]), (4.0, [227, 159, 69]), (12.0, couleur_du_blob(&[3.0])), (20.0, [230, 114, 55])]
    {
        assert_eq!(photo(absorption), attendue, "absorption {absorption}");
    }
    assert_eq!(photo(100.0), couleur_du_blob(&[25.0]));
    let substances = vec![
        Substance { aversion: 0.4, absorption: 1.7, perte: 0.03 },
        Substance { aversion: 0.2, absorption: 0.9, perte: 0.01 },
    ];
    let jours: Vec<Option<Repulsif>> = (0..6).map(|j| porte(j % 2, 1.0)).collect();
    let fini = joue(Protocole::new(arene, une_case_par_pas(2), substances, jours, 30).unwrap());
    let image = fini.apercu(1);
    let mut vues = Vec::new();
    for (j, photo) in fini.photos().iter().enumerate() {
        let vue = point(&image, 1, photo.cases[0] as u32, 2 * j as u32);
        assert_eq!(vue, couleur_du_blob(&photo.teneurs), "jour {j} : {:?}", photo.teneurs);
        vues.push(vue);
    }
    assert!(vues.windows(2).all(|v| v[0] != v[1]), "il se charge de jour en jour : {vues:?}");
}

/// juste : le cadre est celui des positions de **tous** les nœuds, même négatives, même un étage sans nœud ; et deux
/// cases au même point : la dernière recouvre (V-PLA-04). Un graphe écrit à la main : une ligne de `x = -2` à `2` en
/// `y = -1`, une case à part en `(0, 1)` à l'étage 2, et une case de plus au même point que la case 3. Le même graphe,
/// porté loin de l'origine, donne le même dessin.
///
/// Ne couvre pas : l'aperçu d'un scénario (`etape_3_lancer`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn le_cadre_et_les_cases_au_meme_point() {
    let arete = |a, b| Arete { a, b, longueur: 1.0, cout: 1.0 };
    for (dx, dy) in [(0, 0), (40, 7), (-300, -20)] {
        let noeud = |x: i32, y: i32, etage| Noeud { x: x + dx, y: y + dy, etage };
        let ligne = [noeud(-2, -1, 0), noeud(-1, -1, 0), noeud(0, -1, 0), noeud(1, -1, 0), noeud(2, -1, 0)];
        let noeuds = [&ligne[..], &[noeud(0, 1, 2), noeud(1, -1, 0)]].concat();
        let graphe =
            Graphe::new(noeuds, vec![arete(0, 1), arete(1, 2), arete(2, 3), arete(3, 4), arete(5, 6)]).unwrap();
        // la case 3 est sur le pont, la case 6, au même point, n'y est pas : elle la recouvre
        let pont = vec![false, false, false, true, false, false, false];
        let arene = Arene::new(graphe, pont, 0, 4).unwrap();
        let fini = joue(Protocole::new(arene, une_case_par_pas(2), vec![], vec![None], 3).unwrap());
        let attendu = ["##..o            ", "                 ", "              .  "];
        assert_eq!(dessin(&fini.apercu(1), 1), attendu, "décalé de ({dx}, {dy})");
    }
}

/// juste : la doc (« Panique ») : une échelle nulle, ou une planche demandée avant la première photo, paniquent ; la
/// même planche, une fois la photo prise, se dessine (V-PLA-05).
///
/// Ne couvre pas : le texte des paniques.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_paniques() {
    let neuf = || Protocole::new(couloir(9, 4, 5), une_case_par_pas(2), vec![], vec![None], 12).unwrap();
    let mut avant = neuf();
    (0..2).for_each(|_| assert!(avant.avancer()));
    let mut apres = avant.clone();
    assert!(apres.avancer());
    assert_eq!((avant.photos().len(), apres.photos().len()), (0, 1));
    assert_eq!((apres.apercu(1).largeur, apres.apercu(4).hauteur), (9, 4));
    assert!(std::panic::catch_unwind(|| avant.apercu(1)).is_err(), "aucune photo");
    assert!(std::panic::catch_unwind(|| apres.apercu(0)).is_err(), "échelle nulle");
}
