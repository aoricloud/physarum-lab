// Lit l'état d'une simulation par le module WebAssembly de la vitrine, comme le ferait une page.
//
// Usage : node etat-wasm.mjs <fichier.wasm> <scenario> <graine_haute> <graine_basse> <morceaux>
//
// <scenario>, <graine_haute> et <graine_basse> sont des entiers de 32 bits non signés, <morceaux> une liste de tels
// entiers séparés par des virgules (`0,1,4,17`). Chiffres décimaux seulement.
//
// Charge le module (sans aucune importation) et écrit sur la sortie standard, une ligne chacune :
//
//   vide <etat> <avancer(3)> <conductivite(0) : nan ou nombre> <empreinte_mot(0)>       avant tout démarrage
//   refus <physarum_demarrer(8, 0, 1)>
//   demarre <physarum_demarrer(scenario, graine_haute, graine_basse)>
//   geometrie <largeur> <hauteur> <etages> <nb_noeuds> <nb_aretes> <nb_nourritures> <nb_murs> <N> <A> <L> <R> <M>
//
// puis, pour chaque élément k de <morceaux> dans l'ordre, après `physarum_avancer(k)` :
//
//   pas <joués> <temps> <duree> <etat> <empreinte> <source> <puits> <C> <Cb> <F> <Fb> <P> <Pb> <K> <Kb>
//
// <empreinte> : les 64 chiffres hexadécimaux des huit mots. N, A, L, R, M : le SHA-256 (hexadécimal) des colonnes,
// lignes et étages des nœuds (trois `u32` par nœud), des bouts des arêtes (deux `u32`), des longueurs (`f64`), des
// nourritures (`u32`) et des murs (cinq `u32`), lus un par un, petit-boutistes. C, F, P, K : le SHA-256 des
// conductivités, des flux, des pressions et des concentrations lus un par un (`f64` petit-boutistes) ; `-` s'il n'y a
// rien (aucun élément, ou le premier vaut NaN). Cb, Fb, Pb, Kb : le SHA-256 des mêmes tableaux lus **d'un bloc**, à
// l'adresse rendue par `physarum_copier_*`, dans la mémoire du module ; `-` si l'adresse vaut 0.
//
// En cas d'erreur (fichier, arguments, exportation manquante), un message sur la sortie d'erreur, le code 1, et rien
// sur la sortie standard. Aucune dépendance : les modules intégrés de Node seulement.

import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const MAX_U32 = 4294967295;

function entier32(texte, nom) {
  if (!/^[0-9]+$/.test(texte) || Number(texte) > MAX_U32) {
    throw new Error(`${nom} doit être un entier de 0 à ${MAX_U32} : « ${texte} »`);
  }
  return Number(texte);
}

function sha(octets) {
  return createHash("sha256").update(octets).digest("hex");
}

/** Le SHA-256 d'une suite d'entiers de 32 bits non signés, petit-boutistes. */
function shaEntiers(valeurs) {
  const vue = new DataView(new ArrayBuffer(4 * valeurs.length));
  valeurs.forEach((v, i) => vue.setUint32(4 * i, v, true));
  return sha(new Uint8Array(vue.buffer));
}

/** Le SHA-256 d'une suite de f64, petit-boutistes ; `-` si elle est vide ou si son premier élément est NaN. */
function shaFlottants(valeurs) {
  if (valeurs.length === 0 || Number.isNaN(valeurs[0])) {
    return "-";
  }
  const vue = new DataView(new ArrayBuffer(8 * valeurs.length));
  valeurs.forEach((v, i) => vue.setFloat64(8 * i, v, true));
  return sha(new Uint8Array(vue.buffer));
}

async function principal() {
  const args = process.argv.slice(2);
  if (args.length !== 5) {
    throw new Error("usage : node etat-wasm.mjs <fichier.wasm> <scenario> <graine_haute> <graine_basse> <morceaux>");
  }
  const scenario = entier32(args[1], "le scénario");
  const haute = entier32(args[2], "la graine haute");
  const basse = entier32(args[3], "la graine basse");
  const morceaux = args[4].split(",").map((texte) => entier32(texte, "chaque nombre de pas"));

  const { instance } = await WebAssembly.instantiate(readFileSync(args[0]), {});
  const x = instance.exports;
  const u = (valeur) => valeur >>> 0;
  const lignes = [];

  const c0 = x.physarum_conductivite(0);
  lignes.push(
    `vide ${u(x.physarum_etat())} ${u(x.physarum_avancer(3))} ${Number.isNaN(c0) ? "nan" : c0} ` +
      `${u(x.physarum_empreinte_mot(0))}`,
  );
  lignes.push(`refus ${u(x.physarum_demarrer(8, 0, 1))}`);
  lignes.push(`demarre ${u(x.physarum_demarrer(scenario, haute, basse))}`);

  const nbNoeuds = u(x.physarum_nb_noeuds());
  const nbAretes = u(x.physarum_nb_aretes());
  const nbNourritures = u(x.physarum_nb_nourritures());
  const nbMurs = u(x.physarum_nb_murs());
  const noeuds = [];
  for (let i = 0; i < nbNoeuds; i++) {
    noeuds.push(u(x.physarum_noeud_x(i)), u(x.physarum_noeud_y(i)), u(x.physarum_noeud_etage(i)));
  }
  const aretes = [];
  const longueurs = [];
  for (let e = 0; e < nbAretes; e++) {
    aretes.push(u(x.physarum_arete_a(e)), u(x.physarum_arete_b(e)));
    longueurs.push(x.physarum_longueur(e));
  }
  const nourritures = [];
  for (let k = 0; k < nbNourritures; k++) {
    nourritures.push(u(x.physarum_nourriture(k)));
  }
  const murs = [];
  for (let i = 0; i < nbMurs; i++) {
    for (let k = 0; k < 5; k++) {
      murs.push(u(x.physarum_mur(i, k)));
    }
  }
  lignes.push(
    [
      "geometrie",
      u(x.physarum_largeur()),
      u(x.physarum_hauteur()),
      u(x.physarum_etages()),
      nbNoeuds,
      nbAretes,
      nbNourritures,
      nbMurs,
      shaEntiers(noeuds),
      shaEntiers(aretes),
      shaFlottants(longueurs),
      shaEntiers(nourritures),
      shaEntiers(murs),
    ].join(" "),
  );

  /** Lit `longueur` f64 à l'adresse `adresse` de la mémoire du module, d'un bloc ; `-` si l'adresse vaut 0. */
  const bloc = (adresse, longueur) => {
    if (u(adresse) === 0) {
      return "-";
    }
    // La mémoire peut avoir grandi : la vue se recrée après la copie.
    return sha(new Uint8Array(x.memory.buffer, u(adresse), 8 * longueur));
  };
  const unParUn = (lire, longueur) => {
    const valeurs = [];
    for (let i = 0; i < longueur; i++) {
      valeurs.push(lire(i));
    }
    return shaFlottants(valeurs);
  };

  for (const k of morceaux) {
    const joues = u(x.physarum_avancer(k));
    let empreinte = "";
    for (let i = 0; i < 8; i++) {
      empreinte += u(x.physarum_empreinte_mot(i)).toString(16).padStart(8, "0");
    }
    lignes.push(
      [
        "pas",
        joues,
        u(x.physarum_temps()),
        u(x.physarum_duree()),
        u(x.physarum_etat()),
        empreinte,
        u(x.physarum_source_du_pas()),
        u(x.physarum_puits_du_pas()),
        unParUn(x.physarum_conductivite, nbAretes),
        bloc(x.physarum_copier_conductivites(), nbAretes),
        unParUn(x.physarum_flux, nbAretes),
        bloc(x.physarum_copier_flux(), nbAretes),
        unParUn(x.physarum_pression, nbNoeuds),
        bloc(x.physarum_copier_pressions(), nbNoeuds),
        unParUn(x.physarum_concentration, nbNoeuds),
        bloc(x.physarum_copier_concentrations(), nbNoeuds),
      ].join(" "),
    );
  }
  process.stdout.write(lignes.join("\n") + "\n");
}

principal().catch((erreur) => {
  process.stderr.write(`etat-wasm : ${erreur.message}\n`);
  process.exitCode = 1;
});
