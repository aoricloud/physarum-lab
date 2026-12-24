//! Étape 3 : un jour, pas à pas (`habituation::Passage`) : l'avance que l'aversion freine, la teneur qui monte au
//! contact du pont et baisse le reste du temps, l'entrée et la sortie, les erreurs. Valeurs attendues :
//! `references/etape-3-valeurs.md`, identifiants `V-PAS-xx`.
//!
//! La source est la doc du module (« Un pas, à la lettre »), suivie de trois façons : des calculs exacts à la main (des
//! fractions de puissances de deux), un compte entier de 512ᵉ de case, et le blob naïf de `common/pont_3.rs`, bit pour
//! bit.

#[path = "common/pont_3.rs"]
mod pont_3;

use physarum_lab::graphe::Voisinage;
use physarum_lab::habituation::{ABSORPTION_MAX, Arene, ErreurPont, Journee, Passage, Reglage, Repulsif, Substance};
use pont_3::{BLOB_SEL, Naif, SEL, a_la_main, arene_de_l_article, bits, comparer, couloir, grille, porte, serie};

/// Une substance qui freine sans jamais entrer ni sortir : la teneur ne bouge pas.
fn inerte(aversion: f64) -> Substance {
    Substance { aversion, absorption: 0.0, perte: 0.0 }
}

/// Un appel de `Passage::new` et l'erreur attendue : le blob, la substance, le pont, les teneurs.
type Appel<'a> = (Reglage, Substance, Option<Repulsif>, &'a [f64], ErreurPont);

/// Joue `pas` pas et rend la journée.
fn jouer(arene: &Arene, reglage: Reglage, s: &[Substance], r: Option<Repulsif>, teneurs: &[f64], pas: u32) -> Journee {
    let mut passage = Passage::new(arene, &reglage, s, r, teneurs).expect("se lance");
    (0..pas).for_each(|_| passage.avancer(arene));
    passage.journee()
}

/// juste : sur de la gélose, un pas de `h` fait avancer de `h × I0` case. Dans un couloir, un blob de `N` cases parti
/// du bout occupe la case `p` au mouvement `p - N + 1` ; avec `h × I0` une puissance de deux, chaque mouvement prend
/// exactement `1 / (h × I0)` pas, sans aucun arrondi. L'entrée et la sortie sont donc connues au pas près, et la
/// traversée d'un pont de `L` cases prend `L / (h × I0)` pas (V-PAS-01).
///
/// Ne couvre pas : un pont qui porte une substance (V-PAS-02).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_gelose_au_pas_pres() {
    for (h, debit, par_case) in [(0.25, 1.0, 4), (0.5, 1.0, 2), (0.125, 0.5, 16), (0.5, 2.0, 1), (0.0625, 4.0, 4)] {
        for cases in [2_usize, 3, 5] {
            for (debut, fin) in [(5_usize, 5_usize), (6, 9), (5, 17)] {
                let arene = couloir(20, debut, fin);
                let journee = jouer(&arene, Reglage { cases, debit, h }, &[], None, &[], 20 * par_case);
                let entree = (debut - cases + 1) as u32 * par_case;
                let traversee = (fin - debut + 1) as u32 * par_case;
                let quoi = format!("h {h}, débit {debit}, {cases} cases, pont {debut} à {fin}");
                assert_eq!(journee.entree, Some(entree), "{quoi} : entrée");
                assert_eq!(journee.sortie, Some(entree + traversee), "{quoi} : sortie");
                assert_eq!(journee.traversee(), Some(traversee), "{quoi} : traversée");
                assert!(journee.teneurs.is_empty(), "{quoi} : sans substance");
            }
        }
    }
}

/// juste : une aversion constante (une teneur qui ne bouge pas) ralentit le blob de `1 - (α C) / (1 + m)` tant que sa
/// pointe ou sa case neuve est sur le pont : dès la case qui précède le pont, et jusqu'à la première case d'après
/// comprise. Ici tout tombe juste en 512ᵉ de case : l'attendu est un compte entier, avec le reste qui passe d'une case
/// à la suivante (V-PAS-02). Une aversion de 0,5 double exactement la traversée ; une teneur de 1 la ramène à 0,25.
///
/// Ne couvre pas : une teneur qui change en route (V-PAS-04).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn une_aversion_constante() {
    let (cases, debut, fin) = (3_usize, 6_usize, 10_usize);
    let arene = couloir(16, debut, fin);
    for (aversion, concentration, teneur, frein) in [
        (0.5, 1.0, 0.0, 32),
        (0.75, 1.0, 0.0, 48),
        (0.5, 1.0, 1.0, 16),
        (0.75, 0.5, 0.0, 24),
        (0.75, 1.0, 0.5, 32),
        (0.96875, 1.0, 0.0, 62),
        (0.0, 1.0, 0.0, 0),
    ] {
        for (h, debit, huitieme) in [(0.25, 1.0, 2_u32), (0.125, 3.0, 3), (0.5, 1.25, 5)] {
            // `huitieme / 8` de case par pas sur la gélose ; sur le pont, `(64 - frein) / 64` de cela
            let (mut attendu, mut place, mut avance) = ((None, None), cases, 0);
            let mut pas = 0;
            while place < 16 {
                let freine = (debut..=fin).contains(&place) || (debut..=fin).contains(&(place - 1));
                avance += huitieme * if freine { 64 - frein } else { 64 };
                pas += 1;
                if avance >= 512 {
                    avance -= 512;
                    if place == debut {
                        attendu.0 = Some(pas);
                    }
                    if place == fin + 1 {
                        attendu.1 = Some(pas);
                    }
                    place += 1;
                }
            }
            let reglage = Reglage { cases, debit, h };
            let journee = jouer(&arene, reglage, &[inerte(aversion)], porte(0, concentration), &[teneur], pas);
            let quoi = format!("aversion {aversion}, concentration {concentration}, teneur {teneur}, h {h}");
            assert_eq!((journee.entree, journee.sortie), attendu, "{quoi}");
            assert_eq!(bits(&journee.teneurs), bits(&[teneur]), "{quoi} : la teneur ne bouge pas");
        }
    }
    let traversee = |aversion: f64, teneur: f64| {
        let reglage = Reglage { cases, debit: 1.0, h: 0.25 };
        jouer(&arene, reglage, &[inerte(aversion)], porte(0, 1.0), &[teneur], 200).traversee()
    };
    assert_eq!((traversee(0.0, 0.0), traversee(0.5, 0.0), traversee(0.75, 0.0)), (Some(20), Some(40), Some(80)));
}

/// juste : la teneur, suivie à la main (V-PAS-03). Un couloir, quatre cases, le pont à partir de la case 4 ;
/// `h = 0,25`, débit 4 (une case par pas), sans aversion, absorption 2, perte 1, concentration 0,5. Le pas `t` (à
/// partir de 0) commence avec `n = t` cases sur le pont (jusqu'à 4) : `m ← m + 0,25 (2 × 0,5 × n / 4 - m)`, soit, en
/// fractions exactes : 0 ; 1/16 ; 11/64 ; 81/256 ; 499/1024, puis `(3 m + 1) / 4`.
///
/// Ne couvre pas : l'aversion que cette teneur adoucit (V-PAS-04).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_teneur_a_la_main() {
    let arene = couloir(20, 4, 15);
    let substance = Substance { aversion: 0.0, absorption: 2.0, perte: 1.0 };
    let reglage = Reglage { cases: 4, debit: 4.0, h: 0.25 };
    let mut passage = Passage::new(&arene, &reglage, &[substance], porte(0, 0.5), &[0.0]).unwrap();
    let mut m = 499.0 / 1024.0;
    let attendues = [0.0, 1.0 / 16.0, 11.0 / 64.0, 81.0 / 256.0, m];
    for (t, attendue) in attendues.into_iter().enumerate() {
        assert_eq!(passage.sur_le_pont(&arene), t, "avant le pas {t}");
        passage.avancer(&arene);
        assert_eq!(bits(passage.teneurs()), bits(&[attendue]), "après le pas {t}");
    }
    for t in 5..9 {
        passage.avancer(&arene);
        m = (3.0 * m + 1.0) / 4.0;
        assert_eq!(bits(passage.teneurs()), bits(&[m]), "après le pas {t}");
    }
}

/// juste : l'ordre d'un pas, à la main (V-PAS-04) : l'aversion lit la teneur d'**avant** le pas, et l'absorption compte
/// les cases d'**avant** le mouvement. Un couloir, deux cases, le pont de 2 à 5, `h = 0,5`, débit 1, aversion 0,5,
/// absorption 2, sans perte. Pas 1 et 2 : `a = 1/2`, l'avance vaut 1/4 puis 1/2, rien d'absorbé ; pas 3 et 4 : 3/4 puis
/// 1, la case 2 est prise (`entree = 4`). Pas 5 : une case sur deux est sur le pont, l'avance vaut 1/4 (teneur
/// d'avant : 0) et la teneur 1/2 ; pas 6 : `a = 0,5 / 1,5`, l'avance vaut `1/4 + 0,5 × (1 - 1/3)` et la teneur 1.
///
/// Ne couvre pas : deux substances (V-PAS-08).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn l_ordre_d_un_pas() {
    let arene = couloir(9, 2, 5);
    let substance = Substance { aversion: 0.5, absorption: 2.0, perte: 0.0 };
    let reglage = Reglage { cases: 2, debit: 1.0, h: 0.5 };
    let mut passage = Passage::new(&arene, &reglage, &[substance], porte(0, 1.0), &[0.0]).unwrap();
    let tiers: f64 = 0.5 / 1.5;
    let attendus: [(f64, f64, &[usize]); 6] = [
        (0.25, 0.0, &[0, 1]),
        (0.5, 0.0, &[0, 1]),
        (0.75, 0.0, &[0, 1]),
        (0.0, 0.0, &[1, 2]),
        (0.25, 0.5, &[1, 2]),
        (0.25 + 0.5 * (1.0 - tiers), 1.0, &[1, 2]),
    ];
    for (k, (avance, teneur, cases)) in attendus.into_iter().enumerate() {
        passage.avancer(&arene);
        assert_eq!(passage.avance().to_bits(), avance.to_bits(), "avance après {} pas", k + 1);
        assert_eq!(bits(passage.teneurs()), bits(&[teneur]), "teneur après {} pas", k + 1);
        assert_eq!((passage.cases(), passage.temps()), (cases, k as u32 + 1));
    }
    assert_eq!((passage.journee().entree, passage.journee().sortie), (Some(4), None));
    assert_eq!(passage.journee().traversee(), None, "pas encore sorti");
}

/// juste : sur la série d'arènes (couloir, grilles, étages, graphes au hasard), à trois tailles et sous quatre réglages
/// qui n'ont rien de rond, chaque pas est celui du blob naïf écrit d'après la doc, **bit pour bit** : les cases,
/// l'avance, les teneurs, le mouvement, l'entrée, la sortie (V-PAS-05). Deux substances ; le pont porte l'une, l'autre,
/// ou rien.
///
/// Ne couvre pas : la suite des jours (`etape_3_protocole`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn pas_a_pas_contre_le_naif() {
    let substances = [
        Substance { aversion: 0.83, absorption: 0.61, perte: 0.057 },
        Substance { aversion: 0.47, absorption: 1.9, perte: 0.31 },
    ];
    let (mut essais, mut sortis) = (0, 0);
    for p in serie() {
        let arene = p.arene();
        for cases in p.tailles(&[2, 5, 9]) {
            for (h, debit, repulsif, teneurs) in [
                (0.1, 1.3, porte(0, 1.0), [0.0, 0.0]),
                (0.23, 2.1, porte(1, 0.37), [0.7, 1.3]),
                (0.07, 3.7, porte(0, 0.61), [2.9, 0.0]),
                (0.31, 0.9, None, [0.4, 5.1]),
            ] {
                let reglage = Reglage { cases, debit, h };
                let mut passage = Passage::new(&arene, &reglage, &substances, repulsif, &teneurs).expect("se lance");
                let mut naif = Naif::au_matin(&p, cases, &teneurs);
                let quoi = format!("{cases} cases, h {h}, {repulsif:?}");
                comparer(&passage, &arene, &naif, &p, &quoi);
                for _ in 0..260 {
                    passage.avancer(&arene);
                    naif.pas(&p, &reglage, &substances, repulsif);
                    comparer(&passage, &arene, &naif, &p, &quoi);
                }
                essais += 1;
                sortis += usize::from(passage.journee().traversee().is_some());
            }
        }
    }
    assert!(essais >= 80 && sortis >= 50, "{essais} essais, {sortis} traversées seulement");
}

/// juste : loin de toute substance, la teneur est multipliée par `1 - h k` à chaque pas : un oubli exponentiel, le même
/// que le blob bouge ou non (V-PAS-06). Le produit est refait ici ; l'écart relatif permis est `1e-12` (les deux
/// écritures n'arrondissent pas pareil).
///
/// Ne couvre pas : la valeur de la perte (`etape_3_critere`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn l_oubli_est_un_produit() {
    let arene = couloir(14, 6, 9);
    for (h, perte, depart) in [(0.1, 0.00668, 1.0), (0.25, 0.4, 3.0), (0.5, 1.0, 0.125), (0.3, 0.0, 2.0)] {
        let substance = Substance { aversion: 0.9, absorption: 5.0, perte };
        let reglage = Reglage { cases: 4, debit: 1.0, h };
        let mut passage = Passage::new(&arene, &reglage, &[substance], None, &[depart]).unwrap();
        let mut attendue = depart;
        for t in 1..=400 {
            passage.avancer(&arene);
            attendue *= 1.0 - h * perte;
            let ecart = (passage.teneurs()[0] - attendue).abs();
            assert!(ecart <= 1e-12 * attendue, "h {h}, perte {perte}, pas {t} : {ecart:e}");
        }
        assert_eq!(passage.mouvement(), None, "il a fini de bouger bien avant");
    }
}

/// juste : sans perte, la teneur du soir est l'absorption fois la concentration fois le **contact** : la somme, pas
/// après pas, de `h × (cases sur le pont / cases du blob)`, refaite ici (V-PAS-07). Le contact ne s'arrête pas quand la
/// tête est passée : c'est le blob entier qui traverse. Écart relatif permis : `1e-12`.
///
/// Ne couvre pas : la perte (V-PAS-06).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_teneur_est_le_contact() {
    let arene = arene_de_l_article();
    for (concentration, absorption) in [(1.0, 0.0655), (0.4, 2.0)] {
        let substance = Substance { aversion: 0.642, absorption, perte: 0.0 };
        let mut passage = Passage::new(&arene, &BLOB_SEL, &[substance], porte(0, concentration), &[0.0]).unwrap();
        let (mut contact, mut apres_la_sortie) = (0.0, 0.0);
        for _ in 0..1440 {
            let part = passage.sur_le_pont(&arene) as f64 / 49.0;
            contact += 0.1 * part;
            apres_la_sortie += if passage.journee().sortie.is_some() { 0.1 * part } else { 0.0 };
            passage.avancer(&arene);
        }
        let attendue = absorption * concentration * contact;
        let teneur = passage.teneurs()[0];
        assert!((teneur - attendue).abs() <= 1e-12 * attendue, "teneur {teneur}, attendue {attendue}");
        assert!(apres_la_sortie > 0.2 * contact, "la queue du blob absorbe encore : {apres_la_sortie} sur {contact}");
    }
}

/// juste : deux substances ne se mélangent pas (V-PAS-08) : la teneur de celle que le pont ne porte pas ne freine rien
/// et ne fait que baisser ; celle que le pont porte évolue comme si elle était seule, bit pour bit, quel que soit son
/// rang. La doc : l'aversion d'un pas ne lit que la substance du pont.
///
/// Ne couvre pas : le critère de spécificité sur l'arène de l'article (`etape_3_critere`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn deux_substances_separees() {
    let arene = couloir(18, 6, 11);
    let reglage = Reglage { cases: 5, debit: 1.1, h: 0.15 };
    let a = Substance { aversion: 0.8, absorption: 0.9, perte: 0.02 };
    let b = Substance { aversion: 0.6, absorption: 0.3, perte: 0.11 };
    let seul = |s: Substance, m: f64, r| {
        let mut passage = Passage::new(&arene, &reglage, &[s], r, &[m]).unwrap();
        (0..300).for_each(|_| passage.avancer(&arene));
        passage
    };
    for (a_porte, substances, teneurs) in [(0, [a, b], [0.3, 4.0]), (1, [b, a], [4.0, 0.3])] {
        let mut passage = Passage::new(&arene, &reglage, &substances, porte(a_porte, 0.7), &teneurs).unwrap();
        (0..300).for_each(|_| passage.avancer(&arene));
        let (avec, sans) = (seul(a, 0.3, porte(0, 0.7)), seul(b, 4.0, None));
        assert_eq!(passage.cases(), avec.cases());
        assert_eq!(
            (passage.journee().entree, passage.journee().sortie),
            (avec.journee().entree, avec.journee().sortie)
        );
        assert_eq!(passage.teneurs()[a_porte].to_bits(), avec.teneurs()[0].to_bits(), "la substance du pont");
        assert_eq!(passage.teneurs()[1 - a_porte].to_bits(), sans.teneurs()[0].to_bits(), "l'autre");
        // le code se compare ici à lui-même : il faut au moins que le blob ait passé le pont et que les teneurs bougent
        assert!(passage.journee().traversee().is_some(), "il a passé le pont");
        assert!(passage.teneurs()[a_porte] > 0.3 && passage.teneurs()[1 - a_porte] < 4.0, "{:?}", passage.teneurs());
    }
}

/// juste : plus le blob porte de substance, plus il passe vite, jamais plus vite que sur la gélose (V-PAS-09) : la doc,
/// `a = (α C) / (1 + m)` baisse quand `m` monte. À teneur énorme, il ne reste rien de l'aversion.
///
/// Ne couvre pas : de combien (`etape_3_critere`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn plus_il_en_porte_plus_il_va_vite() {
    let arene = arene_de_l_article();
    let traversee = |m: f64, r| jouer(&arene, BLOB_SEL, &[SEL], r, &[m], 1440).traversee().expect("il passe");
    let gelose = traversee(0.0, None);
    let temps: Vec<u32> = [0.0, 0.3, 1.0, 3.0, 10.0, 1e9].iter().map(|&m| traversee(m, porte(0, 1.0))).collect();
    assert!(temps.windows(2).all(|t| t[0] > t[1]), "{temps:?}");
    assert_eq!(temps[5], gelose, "sans aversion, le temps de la gélose");
    let concentrations: Vec<u32> = [1.0, 0.6, 0.3, 0.05].iter().map(|&c| traversee(0.0, porte(0, c))).collect();
    assert!(concentrations.windows(2).all(|t| t[0] > t[1]), "moins concentré, plus vite : {concentrations:?}");
}

/// juste : un blob rassemblé n'avance plus, mais sa teneur évolue encore (V-PAS-10). Le pont touche ici la nourriture :
/// le blob s'arrête avec trois de ses quatre cases sur le pont, et sa teneur continue de monter vers l'équilibre
/// `u C (3/4) / k`, qu'elle atteint à `1e-9` près. L'entrée et la sortie ne bougent plus.
///
/// Ne couvre pas : un pont qui ne touche pas la nourriture (la teneur baisse alors, V-PAS-06).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn rassemble_il_absorbe_encore() {
    let arene = couloir(12, 5, 10);
    let substance = Substance { aversion: 0.5, absorption: 0.8, perte: 0.04 };
    let reglage = Reglage { cases: 4, debit: 1.0, h: 0.25 };
    let mut passage = Passage::new(&arene, &reglage, &[substance], porte(0, 0.5), &[0.0]).unwrap();
    while passage.mouvement().is_some() {
        passage.avancer(&arene);
    }
    assert_eq!((passage.cases(), passage.sur_le_pont(&arene)), ([8, 9, 10, 11].as_slice(), 3));
    let (journee, avance, au_repos) = (passage.journee(), passage.avance(), passage.teneurs()[0]);
    (0..4000).for_each(|_| passage.avancer(&arene));
    assert_eq!(passage.cases(), [8, 9, 10, 11]);
    assert_eq!((passage.journee().entree, passage.journee().sortie), (journee.entree, journee.sortie));
    assert_eq!(passage.avance().to_bits(), avance.to_bits(), "l'avance ne bouge plus");
    let equilibre = 0.8 * 0.5 * 0.75 / 0.04;
    assert!(au_repos < 0.95 * equilibre, "au repos, encore loin de l'équilibre : {au_repos}");
    assert!((passage.teneurs()[0] - equilibre).abs() < 1e-9, "teneur {}", passage.teneurs()[0]);
}

/// juste : l'entrée est le **premier** contact avec le pont, la sortie la **première** case d'après (V-PAS-11) : un
/// pont en deux morceaux ne compte qu'une entrée et qu'une sortie, celles du premier morceau ; un blob qui passe à côté
/// du pont n'entre jamais ; une journée trop courte s'arrête avant l'entrée, puis avant la sortie.
///
/// Ne couvre pas : les scénarios du dépôt (`etape_3_lancer`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn deux_ponts_ou_aucun() {
    // un couloir de 16 cases, le pont sur les cases 5, 6, 10, 11 ; une case par pas : la case i est prise au pas i - 2
    let graphe = grille(16, 1, 1, Voisinage::Quatre).graphe().unwrap();
    let pont = (0..16).map(|i| [5, 6, 10, 11].contains(&i)).collect();
    let arene = Arene::new(graphe, pont, 0, 15).unwrap();
    let reglage = Reglage { cases: 3, debit: 2.0, h: 0.5 };
    for (pas, entree, sortie) in
        [(2, None, None), (3, Some(3), None), (4, Some(3), None), (5, Some(3), Some(5)), (20, Some(3), Some(5))]
    {
        let journee = jouer(&arene, reglage, &[], None, &[], pas);
        assert_eq!((journee.entree, journee.sortie), (entree, sortie), "après {pas} pas");
        assert_eq!(journee.traversee(), sortie.map(|s| s - 3), "après {pas} pas");
    }
    // le pont est sur un détour (la case 5) : le plus court chemin, 0-1-2-3-4, n'y passe pas
    let graphe = a_la_main(6, &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0), (3, 4, 1.0), (1, 5, 4.0), (5, 3, 4.0)]);
    let arene = Arene::new(graphe, vec![false, false, false, false, false, true], 0, 4).unwrap();
    let journee = jouer(&arene, Reglage { cases: 2, ..reglage }, &[SEL], porte(0, 1.0), &[0.0], 50);
    assert_eq!((journee.entree, journee.sortie, journee.traversee()), (None, None, None));
    assert_eq!(bits(&journee.teneurs), bits(&[0.0]), "rien d'absorbé");
}

/// juste : la doc de `Journee::traversee` : la différence quand il est entré et sorti, `None` sinon, quoi qu'on y ait
/// mis (V-PAS-14).
///
/// Ne couvre pas : une sortie avant l'entrée, qu'aucun passage ne donne.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_traversee_d_une_journee() {
    for (entree, sortie, traversee) in
        [(Some(3), Some(10), Some(7)), (Some(3), None, None), (None, Some(10), None), (None, None, None)]
    {
        let journee = Journee { entree, sortie, teneurs: vec![] };
        assert_eq!(journee.traversee(), traversee, "{journee:?}");
    }
}

/// juste : l'avance garde son reste d'une case à l'autre (V-PAS-12) : `h × I0 = 0,3 × 1` n'est pas une fraction juste,
/// l'avance après chaque mouvement est la précédente plus `0,3`, moins 1, et jamais remise à zéro. Le compte est refait
/// ici ; un pas qui fait exactement 1 suffit à passer (`>=`).
///
/// Ne couvre pas : une aversion (V-PAS-05).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn l_avance_garde_son_reste() {
    let arene = couloir(30, 10, 12);
    let mut passage = Passage::new(&arene, &Reglage { cases: 3, debit: 1.0, h: 0.3 }, &[], None, &[]).unwrap();
    let (mut avance, mut place) = (0.0_f64, 2);
    while place < 29 {
        passage.avancer(&arene);
        avance += 0.3;
        if avance >= 1.0 {
            avance -= 1.0;
            place += 1;
        }
        assert_eq!(passage.avance().to_bits(), avance.to_bits(), "case {place}, pas {}", passage.temps());
        assert_eq!(passage.cases().last(), Some(&place), "pas {}", passage.temps());
    }
    let mut passage = Passage::new(&arene, &Reglage { cases: 3, debit: 4.0, h: 0.25 }, &[], None, &[]).unwrap();
    passage.avancer(&arene);
    assert_eq!((passage.cases(), passage.avance().to_bits()), ([1, 2, 3].as_slice(), 0.0_f64.to_bits()));
}

/// juste : la doc (« Les vérifications »), `Passage::new` : chaque borne, des deux côtés, puis l'ordre des erreurs :
/// un appel où tout est faux rend la première, et réparé une à une, il les rend toutes, dans l'ordre (V-PAS-13).
///
/// Ne couvre pas : les erreurs d'une suite de jours (`etape_3_protocole`).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn les_erreurs_et_leur_ordre() {
    let arene = couloir(12, 5, 8);
    let bon = Reglage { cases: 4, debit: 1.0, h: 0.25 };
    let s = Substance { aversion: 0.5, absorption: 1.0, perte: 0.1 };
    let essai = |r: Reglage, s: &[Substance], pont, m: &[f64]| Passage::new(&arene, &r, s, pont, m).err();
    let (nan, inf) = (f64::NAN, f64::INFINITY);
    assert_eq!(essai(bon, &[s], porte(0, 1.0), &[0.0]), None);
    // 1. une teneur par substance
    for (n, m) in [(0, 1), (1, 0), (1, 2), (2, 1)] {
        assert_eq!(essai(bon, &vec![s; n], None, &vec![0.0; m]), Some(ErreurPont::Taille), "{n} et {m}");
    }
    // 2. les cases : de 2 à 12, et le blob du matin ne touche pas le pont (cases 0 à 4 au plus)
    for (cases, erreur) in [
        (0, Some(ErreurPont::Cases)),
        (1, Some(ErreurPont::Cases)),
        (2, None),
        (5, None),
        (6, Some(ErreurPont::BlobSurLePont)),
        (12, Some(ErreurPont::BlobSurLePont)),
        (13, Some(ErreurPont::Cases)),
        (usize::MAX, Some(ErreurPont::Cases)),
    ] {
        assert_eq!(essai(Reglage { cases, ..bon }, &[s], None, &[0.0]), erreur, "{cases} cases");
    }
    // 3. le pas
    for h in [0.0, -0.25, 1.0, 1.5, nan, inf, -inf] {
        assert_eq!(essai(Reglage { h, ..bon }, &[s], None, &[0.0]), Some(ErreurPont::Pas), "h {h}");
    }
    assert_eq!(essai(Reglage { h: 1.0 - f64::EPSILON, ..bon }, &[s], None, &[0.0]), None);
    // 4. le débit : au plus une case par pas, tout juste
    for debit in [0.0, -1.0, nan, inf, 4.0 + 4.0 * f64::EPSILON, 1e300] {
        assert_eq!(essai(Reglage { debit, ..bon }, &[s], None, &[0.0]), Some(ErreurPont::Debit), "débit {debit}");
    }
    assert_eq!(essai(Reglage { debit: 4.0, ..bon }, &[s], None, &[0.0]), None);
    // 5. chaque substance : l'aversion dans [0 ; 1[, l'absorption dans [0 ; 100], la perte finie, >= 0, h k <= 0,5
    assert_eq!(ABSORPTION_MAX, 100.0);
    let bornes: [(Substance, bool); 18] = [
        (Substance { aversion: 0.0, ..s }, true),
        (Substance { aversion: 1.0 - f64::EPSILON, ..s }, true),
        (Substance { aversion: 1.0, ..s }, false),
        (Substance { aversion: -f64::EPSILON, ..s }, false),
        (Substance { aversion: nan, ..s }, false),
        (Substance { aversion: inf, ..s }, false),
        (Substance { absorption: 0.0, ..s }, true),
        (Substance { absorption: ABSORPTION_MAX, ..s }, true),
        (Substance { absorption: ABSORPTION_MAX + 1e-9, ..s }, false),
        (Substance { absorption: -1e-9, ..s }, false),
        (Substance { absorption: nan, ..s }, false),
        (Substance { absorption: inf, ..s }, false),
        (Substance { perte: 0.0, ..s }, true),
        (Substance { perte: 2.0, ..s }, true),
        (Substance { perte: 2.0 + 1e-9, ..s }, false),
        (Substance { perte: -1e-9, ..s }, false),
        (Substance { perte: nan, ..s }, false),
        (Substance { perte: inf, ..s }, false),
    ];
    for (essayee, bonne) in bornes {
        let erreur = |i| if bonne { None } else { Some(ErreurPont::Substance(i)) };
        assert_eq!(essai(bon, &[essayee], None, &[0.0]), erreur(0), "{essayee:?}");
        assert_eq!(essai(bon, &[s, s, essayee], None, &[0.0; 3]), erreur(2), "{essayee:?} au rang 2");
    }
    let mauvaise = Substance { aversion: 1.0, ..s };
    assert_eq!(essai(bon, &[s, mauvaise, mauvaise], None, &[0.0; 3]), Some(ErreurPont::Substance(1)), "la première");
    // 6. le répulsif : une substance connue, une concentration dans ]0 ; 1]
    for (rang, concentration) in [(1, 1.0), (0, 0.0), (0, -0.0), (0, -0.5), (0, 1.0 + f64::EPSILON), (0, nan), (0, inf)]
    {
        let erreur = essai(bon, &[s], porte(rang, concentration), &[0.0]);
        assert_eq!(erreur, Some(ErreurPont::Repulsif), "rang {rang}, {concentration}");
    }
    assert_eq!(essai(bon, &[], porte(0, 1.0), &[]), Some(ErreurPont::Repulsif), "aucune substance");
    assert_eq!(essai(bon, &[s], porte(0, f64::MIN_POSITIVE), &[0.0]), None);
    // 7. les teneurs : la première qui n'est pas un nombre fini >= 0
    for m in [-1e-300, nan, inf, -inf] {
        assert_eq!(essai(bon, &[s, s], None, &[0.0, m]), Some(ErreurPont::Teneur(1)), "teneur {m}");
        assert_eq!(essai(bon, &[s, s, s], None, &[0.0, m, m]), Some(ErreurPont::Teneur(1)), "teneur {m}");
    }
    assert_eq!(essai(bon, &[s], None, &[1e300]), None);
    assert_eq!(essai(bon, &[s], None, &[-0.0]), None, "-0.0 vaut 0");
    // l'ordre : tout est faux, puis on répare une chose à la fois
    let (faux, zero) = (Reglage { cases: 1, debit: 0.0, h: 0.0 }, Substance { perte: nan, ..s });
    let ordre: [Appel; 8] = [
        (faux, zero, porte(1, 1.0), &[], ErreurPont::Taille),
        (faux, zero, porte(1, 1.0), &[nan], ErreurPont::Cases),
        (Reglage { cases: 6, ..faux }, zero, porte(1, 1.0), &[nan], ErreurPont::Pas),
        (Reglage { cases: 6, debit: 0.0, ..bon }, zero, porte(1, 1.0), &[nan], ErreurPont::Debit),
        (Reglage { cases: 6, ..bon }, zero, porte(1, 1.0), &[nan], ErreurPont::Substance(0)),
        (Reglage { cases: 6, ..bon }, s, porte(1, 1.0), &[nan], ErreurPont::Repulsif),
        (Reglage { cases: 6, ..bon }, s, porte(0, 1.0), &[nan], ErreurPont::Teneur(0)),
        (Reglage { cases: 6, ..bon }, s, porte(0, 1.0), &[0.0], ErreurPont::BlobSurLePont),
    ];
    for (reglage, substance, repulsif, teneurs, attendue) in ordre {
        assert_eq!(essai(reglage, &[substance], repulsif, teneurs), Some(attendue));
    }
}
