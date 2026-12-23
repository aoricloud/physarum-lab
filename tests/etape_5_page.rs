//! Étape 5, la page : `docs/index.html`, `docs/app.js`, `docs/lecture.js`, `docs/page.css`, `docs/polices.css`. Valeurs
//! attendues : `references/etape-5p-valeurs.md`, identifiants `V-PAG-xx`.
//!
//! Deux sortes de tests. Les tests **justes** font tourner `docs/lecture.js` sous Node (le script
//! `tests/etape_5_page/lecture-page.mjs`), sur le module commité, et comparent ce qu'il lit au déroulé **natif**
//! (`vitrine_5::natif`), ou à une valeur de la fiche. Les tests de **forme** lisent les fichiers de la page comme du
//! texte : ils figent des promesses de la page (ses identifiants, ses phrases, rien de chargé du dehors, `lecture.js`
//! sans DOM, les seules fonctions du module, un poids borné), jamais ce qu'elle dessine. Le dessin, l'animation et le
//! tiroir ne tournent que dans un navigateur : ils ne sont éprouvés que par leur forme et par l'œil (voir « Ce que cela
//! n'établit pas » dans `MODELE.md`).
//!
//! Le code JavaScript lu par les tests de forme est le texte de `app.js` et de `lecture.js` **sans leurs commentaires**
//! (`//` et `/* */`, hors des chaînes ; un nom qui ne figure que dans un commentaire n'est pas employé). Le découpage
//! ne connaît pas les littéraux d'expression régulière : ils ne doivent contenir ni guillemet, ni apostrophe, ni
//! accent grave, ni `//`, ni `/*`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::{Command, Output};

use vitrine_5::{FONCTIONS, natif, node_est_la, racine, reference, resume, resume_entiers};

// ---------------------------------------------------------------------------------------------------------------
// Les fichiers de la page, Node, et le découpage du JavaScript.
// ---------------------------------------------------------------------------------------------------------------

fn docs() -> PathBuf {
    racine().join("docs")
}

/// Le texte d'un fichier de `docs/`.
fn lire(nom: &str) -> String {
    let chemin = docs().join(nom);
    std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()))
}

/// Lance `tests/etape_5_page/lecture-page.mjs` sur `docs/` avec ce mode et ces arguments ; rend ses lignes.
fn lecture(arguments: &[&str]) -> Vec<String> {
    let script = racine().join("tests").join("etape_5_page").join("lecture-page.mjs");
    let sortie: Output = Command::new("node")
        .arg(script)
        .arg(docs())
        .args(arguments)
        .output()
        .unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"));
    assert!(sortie.status.success(), "le script échoue : {}", String::from_utf8_lossy(&sortie.stderr));
    String::from_utf8(sortie.stdout).expect("UTF-8").lines().map(str::to_string).collect()
}

/// Le code JavaScript sans ses commentaires (les chaînes gardées telles quelles, avec leurs guillemets).
fn sans_commentaires(code: &str) -> String {
    let c: Vec<char> = code.chars().collect();
    let mut sortie = String::with_capacity(code.len());
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
                sortie.push(' ');
            }
            '"' | '\'' | '`' => {
                let guillemet = c[i];
                sortie.push(guillemet);
                i += 1;
                while i < c.len() && c[i] != guillemet {
                    if c[i] == '\\' && i + 1 < c.len() {
                        sortie.push(c[i]);
                        i += 1;
                    }
                    sortie.push(c[i]);
                    i += 1;
                }
                if i < c.len() {
                    sortie.push(guillemet);
                }
                i += 1;
            }
            x => {
                sortie.push(x);
                i += 1;
            }
        }
    }
    sortie
}

/// Le code de `app.js` et de `lecture.js`, sans leurs commentaires.
fn code_de(nom: &str) -> String {
    sans_commentaires(&lire(nom))
}

/// Les balises du HTML, chacune réduite à son contenu entre `<` et `>`.
fn balises(html: &str) -> Vec<&str> {
    html.split('<').skip(1).filter_map(|morceau| morceau.split('>').next()).collect()
}

/// Le nom d'une balise, en minuscules.
fn nom_de_balise(balise: &str) -> String {
    balise.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("").to_lowercase()
}

/// La valeur de l'attribut `nom` d'une balise (entre guillemets ou apostrophes, précédé d'une espace).
fn attribut(balise: &str, nom: &str) -> Option<String> {
    for guillemet in ['"', '\''] {
        let motif = format!(" {nom}={guillemet}");
        if let Some(debut) = balise.find(&motif) {
            let reste = &balise[debut + motif.len()..];
            return reste.find(guillemet).map(|fin| reste[..fin].to_string());
        }
    }
    None
}

fn balise_d_id<'a>(html: &'a str, id: &str) -> Option<&'a str> {
    balises(html).into_iter().find(|balise| attribut(balise, "id").as_deref() == Some(id))
}

/// Pour chaque appel `nom(…)` du code (un `nom` précédé d'une lettre, d'un chiffre ou d'un `_` est un autre nom), le
/// nombre d'arguments : les virgules de premier niveau plus un, 0 si les parenthèses sont vides.
fn arites(code: &str, nom: &str) -> Vec<usize> {
    let motif = format!("{nom}(");
    let mut resultat = Vec::new();
    let mut depuis = 0;
    while let Some(position) = code[depuis..].find(&motif) {
        let debut = depuis + position;
        depuis = debut + motif.len();
        if code[..debut].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let (mut profondeur, mut virgules, mut vide) = (0_usize, 0_usize, true);
        for c in code[depuis..].chars() {
            match c {
                '(' | '[' | '{' => {
                    profondeur += 1;
                    vide = false;
                }
                ')' | ']' | '}' => {
                    if profondeur == 0 {
                        break;
                    }
                    profondeur -= 1;
                }
                ',' if profondeur == 0 => virgules += 1,
                c if c.is_whitespace() => {}
                _ => vide = false,
            }
        }
        resultat.push(if vide { 0 } else { virgules + 1 });
    }
    resultat
}

/// Les noms `physarum_…` employés dans le code.
fn noms_du_module(code: &str) -> BTreeSet<String> {
    let mut noms = BTreeSet::new();
    let mut reste = code;
    while let Some(debut) = reste.find("physarum_") {
        let a_partir = &reste[debut..];
        let fin = a_partir.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(a_partir.len());
        let avant = reste[..debut].chars().next_back();
        if !avant.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            noms.insert(a_partir[..fin].to_string());
        }
        reste = &a_partir[fin..];
    }
    noms
}

// ---------------------------------------------------------------------------------------------------------------
// Ce que `lecture.js` lit dans le module, comparé au natif.
// ---------------------------------------------------------------------------------------------------------------

/// Les lignes que le mode `etat` doit écrire, d'après le déroulé natif.
fn lignes_attendues(numero: usize, graine: u64, morceaux: &[u32]) -> Vec<String> {
    let depart = natif(numero, graine, 0);
    let graphe = depart.graphe();
    let grille = depart.grille();
    let noeuds: Vec<u32> = graphe.noeuds().iter().flat_map(|n| [n.x as u32, n.y as u32, n.etage]).collect();
    let aretes: Vec<u32> = graphe.aretes().iter().flat_map(|a| [a.a as u32, a.b as u32]).collect();
    let nourritures: Vec<u32> = depart.nourritures().iter().map(|&n| n as u32).collect();
    let murs: Vec<u32> = depart.murs().iter().flat_map(|m| [m.x0, m.y0, m.x1, m.y1, m.etage]).collect();
    let mut lignes = vec![format!(
        "geometrie {} {} {} {} {} {} {} Uint32Array",
        grille.largeur,
        grille.hauteur,
        grille.etages,
        resume_entiers(&noeuds),
        resume_entiers(&aretes),
        resume_entiers(&nourritures),
        resume_entiers(&murs),
    )];
    let tiret = |v: &[f64]| if v.is_empty() { "-".to_string() } else { resume(v) };
    let mut cible = 0_u32;
    for &k in morceaux {
        cible = cible.saturating_add(k);
        let deroule = natif(numero, graine, cible);
        let conductivites = deroule.conductivites();
        let flux = deroule.dernier_pas().map_or("-".to_string(), |(_, _, e)| tiret(&e.flux));
        let tubes = conductivites.iter().filter(|&&c| c > 0.1).count();
        lignes.push(format!(
            "pas {} {} {} {flux} {tubes} oui",
            deroule.temps(),
            deroule.empreinte(),
            tiret(conductivites),
        ));
    }
    lignes
}

fn verifier_l_etat(numero: usize, graine: u64, morceaux: &[u32]) {
    let texte: Vec<String> = morceaux.iter().map(u32::to_string).collect();
    let haute = ((graine >> 32) as u32).to_string();
    let basse = (graine as u32).to_string();
    let lues = lecture(&["etat", &numero.to_string(), &haute, &basse, &texte.join(",")]);
    let attendues = lignes_attendues(numero, graine, morceaux);
    assert_eq!(lues.len(), attendues.len(), "scénario {numero}, graine {graine} : nombre de lignes");
    for (lue, attendue) in lues.iter().zip(&attendues) {
        assert_eq!(lue, attendue, "scénario {numero}, graine {graine}");
    }
}

/// juste : `lecture.js` lit le module comme le code natif : la géométrie (grille, nœuds, arêtes, nourritures, murs, en
/// `Uint32Array`), puis après chaque morceau de pas l'empreinte, les conductivités et les flux (copiés d'un bloc, dans des
/// tableaux à eux) et le nombre de tubes au-dessus de 0,1 : tout égal, bit pour bit, au déroulé natif. Le labyrinthe
/// avec les graines 1, 2 et 3 (la tournée de la page), aux pas 0, 1, 3, 4, 22, 193 et 500 ; les trois autres scénarios
/// que la page propose ; et `etages` (graine 1, pas 0 et 1), que la page ne propose pas, mais le seul genre de scénario
/// dont des nœuds sont hors de l'étage 0 : sans lui, la colonne de l'étage ne vaut que 0. **V-PAG-01**.
/// Ne couvre pas : un navigateur (le moteur de Node seulement) ; ce que la page fait de ces valeurs (le dessin) ; l'étage
/// d'un mur (aucun mur des huit scénarios n'est hors de l'étage 0).
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn lecture_js_lit_le_module_comme_le_natif() {
    if !node_est_la() {
        return;
    }
    for graine in [1, 2, 3] {
        verifier_l_etat(0, graine, &[0, 1, 2, 1, 18, 171, 307]);
    }
    verifier_l_etat(1, 1, &[0, 5, 595]);
    verifier_l_etat(2, 1, &[0, 1, 399]);
    verifier_l_etat(3, (1 << 32) + 7, &[0, 100, 300]);
    verifier_l_etat(4, 1, &[0, 1]);
}

/// juste : les constantes de `lecture.js` : le seuil des tubes (0,1, la légende du guide des vitrines), les points de la
/// courbe de l'ouverture (la fiche), et les empreintes natives du labyrinthe au bout, graines 1, 2 et 3, celles du
/// déroulé natif, la première étant aussi `references/labyrinthe-graine-1.empreinte`. **V-PAG-02**.
/// Ne couvre pas : que la page affiche ces empreintes (forme : V-PAG-07).
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn les_constantes_de_la_page() {
    if !node_est_la() {
        return;
    }
    let mut attendues = vec!["seuil 0.1".to_string()];
    for (t, p) in ["0 0", "0.6 0", "2.6 24", "3.6 60", "7.4 200", "9 500"].iter().map(|x| x.split_once(' ').unwrap()) {
        attendues.push(format!("courbe {t} {p}"));
    }
    for graine in [1_u64, 2, 3] {
        attendues.push(format!("native {graine} {}", natif(0, graine, u32::MAX).empreinte()));
    }
    assert_eq!(lecture(&["constantes"]), attendues);
    assert_eq!(natif(0, 1, u32::MAX).empreinte(), reference("labyrinthe-graine-1.empreinte"));
}

/// Le pas de l'ouverture à `t` secondes, d'après les points de la fiche (V-PAG-03).
fn page_attendue(t: f64) -> f64 {
    const POINTS: [(f64, f64); 6] = [(0.0, 0.0), (0.6, 0.0), (2.6, 24.0), (3.6, 60.0), (7.4, 200.0), (9.0, 500.0)];
    if t.is_nan() || t <= 0.0 {
        return 0.0;
    }
    for paire in POINTS.windows(2) {
        let ((t0, p0), (t1, p1)) = (paire[0], paire[1]);
        if t <= t1 {
            return p0 + (p1 - p0) * (t - t0) / (t1 - t0);
        }
    }
    500.0
}

/// juste : `pasAuTemps(t)` suit la ligne brisée de la fiche (le rythme du guide des vitrines) : 0 avant le départ, et
/// pour un temps qui n'est pas un nombre ; les points eux-mêmes ; l'entre-deux (le milieu de chaque segment, et un
/// temps de chaque segment où le pas n'est pas entier : un pas arrondi échoue) ; 500 tenu après 9 s. À `1e-9` près (un
/// autre ordre des mêmes opérations peut changer le dernier bit). **V-PAG-03**.
/// Ne couvre pas : que la page montre ce pas (forme seulement).
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn la_courbe_de_l_ouverture() {
    if !node_est_la() {
        return;
    }
    let temps = [
        "-1", "0", "0.3", "0.6", "1", "1.6", "2.6", "3.1", "3.3", "3.6", "5.5", "6", "7.4", "8.2", "8.5", "9", "12",
        "NaN",
    ];
    let lues = lecture(&["pages", &temps.join(",")]);
    assert_eq!(lues.len(), temps.len());
    for (ligne, t) in lues.iter().zip(temps) {
        let valeur: f64 = ligne.rsplit(' ').next().unwrap().parse().unwrap_or_else(|_| panic!("un nombre : {ligne}"));
        let attendue = page_attendue(t.parse().unwrap());
        assert!((valeur - attendue).abs() <= 1e-9, "pasAuTemps({t}) = {valeur}, attendu {attendue}");
    }
}

/// juste : `rayon(avant, apres, t)` est `D^(1/4)` sur l'interpolation du log10 : à `t = 0` la racine quatrième de
/// `avant`, à `t = 1` celle de `apres`, à `t = 1/2` la racine huitième de leur produit (calculées ici par des racines
/// carrées), sans borne (`√√2,5 > 1,25`) ; 0 pour une conductivité nulle, négative, ou qui n'est pas un nombre, avant
/// comme après. À `1e-12` près en relatif. **V-PAG-04**.
/// Ne couvre pas : les autres `t` (la même formule, sans valeur exacte simple).
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn le_rayon_d_un_tube() {
    if !node_est_la() {
        return;
    }
    let cas: [(f64, f64, f64); 9] = [
        (1.0, 1.0, 0.5),
        (0.0016, 1.0, 0.0),
        (0.0016, 1.0, 1.0),
        (0.0016, 1.0, 0.5),
        (1e-6, 0.37, 0.5),
        (2.5, 0.09, 0.5),
        (2.5, 0.09, 0.0),
        (0.0, 1.0, 0.5),
        (0.5, -1.0, 0.5),
    ];
    let sans_nombre = ["NaN:1:0.5", "1:NaN:0.5"];
    let mut texte: Vec<String> = cas.iter().map(|(a, b, t)| format!("{a}:{b}:{t}")).collect();
    texte.extend(sans_nombre.iter().map(|x| x.to_string()));
    let lues = lecture(&["rayons", &texte.join(";")]);
    assert_eq!(lues.len(), cas.len() + sans_nombre.len());
    let racine4 = |x: f64| x.sqrt().sqrt();
    for (ligne, &(a, b, t)) in lues.iter().zip(&cas) {
        let valeur: f64 = ligne.rsplit(' ').next().unwrap().parse().expect("un nombre");
        let attendue = if a <= 0.0 || b <= 0.0 {
            0.0
        } else if t == 0.0 {
            racine4(a)
        } else if t == 1.0 {
            racine4(b)
        } else {
            racine4((a * b).sqrt())
        };
        let ecart = (valeur - attendue).abs();
        assert!(
            ecart <= 1e-12 * attendue.max(1e-300) || ecart == 0.0,
            "rayon({a}, {b}, {t}) = {valeur}, attendu {attendue}"
        );
    }
    for (ligne, triplet) in lues[cas.len()..].iter().zip(sans_nombre) {
        assert_eq!(ligne, "rayon 0", "rayon({triplet})");
    }
}

/// Une chaîne JSON : les caractères ASCII visibles tels quels (sauf `"` et `\`, échappés), les autres en `\uXXXX`
/// (le plan multilingue de base seulement, ce qui suffit ici).
fn en_json(texte: &str) -> String {
    let mut sortie = String::from("\"");
    for c in texte.chars() {
        match c {
            '"' => sortie.push_str("\\\""),
            '\\' => sortie.push_str("\\\\"),
            c if c.is_ascii_graphic() || c == ' ' => sortie.push(c),
            c => sortie.push_str(&format!("\\u{:04x}", c as u32)),
        }
    }
    sortie.push('"');
    sortie
}

/// juste : `lireGraine` lit la graine écrite (la fiche) : sans les espaces autour (une espace au milieu est refusée), des
/// chiffres décimaux ASCII seulement, au plus 4294967295 ; sinon `null`. **V-PAG-05**.
/// Ne couvre pas : ce que la page dit d'une graine refusée.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn la_graine_ecrite() {
    if !node_est_la() {
        return;
    }
    let cas = [
        ("1", "1"),
        (" 42 ", "42"),
        ("0", "0"),
        ("007", "7"),
        ("4294967295", "4294967295"),
        ("4294967296", "null"),
        ("", "null"),
        ("   ", "null"),
        ("-1", "null"),
        ("+3", "null"),
        ("1.5", "null"),
        ("1e3", "null"),
        ("0x10", "null"),
        ("12a", "null"),
        ("4 2", "null"),
        ("\u{ff11}", "null"),
    ];
    let json: Vec<String> = cas.iter().map(|(texte, _)| en_json(texte)).collect();
    let lues = lecture(&["graines", &format!("[{}]", json.join(","))]);
    let attendues: Vec<String> = cas.iter().map(|(_, r)| format!("graine {r}")).collect();
    assert_eq!(lues, attendues);
}

/// juste : `compterTubes(conductivités, seuil)` compte les valeurs **strictement** plus grandes que le seuil passé (la
/// fiche, V-PAG-02 : « au-dessus de 0,1 » se lit `c > 0,1`) : le seuil lui-même, son voisin du dessous et `NaN` ne
/// comptent pas ; son voisin du dessus et l'infini comptent ; un tableau vide donne 0. Le compte attendu est fait ici,
/// par `c > seuil`, avec les seuils 0,1, 0,5 et 1. **V-PAG-14**.
/// Ne couvre pas : les conductivités du module (V-PAG-01, où aucune ne tombe exactement sur le seuil).
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn le_compte_des_tubes() {
    if !node_est_la() {
        return;
    }
    let textes = ["0.1", "0.10000000000000002", "0.09999999999999999", "1", "0", "-1", "NaN", "Infinity"];
    let valeurs: Vec<f64> = textes.iter().map(|t| t.parse().expect("un nombre")).collect();
    for seuil in ["0.1", "0.5", "1"] {
        let s: f64 = seuil.parse().unwrap();
        let attendu = valeurs.iter().filter(|&&c| c > s).count();
        assert_eq!(lecture(&["tubes", seuil, &textes.join(",")]), [format!("tubes {attendu}")], "seuil {seuil}");
    }
    assert_eq!(lecture(&["tubes", "0.1", "-"]), ["tubes 0"], "un tableau vide");
}

// ---------------------------------------------------------------------------------------------------------------
// La forme de la page.
// ---------------------------------------------------------------------------------------------------------------

/// Les identifiants que la page doit avoir.
const IDENTIFIANTS: [&str; 26] = [
    "scene",
    "specimen",
    "message",
    "legende-fig",
    "pas",
    "duree",
    "tubes",
    "graine-lue",
    "legende-modele",
    "trait",
    "ouvrir-reglages",
    "comment-on-le-sait",
    "preuve-graine",
    "preuve-pas",
    "empreinte",
    "empreinte-native",
    "verdict",
    "voile",
    "tiroir",
    "fermer-reglages",
    "r-scenario",
    "r-graine",
    "r-vitesse",
    "recommencer",
    "jusquau-bout",
    "mot",
];

/// régression (forme) : `docs/index.html` est en français, a un `<title>`, un viewport `width=device-width`, le
/// `<canvas id="specimen">`, un seul `<script type="module" src="app.js">`, les deux feuilles `polices.css` et `page.css`,
/// et chacun des identifiants de la fiche, une fois ; le choix du scénario a les options 0, 1, 2 et 3, dans cet ordre ; la
/// vitesse est un curseur de 1 à 8. **V-PAG-06**.
/// Ne couvre pas : ce que la page montre ; que le script tourne.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn la_page_a_son_squelette() {
    let html = lire("index.html");
    let tout = balises(&html);
    let racine = tout.iter().find(|b| nom_de_balise(b) == "html").expect("<html>");
    assert_eq!(attribut(racine, "lang").as_deref(), Some("fr"), "la langue de la page");
    assert!(html.contains("<title>"), "un <title>");
    let viewport = tout
        .iter()
        .find(|b| nom_de_balise(b) == "meta" && attribut(b, "name").as_deref() == Some("viewport"))
        .expect("un viewport");
    assert!(attribut(viewport, "content").unwrap_or_default().replace(' ', "").contains("width=device-width"));
    assert_eq!(nom_de_balise(balise_d_id(&html, "specimen").expect("#specimen")), "canvas");
    let scripts: Vec<&&str> = tout.iter().filter(|b| nom_de_balise(b) == "script").collect();
    assert_eq!(scripts.len(), 1, "un seul script");
    assert_eq!(attribut(scripts[0], "type").as_deref(), Some("module"));
    assert_eq!(attribut(scripts[0], "src").as_deref(), Some("app.js"));
    let feuilles: Vec<String> = tout
        .iter()
        .filter(|b| nom_de_balise(b) == "link" && attribut(b, "rel").as_deref() == Some("stylesheet"))
        .filter_map(|b| attribut(b, "href"))
        .collect();
    assert_eq!(feuilles, ["polices.css", "page.css"], "les feuilles de style");
    for id in IDENTIFIANTS {
        let n = tout.iter().filter(|b| attribut(b, "id").as_deref() == Some(id)).count();
        assert_eq!(n, 1, "l'identifiant « {id} »");
    }
    let debut = html.find("id=\"r-scenario\"").expect("le choix du scénario");
    let fin = debut + html[debut..].find("</select>").expect("</select>");
    let valeurs: Vec<String> = balises(&html[debut..fin])
        .iter()
        .filter(|b| nom_de_balise(b) == "option")
        .filter_map(|b| attribut(b, "value"))
        .collect();
    assert_eq!(valeurs, ["0", "1", "2", "3"], "les scénarios proposés");
    let vitesse = balise_d_id(&html, "r-vitesse").expect("#r-vitesse");
    assert_eq!(attribut(vitesse, "type").as_deref(), Some("range"));
    assert_eq!(attribut(vitesse, "min").as_deref(), Some("1"));
    assert_eq!(attribut(vitesse, "max").as_deref(), Some("8"));
}

/// régression (forme) : la page dit ce qu'elle est (le guide des vitrines, § 3) : la légende du labyrinthe, « Calculé en
/// direct, dans ce navigateur, par le module du dépôt », le lien « Comment on le sait » vers la section de ce nom, le
/// sceau « Built under Lydite » une fois ; et la section montre l'empreinte native de la graine 1 (V-PAG-02).
/// **V-PAG-07**.
/// Ne couvre pas : que ces phrases soient vraies (relues à part) ; le nombre de pull requests du sceau.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn la_page_dit_ce_qu_elle_est() {
    let html = lire("index.html");
    for phrase in [
        "Labyrinthe de Nakagaki, Yamada et Tóth (<i>Nature</i>, 2000), sur notre grille de 41 × 29 cases ; un flocon \
         d'avoine à chaque sortie.",
        "Calculé en direct, dans ce navigateur, par le module du dépôt",
        "href=\"#comment-on-le-sait\"",
        "<h2 id=\"titre-preuve\">Comment on le sait</h2>",
        &reference("labyrinthe-graine-1.empreinte"),
    ] {
        assert!(html.contains(phrase), "la page ne dit pas : {phrase}");
    }
    assert_eq!(html.matches("Built under Lydite").count(), 1, "le sceau de Lydite, une fois");
}

/// Le nombre de fois que `mot` figure dans le code comme un mot entier (ni précédé ni suivi d'une lettre, d'un chiffre,
/// d'un `_` ou d'un `$`).
fn compter_le_mot(code: &str, mot: &str) -> usize {
    let du_nom = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    code.match_indices(mot)
        .filter(|&(i, _)| {
            !code[..i].chars().next_back().is_some_and(du_nom)
                && !code[i + mot.len()..].chars().next().is_some_and(du_nom)
        })
        .count()
}

/// régression (forme) : rien n'est chargé du dehors. Dans `index.html`, chaque `src` et chaque `href` d'un `<link>` est
/// un nom de fichier relatif (ni `//`, ni `:`) ; les feuilles de style, et `index.html` lui-même (un `<style>` ou un
/// attribut `style`), n'ont aucun `@import`, et chaque `url(` y est une adresse `data:` ; le code de `app.js` et de
/// `lecture.js` ne contient ni `http:`, ni `https:`, ni `//` (une adresse sans protocole : les commentaires sont ôtés),
/// ni `import(` ; `app.js` a une seule importation, de `./lecture.js`, et `lecture.js` aucune ; le seul `fetch(` de
/// `app.js` charge `"physarum.wasm"`. **V-PAG-08**.
/// Ne couvre pas : une adresse construite à l'exécution par un autre moyen.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn rien_ne_vient_du_dehors() {
    let html = lire("index.html");
    for balise in balises(&html) {
        let nom = nom_de_balise(balise);
        let mut adresses = vec![attribut(balise, "src")];
        if nom == "link" {
            adresses.push(attribut(balise, "href"));
        }
        for adresse in adresses.into_iter().flatten() {
            assert!(!adresse.contains("//") && !adresse.contains(':'), "une adresse du dehors : <{balise}>");
        }
    }
    for feuille in ["page.css", "polices.css", "index.html"] {
        let css = lire(feuille);
        assert!(!css.contains("@import"), "{feuille} : @import");
        for (i, _) in css.match_indices("url(") {
            let suite = css[i + 4..].trim_start_matches(['"', '\'', ' ']);
            assert!(suite.starts_with("data:"), "{feuille} : une url( qui n'est pas data:");
        }
    }
    let app = code_de("app.js");
    let lecture_js = code_de("lecture.js");
    for (nom, code) in [("app.js", &app), ("lecture.js", &lecture_js)] {
        assert!(!code.contains("http:") && !code.contains("https:"), "{nom} : une adresse http");
        assert!(!code.contains("//"), "{nom} : une adresse sans protocole (//)");
        assert!(!code.contains("import("), "{nom} : import(");
        assert!(!code.contains("importScripts"), "{nom} : importScripts");
    }
    assert_eq!(compter_le_mot(&app, "import"), 1, "app.js : une seule importation");
    assert_eq!(compter_le_mot(&lecture_js, "import"), 0, "lecture.js n'importe rien");
    let importations: Vec<&str> = app.lines().filter(|l| l.contains(" from ")).collect();
    assert!(!importations.is_empty(), "app.js n'importe rien");
    for ligne in importations {
        assert!(ligne.trim_end().trim_end_matches(';').ends_with("from \"./lecture.js\""), "app.js importe : {ligne}");
    }
    assert!(!lecture_js.contains(" from "), "lecture.js importe quelque chose");
    assert_eq!(arites(&app, "fetch"), [1], "un seul fetch dans app.js");
    assert!(app.contains("fetch(\"physarum.wasm\")"), "le fetch charge physarum.wasm");
    assert!(arites(&lecture_js, "fetch").is_empty(), "lecture.js ne charge rien");
}

/// régression (forme) : `lecture.js` est sans DOM (Node le charge seul) : son code n'emploie ni `document`, ni `window`,
/// ni `navigator`, ni `requestAnimationFrame`, ni `getContext`, ni `performance`. **V-PAG-09**.
/// Ne couvre pas : un accès au DOM par un autre nom.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn lecture_js_est_sans_dom() {
    let code = code_de("lecture.js");
    for mot in ["document", "window", "navigator", "requestAnimationFrame", "getContext", "performance"] {
        assert!(!code.contains(mot), "lecture.js emploie {mot}");
    }
}

/// Ce que `app.js` doit importer de `lecture.js`, et employer.
const IMPORTS: [&str; 10] = [
    "EMPREINTES_NATIVES",
    "SEUIL_DES_TUBES",
    "compterTubes",
    "lireConductivites",
    "lireEmpreinte",
    "lireFlux",
    "lireGeometrie",
    "lireGraine",
    "pasAuTemps",
    "rayon",
];

/// Les fonctions de `lecture.js` que `app.js` appelle, avec leur nombre de paramètres (la fiche).
const APPELS: [(&str, usize); 8] = [
    ("compterTubes", 2),
    ("lireConductivites", 1),
    ("lireEmpreinte", 1),
    ("lireFlux", 1),
    ("lireGeometrie", 1),
    ("lireGraine", 1),
    ("pasAuTemps", 1),
    ("rayon", 3),
];

/// Les seules fonctions du module que `app.js` appelle lui-même : ses commandes, qui ne lisent rien du modèle.
const COMMANDES: [&str; 7] = [
    "physarum_nb_scenarios",
    "physarum_demarrer",
    "physarum_avancer",
    "physarum_etat",
    "physarum_pas_arret",
    "physarum_temps",
    "physarum_duree",
];

/// régression (forme) : la page n'appelle que le module. Chaque nom `physarum_…` du code de `app.js` et de `lecture.js`
/// est une des trente-trois fonctions de la vitrine, appelée avec son nombre de paramètres ; `lecture.js` emploie les
/// fonctions de lecture de sa fiche ; `app.js` démarre et avance le module, et n'en appelle que les commandes
/// (`COMMANDES`) : la géométrie, les conductivités, les flux et l'empreinte, il les lit par `lecture.js` seulement
/// (`AGENTS.md`, règle 14) ; `app.js` importe les dix noms de `lecture.js` de la fiche, emploie chacun (un mot entier),
/// et appelle chacune des huit fonctions, toujours avec son nombre de paramètres. **V-PAG-10**.
/// Ne couvre pas : l'ordre des appels ou des arguments ; ce que la page fait des valeurs.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn la_page_n_appelle_que_le_module() {
    let app = code_de("app.js");
    let lecture_js = code_de("lecture.js");
    let fonctions: BTreeSet<&str> = FONCTIONS.iter().map(|f| f.0).collect();
    for code in [&app, &lecture_js] {
        for nom in noms_du_module(code) {
            assert!(fonctions.contains(nom.as_str()), "pas une fonction du module : {nom}");
            let parametres = FONCTIONS.iter().find(|f| f.0 == nom).unwrap().1.len();
            for arite in arites(code, &nom) {
                assert_eq!(arite, parametres, "{nom} appelée avec {arite} arguments");
            }
        }
    }
    let lues = noms_du_module(&lecture_js);
    for nom in [
        "physarum_empreinte_mot",
        "physarum_copier_conductivites",
        "physarum_copier_flux",
        "physarum_nb_aretes",
        "physarum_nb_noeuds",
        "physarum_noeud_x",
        "physarum_noeud_y",
        "physarum_noeud_etage",
        "physarum_arete_a",
        "physarum_arete_b",
        "physarum_nb_nourritures",
        "physarum_nourriture",
        "physarum_nb_murs",
        "physarum_mur",
        "physarum_largeur",
        "physarum_hauteur",
        "physarum_etages",
    ] {
        assert!(lues.contains(nom), "lecture.js n'emploie pas {nom}");
    }
    let employes = noms_du_module(&app);
    for nom in ["physarum_demarrer", "physarum_avancer"] {
        assert!(employes.contains(nom), "app.js n'emploie pas {nom}");
    }
    for nom in employes {
        assert!(COMMANDES.contains(&nom.as_str()), "app.js lit {nom} sans passer par lecture.js");
    }
    let fin_des_imports = app.find("from \"./lecture.js\"").expect("l'importation de lecture.js");
    let (imports, reste) = app.split_at(fin_des_imports);
    for nom in IMPORTS {
        assert!(imports.contains(nom), "app.js n'importe pas {nom}");
        assert!(compter_le_mot(reste, nom) > 0, "app.js n'emploie pas {nom}");
    }
    for (nom, parametres) in APPELS {
        let appels = arites(reste, nom);
        assert!(!appels.is_empty(), "app.js n'appelle pas {nom}");
        for arite in appels {
            assert_eq!(arite, parametres, "{nom} appelée avec {arite} arguments");
        }
    }
}

/// régression (forme) : le poids et les polices. Les fichiers que la page charge (`index.html`, `app.js`, `lecture.js`,
/// `page.css`, `polices.css`) pèsent ensemble au plus 200 Kio, le module à part ; `polices.css` a trois `@font-face`,
/// chacune en `data:font/woff2;base64,` ; leurs trois licences (SIL Open Font License) sont dans `docs/polices/`.
/// **V-PAG-11**.
/// Ne couvre pas : que les polices soient celles qu'on croit (relu à part).
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn le_poids_et_les_polices() {
    let poids: u64 = ["index.html", "app.js", "lecture.js", "page.css", "polices.css"]
        .iter()
        .map(|nom| std::fs::metadata(docs().join(nom)).map(|m| m.len()).unwrap_or_else(|e| panic!("{nom} : {e}")))
        .sum();
    assert!(poids <= 200 * 1024, "la page pèse {poids} octets");
    let polices = lire("polices.css");
    assert_eq!(polices.matches("@font-face").count(), 3, "trois polices");
    assert_eq!(polices.matches("url(\"data:font/woff2;base64,").count(), 3, "trois polices en data:");
    for licence in ["OFL-inter.txt", "OFL-jetbrainsmono.txt", "OFL-ebgaramond.txt"] {
        assert!(lire(&format!("polices/{licence}")).contains("SIL Open Font License"), "{licence}");
    }
}

/// Les clés des phrases que `app.js` prend dans le `<template id="textes">` de `index.html`.
const PHRASES: [&str; 10] = [
    "identiques",
    "differentes",
    "sans-reference",
    "en-attente",
    "en-cours",
    "natif-absent",
    "chargement",
    "refus",
    "graine-refusee",
    "graine",
];

/// Le contenu des chaînes d'un code sans commentaires (entre `"`, `'` ou accents graves) ; dans un gabarit, chaque
/// `${…}` devient une espace, et chaque échappement `\x` aussi.
fn chaines(code: &str) -> Vec<String> {
    let c: Vec<char> = code.chars().collect();
    let mut chaines = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let guillemet = c[i];
        i += 1;
        if !matches!(guillemet, '"' | '\'' | '`') {
            continue;
        }
        let mut chaine = String::new();
        while i < c.len() && c[i] != guillemet {
            if c[i] == '\\' {
                chaine.push(' ');
                i += 2;
            } else if guillemet == '`' && c[i] == '$' && c.get(i + 1) == Some(&'{') {
                let mut profondeur = 0_usize;
                while i < c.len() {
                    match c[i] {
                        '{' => profondeur += 1,
                        '}' => {
                            profondeur -= 1;
                            if profondeur == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
                chaine.push(' ');
                i += 1;
            } else {
                chaine.push(c[i]);
                i += 1;
            }
        }
        i += 1;
        chaines.push(chaine);
    }
    chaines
}

/// Le plus grand nombre de mots qui se suivent dans un texte, séparés chacun par une espace. Un mot est fait de lettres
/// ASCII, d'apostrophes et de traits d'union (au moins une lettre), une ponctuation collée devant ou derrière ôtée.
fn mots_de_suite(texte: &str) -> usize {
    let (mut plus, mut suite) = (0, 0);
    for morceau in texte.split(' ') {
        let mot = morceau
            .trim_start_matches(['(', '"', '\''])
            .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '"', '\'']);
        let est_un_mot = mot.chars().any(|c| c.is_ascii_alphabetic())
            && mot.chars().all(|c| c.is_ascii_alphabetic() || c == '\'' || c == '-');
        suite = if est_un_mot { suite + 1 } else { 0 };
        plus = plus.max(suite);
    }
    plus
}

/// régression (forme) : toutes les phrases de la page sont dans `index.html`, aucune dans `app.js` ni dans `lecture.js`
/// (le message d'une erreur qu'il lance finit dans la page). `index.html` a un `<template id="textes">` qui porte la
/// légende de chacun des quatre scénarios (`data-legende` 0 à 3, chacune avec son `data-modele`) et chacune des phrases
/// de la fiche (`data-texte`) ; le code de `app.js` nomme chacune de ces clés ; le code de `app.js` et de `lecture.js`
/// (sans leurs commentaires) est en ASCII, et aucune de leurs chaînes n'a trois mots de suite (une phrase, même sans
/// accent ou en anglais). **V-PAG-13**.
/// Ne couvre pas : une phrase d'un ou deux mots, ou faite de morceaux.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn les_phrases_sont_dans_la_page() {
    let html = lire("index.html");
    let debut = html.find("<template id=\"textes\">").expect("le <template id=\"textes\">");
    let fin = debut + html[debut..].find("</template>").expect("</template>");
    let modele = &html[debut..fin];
    for numero in 0..4 {
        let balise = balises(modele)
            .into_iter()
            .find(|b| attribut(b, "data-legende").as_deref() == Some(&numero.to_string()))
            .unwrap_or_else(|| panic!("la légende du scénario {numero}"));
        assert!(attribut(balise, "data-modele").is_some_and(|m| !m.is_empty()), "le modèle du scénario {numero}");
    }
    let app = code_de("app.js");
    for cle in PHRASES {
        assert!(modele.contains(&format!("data-texte=\"{cle}\"")), "la phrase « {cle} » manque dans index.html");
        assert!(app.contains(&format!("\"{cle}\"")), "app.js ne prend pas la phrase « {cle} »");
    }
    for nom in ["app.js", "lecture.js"] {
        let code = code_de(nom);
        if let Some(c) = code.chars().find(|c| !c.is_ascii()) {
            panic!("{nom} écrit un caractère non ASCII hors de ses commentaires : {c}");
        }
        for chaine in chaines(&code) {
            assert!(mots_de_suite(&chaine) < 3, "{nom} écrit une phrase : « {chaine} »");
        }
    }
}

/// régression (forme) : l'or n'est qu'au sceau de Lydite : `#E8B931` n'est écrit qu'une fois dans la page (sa variable de
/// `page.css`), et ni `app.js` ni `index.html` ne l'écrivent. **V-PAG-12**.
/// Ne couvre pas : une autre façon d'écrire cette couleur.
#[test]
#[cfg_attr(not(feature = "etape-5p"), ignore)]
fn l_or_seulement_au_sceau() {
    let compte = |texte: &str| texte.to_uppercase().matches("#E8B931").count();
    assert_eq!(compte(&lire("page.css")), 1, "page.css");
    assert_eq!(compte(&lire("app.js")) + compte(&lire("index.html")) + compte(&lire("lecture.js")), 0);
}
