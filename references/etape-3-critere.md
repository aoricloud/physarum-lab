# Étape 3, « il apprend » : le critère de réussite, écrit avant toute mesure

*Écrit le 24/12/2026 à 01h09 UTC (`date -u`), avant la première ligne du prototype. Ce fichier ne change plus : ce qui
vient après (essais, variantes, écarts) s'écrit ailleurs (`MESURES.md`), points ratés compris.*

*Ce que je savais en l'écrivant : les valeurs publiées ci-dessous (c'est leur rôle), et un calcul à la main à un seul
compartiment (aucun programme), qui laissait penser que 15 % était tenable et que le retour de l'aversion au jour 9
serait le point le plus serré.*

## La question

**Une mémoire faite de la seule substance absorbée, qui s'oublie à la vitesse mesurée par la chimie, suffit-elle à donner
les temps de passage publiés, jour après jour ?** La réponse peut être non.

- Le mécanisme est celui de Boussard et al. (2019) : le blob absorbe le répulsif, le garde, puis le rejette ; ce qu'il en
  porte adoucit son aversion.
- L'oubli n'est pas réglé sur le comportement : il vient du sodium mesuré dans le blob (Boussard et al., fig. 2d). En deux
  jours de repos, l'excès de sodium tombe de 0,0639 à 0,0093 (en % du poids frais) : il en reste **14,6 %**.

## Les nombres publiés visés

Lus au pixel sur les figures en ligne (PMC), le 24/12 ; l'erreur de lecture est d'environ 1 %. Les données brutes (Dryad)
n'ont pas été téléchargées. Entre parenthèses, l'intervalle publié à 95 %.

**Le sel** (Vogel et Dussutour 2016, NaCl 150 mM, pont de 13 mm, fig. 2 ; H : exposés chaque jour ; U : témoins sur gélose)

| Jour | H, min | U, min | Ce qu'on compare |
|---|---|---|---|
| 1 | 494 (466 à 521) | 201 (188 à 215) | H/U = 2,45 |
| 2 | 254 (234 à 274) | 155 (147 à 165) | H/U = 1,63 |
| 3 | 234 (220 à 246) | 149 (141 à 157) | H/U = 1,57 |
| 4 | 209 (195 à 223) | 132 (122 à 142) | H/U = 1,58 |
| 5 | 205 (188 à 221) | 132 (122 à 139) | H/U = 1,55 |
| 6 (sel pour tous) | | | H/U = 0,558 (indice 0,44 ; 0,40 à 0,48) |
| 7 et 8 (gélose pour tous) | 130,1 ± 3,6 (dans le texte) | 136,7 ± 4,6 (dans le texte) | H/U = 0,95 |
| 9 (sel pour tous) | | | H/U = 0,981 (indice 0,02 ; −0,06 à 0,10) |

**La quinine** (Boisseau, Vogel et Dussutour 2016, quinine 4 mM, même pont, autre souche, fig. 2 ; Q et C)

| Jour | Q, min | C, min | Ce qu'on compare |
|---|---|---|---|
| 1 | 220 (196 à 245) | 78, gélose | Q/C = 2,82 |
| 2 | 162 (152 à 172) | 77, gélose | Q/C = 2,11 |
| 3 | 142 (135 à 149) | 68, gélose | Q/C = 2,10 |
| 4 | 152 (142 à 161) | 73, gélose | Q/C = 2,09 |
| 5 | 145 (136 à 155) | 74, gélose | Q/C = 1,97 |
| 6 | 117 (112 à 121) | 180 (164 à 195), quinine pour la première fois | Q/C = 0,648 |
| 9 | 175 (156 à 191) | 186 (168 à 205), quinine | Q/C = 0,939 |

On compare des **rapports au témoin du même jour** : dans les deux études le témoin accélère lui aussi au fil des jours (de
201 à 132 min pour le sel) ; notre modèle n'explique pas cette accélération générale et ne la vise pas.

## Ce qui est calé, et rien d'autre

1. **L'échelle de temps** : le pont de gélose se traverse en 130 min (sel) et en 74,6 min (quinine, moyenne des neuf jours).
2. **L'oubli** : 14,6 % de reste après deux jours, d'après le sodium. **Le même pour la quinine**, dont personne n'a mesuré la
   teneur : c'est une hypothèse, dite comme telle.
3. **Deux nombres par substance** : la force de l'aversion et la vitesse d'absorption, choisis pour que les rapports des
   **jours 1 et 2** soient ceux publiés, à 1 % près.

## Le critère (tout doit être vrai)

- **K1, il apprend.** Les quatre rapports prédits des jours 3, 4, 5 et 6 sont chacun à **15 % près** des valeurs publiées, pour
  le sel et pour la quinine (huit nombres). Et pendant l'entraînement, le temps ne remonte jamais d'un jour à l'autre.
- **K2, il oublie.** Le rapport prédit du jour 9 est à **15 % près** de la valeur publiée, pour les deux (deux nombres). Et le
  temps du jour 9 a regagné au moins la moitié de ce que l'entraînement avait fait perdre entre les jours 1 et 6.
- **K3, la gélose n'en sait rien.** Les jours 7 et 8, sur gélose, l'entraîné et le témoin passent en des temps égaux à 5 % près.
- **K4, il ne confond pas.** Un blob entraîné au sel passe un pont de quinine comme un blob jamais entraîné, à 5 % près, et
  l'inverse.
- **K5, la mémoire est la substance.** Vidé de sa substance, un blob entraîné repasse comme un naïf ; chargé de la même
  quantité, un naïf passe comme un entraîné (à 1 % près dans les deux sens).
- **K6, deux autres expériences, sans rien recaler** (Boussard et al. 2019, sel). On compare ce qui reste de l'aversion, soit
  (temps sur sel / temps sur gélose − 1), entraîné sur naïf, publié par l'indice d'aversion :
  - six jours posé sur une nourriture salée (50 mM), puis un pont à 100 mM : publié 0,08 (0,44 contre 5,80) ; le modèle doit
    donner **au plus 0,20** ;
  - deux heures d'absorption forcée (100 mM), puis une arène à 100 mM : publié 0,37 pour la vitesse d'expansion (0,46
    contre 1,24) et 0,56 pour le premier pseudopode (0,59 contre 1,05, écart non significatif d'après l'article) ; le
    modèle doit donner **entre 0,15 et 0,65**.
- **K7, le critère sait dire non.** Le même modèle **sans oubli**, recalé de la même façon sur les jours 1 et 2, échoue à K2.

**Pourquoi 15 %** : les intervalles publiés à 95 % des rapports font de 8 à 11 % ; le seul modèle publié de cette
expérience (Nishi et al., prépublication, 2025, quinine) s'écarte jusqu'à 17 % d'un de ses points (jour 4, lu sur leur
figure 5). 15 % est donc un peu plus large que l'incertitude des mesures, pas plus.

**Si un point rate** : il est dit tel quel, dans `MODELE.md` et dans la page de l'étape. On ne change ni la tolérance, ni les
points, ni ce qui est calé. Le nombre de variantes du modèle essayées avant de retenir la bonne est dit aussi.

## Ce que le critère ne vise pas, dit d'avance

- **Le temps d'entrée** (figure 1 de Boisseau) : on demande seulement qu'il baisse avec l'entraînement et remonte après le
  repos. Ses valeurs ne sont pas visées.
- **La caféine** : son aversion se voit au bord du pont, pas pendant la traversée, et elle ne s'efface presque pas en deux jours
  (281 min au jour 1, 77 au jour 6, 64 au jour 9). Un seul oubli pour toutes les substances ne peut pas donner cela.
- **La taille et la forme du pseudopode** (figures 3 et 4), **la dispersion entre individus**, **la dormance** (un mois).
- **La transmission par fusion** : c'est l'étape 4 de la feuille de route.
