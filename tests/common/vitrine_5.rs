//! Aides communes aux tests de l'étape 5 (le module de la vitrine) : la table des huit scénarios de la doc de
//! `vitrine`, le déroulé **natif** en face (construit par `lancer::Deroule`, jamais par `vitrine`), les mots d'une
//! empreinte, l'écriture d'un tableau de `f64` en résumé SHA-256, un petit lecteur du format binaire WebAssembly, et le
//! lancement de Node.
//!
//! Ce fichier n'est pas un test : il ne contient aucune fonction `#[test]`. Il est gelé avec les tests.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, MutexGuard};

use physarum_lab::empreinte::sha256_hex;
use physarum_lab::lancer::Deroule;
use physarum_lab::scenario::lire_scenario;

// ---------------------------------------------------------------------------------------------------------------
// La table de la doc de `vitrine`, et le déroulé natif en face.
// ---------------------------------------------------------------------------------------------------------------

/// Les huit scénarios de la table « Les huit scénarios » de la doc de `vitrine`, par numéro : **les valeurs de la
/// doc**, écrites ici à la main.
pub const SCENARIOS: [&str; 8] = [
    "labyrinthe.txt",
    "chemin.txt",
    "reseau.txt",
    "souvenir.txt",
    "etages.txt",
    "etages-pont.txt",
    "etages-cher.txt",
    "grille.txt",
];

pub fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Le texte du scénario numéro `numero`, lu dans `scenarios/`.
pub fn texte(numero: usize) -> String {
    let chemin = racine().join("scenarios").join(SCENARIOS[numero]);
    std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()))
}

/// Le contenu d'un fichier de `references/`, sans l'espace final.
pub fn reference(nom: &str) -> String {
    let chemin = racine().join("references").join(nom);
    std::fs::read_to_string(&chemin)
        .unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()))
        .trim()
        .to_string()
}

/// Le déroulé natif du scénario `numero` avec cette graine, après `pas` appels de `avancer` (au plus jusqu'au bout).
pub fn natif(numero: usize, graine: u64, pas: u32) -> Deroule {
    let scenario = lire_scenario(&texte(numero)).expect("un scénario du dépôt se lit");
    let mut deroule = Deroule::new(&scenario, graine).expect("un scénario du dépôt se lance");
    for _ in 0..pas {
        if !deroule.avancer().expect("un scénario du dépôt ne s'arrête pas") {
            break;
        }
    }
    deroule
}

/// Les huit mots de 32 bits d'une empreinte de 64 chiffres hexadécimaux, gros-boutistes.
pub fn mots(empreinte: &str) -> [u32; 8] {
    let mut mots = [0_u32; 8];
    for (i, mot) in mots.iter_mut().enumerate() {
        *mot = u32::from_str_radix(&empreinte[8 * i..8 * i + 8], 16).expect("hexadécimal");
    }
    mots
}

/// Le résumé d'un tableau de `f64` : le SHA-256 de leurs bits, petit-boutistes, dans l'ordre (comme le script Node).
pub fn resume(valeurs: &[f64]) -> String {
    let mut octets = Vec::with_capacity(8 * valeurs.len());
    for valeur in valeurs {
        octets.extend_from_slice(&valeur.to_bits().to_le_bytes());
    }
    sha256_hex(&octets)
}

/// Le résumé d'un tableau d'entiers de 32 bits : le SHA-256 de leurs octets petit-boutistes, dans l'ordre.
pub fn resume_entiers(valeurs: &[u32]) -> String {
    let mut octets = Vec::with_capacity(4 * valeurs.len());
    for valeur in valeurs {
        octets.extend_from_slice(&valeur.to_le_bytes());
    }
    sha256_hex(&octets)
}

/// Le verrou des tests qui touchent l'état de la vitrine (une seule simulation à la fois dans le processus).
pub fn verrou() -> MutexGuard<'static, ()> {
    static VERROU: Mutex<()> = Mutex::new(());
    VERROU.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner())
}

// ---------------------------------------------------------------------------------------------------------------
// Les fonctions du module : leurs signatures, et un petit lecteur du format binaire WebAssembly.
// ---------------------------------------------------------------------------------------------------------------

/// Les types de valeurs WebAssembly qui servent ici, tels que le format binaire les code.
pub const I32: u8 = 0x7F;
pub const F64: u8 = 0x7C;

/// Les trente-trois fonctions que le module doit exporter, avec leur signature : types des paramètres, types des
/// résultats (`u32` est un `i32` en WebAssembly). Ce sont les fonctions de la doc de `vitrine`.
pub const FONCTIONS: [(&str, &[u8], &[u8]); 33] = [
    ("physarum_nb_scenarios", &[], &[I32]),
    ("physarum_demarrer", &[I32, I32, I32], &[I32]),
    ("physarum_avancer", &[I32], &[I32]),
    ("physarum_etat", &[], &[I32]),
    ("physarum_pas_arret", &[], &[I32]),
    ("physarum_temps", &[], &[I32]),
    ("physarum_duree", &[], &[I32]),
    ("physarum_largeur", &[], &[I32]),
    ("physarum_hauteur", &[], &[I32]),
    ("physarum_etages", &[], &[I32]),
    ("physarum_nb_noeuds", &[], &[I32]),
    ("physarum_noeud_x", &[I32], &[I32]),
    ("physarum_noeud_y", &[I32], &[I32]),
    ("physarum_noeud_etage", &[I32], &[I32]),
    ("physarum_nb_aretes", &[], &[I32]),
    ("physarum_arete_a", &[I32], &[I32]),
    ("physarum_arete_b", &[I32], &[I32]),
    ("physarum_longueur", &[I32], &[F64]),
    ("physarum_nb_nourritures", &[], &[I32]),
    ("physarum_nourriture", &[I32], &[I32]),
    ("physarum_nb_murs", &[], &[I32]),
    ("physarum_mur", &[I32, I32], &[I32]),
    ("physarum_conductivite", &[I32], &[F64]),
    ("physarum_flux", &[I32], &[F64]),
    ("physarum_pression", &[I32], &[F64]),
    ("physarum_source_du_pas", &[], &[I32]),
    ("physarum_puits_du_pas", &[], &[I32]),
    ("physarum_concentration", &[I32], &[F64]),
    ("physarum_copier_conductivites", &[], &[I32]),
    ("physarum_copier_flux", &[], &[I32]),
    ("physarum_copier_pressions", &[], &[I32]),
    ("physarum_copier_concentrations", &[], &[I32]),
    ("physarum_empreinte_mot", &[I32], &[I32]),
];

/// Un lecteur d'octets avec une position.
struct Lecteur<'a> {
    octets: &'a [u8],
    position: usize,
}

impl<'a> Lecteur<'a> {
    fn new(octets: &'a [u8]) -> Lecteur<'a> {
        Lecteur { octets, position: 0 }
    }

    fn fini(&self) -> bool {
        self.position >= self.octets.len()
    }

    fn octet(&mut self) -> u8 {
        let octet = *self.octets.get(self.position).expect("fin inattendue du module");
        self.position += 1;
        octet
    }

    /// Un entier non signé de 32 bits en LEB128 : 7 bits par octet, le bit de poids fort dit qu'il y en a un autre.
    fn entier(&mut self) -> u32 {
        let mut valeur: u64 = 0;
        for rang in 0..5 {
            let octet = self.octet();
            valeur |= u64::from(octet & 0x7F) << (7 * rang);
            if octet & 0x80 == 0 {
                return u32::try_from(valeur).expect("entier LEB128 trop grand pour 32 bits");
            }
        }
        panic!("entier LEB128 de plus de 5 octets");
    }

    fn tranche(&mut self, longueur: usize) -> &'a [u8] {
        let fin = self.position.checked_add(longueur).filter(|fin| *fin <= self.octets.len());
        let fin = fin.expect("section plus longue que le module");
        let tranche = &self.octets[self.position..fin];
        self.position = fin;
        tranche
    }

    fn nom(&mut self) -> String {
        let longueur = self.entier() as usize;
        String::from_utf8(self.tranche(longueur).to_vec()).expect("nom en UTF-8")
    }
}

/// Une exportation : son nom, son genre (0 fonction, 1 table, 2 mémoire, 3 globale) et son indice.
pub struct Exportation {
    pub nom: String,
    pub genre: u8,
    pub indice: u32,
}

/// Ce que le test lit d'un module.
pub struct Module {
    /// Le nombre d'importations (0 si la section est absente).
    pub importations: u32,
    /// La section des types : pour chacun, les types des paramètres et ceux des résultats.
    pub types: Vec<(Vec<u8>, Vec<u8>)>,
    /// La section des fonctions : l'indice de type de chaque fonction définie dans le module.
    pub fonctions: Vec<u32>,
    pub exportations: Vec<Exportation>,
}

/// Analyse un module : l'en-tête (`\0asm` puis la version 1), puis les sections repérées par leur numéro. Les sections
/// qui ne servent pas ici (personnalisées, mémoire, code, données…) sont sautées sans être lues.
pub fn analyser(octets: &[u8]) -> Module {
    assert!(octets.len() >= 8, "module trop court : {} octets", octets.len());
    assert_eq!(&octets[0..4], b"\0asm", "le module ne commence pas par \\0asm");
    assert_eq!(octets[4..8], [1, 0, 0, 0], "le module n'est pas en version 1");

    let mut module = Module { importations: 0, types: Vec::new(), fonctions: Vec::new(), exportations: Vec::new() };
    let mut lecteur = Lecteur::new(&octets[8..]);
    while !lecteur.fini() {
        let numero = lecteur.octet();
        let taille = lecteur.entier() as usize;
        let mut section = Lecteur::new(lecteur.tranche(taille));
        match numero {
            1 => {
                for _ in 0..section.entier() {
                    assert_eq!(section.octet(), 0x60, "un type de fonction commence par 0x60");
                    let parametres = (0..section.entier()).map(|_| section.octet()).collect();
                    let resultats = (0..section.entier()).map(|_| section.octet()).collect();
                    module.types.push((parametres, resultats));
                }
            }
            2 => module.importations = section.entier(),
            3 => {
                for _ in 0..section.entier() {
                    module.fonctions.push(section.entier());
                }
            }
            7 => {
                for _ in 0..section.entier() {
                    let nom = section.nom();
                    let genre = section.octet();
                    let indice = section.entier();
                    module.exportations.push(Exportation { nom, genre, indice });
                }
            }
            _ => {}
        }
    }
    module
}

// ---------------------------------------------------------------------------------------------------------------
// Le module commité et Node.
// ---------------------------------------------------------------------------------------------------------------

pub fn chemin_module() -> PathBuf {
    racine().join("docs").join("physarum.wasm")
}

pub fn lire_module() -> Vec<u8> {
    std::fs::read(chemin_module()).unwrap_or_else(|erreur| panic!("docs/physarum.wasm se lit : {erreur}"))
}

pub fn chemin_script(nom: &str) -> PathBuf {
    racine().join("tests").join("etape_5").join(nom)
}

/// Vrai si Node est là. Sinon : le test échoue si la variable d'environnement `CI` est définie (les machines de la CI
/// ont Node, et un test qui ne vérifie rien n'y est pas acceptable) ; autrement une note sur la sortie d'erreur et le
/// test passe (un poste sans Node ne bloque pas le développement).
pub fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

/// Lance ce script (de `tests/etape_5/`) avec ces arguments.
pub fn lancer_le_script(script: &str, arguments: &[&str]) -> Output {
    Command::new("node")
        .arg(chemin_script(script))
        .args(arguments)
        .output()
        .unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"))
}
