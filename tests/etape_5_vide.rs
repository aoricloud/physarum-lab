//! Étape 5, le module : la vitrine **avant tout démarrage**. Ce fichier est un binaire de test à lui seul, avec un seul
//! test : rien n'y appelle `physarum_demarrer` avant lui. Valeurs attendues : `references/etape-5-valeurs.md`,
//! identifiant `V-VIT-01`.

use physarum_lab::vitrine::*;

/// juste : la doc de `vitrine` (« La géométrie » : « Tant que rien n'est démarré, chaque nombre vaut 0 et chaque accès
/// est hors de portée », et les valeurs hors de portée de chaque fonction) : avant tout démarrage, `etat` vaut 0,
/// `avancer` ne joue rien, chaque nombre vaut 0, chaque accès entier `u32::MAX`, chaque valeur `NaN`, chaque copie et
/// chaque mot d'empreinte 0. **V-VIT-01**.
/// Ne couvre pas : le module WebAssembly (le même code ; voir `etape_5_module.rs`).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn avant_tout_demarrage() {
    assert_eq!(physarum_nb_scenarios(), 8);
    assert_eq!(physarum_etat(), 0);
    assert_eq!(physarum_avancer(10), 0);
    assert_eq!(physarum_etat(), 0, "avancer ne démarre rien");
    for nombre in [
        physarum_temps(),
        physarum_duree(),
        physarum_largeur(),
        physarum_hauteur(),
        physarum_etages(),
        physarum_nb_noeuds(),
        physarum_nb_aretes(),
        physarum_nb_nourritures(),
        physarum_nb_murs(),
    ] {
        assert_eq!(nombre, 0);
    }
    for entier in [
        physarum_pas_arret(),
        physarum_noeud_x(0),
        physarum_noeud_y(0),
        physarum_noeud_etage(0),
        physarum_arete_a(0),
        physarum_arete_b(0),
        physarum_nourriture(0),
        physarum_mur(0, 0),
        physarum_source_du_pas(),
        physarum_puits_du_pas(),
    ] {
        assert_eq!(entier, u32::MAX);
    }
    for valeur in [
        physarum_longueur(0),
        physarum_conductivite(0),
        physarum_flux(0),
        physarum_pression(0),
        physarum_concentration(0),
    ] {
        assert!(valeur.is_nan());
    }
    for copie in [
        physarum_copier_conductivites(),
        physarum_copier_flux(),
        physarum_copier_pressions(),
        physarum_copier_concentrations(),
    ] {
        assert_eq!(copie, 0);
    }
    for i in 0..9 {
        assert_eq!(physarum_empreinte_mot(i), 0);
    }
    assert_eq!(physarum_demarrer(8, 0, 1), 1, "un numéro hors de portée");
    assert_eq!(physarum_etat(), 0, "un refus ne démarre rien");
}
