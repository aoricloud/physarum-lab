//! Étape 5, le module : le test ajouté par le juge après la campagne de fautes, pour la **vitrine native** (les
//! fonctions `physarum_*` appelées comme des fonctions Rust). Il fixe le fait qui rend trois valeurs de la vitrine hors
//! d'atteinte par ses huit scénarios : aucun ne s'arrête. Valeurs attendues : `references/etape-5-valeurs.md`,
//! identifiant `V-CAM-03`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use physarum_lab::vitrine::*;
use vitrine_5::{SCENARIOS, verrou};

/// La durée de chaque scénario embarqué, par numéro : le `nombre` de sa directive `pas`, lu dans `scenarios/` et
/// écrit ici à la main (0 pour la grille seule, qui n'a pas de directive).
const DUREES: [u32; 8] = [500, 600, 400, 400, 300, 300, 300, 0];

/// juste : la doc de `vitrine` (« Démarrer, avancer » : « aucun des huit scénarios ne s'arrête ») et les durées lues
/// dans `scenarios/` : pour les huit scénarios et les graines 1, 2 et 3 (la tournée de la vitrine), `demarrer` rend 0
/// (jamais 2), `avancer(u32::MAX)` joue toute la durée, puis plus rien ; `etat` vaut 1 puis 2 (2 dès le démarrage pour
/// la grille seule), **jamais 3**, et `pas_arret` vaut `u32::MAX` du début à la fin. **V-CAM-03**.
/// Ne couvre pas : les autres graines ; le code 2 de `demarrer`, l'état 3 et un `pas_arret` qui donne un numéro
/// (aucun scénario embarqué n'y mène : le déroulé arrêté est éprouvé à part, V-DER-08 et V-DER-11).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn les_huit_scenarios_vont_au_bout() {
    let _garde = verrou();
    for (numero, nom) in SCENARIOS.iter().enumerate() {
        let duree = DUREES[numero];
        for graine in [1, 2, 3] {
            let quoi = format!("{nom}, graine {graine}");
            assert_eq!(physarum_demarrer(numero as u32, 0, graine), 0, "{quoi} : démarré");
            assert_eq!(physarum_duree(), duree, "{quoi} : durée");
            assert_eq!(physarum_etat(), if duree == 0 { 2 } else { 1 }, "{quoi} : état au départ");
            assert_eq!(physarum_pas_arret(), u32::MAX, "{quoi} : pas d'arrêt au départ");
            assert_eq!(physarum_avancer(u32::MAX), duree, "{quoi} : toute la durée");
            assert_eq!(physarum_temps(), duree, "{quoi} : temps au bout");
            assert_eq!(physarum_etat(), 2, "{quoi} : au bout, pas arrêté");
            assert_eq!(physarum_pas_arret(), u32::MAX, "{quoi} : pas d'arrêt au bout");
            assert_eq!(physarum_avancer(1), 0, "{quoi} : plus rien à jouer");
            assert_eq!((physarum_etat(), physarum_pas_arret()), (2, u32::MAX), "{quoi} : toujours au bout");
        }
    }
}
