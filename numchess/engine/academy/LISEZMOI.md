# Cours de l'Academy

Le cours est dans `cours.txt`. L'appli le lit directement : il n'y a pas de génération de code. Pour ajouter une leçon, il suffit de modifier ce fichier.

## Format

Chaque bloc commence par une ligne `@type`. Le texte qui suit appartient au bloc.

| Bloc | Contenu |
|---|---|
| `@level Titre` | Un niveau. Il contient des leçons. |
| `@lesson Titre` | Une leçon. Elle contient des étapes. Un titre qui commence par `Examen` est un examen : 70 % de bonnes réponses sont requis. |
| `@page` | Une page de texte. |
| `@diag position\|cases` | Un diagramme avec du texte et des cases marquées (`e4 d4`). |
| `@line w` ou `@line b` | Une ligne d'ouverture. L'élève la lit coup par coup, puis la rejoue de mémoire dans le camp `w` (blancs) ou `b` (noirs). Chaque ligne du bloc est `coup\|commentaire`. |
| `@quiz position\|réponses\|t` ou `...\|s` | Une question. Le texte avant `--` est la question. Le texte après est l'explication. |

Une position est une FEN, ou `startpos` suivi de coups : `startpos e2e4 e7e5 g1f3`. Les coups sont au format UCI (`e2e4`, `a7a8q`).

Le drapeau `t` veut dire tactique : la réponse doit être le meilleur coup. Le drapeau `e` veut dire finale : même contrôle, avec une recherche plus profonde. Le drapeau `p` veut dire piège nommé : seule la légalité est contrôlée, car le coup n'est pas le meilleur selon le moteur (exemple : le sacrifice du Foie grillé). Le drapeau `s` veut dire stratégique : la réponse est un choix pédagogique.

Le texte est en ASCII, sans accent, car la police de la calculatrice n'est pas garantie pour les accents. Une page tient en 42 caractères par ligne. Le texte à côté d'un échiquier tient en 20 caractères par ligne.

## Validation (`cargo test --release --test cours`)

- La structure est correcte et le texte tient à l'écran.
- Chaque position est légale. Chaque coup d'une ligne est légal.
- Pour un quiz `t` ou `e` : le moteur doit trouver la réponse, et aucun autre coup à moins de 60 centipions du meilleur ne doit manquer dans la liste. Pour un mat, seuls les mats aussi rapides comptent.
- Pour un quiz `s` : chaque réponse acceptée doit rester à moins de 150 centipions du meilleur coup. Le moteur ne prouve pas qu'elle est la meilleure. C'est un contrôle de bon sens, pas une preuve.

Le test a déjà trouvé deux erreurs de rédaction : un coup présenté comme bon qui perdait un cavalier, et une finale où la réponse n'était pas unique.

## Sources et licence

Le texte des leçons est original. Il est publié avec le reste de `numchess/` sous FSL-1.1-MIT.

Le plan de cours suit la structure de deux livres de Wikibooks, sous licence CC BY-SA 4.0 :

- Chess Opening Theory : https://en.wikibooks.org/wiki/Chess_Opening_Theory
- Chess Strategy : https://en.wikibooks.org/wiki/Chess_Strategy

Aucun texte de ces livres n'est copié. Le contenu des pages de ces livres n'a pas été lu : seuls la liste des chapitres et l'arbre des variantes ont servi à choisir les sujets. Les coups d'ouverture sont de la théorie courante. Les parties célèbres (Légal, Morphy contre le duc de Brunswick et le comte Isouard, 1858) sont du domaine public.
