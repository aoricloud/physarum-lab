//! Étape 3, les aperçus : le blob s'habitue à un pont. Les deux planches (`scenarios/pont-sel.txt` et
//! `scenarios/pont-quinine.txt`, graine 1), puis la courbe du temps de passage, jour par jour : ce que le calcul donne et
//! ce que les articles ont mesuré. Les images sont écrites dans `apercus/`. Un aperçu est pour l'œil, jamais une preuve :
//! le critère est dans `tests/etape_3_critere.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use physarum_lab::habituation::{ENDUIT, GELOSE};
use physarum_lab::image::ecrire_png;
use physarum_lab::lancer::{Deroule, lancer};
use physarum_lab::rendu::FOND;
use physarum_lab::scenario::lire_scenario;

/// Ce que publient les articles, jour par jour : le temps des exposés sur celui des témoins (`references/etape-3-valeurs.md` ;
/// les jours 7 et 8 de la quinine sont lus sur la même figure).
const PUBLIE: [(&str, &str, [f64; 9]); 2] = [
    ("SEL", "pont-sel", [2.45, 1.63, 1.57, 1.58, 1.55, 0.558, 0.95, 0.95, 0.981]),
    ("QUININE", "pont-quinine", [2.82, 2.11, 2.10, 2.09, 1.97, 0.648, 0.93, 0.91, 0.939]),
];

/// Le calcul (la couleur du blob), l'article, le texte, le texte discret, une ligne de repère.
const CALCUL: [u8; 3] = [221, 227, 90];
const ARTICLE: [u8; 3] = [120, 180, 255];
const TEXTE: [u8; 3] = [226, 228, 232];
const DISCRET: [u8; 3] = [150, 158, 172];
const REPERE: [u8; 3] = [44, 52, 66];

const LARGEUR: i32 = 960;
const HAUTEUR: i32 = 440;
/// La ligne du zéro, et la hauteur d'une unité de rapport.
const BASE: i32 = 330;
const UNITE: f64 = 72.0;

/// Une police de 5 × 7 points, un bit par point, pour les seules lettres de l'image.
const LETTRES: [(char, [u8; 7]); 40] = [
    ('A', [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11]),
    ('B', [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E]),
    ('C', [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E]),
    ('D', [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E]),
    ('E', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F]),
    ('É', [0x02, 0x04, 0x1F, 0x10, 0x1E, 0x10, 0x1F]),
    ('F', [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10]),
    ('G', [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F]),
    ('I', [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('J', [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C]),
    ('L', [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F]),
    ('M', [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11]),
    ('O', [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('P', [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10]),
    ('Q', [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D]),
    ('R', [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11]),
    ('S', [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E]),
    ('T', [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E]),
    ('V', [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04]),
    ('0', [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E]),
    ('1', [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E]),
    ('2', [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F]),
    ('3', [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E]),
    ('4', [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02]),
    ('5', [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E]),
    ('6', [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E]),
    ('7', [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E]),
    ('9', [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C]),
    (',', [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08]),
    ('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C]),
    (':', [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00]),
    ('%', [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03]),
    ('±', [0x04, 0x04, 0x1F, 0x04, 0x04, 0x00, 0x1F]),
    ('\'', [0x0C, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00]),
    ('(', [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02]),
    (')', [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08]),
    (' ', [0x00; 7]),
];

struct Toile {
    rvb: Vec<u8>,
}

impl Toile {
    fn new() -> Toile {
        Toile { rvb: FOND.repeat((LARGEUR * HAUTEUR) as usize) }
    }

    fn rectangle(&mut self, x: i32, y: i32, largeur: i32, hauteur: i32, couleur: [u8; 3]) {
        for py in y.max(0)..(y + hauteur).min(HAUTEUR) {
            for px in x.max(0)..(x + largeur).min(LARGEUR) {
                let debut = 3 * (py * LARGEUR + px) as usize;
                self.rvb[debut..debut + 3].copy_from_slice(&couleur);
            }
        }
    }

    fn disque(&mut self, x: i32, y: i32, rayon: i32, couleur: [u8; 3]) {
        for dy in -rayon..=rayon {
            for dx in -rayon..=rayon {
                if dx * dx + dy * dy <= rayon * rayon + rayon / 2 {
                    self.rectangle(x + dx, y + dy, 1, 1, couleur);
                }
            }
        }
    }

    /// Écrit un texte, chaque point de la police en un carré de `taille` pixels ; rend l'abscisse d'après.
    fn texte(&mut self, x: i32, y: i32, taille: i32, texte: &str, couleur: [u8; 3]) -> i32 {
        let mut place = x;
        for lettre in texte.chars() {
            let (_, points) = LETTRES.iter().find(|(l, _)| *l == lettre).unwrap_or_else(|| panic!("lettre {lettre:?}"));
            for (ligne, bits) in points.iter().enumerate() {
                for colonne in 0..5 {
                    if bits >> (4 - colonne) & 1 == 1 {
                        self.rectangle(place + colonne * taille, y + ligne as i32 * taille, taille, taille, couleur);
                    }
                }
            }
            place += 6 * taille;
        }
        place
    }

    fn texte_centre(&mut self, x: i32, y: i32, taille: i32, texte: &str, couleur: [u8; 3]) {
        let largeur = 6 * taille * texte.chars().count() as i32 - taille;
        self.texte(x - largeur / 2, y, taille, texte, couleur);
    }
}

/// Les temps de traversée d'un scénario de pont, jour par jour, en pas.
fn traversees(scenario: &str) -> Vec<f64> {
    let scenario = lire_scenario(scenario).expect("scénario valide");
    let mut deroule = Deroule::new(&scenario, 1).expect("le scénario se lance");
    while deroule.avancer().expect("aucun pas n'échoue") {}
    let journees = deroule.protocole().expect("un pont").journees();
    journees.iter().map(|j| f64::from(j.traversee().expect("il passe le pont"))).collect()
}

/// Le même scénario pour un témoin : les cinq premiers jours, le pont est de gélose.
fn temoin(scenario: &str) -> String {
    let mut jours = 0;
    let mut texte = String::new();
    for ligne in scenario.lines() {
        jours += usize::from(ligne.starts_with("jour "));
        texte += if ligne.starts_with("jour ") && jours <= 5 { "jour gelose" } else { ligne };
        texte.push('\n');
    }
    texte
}

fn ordonnee(rapport: f64) -> i32 {
    BASE - (rapport * UNITE).round() as i32
}

fn courbe(racine: &Path) -> Vec<u8> {
    let mut toile = Toile::new();
    toile.texte(40, 22, 2, "TEMPS DE PASSAGE DU PONT, EN FOIS CELUI D'UN BLOB SANS ENTRAINEMENT", TEXTE);
    for (panneau, (nom, fichier, publie)) in PUBLIE.into_iter().enumerate() {
        let gauche = 70 + 460 * panneau as i32;
        let scenario = fs::read_to_string(racine.join(format!("scenarios/{fichier}.txt"))).expect("le scénario se lit");
        let (exposes, temoins) = (traversees(&scenario), traversees(&temoin(&scenario)));
        toile.texte(gauche, 62, 3, nom, TEXTE);
        for rapport in 0..=3 {
            let y = ordonnee(f64::from(rapport));
            toile.rectangle(
                gauche,
                y,
                400,
                if rapport == 1 { 2 } else { 1 },
                if rapport == 1 { DISCRET } else { REPERE },
            );
            toile.texte(gauche - 24, y - 7, 2, &rapport.to_string(), DISCRET);
        }
        for jour in 0..9 {
            let centre = gauche + 28 + 43 * jour as i32;
            let (calcul, article) = (ordonnee(exposes[jour] / temoins[jour]), ordonnee(publie[jour]));
            toile.rectangle(centre - 13, calcul, 26, BASE - calcul, CALCUL);
            // l'article : un point cerné de fond ; les jours prédits, les 15 % que le critère permet
            if (2..6).contains(&jour) || jour == 8 {
                let (haut, bas) = (ordonnee(publie[jour] * 1.15), ordonnee(publie[jour] * 0.85));
                toile.rectangle(centre - 3, haut - 1, 6, bas - haut + 2, FOND);
                toile.rectangle(centre - 1, haut, 2, bas - haut, ARTICLE);
                toile.rectangle(centre - 6, haut, 12, 2, ARTICLE);
                toile.rectangle(centre - 6, bas - 2, 12, 2, ARTICLE);
            }
            toile.disque(centre, article, 7, FOND);
            toile.disque(centre, article, 5, ARTICLE);
            toile.texte_centre(centre, BASE + 12, 2, &(jour + 1).to_string(), TEXTE);
            let pont = if (6..8).contains(&jour) { GELOSE } else { ENDUIT };
            toile.rectangle(centre - 13, BASE + 34, 26, 8, pont);
        }
        toile.texte(gauche - 62, BASE + 12, 2, "JOUR", DISCRET);
        toile.texte_centre(gauche + 49, 94, 1, "JOURS CALÉS", DISCRET);
        toile.rectangle(gauche + 14, 106, 72, 1, DISCRET);
        toile.texte_centre(gauche + 243, 94, 1, "JOURS PRÉDITS", DISCRET);
        toile.rectangle(gauche + 100, 106, 286, 1, DISCRET);
    }
    let y = HAUTEUR - 40;
    toile.rectangle(40, y, 20, 14, CALCUL);
    let mut x = toile.texte(70, y, 2, "LE CALCUL", TEXTE) + 24;
    toile.disque(x + 5, y + 7, 5, ARTICLE);
    x = toile.texte(x + 20, y, 2, "LES ARTICLES (± 15 %)", TEXTE) + 24;
    toile.rectangle(x, y + 3, 26, 8, ENDUIT);
    x = toile.texte(x + 36, y, 2, "SEL OU QUININE", TEXTE) + 24;
    toile.rectangle(x, y + 3, 26, 8, GELOSE);
    toile.texte(x + 36, y, 2, "GÉLOSE SEULE", TEXTE);
    ecrire_png(LARGEUR as u32, HAUTEUR as u32, &toile.rvb)
}

fn main() {
    let racine = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dossier = racine.join("apercus");
    fs::create_dir_all(&dossier).expect("le dossier apercus/ se crée");
    for nom in ["pont-sel", "pont-quinine"] {
        let texte = fs::read_to_string(racine.join(format!("scenarios/{nom}.txt"))).expect("le scénario se lit");
        let sortie = lancer(&lire_scenario(&texte).expect("scénario valide"), 1).expect("le scénario se lance");
        fs::write(dossier.join(format!("etape-3-{nom}.png")), sortie.apercu).expect("l'image s'écrit");
    }
    fs::write(dossier.join("etape-3-courbe.png"), courbe(&racine)).expect("l'image s'écrit");
}
