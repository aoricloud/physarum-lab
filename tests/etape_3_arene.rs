//! Étape 3 : l'arène, les cases du matin et la façon dont le blob rampe (`habituation`, « L'arène », « Le blob, et
//! comment il avance »). Valeurs attendues : `references/etape-3-valeurs.md`, identifiants `V-ARE-xx`.
//!
//! La source est la doc du module, suivie de deux façons : à la main sur de petits graphes dessinés dans le test, et
//! par un blob naïf (`common/pont_3.rs`) qui recalcule tout depuis les cases occupées, sans rien emprunter au code
//! jugé.

#[path = "common/pont_3.rs"]
mod pont_3;

use physarum_lab::graphe::Voisinage;
use physarum_lab::habituation::{Arene, ErreurPont, Mouvement, Passage, Reglage};
use pont_3::{Naif, Pieces, a_la_main, comparer, couloir, distances, grille, matin_naif, serie};

/// Un blob de `cases` cases qui avance d'une case par pas sur de la gélose (`0.5 × 2 = 1`, exact).
fn une_case_par_pas(cases: usize) -> Reglage {
    Reglage { cases, debit: 2.0, h: 0.5 }
}

fn matin(arene: &Arene, cases: usize) -> Result<Passage, ErreurPont> {
    Passage::new(arene, &une_case_par_pas(cases), &[], None, &[])
}

/// Un graphe écrit à la main : ses arêtes `(a, b, coût)`, le nombre de cases du blob, les cases du matin, puis chaque
/// mouvement `(neuve, pointe, arrière)` jusqu'à ce que le blob soit rassemblé. Le départ est la case 0, l'arrivée la
/// dernière.
struct ALaMain {
    nom: &'static str,
    cases: usize,
    aretes: &'static [(usize, usize, f64)],
    blob: usize,
    matin: &'static [usize],
    mouvements: &'static [(usize, usize, usize)],
}

const A_LA_MAIN: [ALaMain; 9] = [
    // 0-1-2-3-4-5-6-7 : il rampe d'une case à la fois et s'arrête quand sa pointe est sur la nourriture
    ALaMain {
        nom: "couloir",
        cases: 8,
        aretes: &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0), (3, 4, 1.0), (4, 5, 1.0), (5, 6, 1.0), (6, 7, 1.0)],
        blob: 3,
        matin: &[0, 1, 2],
        mouvements: &[(3, 2, 0), (4, 3, 1), (5, 4, 2), (6, 5, 3), (7, 6, 4)],
    },
    // deux pointes possibles, 1 et 2, aussi près l'une que l'autre : la première l'emporte, et l'arrière est l'autre
    ALaMain {
        nom: "losange",
        cases: 6,
        aretes: &[(0, 1, 1.0), (0, 2, 1.0), (1, 3, 1.0), (2, 3, 1.0), (3, 4, 1.0), (4, 5, 1.0)],
        blob: 3,
        matin: &[0, 1, 2],
        mouvements: &[(3, 1, 2), (4, 3, 0), (5, 4, 1)],
    },
    // deux arrières possibles, 1 et 2, à la même distance de la pointe : le plus grand indice l'emporte ; et au matin,
    // trois cases à la distance 1 pour deux places : les plus petits indices
    ALaMain {
        nom: "étoile",
        cases: 6,
        aretes: &[(0, 1, 1.0), (0, 2, 1.0), (0, 3, 1.0), (3, 4, 1.0), (4, 5, 1.0)],
        blob: 3,
        matin: &[0, 1, 2],
        mouvements: &[(3, 0, 2), (4, 3, 1), (5, 4, 0)],
    },
    // deux bras, 0-1-2 et 0-3-4, qui touchent tous deux la case libre 5 : la case 4 est à 4 de la pointe 2 par le blob,
    // mais à 2 par l'arène (à travers la case 5, libre). La distance qui compte est celle du blob
    ALaMain {
        nom: "deux bras",
        cases: 8,
        aretes: &[
            (0, 1, 1.0),
            (1, 2, 1.0),
            (0, 3, 1.0),
            (3, 4, 1.0),
            (2, 5, 1.0),
            (4, 5, 1.0),
            (5, 6, 1.0),
            (6, 7, 1.0),
        ],
        blob: 5,
        matin: &[0, 1, 2, 3, 4],
        mouvements: &[(5, 2, 4), (6, 5, 3), (7, 6, 0)],
    },
    // des coûts inégaux : au matin, la case 2 (coût 1) avant la case 1 (coût 5 d'un seul trait, 2 en passant par 2)
    ALaMain {
        nom: "détour",
        cases: 5,
        aretes: &[(0, 1, 5.0), (0, 2, 1.0), (1, 2, 1.0), (1, 3, 1.0), (2, 3, 5.0), (3, 4, 1.0)],
        blob: 2,
        matin: &[0, 2],
        mouvements: &[(3, 2, 0), (4, 3, 2)],
    },
    // la queue la plus longue se compte en coûts : la case 1 (un trait de coût 3) est plus loin que la case 3 (deux
    // traits de coût 1)
    ALaMain {
        nom: "deux queues",
        cases: 6,
        aretes: &[(0, 1, 3.0), (0, 2, 1.0), (2, 3, 1.0), (0, 4, 3.5), (4, 5, 1.0)],
        blob: 4,
        matin: &[0, 1, 2, 3],
        mouvements: &[(4, 0, 1), (5, 4, 3)],
    },
    // des distances égales sur le papier et pas en `f64` : `0.1 + 0.2` est juste au-dessus de `0.3`. Au matin, la
    // case 4 (0.3) passe avant la case 3 (0.1 + 0.2) ; au premier mouvement, l'arrière est la case 2 (0.1 + 0.2 par le
    // blob), pas la case 4 (0.2) ; au troisième, la case neuve est la 5 (0.6) avant la 4 (0.1 + 0.3 + 0.2, un cheveu de
    // plus), l'arrière la case 0 (0.1 + 0.2) avant la 6 (0.3), et le blob avance encore, d'un cheveu
    ALaMain {
        nom: "au dernier bit",
        cases: 7,
        aretes: &[(0, 1, 0.2), (0, 2, 0.1), (0, 4, 0.3), (1, 3, 0.1), (1, 4, 0.2), (3, 5, 0.3), (3, 6, 0.3)],
        blob: 4,
        matin: &[0, 1, 2, 4],
        mouvements: &[(3, 1, 2), (6, 3, 4), (5, 3, 0)],
    },
    // la pointe aussi se choisit au dernier bit : les cases 1 (0.1 + 0.2) et 2 (0.15 + 0.15 = 0.3, par la case 4)
    // touchent toutes deux la case 3 ; la 2 est plus près, d'un cheveu
    ALaMain {
        nom: "la pointe au dernier bit",
        cases: 6,
        aretes: &[(0, 1, 0.1), (0, 2, 0.1), (1, 3, 0.2), (2, 3, 0.25), (3, 5, 0.1), (2, 4, 0.15), (4, 5, 0.15)],
        blob: 3,
        matin: &[0, 1, 2],
        mouvements: &[(3, 2, 1), (5, 3, 0), (4, 5, 2)],
    },
    // un coût qui disparaît (`2 + 1e-20 = 2`) : les cases 2 et 3 sont à la même distance du départ, le matin prend la
    // case 2, que rien ne relie aux cases 0 et 1. Une case que rien ne relie à la pointe est à une distance infinie :
    // elle part la première, le plus grand indice d'abord
    ALaMain {
        nom: "coupé en deux",
        cases: 6,
        aretes: &[(0, 1, 1.0), (1, 3, 1.0), (2, 3, 1e-20), (2, 4, 1.0), (4, 5, 1.0)],
        blob: 3,
        matin: &[0, 1, 2],
        mouvements: &[(4, 2, 1), (5, 4, 0)],
    },
];

/// juste : les cases du matin et chaque mouvement (la case neuve, la pointe, l'arrière), suivis à la main sur neuf
/// petits graphes dont les égalités et les coûts séparent chaque règle de la doc de sa voisine (V-ARE-01) : aussi des
/// distances qui ne diffèrent que du dernier bit, et un blob en deux morceaux. Après chaque mouvement, le blob a perdu
/// l'arrière et gagné la case neuve ; après le dernier, il est rassemblé.
///
/// Ne couvre pas : de grandes arènes (V-ARE-03), le frein d'un pont (`etape_3_passage`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn chaque_mouvement_a_la_main() {
    for cas in &A_LA_MAIN {
        let nom = cas.nom;
        let graphe = a_la_main(cas.cases, cas.aretes);
        let arene = Arene::new(graphe, vec![false; cas.cases], 0, cas.cases - 1).expect("arène valide");
        let mut passage = matin(&arene, cas.blob).expect("se lance");
        let mut cases = cas.matin.to_vec();
        assert_eq!(passage.cases(), cases, "{nom} : cases du matin");
        for (k, &(neuve, pointe, arriere)) in cas.mouvements.iter().enumerate() {
            assert_eq!(passage.mouvement(), Some(Mouvement { neuve, pointe, arriere }), "{nom}, mouvement {k}");
            passage.avancer(&arene);
            cases.retain(|&i| i != arriere);
            cases.push(neuve);
            cases.sort_unstable();
            assert_eq!(passage.cases(), cases, "{nom}, après le mouvement {k}");
        }
        assert_eq!(passage.mouvement(), None, "{nom} : rassemblé");
    }
}

/// juste : les égalités d'une grille, suivies à la main (V-ARE-02) : 4 × 4 cases à quatre voisins, d'un coin à l'autre,
/// un blob de trois cases. La distance à l'arrivée est `(3 - x) + (3 - y)` : au premier mouvement trois cases neuves
/// sont à égalité (2, 5 et 8, à la distance 4), au deuxième deux (3 et 6) : le plus petit indice. Au bout, la case
/// libre la plus proche (7, à 2) n'est pas plus près que l'arrière (14, à 1) : il s'arrête, rassemblé sur trois cases.
///
/// Ne couvre pas : huit voisins (V-ARE-03).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_egalites_d_une_grille() {
    let graphe = grille(4, 4, 1, Voisinage::Quatre).graphe().unwrap();
    let arene = Arene::new(graphe, vec![false; 16], 0, 15).unwrap();
    let mut passage = matin(&arene, 3).unwrap();
    assert_eq!(passage.cases(), [0, 1, 4]);
    for (neuve, pointe, arriere) in [(2, 1, 4), (3, 2, 0), (7, 3, 1), (11, 7, 2), (15, 11, 3), (14, 15, 7)] {
        assert_eq!(passage.mouvement(), Some(Mouvement { neuve, pointe, arriere }), "{:?}", passage.cases());
        passage.avancer(&arene);
    }
    assert_eq!(passage.cases(), [11, 14, 15]);
    assert_eq!(passage.mouvement(), None);
}

/// juste : sur dix arènes (un couloir, des grilles à quatre et huit voisins, deux étages, cinq graphes au hasard dont
/// deux avec un morceau hors d'atteinte) et cinq tailles de blob, les cases du matin sont celles d'un tri naïf, puis
/// chaque état jusqu'au repos est celui du blob naïf, qui recalcule tout avec un Bellman-Ford (V-ARE-03).
///
/// Ne couvre pas : l'aversion (`etape_3_passage`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn chaque_mouvement_contre_le_naif() {
    let mut essais = 0;
    for p in serie() {
        let arene = p.arene();
        for cases in p.tailles(&[2, 3, 5, 8, 11]) {
            let mut passage = matin(&arene, cases).expect("se lance");
            let mut naif = Naif::au_matin(&p, cases, &[]);
            comparer(&passage, &arene, &naif, &p, &format!("{cases} cases"));
            let mut apres_le_repos = 0;
            while apres_le_repos < 3 {
                passage.avancer(&arene);
                naif.pas(&p, &une_case_par_pas(cases), &[], None);
                comparer(&passage, &arene, &naif, &p, &format!("{cases} cases"));
                apres_le_repos += usize::from(passage.mouvement().is_none());
                assert!(naif.temps < 500, "{} : jamais rassemblé", p.nom);
            }
            essais += 1;
        }
    }
    assert!(essais >= 35, "{essais} essais seulement");
}

/// juste : les trois conséquences écrites dans la doc (« Le blob, et comment il avance »), et le nombre de cases, sur
/// quarante graphes au hasard et la série d'arènes, pont retiré, à cinq tailles au plus (V-ARE-04) : le blob garde son
/// nombre de cases ; il n'est jamais coupé en deux ; la case neuve est toujours plus près de la nourriture que
/// l'arrière (la somme des distances baisse donc à chaque mouvement) ; il occupe la nourriture avant de s'arrêter. Les
/// distances sont recalculées ici.
///
/// Ne couvre pas : un graphe où un coût infime disparaît dans la somme (`1e16 + 1`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn jamais_coupe_et_toujours_arrive() {
    let mut arenes = serie();
    for graine in 6..=45 {
        arenes.push(pont_3::hasard(graine));
    }
    for mut p in arenes {
        p.pont.fill(false);
        let arene = p.arene();
        let toutes = vec![true; p.pont.len()];
        let d = distances(&p.graphe, p.arrivee, &toutes);
        for cases in p.tailles(&[2, 4, 7, 12, 20]) {
            let mut passage = matin(&arene, cases).expect("se lance");
            let mut mouvements = 0;
            while let Some(m) = passage.mouvement() {
                assert!(d[m.neuve] < d[m.arriere], "{} : {m:?} n'approche pas", p.nom);
                assert!(
                    !passage.cases().contains(&m.neuve) && passage.cases().contains(&m.arriere),
                    "{} : {m:?}",
                    p.nom
                );
                passage.avancer(&arene);
                mouvements += 1;
                assert_eq!(passage.cases().len(), cases, "{} : nombre de cases", p.nom);
                let mut occupe = vec![false; toutes.len()];
                passage.cases().iter().for_each(|&i| occupe[i] = true);
                let par_le_blob = distances(&p.graphe, passage.cases()[0], &occupe);
                assert!(passage.cases().iter().all(|&i| par_le_blob[i].is_finite()), "{} : coupé en deux", p.nom);
                assert!(mouvements < 2000, "{} : ne s'arrête pas", p.nom);
            }
            assert!(passage.cases().contains(&p.arrivee), "{}, {cases} cases : arrêté avant la nourriture", p.nom);
        }
    }
}

/// juste : un blob qui remplit toute l'arène n'a aucune case neuve : il est rassemblé dès le matin, le temps passe et
/// rien ne bouge (V-ARE-05). Un blob rassemblé au bout d'un couloir ne bouge plus non plus.
///
/// Ne couvre pas : ses teneurs, qui continuent (`etape_3_passage`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn rassemble_il_ne_bouge_plus() {
    let graphe = a_la_main(4, &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)]);
    let arene = Arene::new(graphe, vec![false; 4], 0, 3).unwrap();
    let mut plein = matin(&arene, 4).unwrap();
    let arene_longue = couloir(9, 4, 5);
    let mut arrive = matin(&arene_longue, 3).unwrap();
    (0..6).for_each(|_| arrive.avancer(&arene_longue));
    assert_eq!((plein.cases(), arrive.cases()), ([0, 1, 2, 3].as_slice(), [6, 7, 8].as_slice()));
    for (passage, arene) in [(&mut plein, &arene), (&mut arrive, &arene_longue)] {
        let (cases, temps) = (passage.cases().to_vec(), passage.temps());
        assert_eq!(passage.mouvement(), None);
        for k in 1..=5 {
            passage.avancer(arene);
            assert_eq!((passage.cases(), passage.mouvement()), (cases.as_slice(), None));
            assert_eq!(passage.temps(), temps + k);
            assert_eq!(passage.avance().to_bits(), 0.0_f64.to_bits());
        }
    }
}

/// juste : la doc (« Les vérifications ») : `Arene::new` refuse un pont de mauvaise longueur (`Taille`, avant tout le
/// reste), puis (`Noeud`) une nourriture hors du graphe, deux fois la même, une nourriture sur le pont ou hors
/// d'atteinte ; un pont vide est permis. Les accesseurs rendent ce qui a été donné (V-ARE-06).
///
/// Ne couvre pas : le blob trop grand ou posé sur le pont (`etape_3_passage`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn l_arene_et_ses_erreurs() {
    // 0-1-2-3-4, et 5-6 à part
    let graphe = a_la_main(7, &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0), (3, 4, 1.0), (5, 6, 1.0)]);
    let pont = vec![false, false, true, false, false, false, false];
    let essai = |pont: &[bool], depart, arrivee| Arene::new(graphe.clone(), pont.to_vec(), depart, arrivee).err();
    for longueur in [0, 6, 8] {
        let mauvais = vec![true; longueur];
        assert_eq!(essai(&mauvais, 0, 4), Some(ErreurPont::Taille), "{longueur} cases");
        assert_eq!(essai(&mauvais, 9, 9), Some(ErreurPont::Taille), "la taille d'abord");
    }
    for (depart, arrivee) in [(7, 4), (0, 7), (usize::MAX, 4), (0, 0), (4, 4), (2, 4), (0, 2), (0, 5), (6, 0)] {
        assert_eq!(essai(&pont, depart, arrivee), Some(ErreurPont::Noeud), "{depart} vers {arrivee}");
    }
    assert_eq!(essai(&pont, 5, 6), None, "le pont peut être ailleurs");
    assert_eq!(essai(&[false; 7], 4, 0), None, "un pont vide");
    let arene = Arene::new(graphe.clone(), pont.clone(), 1, 4).unwrap();
    assert_eq!((arene.graphe(), arene.pont()), (&graphe, pont.as_slice()));
    assert_eq!((arene.depart(), arene.arrivee()), (1, 4));
}

/// juste : la doc (« Au matin » et `Cases`) : sans pont, un blob peut avoir de 2 cases à toutes celles qui sont à
/// distance finie de l'ancienne nourriture, et pas une de plus ; à chaque taille, ses cases sont celles d'un tri naïf
/// (V-ARE-07).
///
/// Ne couvre pas : un pont trop près (`BlobSurLePont`, dans `etape_3_passage`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn de_deux_cases_a_toutes() {
    for mut p in serie() {
        p.pont.fill(false);
        let arene = p.arene();
        let d = distances(&p.graphe, p.depart, &vec![true; p.pont.len()]);
        let atteintes = d.iter().filter(|x| x.is_finite()).count();
        for cases in 0..=p.pont.len() + 1 {
            let passage = matin(&arene, cases);
            if (2..=atteintes).contains(&cases) {
                let occupe = matin_naif(&p.graphe, p.depart, cases).unwrap();
                let attendues: Vec<usize> = (0..occupe.len()).filter(|&i| occupe[i]).collect();
                assert_eq!(passage.expect("se lance").cases(), attendues, "{}, {cases} cases", p.nom);
            } else {
                assert_eq!(passage.err(), Some(ErreurPont::Cases), "{}, {cases} cases", p.nom);
            }
        }
    }
    let Pieces { graphe, .. } = &serie()[6];
    assert_eq!(graphe.nb_noeuds(), 29, "l'arène « au hasard 2 » a trois cases hors d'atteinte");
}
