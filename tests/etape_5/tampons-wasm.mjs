// Éprouve les quatre tampons des copies d'un bloc du module WebAssembly de la vitrine, comme le ferait une page qui
// garde une copie pendant qu'elle en demande une autre.
//
// Usage : node tampons-wasm.mjs <fichier.wasm> <scenario> <graine_haute> <graine_basse> <avant> <apres>
//
// Tous les nombres sont des entiers de 32 bits non signés, en chiffres décimaux seulement.
//
// Charge le module (sans aucune importation), démarre le scénario, joue <avant> pas, puis écrit sur la sortie
// standard, une ligne chacune :
//
//   depart <physarum_demarrer(scenario, graine_haute, graine_basse)> <physarum_avancer(avant)>
//   copie <temps> <C> <F> <P> <K> <Cb> <Fb> <Pb> <Kb> <disjoints>
//   garde <temps> <C> <F> <P> <K> <Cb> <Fb> <Pb> <Kb> <disjoints>
//   copie <temps> <C> <F> <P> <K> <Cb> <Fb> <Pb> <Kb> <disjoints>
//
// C, F, P, K : le SHA-256 (hexadécimal) des conductivités, des flux, des pressions et des concentrations lus **un par
// un** à ce moment (`f64` petit-boutistes) ; `-` s'il n'y a rien (aucun élément, ou le premier vaut NaN).
// Cb, Fb, Pb, Kb : le SHA-256 des tableaux lus **d'un bloc** dans la mémoire du module, à l'adresse rendue par
// `physarum_copier_*` ; `-` si l'adresse vaut 0. <disjoints> : `oui` si les tampons d'adresse non nulle ne se
// recouvrent pas deux à deux, sinon `non`.
//
// - Première ligne `copie` : les quatre copies sont demandées **toutes d'abord**, dans l'ordre conductivités, flux,
//   pressions, concentrations ; les quatre tampons ne sont lus qu'ensuite.
// - Ligne `garde` : après `physarum_avancer(apres)`, **sans nouvelle copie** : C, F, P, K sont les valeurs de
//   maintenant, Cb, Fb, Pb, Kb ce que montrent encore les adresses de la ligne d'avant (un tampon reste valable
//   jusqu'à l'appel suivant de sa fonction).
// - Seconde ligne `copie` : les quatre copies redemandées dans l'ordre inverse (concentrations, pressions, flux,
//   conductivités), puis les quatre tampons lus.
//
// En cas d'erreur (fichier, arguments, exportation manquante, adresse hors de la mémoire), un message sur la sortie
// d'erreur, le code 1, et rien sur la sortie standard. Aucune dépendance : les modules intégrés de Node seulement.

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
  if (args.length !== 6) {
    throw new Error(
      "usage : node tampons-wasm.mjs <fichier.wasm> <scenario> <graine_haute> <graine_basse> <avant> <apres>",
    );
  }
  const scenario = entier32(args[1], "le scénario");
  const haute = entier32(args[2], "la graine haute");
  const basse = entier32(args[3], "la graine basse");
  const avant = entier32(args[4], "le nombre de pas d'avant");
  const apres = entier32(args[5], "le nombre de pas d'après");

  const { instance } = await WebAssembly.instantiate(readFileSync(args[0]), {});
  const x = instance.exports;
  const u = (valeur) => valeur >>> 0;
  const lignes = [];

  const demarre = u(x.physarum_demarrer(scenario, haute, basse));
  lignes.push(`depart ${demarre} ${u(x.physarum_avancer(avant))}`);
  const nbNoeuds = u(x.physarum_nb_noeuds());
  const nbAretes = u(x.physarum_nb_aretes());

  // Les quatre genres, dans l'ordre C, F, P, K : la lecture un par un, la copie d'un bloc, la longueur du tableau.
  const genres = [
    { lire: x.physarum_conductivite, copier: x.physarum_copier_conductivites, longueur: nbAretes },
    { lire: x.physarum_flux, copier: x.physarum_copier_flux, longueur: nbAretes },
    { lire: x.physarum_pression, copier: x.physarum_copier_pressions, longueur: nbNoeuds },
    { lire: x.physarum_concentration, copier: x.physarum_copier_concentrations, longueur: nbNoeuds },
  ];

  const unParUn = (genre) => {
    const valeurs = [];
    for (let i = 0; i < genre.longueur; i++) {
      valeurs.push(genre.lire(i));
    }
    return shaFlottants(valeurs);
  };
  /** Lit le tampon d'un genre à cette adresse, d'un bloc ; `-` si l'adresse vaut 0. */
  const bloc = (adresse, genre) => {
    if (adresse === 0) {
      return "-";
    }
    // La mémoire peut avoir grandi : la vue se recrée à chaque lecture.
    return sha(new Uint8Array(x.memory.buffer, adresse, 8 * genre.longueur));
  };
  /** `oui` si les tampons d'adresse non nulle ne se recouvrent pas deux à deux. */
  const disjoints = (adresses) => {
    for (let a = 0; a < 4; a++) {
      for (let b = a + 1; b < 4; b++) {
        if (adresses[a] === 0 || adresses[b] === 0) {
          continue;
        }
        const finA = adresses[a] + 8 * genres[a].longueur;
        const finB = adresses[b] + 8 * genres[b].longueur;
        if (adresses[a] < finB && adresses[b] < finA) {
          return "non";
        }
      }
    }
    return "oui";
  };
  /** Une ligne : les valeurs lues un par un maintenant, puis les quatre tampons à ces adresses. */
  const ligne = (mot, adresses) =>
    [
      mot,
      u(x.physarum_temps()),
      ...genres.map(unParUn),
      ...genres.map((genre, g) => bloc(adresses[g], genre)),
      disjoints(adresses),
    ].join(" ");

  // Les quatre copies d'abord (C, F, P, K), les lectures ensuite.
  const adresses = [0, 0, 0, 0];
  for (const g of [0, 1, 2, 3]) {
    adresses[g] = u(genres[g].copier());
  }
  lignes.push(ligne("copie", adresses));

  // Des pas, sans nouvelle copie : les tampons montrent encore les valeurs d'avant.
  x.physarum_avancer(apres);
  lignes.push(ligne("garde", adresses));

  // Les quatre copies redemandées dans l'ordre inverse (K, P, F, C), les lectures ensuite.
  for (const g of [3, 2, 1, 0]) {
    adresses[g] = u(genres[g].copier());
  }
  lignes.push(ligne("copie", adresses));

  process.stdout.write(lignes.join("\n") + "\n");
}

principal().catch((erreur) => {
  process.stderr.write(`tampons-wasm : ${erreur.message}\n`);
  process.exitCode = 1;
});
