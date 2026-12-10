//! Étape 5, le module : le déroulé pas à pas (`lancer::Deroule`), sur lequel la vitrine est bâtie. Mené au bout, il
//! donne la sortie de `lancer` ; entre deux pas, son état est celui que la doc des tubes, des réseaux et de la mémoire
//! donne, rejoué ici pas à pas avec les pièces de la bibliothèque déjà éprouvées (étapes 1 et 2). Valeurs attendues :
//! `references/etape-5-valeurs.md`, identifiants `V-DER-xx`.

#[path = "common/vitrine_5.rs"]
mod vitrine_5;

use physarum_lab::alea::Alea;
use physarum_lab::empreinte::sha256_hex;
use physarum_lab::graphe::Grille;
use physarum_lab::labyrinthe::{Mur, Plan, construire};
use physarum_lab::lancer::{Deroule, ErreurLancer, lancer};
use physarum_lab::reseaux::{Loi, Reseau, tirer_paire};
use physarum_lab::scenario::{Scenario, lire_scenario};
use physarum_lab::souvenir::{Couplage, Memoire, Transport};
use physarum_lab::tubes::{Etat, Tubes};
use vitrine_5::{SCENARIOS, natif, reference, texte};

/// Les graines essayées sur chaque scénario : petites, grande, la plus grande.
const GRAINES: [u64; 5] = [1, 2, 3, 42, u64::MAX];

fn lu(texte: &str) -> Scenario {
    lire_scenario(texte).expect("scénario lisible")
}

fn bits(valeurs: &[f64]) -> Vec<u64> {
    valeurs.iter().map(|v| v.to_bits()).collect()
}

/// Les entiers des arguments d'une directive.
fn entiers(scenario: &Scenario, nom: &str) -> Vec<Vec<u32>> {
    scenario
        .directives
        .iter()
        .filter(|d| d.nom == nom)
        .map(|d| d.args.iter().map(|a| a.parse::<u32>().expect("entier")).collect())
        .collect()
}

/// Le plan d'un scénario de tubes ou de réseau, construit ici depuis ses directives (`mur`, `source`/`puits` ou les
/// deux premières `nourriture`), sans `lancer`.
fn plan_de(scenario: &Scenario) -> Plan {
    let grille = scenario.grille;
    let murs: Vec<Mur> =
        entiers(scenario, "mur").iter().map(|m| Mur { x0: m[0], y0: m[1], x1: m[2], y1: m[3], etage: m[4] }).collect();
    let bouts: Vec<Vec<u32>> = {
        let s = entiers(scenario, "source");
        if s.is_empty() { entiers(scenario, "nourriture") } else { [s, entiers(scenario, "puits")].concat() }
    };
    let indice = |b: &Vec<u32>| grille.indice(b[0], b[1], b[2]);
    construire(&grille, &murs, &[], indice(&bouts[0]), indice(&bouts[1])).expect("plan valide")
}

fn comparer_pas(deroule: &Deroule, attendu: (usize, usize, &Etat), conductivites: &[f64], quoi: &str) {
    let (source, puits, etat) = deroule.dernier_pas().unwrap_or_else(|| panic!("{quoi} : un dernier pas"));
    assert_eq!((source, puits), (attendu.0, attendu.1), "{quoi} : source et puits");
    assert_eq!(bits(&etat.pressions), bits(&attendu.2.pressions), "{quoi} : pressions");
    assert_eq!(bits(&etat.flux), bits(&attendu.2.flux), "{quoi} : flux");
    assert_eq!(bits(deroule.conductivites()), bits(conductivites), "{quoi} : conductivités");
}

/// juste : la doc de `lancer` (« Le déroulé pas à pas ») : un déroulé mené au bout donne la sortie de `lancer`,
/// octet pour octet (empreinte, mesures, aperçu), et `avancer` rend `Ok(true)` exactement `nombre()` fois.
/// **V-DER-01**.
/// Ne couvre pas : un scénario hors du dépôt (voir les autres tests).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn au_bout_comme_lancer() {
    for (numero, nom) in SCENARIOS.iter().enumerate() {
        let scenario = lu(&texte(numero));
        for graine in GRAINES {
            let mut deroule = Deroule::new(&scenario, graine).expect("se lance");
            let mut joues = 0;
            while deroule.avancer().expect("ne s'arrête pas") {
                joues += 1;
            }
            assert_eq!(joues, deroule.nombre(), "{nom}, graine {graine} : pas joués");
            assert_eq!(deroule.temps(), deroule.nombre(), "{nom}, graine {graine} : temps au bout");
            let attendue = lancer(&scenario, graine).expect("lancer réussit");
            assert_eq!(deroule.sortie(), Some(attendue), "{nom}, graine {graine} : sortie");
        }
    }
}

/// juste : les empreintes de référence du dépôt (`references/*-graine-1.empreinte`, figées depuis les étapes 0 à 2)
/// sont celles d'un déroulé mené au bout. **V-DER-02**.
/// Ne couvre pas : les autres graines (voir V-DER-01).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn les_references_du_depot() {
    for (numero, fichier) in [(0, "labyrinthe"), (1, "chemin"), (2, "reseau"), (3, "souvenir"), (7, "grille")] {
        let deroule = natif(numero, 1, u32::MAX);
        assert_eq!(deroule.empreinte(), reference(&format!("{fichier}-graine-1.empreinte")), "{fichier}");
    }
}

/// juste : la doc (« Le déroulé pas à pas ») : `temps` va de 0 à `nombre` ; au bout, `avancer` rend `Ok(false)` sans
/// rien changer ; `sortie` est `None` avant le bout ; la grille seule a zéro pas et sa sortie tout de suite.
/// **V-DER-03**.
/// Ne couvre pas : un déroulé arrêté (V-DER-08).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn temps_nombre_et_bout() {
    let scenario = lu(&texte(0));
    let mut deroule = Deroule::new(&scenario, 1).expect("se lance");
    assert_eq!((deroule.temps(), deroule.nombre()), (0, 500));
    assert!(deroule.sortie().is_none(), "pas de sortie au pas 0");
    for t in 1..=250 {
        assert_eq!(deroule.avancer(), Ok(true));
        assert_eq!(deroule.temps(), t);
    }
    assert!(deroule.sortie().is_none(), "pas de sortie au pas 250");
    while deroule.avancer() == Ok(true) {}
    let empreinte = deroule.empreinte();
    let sortie = deroule.sortie();
    for _ in 0..3 {
        assert_eq!(deroule.avancer(), Ok(false), "au bout");
    }
    assert_eq!(deroule.temps(), 500);
    assert_eq!(deroule.empreinte(), empreinte, "rien n'a changé au bout");
    assert_eq!(deroule.sortie(), sortie);
    assert!(sortie.is_some());

    let grille = lu(&texte(7));
    let mut seule = Deroule::new(&grille, 9).expect("se lance");
    assert_eq!((seule.temps(), seule.nombre()), (0, 0));
    assert_eq!(seule.avancer(), Ok(false));
    assert_eq!(seule.sortie(), Some(lancer(&grille, 9).expect("lancer réussit")));
}

/// juste : la doc des tubes (étape 1) rejouée à part : le plan construit depuis les directives, `Alea::new(graine)`,
/// `Tubes::au_hasard`, puis `Tubes::avancer(source, puits, 1.0, h)` à chaque pas : après chaque pas, le dernier pas et
/// les conductivités du déroulé ont les mêmes bits. Labyrinthe, graines 1 et 7, 60 pas. **V-DER-04**.
/// Ne couvre pas : les mesures (V-DER-01 via `lancer`).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn pas_a_pas_des_tubes() {
    let scenario = lu(&texte(0));
    let plan = plan_de(&scenario);
    for graine in [1, 7] {
        let mut deroule = Deroule::new(&scenario, graine).expect("se lance");
        let mut alea = Alea::new(graine);
        let mut tubes = Tubes::au_hasard(&plan.graphe, &mut alea);
        assert_eq!(bits(deroule.conductivites()), bits(tubes.conductivites()), "conductivités de départ");
        assert!(deroule.dernier_pas().is_none(), "aucun pas avant le premier");
        for t in 0..60 {
            let etat = tubes.avancer(&plan.graphe, plan.source, plan.puits, 1.0, 0.5).expect("pas réussi");
            assert_eq!(deroule.avancer(), Ok(true));
            comparer_pas(&deroule, (plan.source, plan.puits, &etat), tubes.conductivites(), &format!("pas {t}"));
        }
        assert!(deroule.concentrations().is_none(), "pas d'agent");
    }
}

/// juste : la doc des réseaux (étape 1R) rejouée à part : `Reseau::au_hasard` sur les nourritures du plan, débit 3,
/// loi sigmoïde, puis `Reseau::avancer(h = 0.1)` (qui tire sa paire) : mêmes paires, mêmes bits. `reseau.txt`, graine
/// 5, 40 pas. **V-DER-05**.
/// Ne couvre pas : les autres lois et débits (V-DER-01 via `lancer`, scénarios du dépôt seulement).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn pas_a_pas_d_un_reseau() {
    let scenario = lu(&texte(2));
    let plan = plan_de(&scenario);
    let grille: Grille = scenario.grille;
    let du_plan: Vec<usize> = entiers(&scenario, "nourriture")
        .iter()
        .map(|n| plan.noeuds[grille.indice(n[0], n[1], n[2])].expect("nourriture du plan"))
        .collect();
    let mut deroule = Deroule::new(&scenario, 5).expect("se lance");
    assert_eq!(deroule.nourritures(), du_plan.as_slice(), "les nourritures par rang");
    let mut alea = Alea::new(5);
    let mut reseau = Reseau::au_hasard(&plan.graphe, &mut alea, du_plan, 3.0, Loi::Sigmoide).expect("réseau valide");
    for t in 0..40 {
        let pas = reseau.avancer(&plan.graphe, &mut alea, 0.1).expect("pas réussi");
        assert_eq!(deroule.avancer(), Ok(true));
        comparer_pas(&deroule, (pas.source, pas.puits, &pas.etat), reseau.conductivites(), &format!("pas {t}"));
    }
}

/// juste : la doc de la mémoire (étape 2M) rejouée à part sur `souvenir.txt` : `Memoire::au_hasard`, puis à chaque
/// pas la paire tirée (`tirer_paire`) et `Memoire::avancer` (débit 3, sigmoïde, `α = 8`, `c0 = 1`, `κ = 0.1`,
/// `k = 0.2`, le stimulus `7 2 0` de débit 2 pour `0 <= t < 100`, `h = 0.1`) : mêmes paires, mêmes bits, mêmes
/// concentrations. Graine 1, 120 pas (le stimulus s'éteint au pas 100). **V-DER-06**.
/// Ne couvre pas : les tubes avec agent (V-DER-01 via `lancer`, et V-DER-08).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn pas_a_pas_de_la_memoire() {
    let scenario = lu(&texte(3));
    let plan = plan_de(&scenario);
    let grille = scenario.grille;
    let nourritures: Vec<usize> = entiers(&scenario, "nourriture")
        .iter()
        .map(|n| plan.noeuds[grille.indice(n[0], n[1], n[2])].expect("nourriture du plan"))
        .collect();
    let stimulus = plan.noeuds[grille.indice(7, 2, 0)].expect("stimulus du plan");
    let couplage = Couplage { force: 8.0, saturation: 1.0 };
    let transport = Transport { diffusion: 0.1, perte: 0.2 };
    let mut deroule = Deroule::new(&scenario, 1).expect("se lance");
    let mut alea = Alea::new(1);
    let mut memoire = Memoire::au_hasard(&plan.graphe, &mut alea);
    assert_eq!(deroule.concentrations().map(bits), Some(bits(memoire.agent().concentrations())));
    for t in 0..120_u32 {
        let (i, j) = tirer_paire(&mut alea, nourritures.len());
        let apports = if t < 100 { vec![(stimulus, 2.0)] } else { vec![] };
        let pas = memoire
            .avancer(
                &plan.graphe,
                nourritures[i],
                nourritures[j],
                3.0,
                Loi::Sigmoide,
                &couplage,
                &transport,
                &apports,
                0.1,
            )
            .expect("pas réussi");
        assert_eq!(deroule.avancer(), Ok(true));
        let quoi = format!("pas {t}");
        comparer_pas(&deroule, (nourritures[i], nourritures[j], &pas.etat), memoire.conductivites(), &quoi);
        assert_eq!(deroule.concentrations().map(bits), Some(bits(memoire.agent().concentrations())), "{quoi}");
    }
}

/// juste : l'écriture canonique `PHYSAR01` de la doc de `lancer`, écrite ici octet par octet sur l'état rejoué à part
/// (V-DER-04) : l'empreinte du déroulé est celle de l'état **actuel**, avec le `nombre` (500) et le `h` (0.5) du
/// scénario, aux pas 0, 1 et 37 ; elle change d'un pas à l'autre. **V-DER-07**.
/// Ne couvre pas : `PHYSAR00`, `PHYSAR02` et `PHYSAR03` entre deux pas (au bout : V-DER-01 et V-DER-02).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn empreinte_entre_deux_pas() {
    let scenario = lu(&texte(0));
    let plan = plan_de(&scenario);
    let mut deroule = Deroule::new(&scenario, 3).expect("se lance");
    let mut alea = Alea::new(3);
    let mut tubes = Tubes::au_hasard(&plan.graphe, &mut alea);
    let a_la_main = |tubes: &Tubes, alea: &Alea| {
        let mut octets = b"PHYSAR01".to_vec();
        octets.extend_from_slice(&plan.graphe.octets());
        octets.extend_from_slice(&(plan.source as u32).to_le_bytes());
        octets.extend_from_slice(&(plan.puits as u32).to_le_bytes());
        octets.extend_from_slice(&500_u32.to_le_bytes());
        octets.extend_from_slice(&0.5_f64.to_bits().to_le_bytes());
        for c in tubes.conductivites() {
            octets.extend_from_slice(&c.to_bits().to_le_bytes());
        }
        octets.extend_from_slice(&alea.octets());
        sha256_hex(&octets)
    };
    let mut precedente = String::new();
    for t in 0..=37_u32 {
        if [0, 1, 37].contains(&t) {
            assert_eq!(deroule.empreinte(), a_la_main(&tubes, &alea), "pas {t}");
        }
        assert_ne!(deroule.empreinte(), precedente, "l'empreinte change au pas {t}");
        precedente = deroule.empreinte();
        tubes.avancer(&plan.graphe, plan.source, plan.puits, 1.0, 0.5).expect("pas réussi");
        assert_eq!(deroule.avancer(), Ok(true));
    }
}

/// juste : V-CAM-06 de l'étape 2M (le pas numéro 5 de ce scénario échoue, avec ou sans agent), et la doc du déroulé :
/// cinq pas passent ; le sixième rend `Calcul(5)` ; ensuite chaque appel rend la même erreur sans rien changer
/// (`temps` reste 5, l'empreinte et le dernier pas aussi) ; `arret` le dit ; aucune sortie. **V-DER-08**.
/// Ne couvre pas : un arrêt dans un réseau.
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn un_calcul_qui_s_arrete() {
    for agent in ["", "agent 0.0 1.0 0.1 0.1\n"] {
        let texte =
            format!("grille 3 1\netages 2 1.0 10000000000000000\nsource 0 0 0\npuits 2 0 1\npas 7 0.5\n{agent}");
        let mut deroule = Deroule::new(&lu(&texte), 1).expect("se lance");
        for _ in 0..5 {
            assert_eq!(deroule.avancer(), Ok(true), "{agent:?}");
        }
        assert!(deroule.arret().is_none());
        let empreinte = deroule.empreinte();
        let dernier = deroule.dernier_pas().map(|(s, p, e)| (s, p, bits(&e.flux)));
        for _ in 0..3 {
            assert_eq!(deroule.avancer(), Err(ErreurLancer::Calcul(5)), "{agent:?}");
        }
        assert_eq!(deroule.temps(), 5);
        assert_eq!(deroule.arret(), Some(ErreurLancer::Calcul(5)));
        assert_eq!(deroule.empreinte(), empreinte, "rien n'a changé");
        assert_eq!(deroule.dernier_pas().map(|(s, p, e)| (s, p, bits(&e.flux))), dernier);
        assert!(deroule.sortie().is_none());
        assert_eq!(lancer(&lu(&texte), 1).err(), Some(ErreurLancer::Calcul(5)), "comme lancer");
    }
}

/// juste : la doc (« Le déroulé pas à pas ») : `Deroule::new` rend les erreurs de `lancer` avant le premier pas, les
/// mêmes lignes : une directive inconnue, un puits muré, un `stimulus` sans `agent`, une nourriture hors du plan, la
/// 1re ou la 2e nourriture murée (V-CAM-07 de 2M), un `agent` mal écrit. **V-DER-09**.
/// Ne couvre pas : la liste entière des erreurs de directives (étapes 1 et 2, testées sur `lancer`).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn erreurs_comme_lancer() {
    let cas = [
        ("grille 5 4\nsource 0 0 0\npuits 4 3 0\npas 2 0.5\nbrouillard 3\n", 5),
        ("grille 5 4\nmur 4 3 4 3 0\nsource 0 0 0\npuits 4 3 0\npas 2 0.5\n", 4),
        ("grille 5 4\nsource 0 0 0\npuits 4 3 0\npas 2 0.5\nstimulus 2 2 0 1.0 0 1\n", 2),
        (
            "grille 5 4\nmur 2 0 2 3 0\nnourriture 0 0 0\nnourriture 1 3 0\nnourriture 4 0 0\ndebit 1.5\nloi lineaire\n\
             pas 2 0.5\n",
            5,
        ),
        ("grille 5 4\nmur 4 3 4 3 0\nnourriture 0 0 0\nnourriture 4 3 0\ndebit 1.5\nloi lineaire\npas 2 0.5\n", 4),
        ("grille 5 4\nmur 0 0 0 0 0\nnourriture 0 0 0\nnourriture 4 3 0\ndebit 1.5\nloi lineaire\npas 2 0.5\n", 3),
        ("grille 5 4\nsource 0 0 0\npuits 4 3 0\npas 2 0.5\nagent 1.0 1.0 0.1\n", 5),
    ];
    for (texte, ligne) in cas {
        let scenario = lu(texte);
        let attendue = lancer(&scenario, 1).err();
        assert_eq!(attendue, Some(ErreurLancer::DirectiveInconnue(ligne)), "lancer sur {texte:?}");
        assert_eq!(Deroule::new(&scenario, 1).err(), attendue, "{texte:?}");
    }
}

/// juste : la doc (« Le déroulé pas à pas ») : la géométrie. Le graphe est celui du plan construit à part depuis les
/// directives ; les murs sont ceux du fichier, dans son ordre (le labyrinthe : 52, le premier `0 0 40 0 0`) ; les
/// nourritures sont `[source, puits]` du plan ; la grille seule a le graphe de sa grille, ni mur, ni nourriture, ni
/// conductivité, ni agent, ni dernier pas. **V-DER-10**.
/// Ne couvre pas : les coûts d'étage (le plan les applique ; V-DER-01 via `lancer`).
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn la_geometrie() {
    let scenario = lu(&texte(0));
    let plan = plan_de(&scenario);
    let deroule = Deroule::new(&scenario, 1).expect("se lance");
    assert_eq!(deroule.graphe(), &plan.graphe);
    assert_eq!(deroule.grille(), &scenario.grille);
    let murs: Vec<(u32, u32, u32, u32, u32)> =
        deroule.murs().iter().map(|m| (m.x0, m.y0, m.x1, m.y1, m.etage)).collect();
    let fichier: Vec<(u32, u32, u32, u32, u32)> =
        entiers(&scenario, "mur").iter().map(|m| (m[0], m[1], m[2], m[3], m[4])).collect();
    assert_eq!(murs, fichier);
    assert_eq!(murs.len(), 52);
    assert_eq!(murs[0], (0, 0, 40, 0, 0));
    assert_eq!(deroule.nourritures(), &[plan.source, plan.puits]);

    let grille = lu(&texte(7));
    let seule = Deroule::new(&grille, 1).expect("se lance");
    assert_eq!(seule.graphe(), &grille.grille.graphe().expect("graphe"));
    assert!(seule.murs().is_empty() && seule.nourritures().is_empty() && seule.conductivites().is_empty());
    assert!(seule.concentrations().is_none() && seule.dernier_pas().is_none() && seule.arret().is_none());
}

/// juste : la doc (« Le déroulé pas à pas ») : quand un pas échoue, **tout** reste celui d'avant ce pas, le générateur
/// compris, même pour un réseau dont la paire est tirée avant le calcul. Un réseau de deux nourritures sur deux étages
/// reliés par un lien de `10^16` (`grille 3 1`, débit 1, loi linéaire, `h = 0.5`, sept pas), avec et sans
/// `agent 0.0 1.0 0.1 0.1` : quatre pas passent, puis `Calcul(4)` trois fois (le pas numéro 4 échoue, constaté avec
/// le binaire de l'étape 2) ; l'empreinte (qui écrit le générateur), les conductivités, les concentrations et le
/// dernier pas sont ceux d'après le quatrième pas, et `lancer` rend la même erreur. **V-DER-11**.
/// Ne couvre pas : un arrêt d'un réseau à plus de deux nourritures.
#[test]
#[cfg_attr(not(feature = "etape-5"), ignore)]
fn un_reseau_qui_s_arrete_garde_son_generateur() {
    for agent in ["", "agent 0.0 1.0 0.1 0.1\n"] {
        let texte = format!(
            "grille 3 1\netages 2 1.0 10000000000000000\nnourriture 0 0 0\nnourriture 2 0 1\ndebit 1\nloi lineaire\n\
             pas 7 0.5\n{agent}"
        );
        let mut deroule = Deroule::new(&lu(&texte), 1).expect("se lance");
        for _ in 0..4 {
            assert_eq!(deroule.avancer(), Ok(true), "{agent:?}");
        }
        let empreinte = deroule.empreinte();
        let conductivites = bits(deroule.conductivites());
        let concentrations = deroule.concentrations().map(bits);
        let dernier = deroule.dernier_pas().map(|(s, p, e)| (s, p, bits(&e.flux), bits(&e.pressions)));
        for _ in 0..3 {
            assert_eq!(deroule.avancer(), Err(ErreurLancer::Calcul(4)), "{agent:?}");
            assert_eq!(deroule.empreinte(), empreinte, "{agent:?} : le générateur n'a pas bougé");
            assert_eq!(bits(deroule.conductivites()), conductivites, "{agent:?}");
            assert_eq!(deroule.concentrations().map(bits), concentrations, "{agent:?}");
            let lu = deroule.dernier_pas().map(|(s, p, e)| (s, p, bits(&e.flux), bits(&e.pressions)));
            assert_eq!(lu, dernier, "{agent:?}");
        }
        assert_eq!(deroule.temps(), 4);
        assert_eq!(deroule.arret(), Some(ErreurLancer::Calcul(4)));
        assert!(deroule.sortie().is_none());
        assert_eq!(lancer(&lu(&texte), 1).err(), Some(ErreurLancer::Calcul(4)), "comme lancer");
    }
}
