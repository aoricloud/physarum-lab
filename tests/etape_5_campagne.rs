//! Étape 5, le module : les tests ajoutés par le juge après la campagne de fautes, pour le **déroulé**
//! (`lancer::Deroule`) ; aucune fonction de la vitrine n'est appelée ici. Chacun ferme une faiblesse que la campagne a
//! trouvée (une faute plausible que les autres tests laissaient passer). Ceux de la vitrine native sont dans
//! `etape_5_campagne_vitrine.rs`, ceux du module WebAssembly dans `etape_5_campagne_module.rs`. Valeurs attendues :
//! `references/etape-5-valeurs.md`, identifiants `V-CAM-xx`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use physarum_lab::lancer::{Deroule, ErreurLancer, lancer};
use physarum_lab::scenario::{Scenario, lire_scenario};
use vitrine_5::{SCENARIOS, natif};

fn lu(texte: &str) -> Scenario {
    lire_scenario(texte).expect("scénario lisible")
}

/// juste : la doc de `lancer` (« Ce que fait l'étape 2, partie 2M », « Les erreurs », ajouts 2 et 3), que
/// `Deroule::new` suit (« Le déroulé pas à pas ») : un `stimulus` **sans** `agent` rend la ligne de la première
/// directive restante **même si** ce stimulus est hors du plan (l'ajout 2 passe avant l'ajout 3) ; avec un `agent`, le
/// même stimulus rend sa propre ligne ; et les erreurs du plan passent avant les deux (le puits muré, une 3e
/// nourriture coupée). Des tubes et un réseau, `grille 5 4` ; chaque ligne est celle que rend le binaire de `main`
/// (`c9ce9bb`, le code de l'étape 2, avant le déroulé), constatée à part. **V-CAM-01**.
/// Ne couvre pas : un stimulus séparé du puits par les murs sans être muré (la même règle : hors du plan).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn un_stimulus_sans_agent_et_hors_du_plan() {
    let tubes = "grille 5 4\nmur 2 2 2 2 0\nsource 0 0 0\npuits 4 3 0\npas 2 0.5\n";
    let reseau = "grille 5 4\nmur 2 2 2 2 0\nnourriture 0 0 0\nnourriture 4 3 0\ndebit 1.5\nloi lineaire\npas 2 0.5\n";
    let agent = "agent 1.0 1.0 0.1 0.1\n";
    let mure = "stimulus 2 2 0 1.0 0 1\n";
    let cas = [
        // Sans agent : la première directive restante (le `mur`, ligne 2), pas la ligne du stimulus (6 ou 8).
        (format!("{tubes}{mure}"), 2, "tubes, sans agent"),
        (format!("{reseau}{mure}"), 2, "réseau, sans agent"),
        // Sans agent, un stimulus du plan puis un stimulus muré : toujours la première directive restante.
        (format!("{tubes}stimulus 0 0 0 1.0 0 1\n{mure}"), 2, "tubes, deux stimuli sans agent"),
        // Avec un agent : le stimulus muré rend sa propre ligne (7 pour les tubes, 9 pour le réseau).
        (format!("{tubes}{agent}{mure}"), 7, "tubes, avec agent"),
        (format!("{reseau}{agent}{mure}"), 9, "réseau, avec agent"),
        // Les erreurs du plan d'abord : le puits muré (ligne 4), la 3e nourriture coupée par un mur (ligne 5).
        (format!("grille 5 4\nmur 4 3 4 3 0\nsource 0 0 0\npuits 4 3 0\npas 2 0.5\n{mure}"), 4, "puits muré"),
        (
            "grille 5 4\nmur 2 0 2 3 0\nnourriture 0 0 0\nnourriture 1 3 0\nnourriture 4 0 0\ndebit 1.5\n\
             loi lineaire\npas 2 0.5\nstimulus 4 3 0 1.0 0 1\n"
                .to_string(),
            5,
            "3e nourriture coupée",
        ),
    ];
    for (texte, ligne, quoi) in cas {
        let scenario = lu(&texte);
        let attendue = Some(ErreurLancer::DirectiveInconnue(ligne));
        assert_eq!(lancer(&scenario, 1).err(), attendue, "{quoi} : lancer");
        assert_eq!(Deroule::new(&scenario, 1).err(), attendue, "{quoi} : Deroule::new");
    }
}

/// juste : la doc de `lancer` (« Le déroulé pas à pas ») : `sortie()` rend la sortie de `lancer` « quand le déroulé
/// est au bout (`temps() == nombre()`, sans arrêt), sinon `None` » : `None` à **chaque** pas d'avant le bout, le
/// dernier compris (`temps() == nombre() - 1`). Des tubes de un, deux et trois pas, regardés à chaque pas ; puis les
/// sept scénarios simulés du dépôt, graine 1, arrêtés un pas avant le bout. **V-CAM-02**.
/// Ne couvre pas : un déroulé arrêté (V-DER-08), ni les pas du milieu des scénarios du dépôt (V-DER-03 : 0 et 250).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn pas_de_sortie_avant_le_dernier_pas() {
    for nombre in 1..=3_u32 {
        let scenario = lu(&format!("grille 5 4\nsource 0 0 0\npuits 4 3 0\npas {nombre} 0.5\n"));
        let mut deroule = Deroule::new(&scenario, 1).expect("se lance");
        for t in 0..nombre {
            assert_eq!(deroule.temps(), t);
            assert!(deroule.sortie().is_none(), "{nombre} pas : pas de sortie au pas {t}");
            assert_eq!(deroule.avancer(), Ok(true));
        }
        assert_eq!(deroule.sortie(), Some(lancer(&scenario, 1).expect("lancer réussit")), "{nombre} pas : au bout");
    }
    for (numero, nom) in SCENARIOS.iter().enumerate().take(7) {
        let nombre = natif(numero, 1, 0).nombre();
        assert!(nombre > 0, "{nom} est simulé");
        let mut deroule = natif(numero, 1, nombre - 1);
        assert_eq!(deroule.temps(), nombre - 1, "{nom}");
        assert!(deroule.sortie().is_none(), "{nom} : pas de sortie un pas avant le bout");
        assert_eq!(deroule.avancer(), Ok(true), "{nom}");
        assert!(deroule.sortie().is_some(), "{nom} : la sortie au bout");
    }
}
