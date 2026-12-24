import { EMPREINTES_NATIVES, SEUIL_DES_TUBES, compterTubes, lireConductivites, lireEmpreinte, lireFlux, lireGeometrie, lireGraine, pasAuTemps, rayon } from "./lecture.js";

/* Etat de la page */
let m = null;
let modele = null;
let canvas = null;
let ctx = null;
let vue = null;
let paramBoucle = false;
let reduit = false;
let instantPresent = false;
let instantSecondes = 0;
let minuterie = 0;
let boucleDemandee = false;

const GRAINES = [1, 2, 3];
const VITESSES = [5, 10, 20, 40, 80, 160, 320, 640];
const BANDES_DE_LUEUR = [[0.5, 0.66], [0.66, 0.8], [0.8, 0.92], [0.92, Infinity]];
const FLOCON = [0.66, 0.46];
const COEUR_DU_FLOCON = [0.36, 0.2];

const etat = {
  mode: "attente",
  scenario: 0,
  graine: 1,
  duree: 0,
  geo: null,
  moduleStep: 0,
  cCourant: null,
  cAvant: null,
  flux: null,
  affichePas: -1,
  preuveFaite: false,
  index: 0,
  premiere: true,
  debut: 0,
  baseT: 0,
  baseP: 0,
  v: 5,
  cibleInstant: 0,
  montre: 0,
  grains: null,
  instantGrains: 0,
};

/* Petits acces DOM */
function element(id) {
  return document.getElementById(id);
}

function phrase(cle) {
  const noeud = modele.content.querySelector('[data-texte="' + cle + '"]');
  return noeud ? noeud.textContent.trim() : "";
}

function lisse(a, b, x) {
  let u = (x - a) / (b - a);
  if (u < 0) {
    u = 0;
  }
  if (u > 1) {
    u = 1;
  }
  return u * u * (3 - 2 * u);
}

const RAMPE = [
  [0, 51, 53, 15],
  [0.3, 110, 115, 24],
  [0.62, 185, 191, 46],
  [0.85, 221, 227, 90],
  [1, 242, 245, 160],
];

function couleurRampe(t) {
  if (t <= 0) {
    return RAMPE[0].slice(1);
  }
  for (let i = 0; i < RAMPE.length - 1; i++) {
    const a = RAMPE[i];
    const b = RAMPE[i + 1];
    if (t <= b[0]) {
      const u = (t - a[0]) / (b[0] - a[0]);
      return [
        Math.round(a[1] + (b[1] - a[1]) * u),
        Math.round(a[2] + (b[2] - a[2]) * u),
        Math.round(a[3] + (b[3] - a[3]) * u),
      ];
    }
  }
  return RAMPE[RAMPE.length - 1].slice(1);
}

/* Mise en page du canvas et de la grille */
function calculerVue() {
  const rect = canvas.getBoundingClientRect();
  const d = Math.min(2, window.devicePixelRatio || 1);
  const wCss = rect.width;
  const hCss = rect.height;
  const w = Math.max(1, Math.round(wCss * d));
  const h = Math.max(1, Math.round(hCss * d));
  if (canvas.width !== w) {
    canvas.width = w;
  }
  if (canvas.height !== h) {
    canvas.height = h;
  }
  let zx;
  let zy;
  let zl;
  let zh;
  if (paramBoucle) {
    zx = 24;
    zy = 24;
    zl = wCss - 48;
    zh = hCss - 48;
  } else {
    const telephone = wCss <= 640;
    const ecart = telephone ? 14 : 18;
    const marge = telephone ? 16 : 32;
    const marque = document.querySelector(".marque").getBoundingClientRect();
    const pied = document.querySelector(".pied").getBoundingClientRect();
    const haut = marque.bottom - rect.top + ecart;
    const bas = pied.top - rect.top - ecart;
    zx = marge;
    zy = haut;
    zl = wCss - 2 * marge;
    zh = bas - haut;
  }
  if (zl < 0) {
    zl = 0;
  }
  if (zh < 0) {
    zh = 0;
  }
  const zxd = zx * d;
  const zyd = zy * d;
  const zld = zl * d;
  const zhd = zh * d;
  const geo = etat.geo;
  if (!geo) {
    vue = { d, w, h, geo: null };
    return;
  }
  const rot = zhd > 1.08 * zld;
  const casesLarge = rot ? geo.hauteur : geo.largeur;
  const casesHaut = rot ? geo.largeur : geo.hauteur;
  const s = Math.min(zld / casesLarge, zhd / casesHaut);
  const ox = zxd + (zld - casesLarge * s) / 2;
  const oy = zyd + (zhd - casesHaut * s) / 2;
  const n = geo.noeuds.length / 3;
  const sommets = new Float64Array(2 * n);
  for (let i = 0; i < n; i++) {
    const x = geo.noeuds[3 * i] + 0.5;
    const y = geo.noeuds[3 * i + 1] + 0.5;
    if (rot) {
      sommets[2 * i] = ox + (geo.hauteur - y) * s;
      sommets[2 * i + 1] = oy + x * s;
    } else {
      sommets[2 * i] = ox + x * s;
      sommets[2 * i + 1] = oy + y * s;
    }
  }
  vue = { d, w, h, s, ox, oy, rot, geo, sommets };
}

function rectMur(x0, y0, x1, y1) {
  const s = vue.s;
  const geo = vue.geo;
  if (vue.rot) {
    return [
      vue.ox + (geo.hauteur - (y1 + 1)) * s,
      vue.oy + x0 * s,
      (y1 + 1 - y0) * s,
      (x1 + 1 - x0) * s,
    ];
  }
  return [
    vue.ox + x0 * s,
    vue.oy + y0 * s,
    (x1 - x0 + 1) * s,
    (y1 - y0 + 1) * s,
  ];
}

function montrerErreur(erreur) {
  etat.mode = "erreur";
  const message = element("message");
  message.hidden = false;
  const detail = erreur && erreur.message ? erreur.message : String(erreur);
  message.textContent = phrase("chargement") + " (" + detail + ")";
  element("trait").classList.remove("vivant");
}

/* Dessin d'une image */
function dessiner(res, alphaVoile, avecGrains, dt) {
  if (!vue || !vue.geo) {
    return;
  }
  const geo = vue.geo;
  const s = vue.s;
  const d = vue.d;
  const sommets = vue.sommets;
  ctx.save();
  ctx.globalCompositeOperation = "source-over";
  ctx.shadowBlur = 0;
  ctx.shadowColor = "rgba(0,0,0,0)";
  ctx.fillStyle = "#0B0D10";
  ctx.fillRect(0, 0, vue.w, vue.h);

  /* Les murs */
  ctx.fillStyle = "#13171C";
  const nbMurs = geo.murs.length / 5;
  for (let i = 0; i < nbMurs; i++) {
    const r = rectMur(geo.murs[5 * i], geo.murs[5 * i + 1], geo.murs[5 * i + 2], geo.murs[5 * i + 3]);
    ctx.fillRect(r[0], r[1], r[2], r[3]);
  }

  /* Les tubes visibles, du plus fin au plus epais */
  const nbAretes = geo.aretes.length / 2;
  const flux = res.flux;
  const liste = [];
  for (let e = 0; e < nbAretes; e++) {
    const k = Math.min(1.25, rayon(res.c0[e], res.c1[e], res.frac));
    if (k < 0.045) {
      continue;
    }
    const a = geo.aretes[2 * e];
    const b = geo.aretes[2 * e + 1];
    const q = flux && e < flux.length ? flux[e] : 0;
    liste.push({
      e,
      k,
      xa: sommets[2 * a],
      ya: sommets[2 * a + 1],
      xb: sommets[2 * b],
      yb: sommets[2 * b + 1],
      q,
    });
  }
  liste.sort(function (p, r) {
    return p.k - r.k;
  });

  ctx.lineCap = "round";
  for (let i = 0; i < liste.length; i++) {
    const t = liste[i];
    const rgb = couleurRampe(lisse(0.04, 1, t.k));
    const op = 0.18 + 0.82 * lisse(0.04, 0.45, t.k);
    ctx.strokeStyle = "rgba(" + rgb[0] + "," + rgb[1] + "," + rgb[2] + "," + op + ")";
    ctx.lineWidth = Math.max(0.8 * d, 0.62 * t.k * s);
    ctx.beginPath();
    ctx.moveTo(t.xa, t.ya);
    ctx.lineTo(t.xb, t.yb);
    ctx.stroke();
  }

  /* La lueur */
  ctx.globalCompositeOperation = "lighter";
  ctx.shadowBlur = 0.85 * s;
  ctx.shadowColor = "rgba(221,227,90,0.75)";
  ctx.strokeStyle = "rgba(221,227,90,0.24)";
  for (let b = 0; b < BANDES_DE_LUEUR.length; b++) {
    const bas = BANDES_DE_LUEUR[b][0];
    const haut = BANDES_DE_LUEUR[b][1];
    let trace = false;
    ctx.beginPath();
    for (let i = 0; i < liste.length; i++) {
      const t = liste[i];
      if (t.k < bas || t.k >= haut) {
        continue;
      }
      ctx.moveTo(t.xa, t.ya);
      ctx.lineTo(t.xb, t.yb);
      trace = true;
    }
    if (trace) {
      ctx.lineWidth = 0.6 * s * ((bas + Math.min(1, haut)) / 2);
      ctx.stroke();
    }
  }
  ctx.shadowBlur = 0;
  ctx.shadowColor = "rgba(0,0,0,0)";
  ctx.globalCompositeOperation = "source-over";

  /* Le coeur */
  ctx.strokeStyle = "rgba(250,252,214,0.82)";
  ctx.lineWidth = Math.max(d, 0.12 * s);
  for (let i = 0; i < liste.length; i++) {
    const t = liste[i];
    if (t.k <= 0.78) {
      continue;
    }
    ctx.beginPath();
    ctx.moveTo(t.xa, t.ya);
    ctx.lineTo(t.xb, t.yb);
    ctx.stroke();
  }

  /* Le courant */
  if (avecGrains) {
    const rayonGrain = Math.max(0.9 * d, 0.065 * s);
    for (let i = 0; i < liste.length; i++) {
      const t = liste[i];
      if (t.k < 0.45) {
        continue;
      }
      const op = 0.85 * lisse(0.45, 0.85, t.k);
      if (op <= 0) {
        continue;
      }
      const signe = Math.sign(t.q);
      const vitesse = signe * Math.min(2.4, 2.2 * Math.abs(t.q));
      ctx.fillStyle = "rgba(250,251,226," + op + ")";
      for (let j = 0; j < 3; j++) {
        const u = etat.grains[3 * t.e + j] + vitesse * dt;
        const part = u - Math.floor(u);
        etat.grains[3 * t.e + j] = part;
        const x = t.xa + (t.xb - t.xa) * part;
        const y = t.ya + (t.yb - t.ya) * part;
        ctx.beginPath();
        ctx.arc(x, y, rayonGrain, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  }

  /* La nourriture */
  const angleExterne = vue.rot ? 1.15 : -0.42;
  ctx.fillStyle = "#EEE4C6";
  ctx.strokeStyle = "rgba(128,100,52,0.5)";
  ctx.lineWidth = Math.max(d, 0.05 * s);
  for (let i = 0; i < geo.nourritures.length; i++) {
    const noeud = geo.nourritures[i];
    const cx = sommets[2 * noeud];
    const cy = sommets[2 * noeud + 1];
    ctx.beginPath();
    ctx.ellipse(cx, cy, FLOCON[0] * s, FLOCON[1] * s, angleExterne, 0, Math.PI * 2);
    ctx.fill();
    ctx.save();
    ctx.translate(cx, cy);
    ctx.rotate(angleExterne);
    ctx.beginPath();
    ctx.ellipse(0.06 * s, 0.02 * s, COEUR_DU_FLOCON[0] * s, COEUR_DU_FLOCON[1] * s, 0.2, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
  }

  /* Le voile */
  if (alphaVoile > 0) {
    ctx.fillStyle = "rgba(11,13,16," + alphaVoile + ")";
    ctx.fillRect(0, 0, vue.w, vue.h);
  }
  ctx.restore();
}

/* Demarrage d'un scenario */
function demarrerScenario(scenario, graine, mode) {
  if (!m) {
    return false;
  }
  const code = m.physarum_demarrer(scenario, 0, graine) >>> 0;
  if (code !== 0) {
    const message = element("message");
    message.hidden = false;
    message.textContent = phrase("refus") + " (" + code + ")";
    etat.mode = "erreur";
    return false;
  }
  const message = element("message");
  message.hidden = true;
  etat.scenario = scenario;
  etat.graine = graine;
  etat.mode = mode;
  etat.geo = lireGeometrie(m);
  etat.duree = m.physarum_duree() >>> 0;
  etat.moduleStep = m.physarum_temps() >>> 0;
  etat.cCourant = lireConductivites(m);
  etat.cAvant = etat.cCourant;
  etat.flux = lireFlux(m);
  etat.affichePas = -1;
  etat.preuveFaite = false;
  const nbAretes = etat.geo.aretes.length / 2;
  etat.grains = [];
  for (let i = 0; i < 3 * nbAretes; i++) {
    etat.grains.push(Math.random());
  }

  const sourceLegende = modele.content.querySelector('[data-legende="' + scenario + '"]');
  if (sourceLegende) {
    element("legende-fig").innerHTML = sourceLegende.innerHTML;
    element("legende-modele").textContent = sourceLegende.getAttribute("data-modele");
  }
  element("duree").textContent = String(etat.duree);
  element("graine-lue").textContent = String(graine);

  if (scenario === 0) {
    element("preuve-graine").textContent = String(graine);
    element("preuve-pas").textContent = "0";
    element("empreinte").textContent = phrase("en-cours");
    const native = EMPREINTES_NATIVES[graine];
    element("empreinte-native").textContent = native === undefined ? phrase("natif-absent") : native;
    element("verdict").textContent = phrase("en-attente");
  }

  calculerVue();
  return true;
}

/* Avance du module et choix du pas montre */
function avancer(cible) {
  const duree = etat.duree;
  if (!(cible > 0)) {
    cible = 0;
  }
  if (cible > duree) {
    cible = duree;
  }
  const auBout = cible >= duree;
  const iCible = auBout ? duree : Math.floor(cible);
  const besoin = auBout ? duree : iCible + 1;
  let joues = 0;
  while (etat.moduleStep < besoin && joues < 120) {
    if (!auBout && etat.moduleStep === iCible) {
      etat.cAvant = etat.cCourant;
    }
    m.physarum_avancer(1);
    etat.moduleStep = m.physarum_temps() >>> 0;
    etat.cCourant = lireConductivites(m);
    etat.flux = lireFlux(m);
    joues += 1;
  }
  if (etat.scenario === 0 && !etat.preuveFaite && etat.moduleStep >= duree) {
    etat.preuveFaite = true;
    const empreinte = lireEmpreinte(m);
    element("empreinte").textContent = empreinte;
    const native = EMPREINTES_NATIVES[etat.graine];
    if (native === undefined) {
      element("verdict").textContent = phrase("sans-reference");
    } else if (empreinte === native) {
      element("verdict").textContent = phrase("identiques");
    } else {
      element("verdict").textContent = phrase("differentes");
    }
  }
  let res;
  if (auBout && etat.moduleStep >= duree) {
    res = { c0: etat.cCourant, c1: etat.cCourant, frac: 0, pasEntier: duree, flux: etat.flux, enRetard: false };
  } else if (etat.moduleStep < besoin) {
    res = { c0: etat.cCourant, c1: etat.cCourant, frac: 0, pasEntier: etat.moduleStep, flux: etat.flux, enRetard: true };
  } else {
    res = { c0: etat.cAvant, c1: etat.cCourant, frac: cible - iCible, pasEntier: iCible, flux: etat.flux, enRetard: false };
  }
  return res;
}

function majCompteurs(res) {
  if (res.pasEntier !== etat.affichePas) {
    etat.affichePas = res.pasEntier;
    element("pas").textContent = String(res.pasEntier);
    element("tubes").textContent = String(compterTubes(res.c0, SEUIL_DES_TUBES));
    if (etat.scenario === 0) {
      element("preuve-pas").textContent = String(res.pasEntier);
    }
  }
  const trait = element("trait");
  if (reduit || etat.moduleStep >= etat.duree) {
    trait.classList.remove("vivant");
  } else {
    trait.classList.add("vivant");
  }
}

function vitesseChoisie() {
  const curseur = element("r-vitesse");
  const index = Number(curseur.value) - 1;
  if (index >= 0 && index < VITESSES.length) {
    return VITESSES[index];
  }
  return VITESSES[0];
}

/* Boucle d'animation */
function demanderImage() {
  if (!boucleDemandee) {
    boucleDemandee = true;
    requestAnimationFrame(image);
  }
}

function image(now) {
  boucleDemandee = false;
  try {
    if (document.hidden) {
      demanderImage();
      return;
    }
    if (etat.mode === "attente" || etat.mode === "erreur" || !m || !etat.geo) {
      return;
    }
    let dt = (now - etat.instantGrains) / 1000;
    etat.instantGrains = now;
    if (!(dt > 0)) {
      dt = 0;
    }
    if (dt > 0.1) {
      dt = 0.1;
    }
    let cible = 0;
    let alpha = 0;
    let avecGrains = false;
    if (etat.mode === "ouverture") {
      let t = (now - etat.debut) / 1000;
      if (!(t > 0)) {
        t = 0;
      }
      if (t > 12.4) {
        etat.index = (etat.index + 1) % GRAINES.length;
        etat.premiere = false;
        demarrerScenario(0, GRAINES[etat.index], "ouverture");
        etat.debut = now;
        t = 0;
      }
      cible = Math.min(etat.duree, pasAuTemps(t));
      if (!etat.premiere && t < 0.35) {
        alpha = 1 - t / 0.35;
      } else {
        alpha = lisse(11.9, 12.4, t);
      }
      avecGrains = !reduit;
    } else if (etat.mode === "manuel") {
      let t = (now - etat.baseT) / 1000;
      if (!(t > 0)) {
        t = 0;
      }
      cible = Math.min(etat.duree, etat.baseP + t * etat.v);
      avecGrains = true;
    } else if (etat.mode === "bout") {
      cible = etat.duree;
      avecGrains = true;
    } else if (etat.mode === "reduit") {
      cible = etat.duree;
      avecGrains = false;
    } else if (etat.mode === "instant") {
      cible = etat.cibleInstant;
      alpha = lisse(11.9, 12.4, instantSecondes);
      avecGrains = true;
    }
    const res = avancer(cible);
    etat.montre = res.enRetard ? res.pasEntier : cible;
    majCompteurs(res);
    dessiner(res, alpha, avecGrains, dt);
    if (etat.mode === "ouverture" || etat.mode === "manuel" || etat.mode === "bout" || res.enRetard) {
      demanderImage();
    }
  } catch (erreur) {
    montrerErreur(erreur);
  }
}

/* Tiroir des reglages */
function ouvrirReglages() {
  const tiroir = element("tiroir");
  tiroir.classList.add("ouvert");
  tiroir.removeAttribute("inert");
  element("voile").hidden = false;
  element("r-scenario").focus();
}

function fermerReglages() {
  const tiroir = element("tiroir");
  tiroir.classList.remove("ouvert");
  tiroir.setAttribute("inert", "");
  element("voile").hidden = true;
  element("ouvrir-reglages").focus();
}

function lancerDepuisTiroir(jusquAuBout) {
  const graine = lireGraine(element("r-graine").value);
  const mot = element("mot");
  if (graine === null) {
    mot.textContent = phrase("graine-refusee");
    return;
  }
  mot.textContent = phrase("graine");
  if (!m) {
    return;
  }
  const scenario = Number(element("r-scenario").value);
  const modeVoulu = jusquAuBout ? "bout" : "manuel";
  const mode = reduit ? "reduit" : modeVoulu;
  try {
    if (!demarrerScenario(scenario, graine, mode)) {
      return;
    }
    if (mode === "manuel") {
      etat.baseP = 0;
      etat.baseT = performance.now();
      etat.v = vitesseChoisie();
    }
    fermerReglages();
    demanderImage();
  } catch (erreur) {
    fermerReglages();
    montrerErreur(erreur);
  }
}

/* Branchement des evenements */
function brancher() {
  modele = element("textes");
  canvas = element("specimen");
  ctx = canvas.getContext("2d");
  const tiroir = element("tiroir");
  tiroir.setAttribute("inert", "");
  element("ouvrir-reglages").addEventListener("click", ouvrirReglages);
  element("fermer-reglages").addEventListener("click", fermerReglages);
  element("voile").addEventListener("click", fermerReglages);
  document.addEventListener("keydown", function (evenement) {
    if (evenement.key === "Escape" && tiroir.classList.contains("ouvert")) {
      fermerReglages();
    }
  });
  element("recommencer").addEventListener("click", function () {
    lancerDepuisTiroir(false);
  });
  element("jusquau-bout").addEventListener("click", function () {
    lancerDepuisTiroir(true);
  });
  element("r-vitesse").addEventListener("input", function () {
    if (etat.mode === "manuel" && m) {
      etat.baseP = Math.min(etat.duree, Math.max(0, etat.montre));
      etat.baseT = performance.now();
    }
    etat.v = vitesseChoisie();
  });
  if (reduit) {
    element("trait").classList.remove("vivant");
  }
  window.addEventListener("resize", function () {
    clearTimeout(minuterie);
    minuterie = setTimeout(function () {
      calculerVue();
      demanderImage();
    }, 120);
  });
}

/* Chargement du module */
async function principal() {
  const params = new URLSearchParams(window.location.search);
  paramBoucle = params.has("boucle");
  if (paramBoucle) {
    document.body.classList.add("boucle");
  }
  const mouvement = params.has("mouvement");
  instantPresent = params.has("instant");
  if (instantPresent) {
    const v = Number(params.get("instant"));
    instantSecondes = Number.isFinite(v) && v >= 0 ? v : 0;
  }
  const requeteReduit = window.matchMedia("(prefers-reduced-motion: reduce)");
  reduit = requeteReduit.matches && !mouvement && !paramBoucle && !instantPresent;
  brancher();
  try {
    const reponse = await fetch("physarum.wasm");
    if (!reponse.ok) {
      throw new Error(String(reponse.status));
    }
    const octets = await reponse.arrayBuffer();
    const resultat = await WebAssembly.instantiate(octets, {});
    m = resultat.instance.exports;
    if (instantPresent) {
      etat.mode = "instant";
      if (demarrerScenario(0, 1, "instant")) {
        etat.cibleInstant = Math.min(etat.duree, pasAuTemps(instantSecondes));
      }
    } else if (reduit) {
      etat.mode = "reduit";
      demarrerScenario(0, 1, "reduit");
    } else {
      etat.mode = "ouverture";
      etat.index = 0;
      etat.premiere = true;
      demarrerScenario(0, GRAINES[etat.index], "ouverture");
      etat.debut = performance.now();
    }
    demanderImage();
  } catch (erreur) {
    montrerErreur(erreur);
    return;
  }
}

principal();
