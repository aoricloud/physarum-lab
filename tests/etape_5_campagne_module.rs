//! Étape 5, le module : le test ajouté par le juge après la campagne de fautes, pour `docs/physarum.wasm`, le module
//! WebAssembly commité. Le script Node `tests/etape_5/tampons-wasm.mjs` demande les quatre copies d'un bloc **avant**
//! d'en lire une seule, puis les relit après d'autres pas : chaque ligne qu'il écrit est comparée à celle que le
//! déroulé natif donne (`vitrine_5::natif`, jamais la vitrine). Valeurs attendues : `references/etape-5-valeurs.md`,
//! identifiant `V-CAM-04`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use physarum_lab::lancer::Deroule;
use vitrine_5::{SCENARIOS, chemin_module, lancer_le_script, natif, node_est_la, resume};

/// Les quatre résumés d'un déroulé, dans l'ordre du script : conductivités, flux, pressions, concentrations ; `-` s'il
/// n'y a rien.
fn resumes(deroule: &Deroule) -> String {
    let tiret = |v: &[f64]| if v.is_empty() { "-".to_string() } else { resume(v) };
    let (flux, pressions) = match deroule.dernier_pas() {
        Some((_, _, etat)) => (tiret(&etat.flux), tiret(&etat.pressions)),
        None => ("-".to_string(), "-".to_string()),
    };
    let concentrations = deroule.concentrations().map_or("-".to_string(), tiret);
    format!("{} {flux} {pressions} {concentrations}", tiret(deroule.conductivites()))
}

/// Lance le script sur ce cas et compare chaque ligne à celle que donne le déroulé natif.
fn verifier(numero: usize, graine: u64, avant: u32, apres: u32) {
    let module = chemin_module();
    let arguments = [
        module.to_str().expect("chemin en UTF-8").to_string(),
        numero.to_string(),
        ((graine >> 32) as u32).to_string(),
        (graine as u32).to_string(),
        avant.to_string(),
        apres.to_string(),
    ];
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let sortie = lancer_le_script("tampons-wasm.mjs", &arguments);
    assert!(sortie.status.success(), "le script échoue : {}", String::from_utf8_lossy(&sortie.stderr));
    let lues: Vec<String> = String::from_utf8(sortie.stdout).expect("UTF-8").lines().map(str::to_string).collect();

    let debut = natif(numero, graine, avant);
    let suite = natif(numero, graine, avant.saturating_add(apres));
    let (au_debut, a_la_suite) = (resumes(&debut), resumes(&suite));
    assert_ne!(au_debut, a_la_suite, "{} : le cas doit faire bouger l'état entre les deux copies", SCENARIOS[numero]);
    let attendues = [
        format!("depart 0 {}", debut.temps()),
        // Les quatre copies demandées d'abord : chaque tampon montre son tableau.
        format!("copie {} {au_debut} {au_debut} oui", debut.temps()),
        // Après d'autres pas, sans nouvelle copie : les valeurs ont changé, les tampons montrent celles d'avant.
        format!("garde {} {a_la_suite} {au_debut} oui", suite.temps()),
        // Les quatre copies redemandées dans l'ordre inverse.
        format!("copie {} {a_la_suite} {a_la_suite} oui", suite.temps()),
    ];
    assert_eq!(lues.len(), attendues.len(), "{} : nombre de lignes", SCENARIOS[numero]);
    for (lue, attendue) in lues.iter().zip(&attendues) {
        assert_eq!(lue, attendue, "{}, graine {graine}", SCENARIOS[numero]);
    }
}

/// juste : la doc de `vitrine` (« D'un bloc ») : « Chaque genre a son tampon, réécrit à chaque appel de sa fonction
/// et valable jusqu'à cet appel suivant ou jusqu'à `physarum_demarrer` ». Dans le module WebAssembly, par Node comme
/// par une page : les quatre copies demandées à la suite puis lues ensemble montrent chacune son tableau (la copie
/// d'un genre n'écrase pas celle d'un autre), les quatre tampons ne se recouvrent pas, et après d'autres pas, sans
/// nouvelle copie, ils montrent encore les valeurs d'avant ces pas ; tout égal, bit pour bit, au déroulé natif. Le
/// labyrinthe (graine 1 : un pas, puis trois), `reseau.txt` (graine `2^32 + 1` : un pas, puis quatre) et
/// `souvenir.txt`, qui a un agent (graine 1 : deux pas, puis cinq). **V-CAM-04**.
/// Ne couvre pas : un navigateur (le moteur de Node seulement) ; une copie relue après `physarum_demarrer` (elle ne
/// vaut plus) ; le contenu d'une copie lue seule, tout de suite (V-MOD-02).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn chaque_copie_garde_son_tampon() {
    if !node_est_la() {
        return;
    }
    verifier(0, 1, 1, 3);
    verifier(2, (1 << 32) + 1, 1, 4);
    verifier(3, 1, 2, 5);
}
