# NumChess

Appli d'échecs pour NumWorks (n0110, n0115, n0120), écrite en Rust. Elle contient un moteur léger, 19 bots d'Elo 100 à 2800 et une interface au clavier.

Licence : FSL-1.1-MIT (voir `LICENSE`). Cette licence est différente de celle du reste du dépôt.

## État

Version 0.3. Fonctions présentes : partie contre un bot, choix du camp, curseur au clavier, sélection de la pièce puis de la case, promotion, roque, prise en passant, détection de mat, pat, nulle par répétition, par 50 coups et par matériel insuffisant, annulation du coup, abandon.

Mode Academy : cours par niveaux sur les ouvertures et la stratégie (voir plus bas).

Fonctions absentes : puzzles, sauvegarde. L'EADK ne donne pas de stockage persistant, donc la sauvegarde n'est pas possible sans modifier Epsilon. La progression de l'Academy est donc perdue à la sortie de l'appli.

Cette appli n'a pas été essayée sur une vraie calculatrice. Tout ce qui est écrit ci-dessous comme vérifié l'a été sur PC.

## Outils nécessaires

- Rust nightly avec le composant `rust-src` (la compilation utilise `-Zbuild-std`).
- La chaîne `arm-none-eabi` (`ld`, `objcopy`, `size`).
- Pour les tests : seulement Rust, sur PC.

Aucune cible Rust ARM à installer : `core` est compilé depuis les sources.

## Compiler le `.nwa`

```sh
./build.sh
```

Le script compile l'appli avec le profil `nwa` (taille minimale, `panic=abort`, LTO), retire le code inutilisé avec `ld -r --gc-sections`, puis écrit `numchess.nwa` et affiche les tailles. Pour choisir le fichier de sortie : `OUT=/chemin/numchess.nwa ./build.sh`.

Le `.nwa` n'est pas commité (voir `.gitignore`).

## Tailles mesurées (version 0.2)

| Élément | Taille |
|---|---|
| Fichier `numchess.nwa` | 281 Ko |
| Binaire final lié par `nwlink nwa-bin` | 186 Ko |
| Code | 42,6 Ko |
| Constantes (cours 133,7 Ko, icône 5,6 Ko) | 143,3 Ko |
| RAM statique | 54,9 Ko |

La RAM statique contient la table de transposition (24 Ko), l'historique de partie, la pile de coups de la recherche et les sprites. La zone de RAM des applis externes n'a pas été mesurée sur la calculatrice.

## Tests (PC)

```sh
cargo test --release
```

| Test | Ce qu'il vérifie |
|---|---|
| `perft` | Nombre exact de positions sur 6 positions de référence, jusqu'à 4,8 millions. |
| `coherence` | Hash et évaluation incrémentaux égaux à ceux d'une position relue, sur 300 parties aléatoires. 200 000 coups invalides refusés sans panique. |
| `bench` | Le moteur trouve des mats en 1 et en 2. La recherche respecte la limite de nœuds. |
| `strength` | Les niveaux sont rangés par force croissante. Un bot plus fort gagne plus souvent. |
| `apercu` | Parcours de l'interface avec un faux écran, dont l'Academy : quiz, étude et pratique d'une ligne. Pour écrire les captures : `NC_OUT=dossier cargo test --release --test apercu`. |
| `cours` | Validation du cours : structure, texte, positions, lignes d'ouverture légales, réponses des quiz contrôlées par le moteur. |

Étalonnage complet des bots (plusieurs minutes) :

```sh
NC_GAMES=60 cargo test --release --test strength -- --ignored --nocapture etalonnage
NC_GAMES=40 NC_POINTS=24 cargo test --release --test calibrage -- --ignored --nocapture ajuster
```

Le second test calcule une table de niveaux à partir d'un classement Bradley-Terry de bots joués les uns contre les autres.

## Academy

Cours en 19 niveaux, lu directement dans `engine/academy/cours.txt` (format et validation : `engine/academy/LISEZMOI.md`).

| Niveau | Sujet |
|---|---|
| 1 | Premiers pas : notation, valeur des pièces, centre, développement, roque, mats de base, pièges |
| 2 | Ouvertures 1.e4 e5 : italienne, espagnole, écossaise, Petroff |
| 3 | Stratégie : règles de Steinitz, partie de l'Opéra, centre, colonnes ouvertes, gambit et tempo |
| 4 | Ouvertures 1.d4 : gambit dame refusé et accepté, Londres, est-indienne |
| 5 | Défenses semi-ouvertes : Sicilienne, française, Caro-Kann, scandinave |
| 6 | Stratégie : pion isolé, pions doublés, pion passé |
| 7 | Stratégie des pièces : bon et mauvais fou, paire de fous, avant-poste, fourchette |
| 8 | Espace et cases : cases faibles et fortes, mobilité, espace |
| 9 | Le roi : abri, roques opposés (attaque yougoslave), partie immortelle, mats classiques |
| 10 | Ouvertures indiennes et de flanc : Nimzo-indienne, Slave, anglaise, Grünfeld, Catalane |
| 11 | Finales : roi actif, opposition, règle du carré, mats de base, majorité de pions |
| 12 | Plans, tactique et révision : plan de milieu de partie, motifs, calcul, examen final |
| 13 | Caro-Kann : échange, Panov-Botvinnik, avance (classique, Short, Tal), classique avec h4, Karpov, gambit Alien, deux cavaliers, fantaisie |
| 14 | Sicilienne, lignes ouvertes : Najdorf, Dragon, Scheveningen, Richter-Rauzer, Sveshnikov, Taimanov |
| 15 | Anti-Siciliennes : Alapin, Grand Prix, fermée, Smith-Morra, Rossolimo |
| 16 | Système de Londres : montage, contre ...c5, contre l'Est-indienne, contre ...Bf5, plans |
| 17 | Défense française : avance, McCutcheon, Winawer, Tarrasch, échange, attaque indienne du roi, Rubinstein |
| 18 | Gambits e4 : Evans (accepté et refusé), gambit du roi et Falkbeer, danois, viennois, Foie grillé, letton |
| 19 | Gambits d4 : dame accepté, Albin (piège de Lasker), Budapest, Englund, Blackmar-Diemer, Benko |

Volume actuel : 118 leçons, 194 quiz, 72 lignes d'ouverture (1 276 coups), 17 diagrammes, environ 23 200 mots (134 Ko). Chaque niveau finit par un examen. Chaque ligne se lit coup par coup, puis se rejoue de mémoire. Un mode Révision tire 10 questions au hasard dans tous les quiz.

Durée estimée pour tout finir : 7 à 10 heures (lecture, quiz, lignes à rejouer). C'est une estimation faite avec le nombre de mots, de questions et de coups. Elle n'a pas été mesurée avec un élève.

Limites :

- La progression n'est pas conservée (pas de stockage persistant). Tous les niveaux sont ouverts.
- Le cours n'a pas été relu par un joueur d'échecs. Le moteur contrôle les coups et les positions, pas la justesse des explications.
- Les quiz de type `s` sont des choix pédagogiques : le moteur contrôle qu'ils ne sont pas mauvais, pas qu'ils sont les meilleurs.
- Le texte est en ASCII, sans accent.

## Comment les bots émulent l'Elo

Chaque bot a quatre réglages (`engine/src/bots.rs`) : profondeur maximale, nombre de nœuds maximal, bruit sur l'évaluation des coups et probabilité de jouer un coup au hasard. Le bot cherche, puis choisit parmi les coups proches du meilleur avec un bruit qui dépend du niveau.

Mesure de la table finale (60 parties par paire de paliers voisins, bruit d'environ 45 points) :

| Paliers | Score du plus fort | Écart mesuré | Écart nominal |
|---|---|---|---|
| 100 à 1000 (pas de 100) | 62 % à 79 % | 83 à 232 | 100 |
| 1000 à 2800 (pas de 200) | 78 % à 91 % | 223 à 398 | 200 |

Chaque palier bat le précédent dans tous les cas mesurés, et l'ordre est correct. Mais l'échelle est étirée : sur toute la plage, l'écart mesuré est d'environ 3800 points pour 2700 nominaux, soit un facteur 1,4. Le haut de l'échelle est le plus étiré. Un nouvel ajustement est possible avec le test `calibrage`.

Limite à connaître : les Elo sont des positions sur une échelle relative, étalonnées entre les bots. Le palier 100 est quasi aléatoire. Les paliers hauts ne sont pas des Elo FIDE : un moteur de cette taille ne joue pas à 2800. Aucune référence externe (par exemple Stockfish) n'a été utilisée pour ancrer l'échelle.

## Structure

- `engine/` : moteur et interface, `no_std`. Les tests tournent sur PC.
- `app/` : liaison avec l'EADK (affichage, clavier, heure). Rien d'autre.

## Sources externes

- Format `.nwa` et API : NumWorks, outil `nwlink` 1.0.0 et son `eadk.h` (utilisés pour la compilation et la vérification, non redistribués).
- Tables de valeurs des pièces : inspirées de la fonction d'évaluation simplifiée du Chess Programming Wiki, écrites de mémoire.
- Plan du cours de l'Academy : structure des livres Wikibooks Chess Opening Theory et Chess Strategy (CC BY-SA 4.0). Aucun texte n'est copié (voir `engine/academy/LISEZMOI.md`).
