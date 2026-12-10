//! Étape 5, le module : `docs/physarum.wasm`, le module WebAssembly commité. Sa forme (aucune importation, les
//! trente-trois exportations de la doc avec leur signature, la mémoire, la taille), puis son comportement : le script
//! Node `tests/etape_5/etat-wasm.mjs` le fait tourner comme une page, et chaque ligne qu'il écrit est comparée à celle
//! que le déroulé natif donne (`vitrine_5::natif`, jamais la vitrine). Valeurs attendues :
//! `references/etape-5-valeurs.md`, identifiants `V-MOD-xx`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use physarum_lab::lancer::Deroule;
use vitrine_5::{
    FONCTIONS, SCENARIOS, analyser, chemin_module, lancer_le_script, lire_module, natif, node_est_la, reference,
    resume, resume_entiers,
};

/// La taille permise du module : moins d'un mébioctet.
const TAILLE_MAX: usize = 1 << 20;

/// juste : la doc de `vitrine` : le module est en version 1, sans **aucune importation**, et exporte exactement les
/// trente-trois fonctions de la doc, chacune avec sa signature, plus `memory`, rien d'autre ; il pèse moins d'un
/// mébioctet. **V-MOD-01**.
/// Ne couvre pas : ce que font les fonctions (V-MOD-02).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn la_forme_du_module() {
    let octets = lire_module();
    assert!(octets.len() < TAILLE_MAX, "le module pèse {} octets", octets.len());
    let module = analyser(&octets);
    assert_eq!(module.importations, 0, "aucune importation");
    let mut noms: Vec<&str> = module.exportations.iter().map(|x| x.nom.as_str()).collect();
    noms.sort_unstable();
    let mut attendus: Vec<&str> = FONCTIONS.iter().map(|f| f.0).chain(["memory"]).collect();
    attendus.sort_unstable();
    assert_eq!(noms, attendus, "les exportations");
    let memoire = module.exportations.iter().find(|x| x.nom == "memory").expect("memory");
    assert_eq!(memoire.genre, 2, "memory est une mémoire");
    for (nom, parametres, resultats) in FONCTIONS {
        let exportation = module.exportations.iter().find(|x| x.nom == nom).expect("exportée");
        assert_eq!(exportation.genre, 0, "{nom} est une fonction");
        let indice = exportation.indice as usize;
        assert!(indice >= module.importations as usize, "{nom} est définie dans le module");
        let type_indice = module.fonctions[indice - module.importations as usize] as usize;
        let (p, r) = &module.types[type_indice];
        assert_eq!((p.as_slice(), r.as_slice()), (parametres, resultats), "la signature de {nom}");
    }
}

/// Les lignes que le script doit écrire pour ce scénario, cette graine et ces morceaux, d'après le déroulé natif.
fn lignes_attendues(numero: usize, graine: u64, morceaux: &[u32]) -> Vec<String> {
    let mut lignes = vec!["vide 0 0 nan 0".to_string(), "refus 1".to_string(), "demarre 0".to_string()];
    let depart = natif(numero, graine, 0);
    let graphe = depart.graphe();
    let grille = depart.grille();
    let noeuds: Vec<u32> = graphe.noeuds().iter().flat_map(|n| [n.x as u32, n.y as u32, n.etage]).collect();
    let aretes: Vec<u32> = graphe.aretes().iter().flat_map(|a| [a.a as u32, a.b as u32]).collect();
    let longueurs: Vec<f64> = graphe.aretes().iter().map(|a| a.longueur).collect();
    let nourritures: Vec<u32> = depart.nourritures().iter().map(|&n| n as u32).collect();
    let murs: Vec<u32> = depart.murs().iter().flat_map(|m| [m.x0, m.y0, m.x1, m.y1, m.etage]).collect();
    let tiret = |v: &[f64]| if v.is_empty() { "-".to_string() } else { resume(v) };
    lignes.push(format!(
        "geometrie {} {} {} {} {} {} {} {} {} {} {} {}",
        grille.largeur,
        grille.hauteur,
        grille.etages,
        graphe.nb_noeuds(),
        graphe.nb_aretes(),
        nourritures.len(),
        depart.murs().len(),
        resume_entiers(&noeuds),
        resume_entiers(&aretes),
        tiret(&longueurs),
        resume_entiers(&nourritures),
        resume_entiers(&murs),
    ));
    let mut cible = 0_u32;
    for &k in morceaux {
        let avant = cible.min(depart.nombre());
        cible = cible.saturating_add(k);
        let deroule: Deroule = natif(numero, graine, cible);
        let joues = deroule.temps() - avant;
        let etat = if deroule.temps() < deroule.nombre() { 1 } else { 2 };
        let (source, puits, flux, pressions) = match deroule.dernier_pas() {
            Some((s, p, e)) => (s as u32, p as u32, tiret(&e.flux), tiret(&e.pressions)),
            None => (u32::MAX, u32::MAX, "-".to_string(), "-".to_string()),
        };
        let conductivites = tiret(deroule.conductivites());
        let concentrations = deroule.concentrations().map_or("-".to_string(), tiret);
        lignes.push(format!(
            "pas {joues} {} {} {etat} {} {source} {puits} {conductivites} {conductivites} {flux} {flux} {pressions} \
             {pressions} {concentrations} {concentrations}",
            deroule.temps(),
            deroule.nombre(),
            deroule.empreinte(),
        ));
    }
    lignes
}

/// Lance le script sur ce cas et compare chaque ligne à l'attendue.
fn verifier(numero: usize, graine: u64, morceaux: &[u32]) {
    let texte_morceaux: Vec<String> = morceaux.iter().map(u32::to_string).collect();
    let module = chemin_module();
    let arguments = [
        module.to_str().expect("chemin en UTF-8").to_string(),
        numero.to_string(),
        ((graine >> 32) as u32).to_string(),
        (graine as u32).to_string(),
        texte_morceaux.join(","),
    ];
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let sortie = lancer_le_script("etat-wasm.mjs", &arguments);
    assert!(sortie.status.success(), "le script échoue : {}", String::from_utf8_lossy(&sortie.stderr));
    let lues: Vec<String> = String::from_utf8(sortie.stdout).expect("UTF-8").lines().map(str::to_string).collect();
    let attendues = lignes_attendues(numero, graine, morceaux);
    assert_eq!(lues.len(), attendues.len(), "{} : nombre de lignes", SCENARIOS[numero]);
    for (lue, attendue) in lues.iter().zip(&attendues) {
        assert_eq!(lue, attendue, "{}, graine {graine}", SCENARIOS[numero]);
    }
}

/// juste : la doc de `vitrine`, rejouée dans le module WebAssembly par Node comme par une page : avant tout
/// démarrage, le refus d'un numéro hors de portée, la géométrie, puis après chaque morceau de pas le nombre joué, le
/// temps, la durée, l'état, l'empreinte, la source et le puits du pas, et les conductivités, flux, pressions et
/// concentrations lus un par un **et** d'un bloc : tout égal, bit pour bit, au déroulé natif. Les huit scénarios ; le
/// labyrinthe avec les graines 1, 2 et 3 (la tournée de la vitrine) ; une graine sur 64 bits. **V-MOD-02**.
/// Ne couvre pas : un navigateur (le moteur de Node seulement), l'état 3 (aucun scénario embarqué ne s'arrête).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn le_module_calcule_comme_le_natif() {
    if !node_est_la() {
        return;
    }
    for graine in [1, 2, 3] {
        verifier(0, graine, &[0, 1, 4, 17, 78, 400, 10]);
    }
    verifier(1, u64::MAX, &[0, 3, 600]);
    verifier(2, 1, &[0, 1, 50, 400]);
    verifier(3, 1, &[0, 1, 99, 2, 400]);
    verifier(4, 7, &[0, 300]);
    verifier(5, (1 << 32) + 1, &[0, 300]);
    verifier(6, 1, &[0, 300]);
    verifier(7, 1, &[0, 5]);
}

/// juste : les empreintes de référence du dépôt (`references/*-graine-1.empreinte`, figées depuis les étapes 0 à 2)
/// sont celles que le module WebAssembly atteint au bout, graine 1 : le labyrinthe, la diagonale, le réseau, le
/// souvenir et la grille seule. **V-MOD-03**.
/// Ne couvre pas : les autres graines (V-MOD-02).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn les_references_dans_le_module() {
    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let chemin = module.to_str().expect("chemin en UTF-8");
    for (numero, fichier) in [(0, "labyrinthe"), (1, "chemin"), (2, "reseau"), (3, "souvenir"), (7, "grille")] {
        let sortie = lancer_le_script("etat-wasm.mjs", &[chemin, &numero.to_string(), "0", "1", "4294967295"]);
        assert!(sortie.status.success(), "le script échoue : {}", String::from_utf8_lossy(&sortie.stderr));
        let texte = String::from_utf8(sortie.stdout).expect("UTF-8");
        let derniere = texte.lines().last().expect("une ligne de pas");
        let empreinte = derniere.split(' ').nth(5).expect("l'empreinte");
        assert_eq!(empreinte, reference(&format!("{fichier}-graine-1.empreinte")), "{fichier}");
    }
}
