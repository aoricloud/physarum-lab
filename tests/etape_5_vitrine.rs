//! Étape 5, le module : les fonctions `physarum_*` de la vitrine, appelées en natif, comparées au déroulé natif
//! (`lancer::Deroule`, construit ici par `vitrine_5::natif`, jamais par la vitrine). Chaque test prend le verrou de
//! `vitrine_5` : la vitrine n'a qu'un état. Valeurs attendues : `references/etape-5-valeurs.md`, identifiants
//! `V-VIT-xx`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use physarum_lab::lancer::{Deroule, lancer};
use physarum_lab::scenario::lire_scenario;
use physarum_lab::vitrine::*;
use vitrine_5::{SCENARIOS, mots, natif, texte, verrou};

/// Les mots d'empreinte que lit la vitrine.
fn mots_lus() -> [u32; 8] {
    let mut lus = [0_u32; 8];
    for (i, mot) in lus.iter_mut().enumerate() {
        *mot = physarum_empreinte_mot(i as u32);
    }
    lus
}

/// Démarre le scénario `numero` avec la graine `graine` (coupée en deux mots de 32 bits).
fn demarrer(numero: usize, graine: u64) -> u32 {
    physarum_demarrer(numero as u32, (graine >> 32) as u32, graine as u32)
}

/// Compare tout l'état que lit la vitrine à ce déroulé natif.
fn comparer(deroule: &Deroule, quoi: &str) {
    assert_eq!(physarum_temps(), deroule.temps(), "{quoi} : temps");
    assert_eq!(physarum_duree(), deroule.nombre(), "{quoi} : durée");
    assert_eq!(mots_lus(), mots(&deroule.empreinte()), "{quoi} : empreinte");
    let conductivites = deroule.conductivites();
    for e in 0..=conductivites.len() {
        let attendue = conductivites.get(e).map_or(f64::NAN.to_bits(), |c| c.to_bits());
        assert_eq!(physarum_conductivite(e as u32).to_bits(), attendue, "{quoi} : conductivité {e}");
    }
    match deroule.dernier_pas() {
        None => {
            assert!(physarum_flux(0).is_nan() && physarum_pression(0).is_nan(), "{quoi} : avant le premier pas");
            assert_eq!((physarum_source_du_pas(), physarum_puits_du_pas()), (u32::MAX, u32::MAX), "{quoi}");
        }
        Some((source, puits, etat)) => {
            assert_eq!((physarum_source_du_pas(), physarum_puits_du_pas()), (source as u32, puits as u32), "{quoi}");
            for (e, f) in etat.flux.iter().enumerate() {
                assert_eq!(physarum_flux(e as u32).to_bits(), f.to_bits(), "{quoi} : flux {e}");
            }
            for (i, p) in etat.pressions.iter().enumerate() {
                assert_eq!(physarum_pression(i as u32).to_bits(), p.to_bits(), "{quoi} : pression {i}");
            }
            assert!(physarum_flux(etat.flux.len() as u32).is_nan(), "{quoi} : flux hors de portée");
            assert!(physarum_pression(etat.pressions.len() as u32).is_nan(), "{quoi} : pression hors de portée");
        }
    }
    match deroule.concentrations() {
        None => assert!(physarum_concentration(0).is_nan(), "{quoi} : sans agent"),
        Some(concentrations) => {
            for (i, c) in concentrations.iter().enumerate() {
                assert_eq!(physarum_concentration(i as u32).to_bits(), c.to_bits(), "{quoi} : concentration {i}");
            }
            assert!(physarum_concentration(concentrations.len() as u32).is_nan(), "{quoi}");
        }
    }
}

/// juste : la doc de `vitrine` (« Démarrer, avancer ») : `demarrer` rend 0 pour les huit scénarios, 1 hors de portée
/// (8, 9, `u32::MAX`) sans rien changer ; un démarrage oublie tout l'état d'avant. **V-VIT-02**.
/// Ne couvre pas : le code 2 (aucun scénario embarqué ne le donne).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn demarrer_et_ses_codes() {
    let _garde = verrou();
    assert_eq!(physarum_nb_scenarios(), 8);
    for (numero, nom) in SCENARIOS.iter().enumerate() {
        assert_eq!(demarrer(numero, 1), 0, "{nom}");
        comparer(&natif(numero, 1, 0), nom);
    }
    assert_eq!(demarrer(0, 1), 0);
    assert_eq!(physarum_avancer(3), 3);
    for hors in [8, 9, u32::MAX] {
        assert_eq!(physarum_demarrer(hors, 0, 1), 1, "{hors}");
        assert_eq!(physarum_temps(), 3, "un refus ne change rien");
    }
    comparer(&natif(0, 1, 3), "après les refus");
    assert_eq!(demarrer(0, 1), 0);
    comparer(&natif(0, 1, 0), "redémarré");
}

/// juste : la doc (« Démarrer, avancer ») : la graine est `graine_haute * 2^32 + graine_basse`, toute la plage d'un
/// `u64` : 0, 1, 2^32, 2^32 + 5, `u64::MAX`, comparées au déroulé natif de cette graine après 25 pas. **V-VIT-03**.
/// Ne couvre pas : les autres graines (le même calcul).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn la_graine_en_deux_mots() {
    let _garde = verrou();
    for graine in [0, 1, 1 << 32, (1 << 32) + 5, u64::MAX] {
        assert_eq!(demarrer(0, graine), 0);
        assert_eq!(physarum_avancer(25), 25);
        comparer(&natif(0, graine, 25), &format!("graine {graine}"));
    }
}

/// juste : la doc (« Démarrer, avancer ») : `avancer(n)` joue au plus `n` pas et rend le nombre joué ; il s'arrête au
/// bout ; `etat` passe de 1 à 2 ; `avancer(1)` répété et `avancer(k)` donnent le même état ; la grille seule est au
/// bout dès le démarrage. **V-VIT-04**.
/// Ne couvre pas : l'état 3 (aucun scénario embarqué ne s'arrête ; le déroulé : V-DER-08).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn avancer_et_l_etat() {
    let _garde = verrou();
    assert_eq!(demarrer(0, 2), 0);
    assert_eq!(physarum_etat(), 1);
    assert_eq!(physarum_avancer(0), 0);
    assert_eq!(physarum_avancer(10), 10);
    assert_eq!(physarum_avancer(10_000), 490, "s'arrête au bout");
    assert_eq!(physarum_etat(), 2);
    assert_eq!(physarum_pas_arret(), u32::MAX);
    assert_eq!(physarum_avancer(5), 0);
    comparer(&natif(0, 2, 500), "au bout");
    let scenario = lire_scenario(&texte(0)).expect("lisible");
    let empreinte = lancer(&scenario, 2).expect("lancer réussit").empreinte;
    assert_eq!(mots_lus(), mots(&empreinte), "au bout : l'empreinte de lancer");

    assert_eq!(demarrer(2, 4), 0);
    for _ in 0..37 {
        assert_eq!(physarum_avancer(1), 1);
    }
    let un_a_un = mots_lus();
    assert_eq!(demarrer(2, 4), 0);
    assert_eq!(physarum_avancer(37), 37);
    assert_eq!(mots_lus(), un_a_un, "avancer(1) × 37 = avancer(37)");

    assert_eq!(demarrer(7, 1), 0);
    assert_eq!((physarum_etat(), physarum_duree(), physarum_avancer(3)), (2, 0, 0), "la grille seule");
}

/// juste : la doc (« La géométrie ») : la grille, les nœuds du plan (colonne, ligne, étage), les arêtes (bouts,
/// longueur, bit pour bit), les nourritures et les murs, pour les huit scénarios, comparés au déroulé natif ; un indice
/// de plus que le dernier est hors de portée. **V-VIT-05**.
/// Ne couvre pas : la géométrie d'un scénario hors du dépôt.
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn la_geometrie() {
    let _garde = verrou();
    for (numero, quoi) in SCENARIOS.iter().enumerate() {
        let deroule = natif(numero, 1, 0);
        assert_eq!(demarrer(numero, 1), 0);
        let grille = deroule.grille();
        assert_eq!(
            (physarum_largeur(), physarum_hauteur(), physarum_etages()),
            (grille.largeur, grille.hauteur, grille.etages)
        );
        let graphe = deroule.graphe();
        assert_eq!(physarum_nb_noeuds() as usize, graphe.nb_noeuds(), "{quoi}");
        for (i, noeud) in graphe.noeuds().iter().enumerate() {
            let i = i as u32;
            let lu = (physarum_noeud_x(i), physarum_noeud_y(i), physarum_noeud_etage(i));
            assert_eq!(lu, (noeud.x as u32, noeud.y as u32, noeud.etage), "{quoi} : nœud {i}");
        }
        let n = graphe.nb_noeuds() as u32;
        assert_eq!((physarum_noeud_x(n), physarum_noeud_y(n), physarum_noeud_etage(n)), (u32::MAX, u32::MAX, u32::MAX));
        assert_eq!(physarum_nb_aretes() as usize, graphe.nb_aretes(), "{quoi}");
        for (e, arete) in graphe.aretes().iter().enumerate() {
            let e = e as u32;
            assert_eq!((physarum_arete_a(e), physarum_arete_b(e)), (arete.a as u32, arete.b as u32), "{quoi} : {e}");
            assert_eq!(physarum_longueur(e).to_bits(), arete.longueur.to_bits(), "{quoi} : longueur {e}");
        }
        let m = graphe.nb_aretes() as u32;
        assert_eq!((physarum_arete_a(m), physarum_arete_b(m)), (u32::MAX, u32::MAX));
        assert!(physarum_longueur(m).is_nan());
        let nourritures = deroule.nourritures();
        assert_eq!(physarum_nb_nourritures() as usize, nourritures.len(), "{quoi}");
        for (k, &noeud) in nourritures.iter().enumerate() {
            assert_eq!(physarum_nourriture(k as u32), noeud as u32, "{quoi} : nourriture {k}");
        }
        assert_eq!(physarum_nourriture(nourritures.len() as u32), u32::MAX);
        assert_eq!(physarum_nb_murs() as usize, deroule.murs().len(), "{quoi}");
        for (i, mur) in deroule.murs().iter().enumerate() {
            let i = i as u32;
            let lu: Vec<u32> = (0..5).map(|k| physarum_mur(i, k)).collect();
            assert_eq!(lu, [mur.x0, mur.y0, mur.x1, mur.y1, mur.etage], "{quoi} : mur {i}");
            assert_eq!(physarum_mur(i, 5), u32::MAX);
        }
        assert_eq!(physarum_mur(deroule.murs().len() as u32, 0), u32::MAX);
    }
}

/// juste : la doc (« L'état, pas après pas ») : à chaque instant, les conductivités, les flux et les pressions du
/// dernier pas, la source et le puits du pas, les concentrations de l'agent et l'empreinte que lit la vitrine sont ceux
/// du déroulé natif, bit pour bit : aux pas 0, 1, 2, 17 et au bout, pour les huit scénarios, graine 3. **V-VIT-06**.
/// Ne couvre pas : les copies d'un bloc (V-VIT-07, et `etape_5_module.rs` en WebAssembly).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn l_etat_pas_apres_pas() {
    let _garde = verrou();
    for (numero, nom) in SCENARIOS.iter().enumerate() {
        assert_eq!(demarrer(numero, 3), 0);
        let mut joues = 0;
        for cible in [0, 1, 2, 17, u32::MAX] {
            joues += physarum_avancer(cible.saturating_sub(joues));
            comparer(&natif(numero, 3, cible), &format!("{nom} au pas {cible}"));
        }
    }
}

/// juste : la doc (« D'un bloc ») : une copie rend 0 quand il n'y a rien à copier (avant le premier pas pour les flux
/// et les pressions ; sans agent pour les concentrations ; la grille seule n'a aucune conductivité), sinon une adresse
/// non nulle. **V-VIT-07**.
/// Ne couvre pas : le contenu des tampons (en natif, l'adresse est tronquée : voir `etape_5_module.rs`).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn les_copies_d_un_bloc() {
    let _garde = verrou();
    assert_eq!(demarrer(0, 1), 0);
    assert_ne!(physarum_copier_conductivites(), 0);
    assert_eq!((physarum_copier_flux(), physarum_copier_pressions()), (0, 0), "avant le premier pas");
    assert_eq!(physarum_copier_concentrations(), 0, "sans agent");
    assert_eq!(physarum_avancer(1), 1);
    assert_ne!(physarum_copier_flux(), 0);
    assert_ne!(physarum_copier_pressions(), 0);
    assert_eq!(demarrer(3, 1), 0);
    assert_ne!(physarum_copier_concentrations(), 0, "avec agent");
    assert_eq!(demarrer(7, 1), 0);
    assert_eq!(physarum_copier_conductivites(), 0, "la grille seule");
}

/// juste : la doc (« L'empreinte ») : au bout, les mots lus sont l'empreinte de `lancer` pour les huit scénarios
/// (graine 1) ; un mot hors de portée (8, 9, `u32::MAX`) vaut 0. **V-VIT-08**.
/// Ne couvre pas : le module WebAssembly (`etape_5_module.rs`).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn l_empreinte_au_bout() {
    let _garde = verrou();
    for (numero, nom) in SCENARIOS.iter().enumerate() {
        assert_eq!(demarrer(numero, 1), 0);
        physarum_avancer(u32::MAX);
        let scenario = lire_scenario(&texte(numero)).expect("lisible");
        let empreinte = lancer(&scenario, 1).expect("lancer réussit").empreinte;
        assert_eq!(mots_lus(), mots(&empreinte), "{nom}");
        for hors in [8, 9, u32::MAX] {
            assert_eq!(physarum_empreinte_mot(hors), 0);
        }
    }
}
