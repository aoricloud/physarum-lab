//! Étape 3 : `lancer` avec un pont (directives `pont`, `blob`, `substance`, `jour`) : l'état (`PHYSAR04`), les mesures,
//! l'aperçu, les erreurs, le déroulé, le binaire, et les deux scénarios du dépôt. Valeurs attendues :
//! `references/etape-3-valeurs.md`, identifiants `V-LPO-xx`.
//!
//! L'état est écrit une fois **à la main**, octet par octet, d'après la doc de `lancer`. Le reste vient de
//! `tests/etape_3/corpus.txt` : ce que donnent vingt-deux scénarios d'après le modèle Python `ref_pont.py`, écrit
//! d'après la seule doc, sans lien avec le code Rust (les mêmes opérations `f64` dans le même ordre, donc les mêmes
//! bits). Seul `regression_references_des_ponts` compare à des fichiers produits par notre code.

mod common;
#[path = "common/pont_3.rs"]
mod pont_3;

use std::fs;
use std::process::Command;

use physarum_lab::alea::Alea;
use physarum_lab::empreinte::sha256_hex;
use physarum_lab::habituation::Protocole;
use physarum_lab::labyrinthe::Mur;
use physarum_lab::lancer::{Deroule, ErreurLancer, Sortie, lancer};
use physarum_lab::scenario::{Scenario, lire_scenario};
use pont_3::{BLOB_QUININE, BLOB_SEL, JOUR, QUININE, SEL, arene_de_l_article, bits, porte};

const RACINE: &str = env!("CARGO_MANIFEST_DIR");
const CORPUS: &str = include_str!("etape_3/corpus.txt");
const FAUTIFS: &str = include_str!("etape_3/fautifs.txt");

fn lu(texte: &str) -> Scenario {
    lire_scenario(texte).expect("scénario lisible")
}

fn lancer_texte(texte: &str, graine: u64) -> Sortie {
    lancer(&lu(texte), graine).unwrap_or_else(|e| panic!("lancer {texte:?} : {e:?}"))
}

fn deroule(texte: &str, graine: u64) -> Deroule {
    Deroule::new(&lu(texte), graine).unwrap_or_else(|e| panic!("{texte:?} : {e:?}"))
}

/// Un scénario du corpus, et ce qu'il donne pour chaque graine.
struct Cas {
    nom: &'static str,
    scenario: String,
    sorties: Vec<(u64, String)>,
}

fn corpus() -> Vec<Cas> {
    let mut cas: Vec<Cas> = Vec::new();
    for ligne in CORPUS.lines().skip_while(|l| !l.starts_with("=== ")) {
        if let Some(nom) = ligne.strip_prefix("=== scenario ") {
            cas.push(Cas { nom, scenario: String::new(), sorties: Vec::new() });
            continue;
        }
        let dernier = cas.last_mut().expect("un scénario d'abord");
        if let Some(graine) = ligne.strip_prefix("=== sortie ") {
            dernier.sorties.push((graine.parse().expect("graine"), String::new()));
            continue;
        }
        let texte = dernier.sorties.last_mut().map_or(&mut dernier.scenario, |(_, sortie)| sortie);
        texte.push_str(ligne);
        texte.push('\n');
    }
    cas
}

fn du_corpus(nom: &str) -> Cas {
    corpus().into_iter().find(|c| c.nom == nom).expect("dans le corpus")
}

/// Ce que donne un scénario, écrit comme dans le corpus : l'empreinte au bout, le nombre de pas, l'aperçu, l'empreinte
/// après 0, 1, `k × (nombre / 7)` et `nombre` pas, puis les mesures.
fn ce_que_donne(texte: &str, graine: u64) -> String {
    let mut deroule = deroule(texte, graine);
    let nombre = deroule.nombre();
    let mut arrets: Vec<u32> = (0..=7).map(|k| nombre / 7 * k).chain([nombre.min(1), nombre]).collect();
    arrets.sort_unstable();
    arrets.dedup();
    let mut pas = String::new();
    for arret in arrets {
        while deroule.temps() < arret {
            assert_eq!(deroule.avancer(), Ok(true));
        }
        pas += &format!("pas {arret} {}\n", deroule.empreinte());
    }
    let sortie = deroule.sortie().expect("au bout");
    let png = common::relire_png(&sortie.apercu).expect("PNG valide");
    let apercu = format!("{} {} {}", png.largeur, png.hauteur, sha256_hex(&sortie.apercu));
    format!("empreinte {}\nnombre {nombre}\napercu {apercu}\n{pas}mesures\n{}", sortie.empreinte, sortie.mesures)
}

/// Un `f64` en huit octets petit-boutistes.
fn f(x: f64) -> [u8; 8] {
    x.to_bits().to_le_bytes()
}

/// Deux jours de six pas dans un couloir de huit cases, une case par pas sur la gélose, deux substances.
const PETIT: &str = "grille 8 1\nsource 0 0 0\npuits 7 0 0\npont 3 0 4 0 0\npas 6 0.5\nblob 2 2\nsubstance sel 0 1 0\n\
substance poivre 0.5 2 1\njour sel 0.5\njour poivre 1\n";

/// Ce qui change d'un pas à l'autre : les jours finis `(entrée, sortie, teneurs)`, puis le passage en cours : son
/// temps, son avance, son entrée, sa sortie, ses deux cases, ses teneurs.
struct Etat {
    finis: Vec<(u32, u32, [f64; 2])>,
    temps: u32,
    avance: f64,
    entree: u32,
    sortie: u32,
    cases: [u32; 2],
    teneurs: [f64; 2],
}

/// L'écriture canonique `PHYSAR04` de `PETIT`, champ par champ comme dans la doc de `lancer`.
fn etat_de_petit(e: &Etat, graine: u64) -> Vec<u8> {
    let mut o = b"PHYSAR04".to_vec();
    let entiers = |o: &mut Vec<u8>, valeurs: &[u32]| valeurs.iter().for_each(|v| o.extend_from_slice(&v.to_le_bytes()));
    // le graphe : huit nœuds (x, 0, étage 0), sept arêtes de longueur et de coût 1
    entiers(&mut o, &[8]);
    (0..8).for_each(|x| entiers(&mut o, &[x, 0, 0]));
    entiers(&mut o, &[7]);
    for a in 0..7 {
        entiers(&mut o, &[a, a + 1]);
        o.extend_from_slice(&f(1.0));
        o.extend_from_slice(&f(1.0));
    }
    // la source et le puits, les deux cases du pont, le blob et le pas
    entiers(&mut o, &[0, 7, 2, 3, 4, 2]);
    o.extend_from_slice(&f(2.0));
    entiers(&mut o, &[6]);
    o.extend_from_slice(&f(0.5));
    // les deux substances, puis les deux jours
    entiers(&mut o, &[2]);
    [0.0, 1.0, 0.0, 0.5, 2.0, 1.0].iter().for_each(|x| o.extend_from_slice(&f(*x)));
    entiers(&mut o, &[2, 0]);
    o.extend_from_slice(&f(0.5));
    entiers(&mut o, &[1]);
    o.extend_from_slice(&f(1.0));
    // les jours finis
    entiers(&mut o, &[e.finis.len() as u32]);
    for (entree, sortie, teneurs) in &e.finis {
        entiers(&mut o, &[*entree, *sortie]);
        teneurs.iter().for_each(|x| o.extend_from_slice(&f(*x)));
    }
    // le passage en cours, puis le générateur
    entiers(&mut o, &[e.temps]);
    o.extend_from_slice(&f(e.avance));
    entiers(&mut o, &[e.entree, e.sortie, e.cases[0], e.cases[1]]);
    e.teneurs.iter().for_each(|x| o.extend_from_slice(&f(*x)));
    o.extend_from_slice(&Alea::new(graine).octets());
    o
}

/// juste : l'état `PHYSAR04`, octet par octet (V-LPO-01), aux pas 0, 4, 6 et 12 de `PETIT`, avec deux graines. Tout est
/// calculé à la main. Le premier jour (sans aversion), le blob avance d'une case par pas : au pas 4 il occupe les cases
/// 4 et 5, entré au pas 2, sorti au pas 4, la teneur du sel vaut 3/8 ; au pas 6, le jour est rangé (teneur 1/2) et le
/// second commence : cases 0 et 1, rien d'entré. Le second jour, le poivre freine : au pas 12 il est sur les cases 3
/// et 4, entré au pas 3, pas sorti, la teneur du poivre vaut 11/8, et l'avance est celle de la recette, refaite ici.
///
/// Ne couvre pas : des murs, des étages (V-LPO-02).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn l_etat_octet_par_octet() {
    const VIDE: u32 = u32::MAX;
    let matin =
        |finis, teneurs| Etat { finis, temps: 0, avance: 0.0, entree: VIDE, sortie: VIDE, cases: [0, 1], teneurs };
    let premier = vec![(2, 4, [0.5, 0.0])];
    let (tiers, reste): (f64, f64) = (0.5 / 1.5, 0.5 / 1.75);
    let avance = 0.5 + 0.5 * (2.0 * (1.0 - tiers)) - 1.0 + 0.5 * (2.0 * (1.0 - reste));
    let soir = Etat {
        finis: vec![premier[0], (3, VIDE, [0.5, 1.375])],
        temps: 6,
        avance,
        entree: 3,
        sortie: VIDE,
        cases: [3, 4],
        teneurs: [0.5, 1.375],
    };
    let etats = [
        (0, matin(vec![], [0.0, 0.0])),
        (4, Etat { temps: 4, entree: 2, sortie: 4, cases: [4, 5], ..matin(vec![], [0.375, 0.0]) }),
        (6, matin(premier, [0.5, 0.0])),
        (12, soir),
    ];
    for graine in [1, 7] {
        let mut deroule = deroule(PETIT, graine);
        for (pas, etat) in &etats {
            while deroule.temps() < *pas {
                assert_eq!(deroule.avancer(), Ok(true));
            }
            let octets = etat_de_petit(etat, graine);
            // 8 + (8 + 12 × 8 + 24 × 7) + 8 + 12 + 12 + 12 + 52 + 28 + 4 + 24 par jour fini + 12 + 8 + 8 + 16 + 16
            assert_eq!(octets.len(), 468 + 24 * etat.finis.len());
            assert_eq!(deroule.empreinte(), sha256_hex(&octets), "graine {graine}, pas {pas}");
        }
        assert_eq!(deroule.sortie().expect("au bout").empreinte, deroule.empreinte());
    }
}

/// juste : vingt-deux scénarios et deux graines, contre le modèle Python (V-LPO-02) : l'empreinte à dix instants au
/// plus, les mesures et le fichier PNG de l'aperçu, octet pour octet. On y trouve deux et huit substances, des
/// concentrations partielles, soixante-quatre jours, des jours trop courts pour entrer ou pour sortir, des murs qui
/// renumérotent les cases, deux étages, un pont en deux morceaux, un pont à côté de la route, un pont tout entier muré,
/// un blob rassemblé sur le pont, un blob de 60 cases et un de 300, une substance dont le nom commence celui d'une
/// autre, les bornes de chaque nombre, `-0`, un coût si petit qu'il disparaît, et les deux scénarios du dépôt.
///
/// Ne couvre pas : que le modèle soit juste (`etape_3_critere`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn contre_le_modele_python() {
    let corpus = corpus();
    assert_eq!(corpus.len(), 22);
    for cas in &corpus {
        assert_eq!(cas.sorties.len(), 2, "{}", cas.nom);
        for (graine, attendue) in &cas.sorties {
            assert_eq!(&ce_que_donne(&cas.scenario, *graine), attendue, "{}, graine {graine}", cas.nom);
        }
    }
}

/// juste : les mesures, à la main (V-LPO-03) : l'en-tête et ses colonnes de teneur, une ligne par jour fini, `gelose`,
/// une traversée vide quand le blob n'est pas sorti ; sans substance, rien après la traversée ; toutes les lignes
/// finissent par `\n`. Un scénario mené par `lancer` et par `Deroule` donne la même sortie.
///
/// Ne couvre pas : les valeurs d'un vrai pont (V-LPO-02).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_mesures_a_la_main() {
    assert_eq!(
        lancer_texte(PETIT, 1).mesures,
        "jour,pont,concentration,entree,traversee,teneur_sel,teneur_poivre\n\
         1,sel,0.500000,2,2,0.500000000,0.000000000\n\
         2,poivre,1.000000,3,,0.500000000,1.375000000\n"
    );
    let gelose =
        "grille 8 1\nsource 0 0 0\npuits 7 0 0\npont 3 0 4 0 0\npas 1 0.5\nblob 2 2\njour gelose\njour gelose\n";
    assert_eq!(
        lancer_texte(gelose, 1).mesures,
        "jour,pont,concentration,entree,traversee\n1,gelose,0.000000,,\n2,gelose,0.000000,,\n"
    );
    let gelose = gelose.replace("pas 1 0.5", "pas 9 0.5");
    assert_eq!(
        lancer_texte(&gelose, 1).mesures,
        "jour,pont,concentration,entree,traversee\n1,gelose,0.000000,2,2\n2,gelose,0.000000,2,2\n"
    );
    let mut deroule = deroule(PETIT, 1);
    while deroule.avancer() == Ok(true) {}
    assert_eq!(deroule.sortie(), Some(lancer_texte(PETIT, 1)));
}

/// juste : les scénarios refusés (V-LPO-04) : cent dix-neuf fichiers, chacun avec un défaut (ou deux, pour
/// l'ordre des priorités), et la ligne que la doc veut, comptée à la main (`tests/etape_3/fautifs.txt`). Une directive
/// d'une autre famille suit chaque faute de lecture : vue trop tard, la faute rendrait cette ligne-là. `lancer` et
/// `Deroule::new` rendent la même erreur, avant tout calcul.
///
/// Ne couvre pas : les erreurs de lecture d'un fichier (`etape_0_scenario`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_scenarios_refuses() {
    let mut essais = 0;
    for bloc in FAUTIFS.split("=== ").skip(1) {
        let (titre, scenario) = bloc.split_once('\n').expect("un titre, puis le scénario");
        let (nom, ligne) = titre.split_once(' ').expect("un nom et une ligne");
        let attendue = ErreurLancer::DirectiveInconnue(ligne.parse().expect("un numéro de ligne"));
        assert_eq!(lancer(&lu(scenario), 1).err(), Some(attendue), "{nom}");
        assert_eq!(Deroule::new(&lu(scenario), 1).err(), Some(attendue), "{nom}, déroulé");
        essais += 1;
    }
    assert_eq!(essais, 119);
}

/// juste : l'ordre des directives, les commentaires et les blancs ne changent rien, sauf l'ordre des `jour` et celui
/// des `substance` (V-LPO-05) ; les noms des substances n'entrent pas dans l'empreinte, mais dans les mesures ; chaque
/// nombre du scénario et la graine la changent.
///
/// Ne couvre pas : les directives d'une autre famille (V-LPO-04).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn ce_qui_change_l_etat() {
    let reference = lancer_texte(PETIT, 1);
    let melange = "# un pont\njour sel 0.5\n\tblob  2 2 \nsubstance sel 0 1 0\n\npas 6 0.5\nsubstance poivre 0.5 2 1\n\
pont 3 0 4 0 0\njour poivre 1\npuits 7 0 0\ngrille 8 1\nsource 0 0 0\n";
    assert_eq!(lancer_texte(melange, 1), reference);
    let rebaptise = PETIT.replace("sel", "sucre");
    let autre = lancer_texte(&rebaptise, 1);
    assert_eq!((&autre.empreinte, &autre.apercu), (&reference.empreinte, &reference.apercu));
    assert_eq!(autre.mesures, reference.mesures.replace("sel", "sucre"));
    let mut empreintes = vec![reference.empreinte, lancer_texte(PETIT, 2).empreinte];
    for (avant, apres) in [
        ("grille 8 1", "grille 8 2"),
        ("source 0 0 0", "source 1 0 0"),
        ("puits 7 0 0", "puits 6 0 0"),
        ("pont 3 0 4", "pont 3 0 5"),
        ("pas 6 0.5", "pas 7 0.5"),
        ("pas 6 0.5", "pas 6 0.4"),
        ("blob 2 2", "blob 3 2"),
        ("blob 2 2", "blob 2 1.5"),
        ("sel 0 1 0", "sel 0.1 1 0"),
        ("sel 0 1 0", "sel 0 1.1 0"),
        ("sel 0 1 0", "sel 0 1 0.1"),
        ("sel 0 1 0", "sel -0 1 0"),
        ("jour sel 0.5", "jour sel 0.6"),
        ("jour sel 0.5", "jour gelose"),
        ("jour sel 0.5\njour poivre 1", "jour poivre 1\njour sel 0.5"),
        ("jour poivre 1", "jour poivre 1\njour gelose"),
        ("substance sel 0 1 0\nsubstance poivre 0.5 2 1", "substance poivre 0.5 2 1\nsubstance sel 0 1 0"),
    ] {
        assert_eq!(PETIT.matches(avant).count(), 1, "{avant}");
        empreintes.push(lancer_texte(&PETIT.replace(avant, apres), 1).empreinte);
    }
    let nombre = empreintes.len();
    empreintes.sort();
    empreintes.dedup();
    assert_eq!(empreintes.len(), nombre, "deux de ces états ont la même empreinte");
}

/// juste : la doc (« Le déroulé pas à pas ») pour un pont (V-LPO-06) : `nombre` compte tous les jours ; le graphe du
/// plan, les murs, les nourritures dans le plan ; ni tubes, ni agent, ni dernier pas, ni arrêt ; `protocole()` suit
/// chaque pas ; pas de sortie avant le bout, puis `Ok(false)` sans rien changer. Les autres familles n'ont pas de
/// protocole.
///
/// Ne couvre pas : la page et le module web, qui ne montrent pas encore le pont.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn le_deroule_d_un_pont() {
    let scenario = du_corpus("murs").scenario;
    let mut deroule = deroule(&scenario, 5);
    let murs = [Mur { x0: 15, y0: 0, x1: 15, y1: 5, etage: 0 }, Mur { x0: 8, y0: 0, x1: 9, y1: 2, etage: 0 }];
    assert_eq!((deroule.murs(), deroule.grille()), (murs.as_slice(), &lu(&scenario).grille));
    // la colonne 15 est murée, donc la 16 est coupée (6 cases chacune) ; l'autre mur retire 6 cases, toutes du pont
    assert_eq!((deroule.temps(), deroule.nombre()), (0, 3 * 260));
    assert_eq!(deroule.graphe().nb_noeuds(), 17 * 6 - 6 - 6 - 6);
    let positions: Vec<(i32, i32)> = deroule
        .nourritures()
        .iter()
        .map(|&i| (deroule.graphe().noeuds()[i].x, deroule.graphe().noeuds()[i].y))
        .collect();
    assert_eq!(positions, [(2, 2), (13, 4)]);
    let mut dernier = 0;
    loop {
        let protocole = deroule.protocole().expect("un protocole");
        assert_eq!((protocole.temps(), protocole.nombre()), (deroule.temps(), 780));
        assert_eq!(protocole.arene().graphe(), deroule.graphe());
        assert_eq!([protocole.arene().depart(), protocole.arene().arrivee()], deroule.nourritures());
        assert!(deroule.conductivites().is_empty() && deroule.concentrations().is_none());
        assert!(deroule.dernier_pas().is_none() && deroule.arret().is_none());
        assert_eq!(deroule.sortie().is_some(), dernier == 780, "au pas {dernier}");
        if dernier == 780 {
            break;
        }
        assert_eq!(deroule.avancer(), Ok(true));
        dernier += 1;
        assert_eq!(deroule.temps(), dernier);
    }
    let (empreinte, sortie) = (deroule.empreinte(), deroule.sortie());
    for _ in 0..3 {
        assert_eq!(deroule.avancer(), Ok(false));
        assert_eq!((deroule.temps(), deroule.empreinte(), deroule.sortie()), (780, empreinte.clone(), sortie.clone()));
    }
    let pont = deroule.protocole().unwrap().arene().pont().iter().filter(|p| **p).count();
    assert_eq!(pont, 4 * 6 - 6, "les cases murées ne sont plus sur le pont");
    // soixante-quatre jours de cent mille pas : la borne de `pas` est par jour
    let long = PETIT.replace("pas 6 0.5", "pas 100000 0.5") + &"jour gelose\n".repeat(62);
    assert_eq!(Deroule::new(&lu(&long), 1).unwrap().nombre(), 6_400_000);
    for texte in ["grille 3 1\n", "grille 4 4\nsource 3 0 0\npuits 0 3 0\npas 3 0.5\n"] {
        assert!(Deroule::new(&lu(texte), 1).unwrap().protocole().is_none(), "{texte:?}");
    }
}

/// juste : les deux scénarios du dépôt sont ceux du critère (V-LPO-07) : `scenarios/pont-sel.txt` et
/// `scenarios/pont-quinine.txt` donnent, bit pour bit, les neuf journées du protocole que `etape_3_critere` juge
/// (l'arène, le blob, la substance, les jours, 1440 pas par jour), et les sorties du corpus pour les graines 1 et 2.
///
/// Ne couvre pas : le critère lui-même (`etape_3_critere`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_scenarios_du_depot_sont_ceux_du_critere() {
    for (nom, reglage, substance) in [("pont-sel", BLOB_SEL, SEL), ("pont-quinine", BLOB_QUININE, QUININE)] {
        let texte =
            fs::read_to_string(format!("{RACINE}/scenarios/{nom}.txt")).unwrap_or_else(|e| panic!("{nom} : {e}"));
        let p = porte(0, 1.0);
        let jours = vec![p, p, p, p, p, p, None, None, p];
        let attendues = Protocole::new(arene_de_l_article(), reglage, vec![substance], jours, JOUR).unwrap().finir();
        let mut deroule = deroule(&texte, 1);
        while deroule.avancer() == Ok(true) {}
        let journees = deroule.protocole().unwrap().journees();
        assert_eq!(journees, attendues, "{nom}");
        for (rendue, attendue) in journees.iter().zip(&attendues) {
            assert_eq!(bits(&rendue.teneurs), bits(&attendue.teneurs), "{nom} : bits des teneurs");
        }
        for (graine, attendue) in du_corpus(nom).sorties {
            assert_eq!(ce_que_donne(&texte, graine), attendue, "{nom}, graine {graine}");
        }
    }
}

/// juste : le binaire avec un pont (V-LPO-08) : `physarum lancer scenarios/pont-sel.txt --graine 1 --sortie <dossier>`
/// rend le code 0 et écrit l'empreinte, les mesures et l'aperçu du corpus ; un `jour` sans sa `substance` rend le code
/// 1, un message sans `panicked` qui dit la ligne, et n'écrit rien.
///
/// Ne couvre pas : les erreurs d'arguments (`etape_0_binaire`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn le_binaire_avec_un_pont() {
    let dossier = common::dossier_temporaire("3_binaire");
    fs::create_dir_all(&dossier).unwrap();
    let lancer_binaire = |scenario: &str, sortie: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_physarum"))
            .args(["lancer", scenario, "--graine", "1", "--sortie", sortie.to_str().unwrap()])
            .output()
            .unwrap()
    };
    let sortie = dossier.join("sortie");
    let resultat = lancer_binaire(&format!("{RACINE}/scenarios/pont-sel.txt"), &sortie);
    assert_eq!(resultat.status.code(), Some(0), "stderr : {}", String::from_utf8_lossy(&resultat.stderr));
    let attendue = &du_corpus("pont-sel").sorties[0].1;
    let empreinte = fs::read_to_string(sortie.join("empreinte.txt")).unwrap();
    let mesures = fs::read_to_string(sortie.join("mesures.csv")).unwrap();
    let apercu = fs::read(sortie.join("apercu.png")).unwrap();
    assert!(attendue.starts_with(&format!("empreinte {empreinte}")), "{empreinte}");
    assert!(attendue.ends_with(&format!("\nmesures\n{mesures}")), "{mesures}");
    assert!(attendue.contains(&format!(" {}\n", sha256_hex(&apercu))));
    let fautif = dossier.join("sans-substance.txt");
    fs::write(&fautif, PETIT.replace("substance sel 0 1 0\n", "")).unwrap();
    let absent = dossier.join("absent").join("sortie");
    let resultat = lancer_binaire(fautif.to_str().unwrap(), &absent);
    let erreur = String::from_utf8_lossy(&resultat.stderr).into_owned();
    assert_eq!(resultat.status.code(), Some(1), "stderr : {erreur}");
    assert!(erreur.contains("ligne 8") && !erreur.contains("panicked"), "{erreur}");
    assert!(!dossier.join("absent").exists(), "rien n'est créé");
    let _ = fs::remove_dir_all(&dossier);
}

/// régression : les deux scénarios du dépôt, graine 1, donnent les empreintes figées de
/// `references/pont-sel-graine-1.empreinte` et `references/pont-quinine-graine-1.empreinte` (V-LPO-09).
///
/// Ne couvre pas : que ces empreintes soient justes : c'est l'affaire de V-LPO-02 et de `etape_3_critere`.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn regression_references_des_ponts() {
    for nom in ["pont-sel", "pont-quinine"] {
        let reference = fs::read_to_string(format!("{RACINE}/references/{nom}-graine-1.empreinte"))
            .unwrap_or_else(|e| panic!("références de {nom} : {e}"));
        let texte = fs::read_to_string(format!("{RACINE}/scenarios/{nom}.txt")).unwrap();
        assert_eq!(format!("{}\n", lancer_texte(&texte, 1).empreinte), reference, "{nom}");
    }
}
