//! Étape 3 : le critère, écrit et daté avant toute mesure. **Une mémoire faite de la seule substance absorbée, qui
//! s'oublie à la vitesse mesurée par la chimie, suffit-elle à donner les temps de passage publiés, jour après jour ?**
//! (En rapport au témoin du même jour : les minutes elles-mêmes ne sont pas visées.)
//! Valeurs attendues : `references/etape-3-valeurs.md`, identifiants `V-CRI-xx`.
//!
//! Les nombres visés sont ceux de Boisseau, Vogel et Dussutour (2016, quinine, figure 2) et de Vogel et Dussutour
//! (2016, sel, figure 2), lus au pixel. On compare chaque jour le **rapport** du temps de traversée à celui des témoins
//! du même jour. Calés : l'échelle de temps, l'oubli (sur le sodium) et deux nombres par substance (sur les jours 1 et
//! 2). Tout le reste est prédit, à 15 % près.

#[path = "common/pont_3.rs"]
mod pont_3;

use physarum_lab::habituation::{Journee, Passage, Protocole, Reglage, Repulsif, Substance};
use pont_3::{BLOB_QUININE, BLOB_SEL, JOUR, QUININE, SEL, arene_de_l_article, porte};

/// La tolérance du critère sur chaque rapport prédit : 15 %.
const TOLERANCE: f64 = 0.15;

/// Ce que publient les deux articles : le rapport « exposés sur témoins » de chaque jour, et le temps des témoins sur
/// la gélose, en minutes, qui donne l'échelle de temps.
struct Publie {
    nom: &'static str,
    entrainement: [f64; 5],
    jour_6: f64,
    jour_9: f64,
    gelose: f64,
}

const SEL_PUBLIE: Publie =
    Publie { nom: "sel", entrainement: [2.45, 1.63, 1.57, 1.58, 1.55], jour_6: 0.558, jour_9: 0.981, gelose: 130.0 };
const QUININE_PUBLIEE: Publie =
    Publie { nom: "quinine", entrainement: [2.82, 2.11, 2.10, 2.09, 1.97], jour_6: 0.648, jour_9: 0.939, gelose: 74.6 };

const LES_DEUX: [(&Publie, Reglage, Substance); 2] =
    [(&SEL_PUBLIE, BLOB_SEL, SEL), (&QUININE_PUBLIEE, BLOB_QUININE, QUININE)];

/// Joue une suite de jours dans l'arène de l'article.
fn jours(reglage: Reglage, substances: &[Substance], ponts: &[Option<Repulsif>]) -> Vec<Journee> {
    Protocole::new(arene_de_l_article(), reglage, substances.to_vec(), ponts.to_vec(), JOUR).expect("se lance").finir()
}

/// Les temps de traversée de chaque jour, en minutes.
fn traversees(journees: &[Journee]) -> Vec<f64> {
    journees.iter().map(|j| f64::from(j.traversee().expect("il passe le pont"))).collect()
}

/// Les neuf jours des exposés : six jours avec la substance (le sixième est le test), deux jours de gélose, un dernier
/// test.
fn exposes(reglage: Reglage, s: Substance) -> Vec<Journee> {
    let p = porte(0, 1.0);
    jours(reglage, &[s], &[p, p, p, p, p, p, None, None, p])
}

/// Les neuf jours des témoins : cinq jours de gélose, puis les mêmes que les exposés.
fn temoins(reglage: Reglage, s: Substance) -> Vec<Journee> {
    let p = porte(0, 1.0);
    jours(reglage, &[s], &[None, None, None, None, None, p, None, None, p])
}

/// Les temps des exposés, et leurs rapports à ceux des témoins, jour par jour.
fn courbe(reglage: Reglage, s: Substance) -> (Vec<f64>, Vec<f64>) {
    let (exposes, temoins) = (traversees(&exposes(reglage, s)), traversees(&temoins(reglage, s)));
    let rapports = exposes.iter().zip(&temoins).map(|(e, t)| e / t).collect();
    (exposes, rapports)
}

/// L'écart relatif d'une valeur du modèle à la valeur publiée.
fn ecart(modele: f64, publie: f64) -> f64 {
    modele / publie - 1.0
}

/// Vrai si les jours 1 et 2 sont ceux publiés, à 1 % près : le modèle est calé.
fn cale(rapports: &[f64], publie: &Publie) -> bool {
    (0..2).all(|j| ecart(rapports[j], publie.entrainement[j]).abs() <= 0.01)
}

/// K1 : les rapports des jours 3 à 6 à 15 % près, et un temps qui ne remonte jamais pendant l'entraînement.
fn il_apprend(temps: &[f64], rapports: &[f64], publie: &Publie) -> bool {
    let entrainement = (2..5).all(|j| ecart(rapports[j], publie.entrainement[j]).abs() <= TOLERANCE);
    let test = ecart(rapports[5], publie.jour_6).abs() <= TOLERANCE;
    entrainement && test && temps[..6].windows(2).all(|t| t[1] <= t[0])
}

/// K2 : le rapport du jour 9 à 15 % près, et la moitié au moins de ce que l'entraînement avait fait perdre, regagnée.
fn il_oublie(temps: &[f64], rapports: &[f64], publie: &Publie) -> bool {
    let regagne = (temps[8] - temps[5]) / (temps[0] - temps[5]);
    ecart(rapports[8], publie.jour_9).abs() <= TOLERANCE && regagne >= 0.5
}

/// juste : l'oubli vient de la chimie, pas du comportement (V-CRI-01). Boussard et al. (2019, figure 2d) : l'excès de
/// sodium d'un blob entraîné sur un témoin est de `0,0777 - 0,01379` au jour 6 et de `0,02376 - 0,01444` au jour 8, en
/// % du poids frais : il en reste 14,6 %. Deux jours de gélose laissent la même part de la teneur, à 0,1 point près (la
/// perte est écrite avec trois chiffres). **La quinine a la même perte** : une hypothèse, sans mesure trouvée.
///
/// Ne couvre pas : le troisième jour, où les auteurs trouvent encore 16,3 % quand le modèle continue d'oublier.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn l_oubli_vient_du_sodium() {
    let publie = (0.02376 - 0.01444) / (0.0777 - 0.01379);
    for (_, reglage, substance) in LES_DEUX {
        let arene = arene_de_l_article();
        let mut passage = Passage::new(&arene, &reglage, &[substance], None, &[1.0]).unwrap();
        (0..2 * JOUR).for_each(|_| passage.avancer(&arene));
        let reste = passage.teneurs()[0];
        assert!((reste - publie).abs() <= 0.001, "il reste {reste}, publié {publie}");
    }
    assert_eq!(SEL.perte, QUININE.perte);
}

/// juste : ce qui est calé (V-CRI-02) : la gélose se passe en 130 minutes (sel, jours 7 et 8 de l'article : 130,1) et
/// en 74,6 (quinine, moyenne des neuf jours des témoins), à 1 % près ; les rapports des jours 1 et 2 sont ceux publiés,
/// à 1 % près.
///
/// Ne couvre pas : les jours prédits (V-CRI-03 et V-CRI-04).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn ce_qui_est_cale() {
    for (publie, reglage, substance) in LES_DEUX {
        let gelose = traversees(&jours(reglage, &[substance], &[None]))[0];
        assert!(ecart(gelose, publie.gelose).abs() <= 0.01, "{} : {gelose} min sur la gélose", publie.nom);
        let (_, rapports) = courbe(reglage, substance);
        assert!(cale(&rapports, publie), "{} : {rapports:?}", publie.nom);
    }
}

/// juste : **K1, il apprend** (V-CRI-03). Les rapports prédits des jours 3, 4, 5 et 6 sont chacun à 15 % près de ceux
/// publiés, pour le sel et pour la quinine, et le temps ne remonte jamais d'un jour à l'autre pendant l'entraînement.
///
/// Ne couvre pas : la dispersion entre les blobs, ni l'accélération des témoins du sel au fil des jours, que le
/// modèle n'explique pas (d'où les rapports).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k1_il_apprend() {
    for (publie, reglage, substance) in LES_DEUX {
        let (temps, rapports) = courbe(reglage, substance);
        assert!(il_apprend(&temps, &rapports, publie), "{} : temps {temps:?}, rapports {rapports:?}", publie.nom);
        assert!(temps[5] < 0.75 * temps[0], "{} : la baisse est franche, {temps:?}", publie.nom);
    }
}

/// juste : **K2, il oublie** (V-CRI-04). Après deux jours de gélose, le rapport prédit du jour 9 est à 15 % près de
/// celui publié, pour les deux substances, et le temps a regagné au moins la moitié de ce que l'entraînement avait fait
/// perdre.
///
/// Ne couvre pas : un repos plus long, ni la dormance (un mois, dans l'article de 2019).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k2_il_oublie() {
    for (publie, reglage, substance) in LES_DEUX {
        let (temps, rapports) = courbe(reglage, substance);
        assert!(il_oublie(&temps, &rapports, publie), "{} : temps {temps:?}, rapports {rapports:?}", publie.nom);
    }
}

/// juste : **K3, la gélose n'en sait rien** (V-CRI-05) : les jours 7 et 8, l'entraîné et le témoin passent la gélose en
/// des temps égaux à 5 % près (article du sel : 130,1 et 136,7 minutes).
///
/// Ne couvre pas : un effet de la substance sur la marche elle-même.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k3_la_gelose_n_en_sait_rien() {
    for (publie, reglage, substance) in LES_DEUX {
        let (_, rapports) = courbe(reglage, substance);
        assert!((6..8).all(|j| (rapports[j] - 1.0).abs() <= 0.05), "{} : {rapports:?}", publie.nom);
    }
}

/// juste : **K4, il ne confond pas** (V-CRI-06) : entraîné cinq jours à une substance, le blob passe un pont de l'autre
/// comme un blob jamais entraîné, à 5 % près, et bien moins vite qu'un blob entraîné à celle-là (Boisseau et al. : la
/// quinine et la caféine). Les deux substances sont ici le sel et la quinine, dans les deux souches et les deux sens.
///
/// Ne couvre pas : la caféine, dont l'aversion se voit au bord du pont et pas pendant la traversée.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k4_il_ne_confond_pas() {
    for reglage in [BLOB_SEL, BLOB_QUININE] {
        for (apprise, autre) in [(0, 1), (1, 0)] {
            let apres = |entrainement, test| {
                let e = entrainement;
                *traversees(&jours(reglage, &[SEL, QUININE], &[e, e, e, e, e, test])).last().unwrap()
            };
            let (a, b) = (porte(apprise, 1.0), porte(autre, 1.0));
            let (confondu, naif, entraine) = (apres(a, b), apres(None, b), apres(b, b));
            assert!(ecart(confondu, naif).abs() <= 0.05, "entraîné à {apprise} : {confondu}, naïf : {naif}");
            assert!(entraine < 0.8 * naif, "entraîné à {autre} : {entraine}, naïf : {naif}");
        }
    }
}

/// juste : **K5, la mémoire est la substance** (V-CRI-07) : vidé de sa substance, un blob entraîné repasse comme un
/// naïf ; chargé de la même quantité, un naïf passe comme un entraîné, à 1 % près (Boussard et al. : un blob forcé
/// d'absorber du sel devient moins averse sans aucun entraînement).
///
/// Ne couvre pas : la preuve que ce soit vrai d'un vrai blob ; dans le modèle, rien d'autre ne passe d'un jour à
/// l'autre.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k5_la_memoire_est_la_substance() {
    for (publie, reglage, substance) in LES_DEUX {
        let journees = exposes(reglage, substance);
        let temps = traversees(&journees);
        let arene = arene_de_l_article();
        let avec = |teneur: f64| {
            let mut passage = Passage::new(&arene, &reglage, &[substance], porte(0, 1.0), &[teneur]).unwrap();
            (0..JOUR).for_each(|_| passage.avancer(&arene));
            traversees(&[passage.journee()])[0]
        };
        let (vide, charge) = (avec(0.0), avec(journees[4].teneurs[0]));
        assert!(ecart(vide, temps[0]).abs() <= 0.01, "{} : vidé {vide}, naïf {}", publie.nom, temps[0]);
        assert!(ecart(charge, temps[5]).abs() <= 0.01, "{} : chargé {charge}, entraîné {}", publie.nom, temps[5]);
    }
}

/// La teneur d'un blob posé tout entier `pas` minutes sur du sel à cette concentration : le pas de la doc, avec toutes
/// ses cases au contact (`n / N = 1`).
fn tout_entier_sur_du_sel(concentration: f64, pas: u32) -> f64 {
    let mut m = 0.0;
    for _ in 0..pas {
        m += BLOB_SEL.h * (SEL.absorption * concentration - SEL.perte * m);
    }
    m
}

/// juste : **K6, deux autres expériences, sans rien recaler** (V-CRI-08), de Boussard et al. (2019), sur le sel. On
/// compare la part de l'aversion qui reste (`temps sur sel / temps sur gélose - 1`, entraîné sur naïf) à celle de leur
/// indice : six jours posé sur une nourriture à 50 mM, puis un pont à 100 mM : publié `0,44 / 5,80 = 0,08`, permis au
/// plus 0,20 ; deux heures d'absorption forcée à 100 mM, puis une arène à 100 mM : publié `0,37` (vitesse) et `0,56`
/// (premier pseudopode), permis de 0,15 à 0,65. La concentration 1 du modèle est celle de Vogel et Dussutour : 150 mM.
///
/// Ne couvre pas : la valeur de leur indice, qui n'est pas un temps de passage. Le premier nombre n'est tenu que de peu
/// (0,165 pour 0,20, deux fois le publié). Le second ne l'est que compté en excès de temps sur un pont : compté comme
/// leur `0,37`, en perte de vitesse dans une arène toute salée, le modèle donne de 0,69 à 0,80, hors de la bande.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k6_deux_autres_experiences() {
    let arene = arene_de_l_article();
    let temps = |teneur: f64, r| {
        let mut passage = Passage::new(&arene, &BLOB_SEL, &[SEL], r, &[teneur]).unwrap();
        (0..JOUR).for_each(|_| passage.avancer(&arene));
        traversees(&[passage.journee()])[0]
    };
    let (gelose, pont_a_100) = (temps(0.0, None), porte(0, 100.0 / 150.0));
    let aversion = |teneur: f64| temps(teneur, pont_a_100) / gelose - 1.0;
    let naif = aversion(0.0);
    let six_jours = aversion(tout_entier_sur_du_sel(50.0 / 150.0, 6 * JOUR)) / naif;
    assert!(six_jours <= 0.20, "six jours à 50 mM : il reste {six_jours} de l'aversion");
    let deux_heures = aversion(tout_entier_sur_du_sel(100.0 / 150.0, 120)) / naif;
    assert!((0.15..=0.65).contains(&deux_heures), "deux heures à 100 mM : il reste {deux_heures} de l'aversion");
}

/// juste : **K7, le critère sait dire non** (V-CRI-09) : le même modèle **sans oubli**, recalé de la même façon sur les
/// jours 1 et 2 (vérifié ici, à 1 % près), échoue à K2 pour les deux substances : au jour 9 il est resté habitué. Sans
/// absorption, il n'apprend pas : le temps du jour 6 est celui du jour 1.
///
/// Ne couvre pas : un autre mécanisme de mémoire, qui tiendrait peut-être aussi.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn k7_le_critere_sait_dire_non() {
    let sans_oubli = [
        (&SEL_PUBLIE, BLOB_SEL, Substance { aversion: 0.6193, absorption: 0.03231, perte: 0.0 }),
        (&QUININE_PUBLIEE, BLOB_QUININE, Substance { aversion: 0.6590, absorption: 0.01792, perte: 0.0 }),
    ];
    for (publie, reglage, substance) in sans_oubli {
        let (temps, rapports) = courbe(reglage, substance);
        assert!(cale(&rapports, publie), "{} sans oubli, mal calé : {rapports:?}", publie.nom);
        assert!(!il_oublie(&temps, &rapports, publie), "{} sans oubli : {rapports:?}", publie.nom);
        assert!(ecart(rapports[8], publie.jour_9) < -TOLERANCE, "{} sans oubli : {rapports:?}", publie.nom);
    }
    for (publie, reglage, substance) in LES_DEUX {
        let (temps, rapports) = courbe(reglage, Substance { absorption: 0.0, ..substance });
        assert!(temps[..6].iter().all(|t| *t == temps[0]), "{} sans absorption : {temps:?}", publie.nom);
        assert!(!il_apprend(&temps, &rapports, publie), "{} sans absorption : {rapports:?}", publie.nom);
    }
}

/// juste : l'oubli que la chimie donne est dans la fenêtre que le comportement accepte, et cette fenêtre a deux bords
/// (V-CRI-10). Recalé à chaque fois sur les jours 1 et 2 (vérifié ici), le modèle du sel passe s'il reste 10 % ou 20 %
/// de la substance après deux jours ; il rate s'il en reste 2 % (il désapprend d'un jour à l'autre : jour 6 trop lent)
/// ou 40 % (il n'a pas assez oublié au jour 9).
///
/// Ne couvre pas : les bords exacts (mesurés à part : de 5 % à 22 % pour le sel, de 1 % à 30 % pour la quinine).
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_fenetre_d_oubli() {
    for (reste, aversion, absorption, perte, apprend, oublie) in [
        (0.02, 0.6791, 0.13109, 0.01357, false, true),
        (0.10, 0.6477, 0.07486, 0.00799, true, true),
        (0.20, 0.6370, 0.05829, 0.00559, true, true),
        (0.40, 0.6291, 0.04544, 0.00318, true, false),
    ] {
        let (temps, rapports) = courbe(BLOB_SEL, Substance { aversion, absorption, perte });
        let quoi = format!("reste {reste} : temps {temps:?}, rapports {rapports:?}");
        assert!(cale(&rapports, &SEL_PUBLIE), "mal calé, {quoi}");
        assert_eq!(il_apprend(&temps, &rapports, &SEL_PUBLIE), apprend, "K1, {quoi}");
        assert_eq!(il_oublie(&temps, &rapports, &SEL_PUBLIE), oublie, "K2, {quoi}");
    }
}

/// juste : le temps mis à **entrer** sur le pont baisse avec l'entraînement et remonte après le repos (V-CRI-11), comme
/// sur la figure 1 de Boisseau et al. (quinine : 154,6 minutes au jour 1, 60,0 au jour 6, 87,5 au jour 9) ; sur la
/// gélose, celui des témoins ne bouge pas.
///
/// Ne couvre pas : ses valeurs, qui ne sont pas visées : le modèle baisse beaucoup moins que le blob.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn le_temps_d_entree() {
    for (publie, reglage, substance) in LES_DEUX {
        let entrees = |j: &[Journee]| -> Vec<u32> { j.iter().map(|j| j.entree.expect("il entre")).collect() };
        let e = entrees(&exposes(reglage, substance));
        assert!(e[..6].windows(2).all(|t| t[1] <= t[0]) && e[5] < e[0], "{} : {e:?}", publie.nom);
        assert!(e[8] > e[5] && e[6] < e[5] && e[6] == e[7], "{} : {e:?}", publie.nom);
        let t = entrees(&temoins(reglage, substance));
        assert!(t[..5].iter().all(|x| *x == e[6]) && t[5] == e[0], "{}, témoins : {t:?}", publie.nom);
    }
}

/// juste : la taille du blob ne fait pas le résultat (V-CRI-12) : avec 25 et 61 cases au lieu de 49, recalé sur les
/// jours 1 et 2 (vérifié ici), le modèle tient K1 et K2 pour les deux substances.
///
/// Ne couvre pas : toute taille ; avec 37 cases, mesuré à part, la quinine remonte d'une minute un jour sur l'autre
/// (l'arrondi des pas), et la règle « ne remonte jamais » est ratée à la lettre.
#[test]
#[cfg_attr(not(feature = "etape-3"), ignore)]
fn la_taille_du_blob() {
    for (publie, debit, cases, aversion, absorption) in [
        (&SEL_PUBLIE, 1.0, 25, 0.7013, 0.08511),
        (&SEL_PUBLIE, 1.0, 61, 0.6244, 0.05157),
        (&QUININE_PUBLIEE, 1.74, 25, 0.7058, 0.05625),
        (&QUININE_PUBLIEE, 1.74, 61, 0.6577, 0.02285),
    ] {
        let reglage = Reglage { cases, debit, h: 0.1 };
        let (temps, rapports) = courbe(reglage, Substance { aversion, absorption, perte: SEL.perte });
        let quoi = format!("{}, {cases} cases : temps {temps:?}, rapports {rapports:?}", publie.nom);
        assert!(cale(&rapports, publie), "mal calé, {quoi}");
        assert!(il_apprend(&temps, &rapports, publie), "K1, {quoi}");
        assert!(il_oublie(&temps, &rapports, publie), "K2, {quoi}");
    }
}
