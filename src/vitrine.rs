//! La vitrine (étape 5, le module) : le simulateur piloté par des nombres seulement, pour une page web qui le fait
//! tourner dans le navigateur et le dessine elle-même.
//!
//! Ce module est compilé deux fois : en natif (les tests appellent ses fonctions comme n'importe quelle fonction
//! Rust) et en WebAssembly (`wasm32-unknown-unknown`, module sans importation). Chaque fonction `physarum_*` est
//! exportée sous son nom (`#[unsafe(no_mangle)] pub extern "C" fn`) et ne prend et ne rend que des nombres : un `u32`
//! devient un `i32` côté WebAssembly (JavaScript le lit signé : `>>> 0` le relit non signé), un `f64` reste un `f64`.
//! **Trente-trois fonctions, ni plus ni moins**, toutes de ce fichier ; le module exporte aussi `memory`, que la cible
//! ajoute, et rien d'autre.
//!
//! **Le module donne l'état, jamais une image.** Il ne projette ni ne dessine rien : la géométrie du plan (nœuds,
//! arêtes, murs, nourritures), puis, à chaque pas, les valeurs du modèle telles que le code natif les tient
//! (conductivités, pressions et flux du dernier pas, concentrations de l'agent). Le trait, les couleurs, l'épaisseur
//! d'un tube (par exemple une puissance de sa conductivité) et un éventuel seuil sont l'affaire de la page.
//!
//! **Aucune de ces fonctions ne doit paniquer, jamais** : une panique dans une `extern "C" fn` fait avorter le
//! processus (le binaire de test tout entier, ou, en WebAssembly, une instruction `unreachable` que la page ne peut pas
//! rattraper). Dans ce fichier, pas d'indice `[i]` non vérifié, pas de `todo!()` : `.get()`, et les valeurs « hors de
//! portée » dites plus bas. Un appel absurde rend une valeur hors de portée ou un **code**. Le déroulé qu'elles
//! appellent peut, lui, paniquer sur un état invalide, que les huit scénarios embarqués ne donnent pas.
//!
//! # Le module WebAssembly
//!
//! `docs/physarum.wasm` est commité. Il se construit, depuis la racine du dépôt, par :
//!
//! ```text
//! cargo rustc --release --lib --target wasm32-unknown-unknown --crate-type cdylib
//! ```
//!
//! puis `target/wasm32-unknown-unknown/release/physarum_lab.wasm` se copie en `docs/physarum.wasm` (et **pas** `cargo
//! build` : `Cargo.toml` ne déclare pas de `cdylib`, c'est `--crate-type cdylib` qui donne le module). `Cargo.toml` ne
//! change pas. Les octets du module changent avec `src/` ; les tests comparent son **comportement**, pas ses octets :
//! `tests/etape_5_module.rs` le fait tourner avec Node et compare ce qu'il lit à ce que donne le code natif (sans Node,
//! il échoue si la variable `CI` est définie, et sinon passe sans rien comparer). Si un calcul que les huit scénarios
//! jouent, aux pas et aux graines de ce test, change sans que le module soit reconstruit, ce test échoue. Le calcul
//! n'emploie que des opérations exactes de `f64` (`AGENTS.md`, règle 2) : le module donne **les mêmes bits** que Linux
//! et Windows (hors des bits d'un `NaN`, que les tests ne comparent pas).
//!
//! # Les huit scénarios
//!
//! Huit scénarios du dépôt sont embarqués dans le module (`include_str!`), dans cet ordre :
//!
//! | numéro | fichier                         |
//! |--------|---------------------------------|
//! | 0      | `scenarios/labyrinthe.txt`      |
//! | 1      | `scenarios/chemin.txt`          |
//! | 2      | `scenarios/reseau.txt`          |
//! | 3      | `scenarios/souvenir.txt`        |
//! | 4      | `scenarios/etages.txt`          |
//! | 5      | `scenarios/etages-pont.txt`     |
//! | 6      | `scenarios/etages-cher.txt`     |
//! | 7      | `scenarios/grille.txt`          |
//!
//! `physarum_nb_scenarios()` rend 8. Chaque scénario se lit et démarre avec toute graine : la graine n'entre dans
//! aucune vérification de `Deroule::new` (les tests démarrent les huit avec les graines 1, 2 et 3, et le labyrinthe
//! avec cinq graines, de 0 à `u64::MAX`).
//!
//! # Démarrer, avancer
//!
//! - `physarum_demarrer(scenario, graine_haute, graine_basse) -> u32` : lit le scénario `scenario` (sa table plus haut)
//!   et prépare son lancer avec la graine `graine_haute * 2^32 + graine_basse` (toute la plage d'un `u64`), comme
//!   `lancer::Deroule::new`. Rend `0` : démarré, au pas 0 ; tout l'état d'avant est oublié. Rend `1` si
//!   `scenario >= 8` (vérifié d'abord), `2` si le scénario ne se lit pas ou si `Deroule::new` le refuse (aucun des huit
//!   ne le fait) : alors **rien ne change**, l'état d'avant reste.
//! - `physarum_avancer(n) -> u32` : joue au plus `n` pas (`Deroule::avancer`), en s'arrêtant au bout du scénario ou au
//!   premier pas qui échoue ; rend le nombre de pas joués, sans compter celui qui a échoué (0 si rien n'est démarré,
//!   si le déroulé est au bout ou arrêté, ou si `n` vaut 0). `physarum_avancer(1)` répété et `physarum_avancer(k)`
//!   donnent le même état.
//! - `physarum_etat() -> u32` : `0` rien n'est démarré, `1` en cours (`temps < duree`), `2` au bout (`temps ==
//!   duree` ; dès le démarrage pour la grille seule, qui a zéro pas), `3` arrêté par un pas qui a échoué.
//!   `physarum_pas_arret() -> u32` : le numéro de ce pas (`ErreurLancer::Calcul(t)`), sinon `u32::MAX`. Aucun des huit
//!   scénarios ne s'arrête (les tests le vérifient pour les graines 1, 2 et 3) : avec eux, `physarum_etat` ne rend
//!   pas `3` et `physarum_pas_arret` rend `u32::MAX` ; ces deux valeurs suivent `Deroule::arret()`.
//! - `physarum_temps()`, `physarum_duree() -> u32` : `Deroule::temps()` et `Deroule::nombre()` (0 si rien n'est
//!   démarré).
//!
//! # La géométrie (fixe pendant un lancer)
//!
//! Tant que rien n'est démarré, chaque nombre vaut 0 et chaque accès est hors de portée.
//!
//! - `physarum_largeur()`, `physarum_hauteur()`, `physarum_etages() -> u32` : la grille du scénario.
//! - `physarum_nb_noeuds() -> u32`, `physarum_noeud_x(i)`, `physarum_noeud_y(i)`, `physarum_noeud_etage(i) -> u32` :
//!   les nœuds **du plan** (`Deroule::graphe()` : les murs retirés, seule la composante du puits gardée, ses nœuds
//!   renumérotés), leur colonne, leur ligne et leur étage dans la grille. Hors de portée (`i >= nb_noeuds`) :
//!   `u32::MAX`.
//! - `physarum_nb_aretes() -> u32`, `physarum_arete_a(e)`, `physarum_arete_b(e) -> u32` : les arêtes du plan et leurs
//!   bouts (`a < b`) ; `physarum_longueur(e) -> f64` : sa longueur. Hors de portée : `u32::MAX`, ou `NaN` pour la
//!   longueur.
//! - `physarum_nb_nourritures() -> u32`, `physarum_nourriture(k) -> u32` : `Deroule::nourritures()` (la source puis le
//!   puits pour des tubes ; les nourritures par rang pour un réseau ; aucune pour la grille seule), des indices de nœud
//!   du plan. Hors de portée : `u32::MAX`.
//! - `physarum_nb_murs() -> u32`, `physarum_mur(i, k) -> u32` : les murs du scénario, dans l'ordre du fichier ;
//!   `k` vaut 0 pour `x0`, 1 pour `y0`, 2 pour `x1`, 3 pour `y1`, 4 pour l'étage (des cases de la grille, bornes
//!   comprises). Hors de portée (`i` ou `k`) : `u32::MAX`.
//!
//! # L'état, pas après pas
//!
//! - `physarum_conductivite(e) -> f64` : `Deroule::conductivites()[e]`, la conductivité actuelle de l'arête `e` (la
//!   grille seule n'en a aucune : `NaN` pour toute arête).
//! - `physarum_flux(e) -> f64` et `physarum_pression(i) -> f64` : le flux de l'arête `e` (positif quand le liquide va
//!   de `a` vers `b`) et la pression du nœud `i` **du dernier pas joué** (`Deroule::dernier_pas()`), calculés avec les
//!   conductivités d'avant ce pas. Avant le premier pas : `NaN`.
//! - `physarum_source_du_pas()`, `physarum_puits_du_pas() -> u32` : la source et le puits du dernier pas, des indices
//!   de nœud du plan (pour un réseau, la paire tirée, et non son rang parmi les nourritures) ; avant le premier pas :
//!   `u32::MAX`.
//! - `physarum_concentration(i) -> f64` : la concentration actuelle de l'agent au nœud `i` ; `NaN` sans agent.
//!
//! Hors de portée, ou rien de démarré : `NaN`. Les valeurs sont les `f64` du code natif, bit pour bit.
//!
//! # D'un bloc
//!
//! `physarum_copier_conductivites()`, `physarum_copier_flux()`, `physarum_copier_pressions()` et
//! `physarum_copier_concentrations() -> u32` copient le tableau entier (`nb_aretes` nombres pour les deux premiers,
//! `nb_noeuds` pour les deux autres, dans l'ordre des indices) dans un tampon du module et rendent son **adresse** dans
//! la mémoire du module (des `f64` petit-boutistes qui se suivent : en JavaScript,
//! `new Float64Array(memory.buffer, adresse, longueur)`). Chaque genre a son tampon, remplacé à chaque appel de sa
//! fonction (son adresse peut changer d'un appel à l'autre) et valable jusqu'à cet appel suivant ou jusqu'à un
//! `physarum_demarrer` qui rend 0 : ni `physarum_avancer` ni la copie d'un autre genre n'y touchent, il garde les
//! valeurs du moment de sa copie. Une vue JavaScript se recrée après chaque appel : la mémoire du module peut grandir
//! et changer de `buffer`. Rien à copier (rien de démarré ; pas de dernier pas pour les flux et les pressions ; pas
//! d'agent pour les concentrations ; un tableau vide, comme les conductivités de la grille seule) : `0` (en
//! WebAssembly, un tampon n'est jamais à l'adresse 0 : un pointeur de Rust n'est jamais nul). En natif, l'adresse est
//! tronquée à 32 bits et n'a pas de sens.
//!
//! # L'empreinte
//!
//! `physarum_empreinte_mot(i) -> u32` : le mot `i` (0 à 7) de `Deroule::empreinte()`, l'empreinte de l'état **actuel**
//! (les 64 chiffres hexadécimaux lus par tranches de 8, gros-boutistes). Au bout du scénario, c'est celle de
//! `lancer::lancer` et du binaire `physarum`. Hors de portée (`i >= 8`) ou rien de démarré : `0`.

use std::sync::{Mutex, MutexGuard};

use crate::lancer::{Deroule, ErreurLancer};
use crate::scenario::lire_scenario;

/// Les huit scénarios embarqués, dans l'ordre de la table de la doc.
const SCENARIOS: [&str; 8] = [
    include_str!("../scenarios/labyrinthe.txt"),
    include_str!("../scenarios/chemin.txt"),
    include_str!("../scenarios/reseau.txt"),
    include_str!("../scenarios/souvenir.txt"),
    include_str!("../scenarios/etages.txt"),
    include_str!("../scenarios/etages-pont.txt"),
    include_str!("../scenarios/etages-cher.txt"),
    include_str!("../scenarios/grille.txt"),
];

/// Les genres de tampons : conductivités, flux, pressions, concentrations.
const GENRES: usize = 4;

/// L'état global de la vitrine : le déroulé et un tampon de copie par genre.
struct Vitrine {
    deroule: Deroule,
    tampons: [Vec<f64>; GENRES],
}

/// Le seul état global, `None` tant que rien n'est démarré.
static ETAT: Mutex<Option<Vitrine>> = Mutex::new(None);

/// Prend le verrou ; un verrou empoisonné se reprend.
fn verrou() -> MutexGuard<'static, Option<Vitrine>> {
    ETAT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Lit une valeur dans le déroulé, ou rend `defaut` si rien n'est démarré.
fn lire<T>(defaut: T, f: impl FnOnce(&Deroule) -> T) -> T {
    match verrou().as_ref() {
        Some(v) => f(&v.deroule),
        None => defaut,
    }
}

/// Un entier de la page, ou `u32::MAX` s'il n'y tient pas.
fn en_u32<T: TryInto<u32>>(valeur: T) -> u32 {
    valeur.try_into().unwrap_or(u32::MAX)
}

/// Un indice de la page, ou `None` s'il ne tient pas dans un `usize`.
fn indice(i: u32) -> Option<usize> {
    usize::try_from(i).ok()
}

/// Copie un tableau dans le tampon du genre `genre` et rend son adresse, ou 0 s'il n'y a rien à copier.
fn copier(genre: usize, valeurs: impl FnOnce(&Deroule) -> Option<Vec<f64>>) -> u32 {
    let mut garde = verrou();
    let Some(v) = garde.as_mut() else {
        return 0;
    };
    let copie = valeurs(&v.deroule).unwrap_or_default();
    let Some(tampon) = v.tampons.get_mut(genre) else {
        return 0;
    };
    *tampon = copie;
    if tampon.is_empty() { 0 } else { tampon.as_ptr() as usize as u32 }
}

/// Le nombre de scénarios embarqués : 8.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_nb_scenarios() -> u32 {
    en_u32(SCENARIOS.len())
}

/// Démarre le scénario `scenario` avec la graine `graine_haute * 2^32 + graine_basse` : `0` démarré, `1` numéro hors
/// de portée, `2` refusé (voir « Démarrer, avancer »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_demarrer(scenario: u32, graine_haute: u32, graine_basse: u32) -> u32 {
    let Some(texte) = indice(scenario).and_then(|s| SCENARIOS.get(s)) else {
        return 1;
    };
    let Ok(lu) = lire_scenario(texte) else {
        return 2;
    };
    let graine = (u64::from(graine_haute) << 32) | u64::from(graine_basse);
    let Ok(deroule) = Deroule::new(&lu, graine) else {
        return 2;
    };
    *verrou() = Some(Vitrine { deroule, tampons: Default::default() });
    0
}

/// Joue au plus `n` pas et rend le nombre de pas joués (voir « Démarrer, avancer »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_avancer(n: u32) -> u32 {
    let mut garde = verrou();
    let Some(v) = garde.as_mut() else {
        return 0;
    };
    let mut joues = 0_u32;
    while joues < n {
        match v.deroule.avancer() {
            Ok(true) => joues += 1,
            _ => break,
        }
    }
    joues
}

/// `0` rien de démarré, `1` en cours, `2` au bout, `3` arrêté par un pas qui a échoué.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_etat() -> u32 {
    lire(0, |d| {
        if d.arret().is_some() {
            3
        } else if d.temps() >= d.nombre() {
            2
        } else {
            1
        }
    })
}

/// Le numéro du pas qui a arrêté le déroulé, sinon `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_pas_arret() -> u32 {
    lire(u32::MAX, |d| match d.arret() {
        Some(ErreurLancer::Calcul(t)) => t,
        _ => u32::MAX,
    })
}

/// Le nombre de pas joués (0 si rien n'est démarré).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_temps() -> u32 {
    lire(0, |d| d.temps())
}

/// Le nombre de pas du scénario (0 si rien n'est démarré).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_duree() -> u32 {
    lire(0, |d| d.nombre())
}

/// La largeur de la grille du scénario.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_largeur() -> u32 {
    lire(0, |d| d.grille().largeur)
}

/// La hauteur de la grille du scénario.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_hauteur() -> u32 {
    lire(0, |d| d.grille().hauteur)
}

/// Le nombre d'étages de la grille du scénario.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_etages() -> u32 {
    lire(0, |d| d.grille().etages)
}

/// Le nombre de nœuds du plan.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_nb_noeuds() -> u32 {
    lire(0, |d| en_u32(d.graphe().nb_noeuds()))
}

/// La colonne du nœud `i` du plan, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_noeud_x(i: u32) -> u32 {
    lire(u32::MAX, |d| indice(i).and_then(|i| d.graphe().noeuds().get(i)).map_or(u32::MAX, |n| en_u32(n.x)))
}

/// La ligne du nœud `i` du plan, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_noeud_y(i: u32) -> u32 {
    lire(u32::MAX, |d| indice(i).and_then(|i| d.graphe().noeuds().get(i)).map_or(u32::MAX, |n| en_u32(n.y)))
}

/// L'étage du nœud `i` du plan, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_noeud_etage(i: u32) -> u32 {
    lire(u32::MAX, |d| indice(i).and_then(|i| d.graphe().noeuds().get(i)).map_or(u32::MAX, |n| n.etage))
}

/// Le nombre d'arêtes du plan.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_nb_aretes() -> u32 {
    lire(0, |d| en_u32(d.graphe().nb_aretes()))
}

/// Le premier bout (le plus petit) de l'arête `e`, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_arete_a(e: u32) -> u32 {
    lire(u32::MAX, |d| indice(e).and_then(|e| d.graphe().aretes().get(e)).map_or(u32::MAX, |a| en_u32(a.a)))
}

/// Le second bout (le plus grand) de l'arête `e`, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_arete_b(e: u32) -> u32 {
    lire(u32::MAX, |d| indice(e).and_then(|e| d.graphe().aretes().get(e)).map_or(u32::MAX, |a| en_u32(a.b)))
}

/// La longueur de l'arête `e`, ou `NaN`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_longueur(e: u32) -> f64 {
    lire(f64::NAN, |d| indice(e).and_then(|e| d.graphe().aretes().get(e)).map_or(f64::NAN, |a| a.longueur))
}

/// Le nombre de nourritures (la source et le puits pour des tubes).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_nb_nourritures() -> u32 {
    lire(0, |d| en_u32(d.nourritures().len()))
}

/// La nourriture de rang `k`, un indice de nœud du plan, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_nourriture(k: u32) -> u32 {
    lire(u32::MAX, |d| indice(k).and_then(|k| d.nourritures().get(k)).map_or(u32::MAX, |&n| en_u32(n)))
}

/// Le nombre de murs du scénario.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_nb_murs() -> u32 {
    lire(0, |d| en_u32(d.murs().len()))
}

/// Le nombre `k` du mur `i` (0 `x0`, 1 `y0`, 2 `x1`, 3 `y1`, 4 l'étage), ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_mur(i: u32, k: u32) -> u32 {
    lire(u32::MAX, |d| {
        let Some(m) = indice(i).and_then(|i| d.murs().get(i)) else {
            return u32::MAX;
        };
        match k {
            0 => m.x0,
            1 => m.y0,
            2 => m.x1,
            3 => m.y1,
            4 => m.etage,
            _ => u32::MAX,
        }
    })
}

/// La conductivité actuelle de l'arête `e`, ou `NaN`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_conductivite(e: u32) -> f64 {
    lire(f64::NAN, |d| indice(e).and_then(|e| d.conductivites().get(e)).map_or(f64::NAN, |&c| c))
}

/// Le flux de l'arête `e` au dernier pas, ou `NaN`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_flux(e: u32) -> f64 {
    lire(f64::NAN, |d| {
        let flux = d.dernier_pas().map(|(_, _, etat)| &etat.flux);
        flux.and_then(|f| indice(e).and_then(|e| f.get(e))).map_or(f64::NAN, |&x| x)
    })
}

/// La pression du nœud `i` au dernier pas, ou `NaN`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_pression(i: u32) -> f64 {
    lire(f64::NAN, |d| {
        let pressions = d.dernier_pas().map(|(_, _, etat)| &etat.pressions);
        pressions.and_then(|p| indice(i).and_then(|i| p.get(i))).map_or(f64::NAN, |&x| x)
    })
}

/// La source du dernier pas, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_source_du_pas() -> u32 {
    lire(u32::MAX, |d| d.dernier_pas().map_or(u32::MAX, |(source, _, _)| en_u32(source)))
}

/// Le puits du dernier pas, ou `u32::MAX`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_puits_du_pas() -> u32 {
    lire(u32::MAX, |d| d.dernier_pas().map_or(u32::MAX, |(_, puits, _)| en_u32(puits)))
}

/// La concentration actuelle de l'agent au nœud `i`, ou `NaN`.
#[unsafe(no_mangle)]
pub extern "C" fn physarum_concentration(i: u32) -> f64 {
    lire(f64::NAN, |d| d.concentrations().and_then(|c| indice(i).and_then(|i| c.get(i))).map_or(f64::NAN, |&x| x))
}

/// Copie les conductivités dans leur tampon et rend son adresse, ou 0 (voir « D'un bloc »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_copier_conductivites() -> u32 {
    copier(0, |d| Some(d.conductivites().to_vec()))
}

/// Copie les flux du dernier pas dans leur tampon et rend son adresse, ou 0 (voir « D'un bloc »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_copier_flux() -> u32 {
    copier(1, |d| d.dernier_pas().map(|(_, _, etat)| etat.flux.clone()))
}

/// Copie les pressions du dernier pas dans leur tampon et rend son adresse, ou 0 (voir « D'un bloc »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_copier_pressions() -> u32 {
    copier(2, |d| d.dernier_pas().map(|(_, _, etat)| etat.pressions.clone()))
}

/// Copie les concentrations de l'agent dans leur tampon et rend son adresse, ou 0 (voir « D'un bloc »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_copier_concentrations() -> u32 {
    copier(3, |d| d.concentrations().map(<[f64]>::to_vec))
}

/// Le mot `i` (0 à 7) de l'empreinte de l'état actuel, ou 0 (voir « L'empreinte »).
#[unsafe(no_mangle)]
pub extern "C" fn physarum_empreinte_mot(i: u32) -> u32 {
    lire(0, |d| {
        let Some(debut) = indice(i).filter(|&i| i < 8).map(|i| 8 * i) else {
            return 0;
        };
        d.empreinte().get(debut..debut + 8).and_then(|mot| u32::from_str_radix(mot, 16).ok()).unwrap_or(0)
    })
}
