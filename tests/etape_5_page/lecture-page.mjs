// Fait lire le module WebAssembly de la vitrine par `docs/lecture.js`, la partie de la page qui lit le module sans DOM :
// c'est elle que la page emploie pour tout ce qu'elle dessine et affiche.
//
// Usage :
//   node lecture-page.mjs <dossier docs> etat <scenario> <graine_haute> <graine_basse> <morceaux>
//   node lecture-page.mjs <dossier docs> pages <t1,t2,…>
//   node lecture-page.mjs <dossier docs> rayons <a:b:t;a:b:t;…>
//   node lecture-page.mjs <dossier docs> graines <JSON d'une liste de textes>
//   node lecture-page.mjs <dossier docs> tubes <seuil> <v1,v2,…>
//   node lecture-page.mjs <dossier docs> constantes
//
// `lecture.js` est lu comme texte et importé par une adresse `data:` (un module ES, quelle que soit la version de Node
// et sans `package.json`) ; `physarum.wasm` est chargé sans aucune importation. Les nombres d'argument sont des entiers
// de 32 bits non signés écrits en chiffres décimaux (les `t`, `a` et `b` : des nombres JavaScript), <morceaux> une
// liste de tels entiers séparés par des virgules.
//
// Mode `etat` : démarre le scénario par `physarum_demarrer` (directement, pas par `lecture.js`), puis écrit :
//
//   geometrie <largeur> <hauteur> <etages> <N> <A> <R> <M> <sortes>
//
// où N, A, R, M sont le SHA-256 des champs `noeuds`, `aretes`, `nourritures` et `murs` de `lireGeometrie(m)` (des
// entiers de 32 bits petit-boutistes, dans l'ordre), et <sortes> `Uint32Array` si les quatre en sont, sinon les noms
// de leurs constructeurs joints par `,` ; puis, pour chaque élément k de <morceaux>, après `physarum_avancer(k)`
// (directement) :
//
//   pas <temps> <empreinte> <C> <F> <tubes> <copie>
//
// où <empreinte> est ce que rend `lireEmpreinte(m)`, C et F le SHA-256 de `lireConductivites(m)` et de `lireFlux(m)`
// (des `f64` petit-boutistes ; `-` pour un tableau vide), <tubes> ce que rend `compterTubes(C, SEUIL_DES_TUBES)`, et
// <copie> `oui` si les deux tableaux sont des `Float64Array` dont le tampon n'est pas la mémoire du module, sinon `non`.
//
// Mode `pages` : `page <t> <pasAuTemps(t)>` pour chaque t, le nombre écrit par `String`.
// Mode `rayons` : `rayon <rayon(a, b, t)>` pour chaque triplet, le nombre écrit par `String`.
// Mode `graines` : `graine <String(lireGraine(texte))>` pour chaque texte, dans l'ordre.
// Mode `tubes` : `tubes <compterTubes(valeurs, seuil)>`, où `valeurs` est un `Float64Array` des nombres donnés (`-` :
// aucun), et `seuil` un nombre JavaScript.
// Mode `constantes` : `seuil <SEUIL_DES_TUBES>`, puis `courbe <t> <p>` pour chaque point de `COURBE_DE_L_OUVERTURE`,
// puis `native <graine> <empreinte>` pour chaque clé de `EMPREINTES_NATIVES`, dans l'ordre croissant des graines.
//
// En cas d'erreur (fichier, arguments, exportation ou fonction manquante, démarrage refusé), un message sur la sortie
// d'erreur, le code 1, et rien sur la sortie standard. Aucune dépendance : les modules intégrés de Node seulement.

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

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

function shaEntiers(valeurs) {
  const vue = new DataView(new ArrayBuffer(4 * valeurs.length));
  for (let i = 0; i < valeurs.length; i++) {
    vue.setUint32(4 * i, valeurs[i], true);
  }
  return sha(new Uint8Array(vue.buffer));
}

function shaFlottants(valeurs) {
  if (valeurs.length === 0) {
    return "-";
  }
  const vue = new DataView(new ArrayBuffer(8 * valeurs.length));
  for (let i = 0; i < valeurs.length; i++) {
    vue.setFloat64(8 * i, valeurs[i], true);
  }
  return sha(new Uint8Array(vue.buffer));
}

async function lireLaPage(docs) {
  const texte = readFileSync(join(docs, "lecture.js"), "utf8");
  return import(`data:text/javascript;base64,${Buffer.from(texte, "utf8").toString("base64")}`);
}

async function chargerLeModule(docs) {
  const octets = readFileSync(join(docs, "physarum.wasm"));
  const { instance } = await WebAssembly.instantiate(octets, {});
  return instance.exports;
}

function exiger(objet, nom) {
  if (typeof objet[nom] !== "function") {
    throw new Error(`lecture.js n'exporte pas la fonction ${nom}`);
  }
  return objet[nom];
}

async function principal() {
  const [docs, mode, ...reste] = process.argv.slice(2);
  if (docs === undefined || mode === undefined) {
    throw new Error("usage : node lecture-page.mjs <dossier docs> <mode> …");
  }
  const page = await lireLaPage(docs);
  const lignes = [];
  if (mode === "etat") {
    const [scenario, haute, basse, morceaux] = reste;
    const m = await chargerLeModule(docs);
    const code = m.physarum_demarrer(entier32(scenario, "scenario"), entier32(haute, "graine_haute"), entier32(basse, "graine_basse")) >>> 0;
    if (code !== 0) {
      throw new Error(`physarum_demarrer rend ${code}`);
    }
    const geo = exiger(page, "lireGeometrie")(m);
    const champs = [geo.noeuds, geo.aretes, geo.nourritures, geo.murs];
    const sortes = champs.every((c) => c instanceof Uint32Array) ? "Uint32Array" : champs.map((c) => c?.constructor?.name).join(",");
    lignes.push(
      `geometrie ${geo.largeur} ${geo.hauteur} ${geo.etages} ${champs.map((c) => shaEntiers(Array.from(c ?? []))).join(" ")} ${sortes}`,
    );
    const lireEmpreinte = exiger(page, "lireEmpreinte");
    const lireConductivites = exiger(page, "lireConductivites");
    const lireFlux = exiger(page, "lireFlux");
    const compterTubes = exiger(page, "compterTubes");
    for (const texte of String(morceaux).split(",")) {
      m.physarum_avancer(entier32(texte, "morceau"));
      const empreinte = lireEmpreinte(m);
      const c = lireConductivites(m);
      const f = lireFlux(m);
      const copie = [c, f].every((x) => x instanceof Float64Array && x.buffer !== m.memory.buffer) ? "oui" : "non";
      const tubes = compterTubes(c, page.SEUIL_DES_TUBES);
      lignes.push(`pas ${m.physarum_temps() >>> 0} ${empreinte} ${shaFlottants(c)} ${shaFlottants(f)} ${tubes} ${copie}`);
    }
  } else if (mode === "pages") {
    const pasAuTemps = exiger(page, "pasAuTemps");
    for (const t of String(reste[0]).split(",")) {
      lignes.push(`page ${t} ${String(pasAuTemps(Number(t)))}`);
    }
  } else if (mode === "rayons") {
    const rayon = exiger(page, "rayon");
    for (const triplet of String(reste[0]).split(";")) {
      const [a, b, t] = triplet.split(":").map(Number);
      lignes.push(`rayon ${String(rayon(a, b, t))}`);
    }
  } else if (mode === "graines") {
    const lireGraine = exiger(page, "lireGraine");
    for (const texte of JSON.parse(reste[0])) {
      lignes.push(`graine ${String(lireGraine(texte))}`);
    }
  } else if (mode === "tubes") {
    const compterTubes = exiger(page, "compterTubes");
    const valeurs = reste[1] === "-" ? [] : String(reste[1]).split(",").map(Number);
    lignes.push(`tubes ${String(compterTubes(Float64Array.from(valeurs), Number(reste[0])))}`);
  } else if (mode === "constantes") {
    lignes.push(`seuil ${String(page.SEUIL_DES_TUBES)}`);
    for (const [t, p] of page.COURBE_DE_L_OUVERTURE) {
      lignes.push(`courbe ${String(t)} ${String(p)}`);
    }
    const graines = Object.keys(page.EMPREINTES_NATIVES).map(Number).sort((a, b) => a - b);
    for (const graine of graines) {
      lignes.push(`native ${graine} ${page.EMPREINTES_NATIVES[graine]}`);
    }
  } else {
    throw new Error(`mode inconnu : ${mode}`);
  }
  process.stdout.write(`${lignes.join("\n")}\n`);
}

principal().catch((erreur) => {
  process.stderr.write(`${erreur.message}\n`);
  process.exit(1);
});
