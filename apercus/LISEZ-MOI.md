# Les aperçus de l'étape 0

Un aperçu est pour l'œil, jamais une preuve : la preuve, c'est l'empreinte et les mesures.

- `etape-0-grille.png` : la grille 12 × 8 à un étage, ses nœuds en clair et, entre eux, les points de ses arêtes.
- `etape-0-deux-etages.png` : la grille 12 × 8 en voisinage 8 avec ses deux étages côte à côte, l'étage 0 à gauche et l'étage 1 à droite, et chaque nœud d'où part un lien vertical peint dans la couleur des puits.

## Étape 1 (le cœur)

- `etape-1-chemin-3.png` : après 3 pas, le blob est partout.
- `etape-1-chemin-40.png` : après 40 pas, il se resserre autour de la diagonale.
- `etape-1-chemin-600.png` : après 600 pas, il ne reste que le plus court chemin de la source au puits.

## Étape 1 (le labyrinthe et les étages)

- `etape-1l-labyrinthe-20.png` : après 20 pas, le blob emplit encore les couloirs.
- `etape-1l-labyrinthe-500.png` : après 500 pas, il ne garde que la route la plus courte et les impasses sont mortes.
- `etape-1l-etages.png` : avec un étage rapide, le réseau monte par deux puits.
- `etape-1l-etages-cher.png` : avec des puits trop chers, il reste en bas.
- `etape-1l-etages-pont.png` : avec un mur qui coupe l'étage du bas, il passe par le haut.

## Étape 1 (les réseaux)

- `etape-1r-reseau-debit-1.png` : à débit 1, le blob relie ses six nourritures par presque l'arbre le plus court.
- `etape-1r-reseau-debit-3.png` : à débit 3, il garde quelques routes de secours.
- `etape-1r-reseau-debit-8.png` : à débit 8, un réseau épais, plein de boucles.

## Étape 2 (l'agent porté par le flux)

Un réseau convergé (la ligne vive entre la source et le puits) ; l'agent, lâché près de la source, est en vert.

- `etape-2t-tache-0.png` : l'agent vient d'être lâché, sur un seul nœud de la ligne.
- `etape-2t-tache-15.png` : après 15 pas de `0,1`, la tache avance le long des tubes vifs.
- `etape-2t-tache-40.png` : après 40 pas, elle s'étire sur la ligne, un peu étalée par la diffusion.
- `etape-2t-tache-80.png` : après 80 pas, elle arrive au puits, au bout de la ligne.

## Étape 2 (la mémoire dans la forme)

Le scénario `scenarios/souvenir.txt` : deux nourritures sur l'axe d'une grille ; un stimulus d'agent (en vert) au-dessus
du milieu pendant les cent premiers pas ; l'agent assouplit les tubes qu'il touche.

- `etape-2m-souvenir-100.png` : à la fin du stimulus, l'agent est là et un détour de tubes épais monte vers lui.
- `etape-2m-souvenir-400.png` : trois cents pas plus tard l'agent a disparu et le détour est resté (loi sigmoïde :
  c'est la mémoire dans la forme).
- `etape-2m-lineaire-400.png` : la même chose sous la loi linéaire (débit 1) : il ne reste que la ligne droite, la
  trace est effacée (le résultat négatif).

## Étape 3 (il apprend)

Un blob passe un pont chaque jour : six jours avec une substance qu'il évite, deux jours de gélose simple, puis encore
un jour avec la substance.

- `etape-3-courbe.png` : le temps de passage, jour par jour, en fois celui d'un blob sans entraînement. En jaune, le
  calcul ; en bleu, ce que les articles ont mesuré, avec les 15 % que le critère permet aux jours prédits.
- `etape-3-pont-sel.png` : le pont de sel (`scenarios/pont-sel.txt`), une photo par jour, l'une sous l'autre, toutes
  prises quatre heures après le départ. Le blob part de la gauche, son fil passe le pont (rouge : il porte du sel ;
  bleu : gélose seule) vers la nourriture, à droite. Plus il porte de sel, plus il est orange, et plus il est loin à la
  même heure.
- `etape-3-pont-quinine.png` : la même chose sur le pont de quinine (`scenarios/pont-quinine.txt`).
