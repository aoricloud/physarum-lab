// Lecture du module physarum.wasm sans DOM : la page lit ici toute la geometrie,
// les conductivites, les flux et l'empreinte, sans jamais calculer le modele.

export const SEUIL_DES_TUBES = 0.1;

// Empreintes natives du labyrinthe au bout (500 pas), donnees par le binaire natif.
export const EMPREINTES_NATIVES = {
  1: "dcdad07950dc6dbb0aaa141bc1bb7fe7c0bdbe309a1f4d75b0cbf2dcba213ded",
  2: "f09a4947f075e05ce0661d9290f71f4f9649813b2bb41cc54f7543eec7fb3b09",
  3: "d0f49427f03b8578840069100179086d36566e0c06680f7b9e3690dfbbf21273",
};

// Points [secondes, pas] de la courbe de l'ouverture.
export const COURBE_DE_L_OUVERTURE = [
  [0, 0],
  [0.6, 0],
  [2.6, 24],
  [3.6, 60],
  [7.4, 200],
  [9, 500],
];

export function lireEmpreinte(m) {
  let texte = "";
  for (let i = 0; i < 8; i++) {
    const mot = m.physarum_empreinte_mot(i) >>> 0;
    texte += mot.toString(16).padStart(8, "0");
  }
  return texte;
}

export function lireGeometrie(m) {
  const largeur = m.physarum_largeur() >>> 0;
  const hauteur = m.physarum_hauteur() >>> 0;
  const etages = m.physarum_etages() >>> 0;
  const nbNoeuds = m.physarum_nb_noeuds() >>> 0;
  const noeuds = new Uint32Array(3 * nbNoeuds);
  for (let i = 0; i < nbNoeuds; i++) {
    noeuds[3 * i] = m.physarum_noeud_x(i) >>> 0;
    noeuds[3 * i + 1] = m.physarum_noeud_y(i) >>> 0;
    noeuds[3 * i + 2] = m.physarum_noeud_etage(i) >>> 0;
  }
  const nbAretes = m.physarum_nb_aretes() >>> 0;
  const aretes = new Uint32Array(2 * nbAretes);
  for (let e = 0; e < nbAretes; e++) {
    aretes[2 * e] = m.physarum_arete_a(e) >>> 0;
    aretes[2 * e + 1] = m.physarum_arete_b(e) >>> 0;
  }
  const nbNourritures = m.physarum_nb_nourritures() >>> 0;
  const nourritures = new Uint32Array(nbNourritures);
  for (let k = 0; k < nbNourritures; k++) {
    nourritures[k] = m.physarum_nourriture(k) >>> 0;
  }
  const nbMurs = m.physarum_nb_murs() >>> 0;
  const murs = new Uint32Array(5 * nbMurs);
  for (let i = 0; i < nbMurs; i++) {
    for (let k = 0; k < 5; k++) {
      murs[5 * i + k] = m.physarum_mur(i, k) >>> 0;
    }
  }
  return { largeur, hauteur, etages, noeuds, aretes, nourritures, murs };
}

export function lireConductivites(m) {
  const nombre = m.physarum_nb_aretes() >>> 0;
  const adresse = m.physarum_copier_conductivites() >>> 0;
  if (adresse === 0 || nombre === 0) {
    return new Float64Array(0);
  }
  return new Float64Array(m.memory.buffer, adresse, nombre).slice();
}

export function lireFlux(m) {
  const nombre = m.physarum_nb_aretes() >>> 0;
  const adresse = m.physarum_copier_flux() >>> 0;
  if (adresse === 0 || nombre === 0) {
    return new Float64Array(0);
  }
  return new Float64Array(m.memory.buffer, adresse, nombre).slice();
}

export function compterTubes(conductivites, seuil) {
  let compte = 0;
  for (let i = 0; i < conductivites.length; i++) {
    if (conductivites[i] > seuil) {
      compte += 1;
    }
  }
  return compte;
}

export function pasAuTemps(secondes) {
  if (!(secondes > 0)) {
    return 0;
  }
  for (let i = 0; i < COURBE_DE_L_OUVERTURE.length - 1; i++) {
    const [t0, p0] = COURBE_DE_L_OUVERTURE[i];
    const [t1, p1] = COURBE_DE_L_OUVERTURE[i + 1];
    if (secondes <= t1) {
      return p0 + ((p1 - p0) * (secondes - t0)) / (t1 - t0);
    }
  }
  return 500;
}

export function rayon(avant, apres, t) {
  if (!(avant > 0) || !(apres > 0)) {
    return 0;
  }
  const log = (1 - t) * Math.log10(avant) + t * Math.log10(apres);
  return Math.pow(10, log / 4);
}

export function lireGraine(texte) {
  const t = texte.trim();
  if (t.length === 0) {
    return null;
  }
  for (let i = 0; i < t.length; i++) {
    const c = t.charCodeAt(i);
    if (c < 48 || c > 57) {
      return null;
    }
  }
  const n = Number(t);
  if (!(n <= 4294967295)) {
    return null;
  }
  return n;
}
