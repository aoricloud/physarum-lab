//! Étape 3 : une suite de jours (`habituation::Protocole`) : ce qui passe d'un jour à l'autre, les photos, la fin, les
//! erreurs. Valeurs attendues : `references/etape-3-valeurs.md`, identifiants `V-PRO-xx`.
//!
//! La source est la doc du module (« Le protocole », « Les vérifications »). Un protocole est comparé, pas à pas, à une
//! suite de `Passage` montée ici à la main ; `Passage` lui-même est jugé dans `etape_3_passage`.

#[path = "common/pont_3.rs"]
mod pont_3;

use physarum_lab::habituation::{Arene, ErreurPont, Passage, Protocole, Reglage, Repulsif, Substance};
use pont_3::{bits, couloir, porte, serie};

const DEUX: [Substance; 2] = [
    Substance { aversion: 0.83, absorption: 0.61, perte: 0.057 },
    Substance { aversion: 0.47, absorption: 1.9, perte: 0.31 },
];

/// Ce que porte le pont, jour après jour, pendant six jours.
fn six_jours() -> Vec<Option<Repulsif>> {
    vec![porte(0, 1.0), porte(1, 0.4), None, porte(0, 0.7), porte(1, 1.0), None]
}

/// Vérifie que deux passages sont le même, bit pour bit.
fn meme(a: &Passage, b: &Passage, quoi: &str) {
    assert_eq!(a, b, "{quoi}");
    assert_eq!(bits(a.teneurs()), bits(b.teneurs()), "{quoi} : bits des teneurs");
    assert_eq!(a.avance().to_bits(), b.avance().to_bits(), "{quoi} : bits de l'avance");
}

/// juste : « Rien ne passe d'un jour au suivant que les teneurs » (V-PRO-01). Sur la série d'arènes, un protocole de
/// six jours à deux substances est rejoué jour par jour avec `Passage::new` et les teneurs du soir d'avant : après
/// chaque pas, le passage en cours est le même, bit pour bit (après le dernier pas d'un jour, c'est déjà le matin du
/// suivant) ; les journées aussi. Des jours assez longs pour traverser, et d'autres coupés en plein pont.
///
/// Ne couvre pas : les photos (V-PRO-02).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn seules_les_teneurs_passent() {
    for p in serie() {
        let arene = p.arene();
        let cases = p.tailles(&[4, 2])[0];
        let reglage = Reglage { cases, debit: 1.3, h: 0.17 };
        for pas_par_jour in [31, 170] {
            let jours = six_jours();
            let mut protocole =
                Protocole::new(arene.clone(), reglage, DEUX.to_vec(), jours.clone(), pas_par_jour).expect("se lance");
            assert_eq!((protocole.temps(), protocole.nombre()), (0, 6 * pas_par_jour));
            let mut teneurs = vec![0.0, 0.0];
            let mut journees = Vec::new();
            for (j, &repulsif) in jours.iter().enumerate() {
                let mut passage = Passage::new(&arene, &reglage, &DEUX, repulsif, &teneurs).expect("se lance");
                for pas in 0..pas_par_jour {
                    meme(protocole.passage(), &passage, &format!("{}, jour {j}, avant le pas {pas}", p.nom));
                    assert_eq!(protocole.journees(), journees, "{} : seulement les jours finis", p.nom);
                    assert!(protocole.avancer());
                    passage.avancer(&arene);
                    assert_eq!(protocole.temps(), j as u32 * pas_par_jour + pas + 1);
                }
                teneurs = passage.teneurs().to_vec();
                journees.push(passage.journee());
                if j == 5 {
                    meme(protocole.passage(), &passage, &format!("{} : le dernier soir", p.nom));
                }
            }
            assert_eq!(protocole.journees(), journees, "{}", p.nom);
            assert!(!protocole.avancer(), "{} : fini", p.nom);
        }
    }
}

/// juste : la photo d'un jour est l'état juste avant son pas numéro `pas_par_jour / 6` (division entière), et
/// `photos()` la rend dès que ce pas est joué, pas avant (V-PRO-02). Des jours de 1 à 1500 pas, dont ceux de moins de
/// six pas (la photo est celle du matin).
///
/// Ne couvre pas : le dessin des photos (`etape_3_planche`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_photos_a_la_meme_heure() {
    let arene = couloir(16, 5, 9);
    let reglage = Reglage { cases: 4, debit: 1.3, h: 0.4 };
    for (pas_par_jour, heure) in [(1, 0), (5, 0), (6, 1), (11, 1), (12, 2), (59, 9), (60, 10), (200, 33), (1500, 250)] {
        let jours = six_jours();
        let mut protocole =
            Protocole::new(arene.clone(), reglage, DEUX.to_vec(), jours.clone(), pas_par_jour).expect("se lance");
        let mut teneurs = vec![0.0, 0.0];
        for (j, &repulsif) in jours.iter().enumerate() {
            let mut passage = Passage::new(&arene, &reglage, &DEUX, repulsif, &teneurs).expect("se lance");
            for pas in 0..pas_par_jour {
                assert_eq!(protocole.photos().len(), j + usize::from(pas > heure), "jour {j}, avant le pas {pas}");
                protocole.avancer();
                if pas == heure {
                    let photo = &protocole.photos()[j];
                    assert_eq!(photo.cases, passage.cases(), "{pas_par_jour} pas par jour, jour {j}");
                    assert_eq!(bits(&photo.teneurs), bits(passage.teneurs()), "{pas_par_jour} pas par jour, jour {j}");
                }
                passage.avancer(&arene);
            }
            teneurs = passage.teneurs().to_vec();
        }
        assert_eq!(protocole.photos().len(), 6);
    }
}

/// juste : au bout, `avancer` rend `false` sans rien changer ; `finir`, appelé au début, au milieu d'un jour, à la fin
/// d'un jour ou au bout, rend les mêmes journées (V-PRO-03).
///
/// Ne couvre pas : le déroulé de `lancer` (`etape_3_lancer`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_fin_et_finir() {
    let reglage = Reglage { cases: 4, debit: 1.3, h: 0.4 };
    let neuf = || Protocole::new(couloir(16, 5, 9), reglage, DEUX.to_vec(), six_jours(), 50).expect("se lance");
    let mut protocole = neuf();
    let mut joues = 0;
    while protocole.avancer() {
        joues += 1;
    }
    assert_eq!((joues, protocole.temps(), protocole.nombre()), (300, 300, 300));
    let au_bout = protocole.clone();
    for _ in 0..3 {
        assert!(!protocole.avancer());
        assert_eq!(protocole, au_bout);
    }
    assert_eq!((protocole.journees().len(), protocole.passage().temps()), (6, 50));
    let journees = protocole.journees().to_vec();
    for deja in [0, 1, 49, 50, 51, 299, 300] {
        let mut protocole = neuf();
        (0..deja).for_each(|_| assert!(protocole.avancer()));
        assert_eq!(protocole.finir(), journees, "après {deja} pas");
    }
}

/// juste : la doc (« Les vérifications »), `Protocole::new` : `Jours` d'abord (aucun jour, zéro pas, ou plus de
/// `u32::MAX` pas en tout, la borne permise), puis les erreurs de `Passage::new` pour le premier jour, puis `Jour(j)`,
/// le premier des jours suivants dont le répulsif ne convient pas (V-PRO-04). L'arène donnée est rendue telle quelle.
///
/// Ne couvre pas : chaque borne d'un passage (`etape_3_passage`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_erreurs_d_un_protocole() {
    let arene = couloir(12, 5, 8);
    let bon = Reglage { cases: 4, debit: 1.0, h: 0.25 };
    let s = Substance { aversion: 0.5, absorption: 1.0, perte: 0.1 };
    let sel = porte(0, 1.0);
    let essai = |r: Reglage, s: &[Substance], jours: &[Option<Repulsif>], pas| {
        Protocole::new(arene.clone(), r, s.to_vec(), jours.to_vec(), pas).err()
    };
    let faux = Reglage { cases: 1, debit: 0.0, h: 0.0 };
    for (jours, pas) in [(0_usize, 10), (3, 0), (0, 0), (2, 1 << 31), (65536, 65536), (3, u32::MAX)] {
        assert_eq!(essai(bon, &[s], &vec![None; jours], pas), Some(ErreurPont::Jours), "{jours} jours de {pas} pas");
        assert_eq!(essai(faux, &[], &vec![sel; jours], pas), Some(ErreurPont::Jours), "avant tout le reste");
    }
    assert_eq!(essai(bon, &[s], &vec![None; 65537], 65535), None, "u32::MAX pas tout juste");
    assert_eq!(essai(bon, &[s], &[None], u32::MAX), None);
    let sucre = porte(1, 1.0);
    for (reglage, substances, jours, attendue) in [
        (faux, vec![s], vec![sucre, sucre], ErreurPont::Cases),
        (Reglage { h: 1.0, ..bon }, vec![s], vec![sucre, sucre], ErreurPont::Pas),
        (Reglage { debit: 5.0, ..bon }, vec![s], vec![sucre, sucre], ErreurPont::Debit),
        (bon, vec![s, Substance { aversion: 1.0, ..s }], vec![porte(2, 1.0)], ErreurPont::Substance(1)),
        (bon, vec![s], vec![sucre, sucre], ErreurPont::Repulsif),
        (Reglage { cases: 6, ..bon }, vec![s], vec![sel, sucre], ErreurPont::BlobSurLePont),
        (bon, vec![s], vec![sel, None, sucre, porte(0, 0.0)], ErreurPont::Jour(2)),
        (bon, vec![s], vec![None, porte(0, 1.5), sel, sucre], ErreurPont::Jour(1)),
        (bon, vec![], vec![None, None, None, sel], ErreurPont::Jour(3)),
    ] {
        assert_eq!(essai(reglage, &substances, &jours, 10), Some(attendue), "{jours:?}");
    }
    let protocole = Protocole::new(arene.clone(), bon, vec![s], vec![sel], 10).unwrap();
    let rendue: &Arene = protocole.arene();
    assert_eq!(rendue, &arene);
    assert_eq!((protocole.photos().len(), protocole.journees().len(), protocole.passage().temps()), (0, 0, 0));
}
