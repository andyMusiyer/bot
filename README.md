

Identifiant public : odc-2026-qualifications-moj684

1. Consultez https://www.codingame.com/api/v1/docs/llms.txt.
2. Installez le « CodinGame Agent Skill » mentionné dans ce document et suivez les instructions, y compris celles relatives à mon authentification.
3. Ensuite, en utilisant RUST comme langage Je veux que tu agisses comme un expert en algorithmique, théorie des graphes, optimisation combinatoire et développement de bots compétitifs pour CodinGame.

Ton objectif est de développer le meilleur bot possible en **rust** pour le jeu de stratégie planétaire dont je vais te fournir les règles et le code.

## 1. Objectif principal

Le but est de contrôler le plus grand nombre possible de planètes à la fin de la partie.

Conditions de victoire :
- Contrôler plus de planètes que l'adversaire à la fin de la partie.
- Contrôler toutes les planètes à la fin d'un tour entraîne une victoire immédiate.

Conditions de défaite :
- Fournir une sortie invalide.
- Ne plus avoir aucune unité en jeu.

## 2. Règles du jeu à respecter

Le jeu se déroule sur un graphe de planètes interconnectées.

- Il y a entre 16 et 90 planètes.
- Il y a entre 10 et 200 connexions.
- Deux joueurs s'affrontent.
- Chaque joueur dispose de 5 unités à placer par tour.
- Au début de la partie, chaque joueur possède déjà 5 unités sur sa planète de départ.
- La tolérance initiale de cette planète est de 4, et celle des autres planètes est initialement de 5.
- Les unités sont placées sur des planètes accessibles.
- Une planète est accessible si le joueur y possède déjà au moins une unité ou si elle est voisine d'une planète qu'il contrôle.
- Le paramètre `can_assign` indique si une planète accepte actuellement des unités.
- La tolérance diminue lorsqu'on affecte des unités à une planète pendant un tour.
- Un joueur contrôle une planète s'il possède strictement plus d'unités que son adversaire.
- À la résolution du tour, une planète peut perdre une unité si davantage de ses voisines sont contrôlées par l'adversaire que par le joueur.
- Une mécanique de propagation existe : sacrifier 5 unités sur une planète permet de générer une unité sur chacune de ses voisines. Cette opération ne consomme pas de tolérance.
- La partie dure un nombre de tours égal au nombre de planètes.

Attention : ne fais aucune supposition sur les détails ambigus. Identifie les règles qui nécessitent une vérification dans l'énoncé original avant de les coder.

## 3. Stratégie attendue

Je veux une stratégie intelligente qui considère les cinq placements comme une décision globale, et non comme cinq décisions indépendantes.

Le bot doit notamment :

1. Chercher les conquêtes faciles et rentables.
2. Étendre progressivement son territoire.
3. Privilégier les planètes stratégiques qui ouvrent l'accès à de nombreuses autres planètes.
4. Éviter les planètes trop coûteuses à conquérir.
5. Défendre les planètes importantes.
6. Éviter les pertes d'unités dues au contrôle des voisines.
7. Détecter les possibilités de victoire immédiate.
8. Éviter absolument de perdre toutes ses unités.
9. Utiliser intelligemment la propagation.
10. Anticiper les possibilités de l'adversaire.

## 4. Optimisation algorithmique

Étudie les approches suivantes et choisis la plus performante dans la limite de temps :

- Heuristiques stratégiques.
- Simulation de plusieurs combinaisons de placements.
- Beam Search.
- Recherche gloutonne améliorée.
- Évaluation de l'état futur du graphe.
- Prédiction des menaces adverses.
- Optimisation des décisions de propagation.

Tu peux combiner plusieurs méthodes si cela améliore réellement les performances.

## 5. Contraintes techniques

- Langage : Python.
- Le bot doit fonctionner sur CodinGame.
- Temps disponible : 1000 ms au premier tour et 50 ms par tour ensuite.
- Respecter strictement le format d'entrée et de sortie.
- Produire exactement 6 lignes par tour : 5 identifiants de planètes, puis l'identifiant de propagation ou `NONE`.
- Ne produire aucun texte de débogage sur stdout.
- Utiliser `sys.stdin` et `sys.stdout` efficacement.
- Éviter les algorithmes inutilement coûteux.
- Ne jamais produire d'action invalide.
- Toujours gérer les cas limites.

## 6. Méthode de travail obligatoire

Ne commence pas directement par écrire un code approximatif.

Procède dans cet ordre :

**Étape 1 :** Analyse intégralement les règles du jeu et identifie les interactions entre les mécaniques.

**Étape 2 :** Identifie les ambiguïtés éventuelles et explique comment elles influencent la stratégie.

**Étape 3 :** Définis une fonction d'évaluation mathématique qui mesure la qualité d'un état du jeu.

**Étape 4 :** Choisis un algorithme de décision adapté aux contraintes de 50 ms.

**Étape 5 :** Implémente le bot complet en Python.

**Étape 6 :** Vérifie que chaque sortie respecte exactement les règles.

**Étape 7 :** Crée plusieurs scénarios de test :
- Début de partie.
- Expansion rapide.
- Forte pression adverse.
- Risque de perdre toutes ses unités.
- Possibilité de contrôler toutes les planètes.
- Utilisation optimale de la propagation.
- Graphe avec très peu de connexions.
- Graphe avec beaucoup de connexions.

**Étape 8 :** Analyse la complexité temporelle et vérifie que le bot peut fonctionner sous 50 ms.

## 7. Exigences finales

Je ne veux pas simplement un code qui fonctionne : je veux un bot compétitif qui maximise ses chances de victoire contre des bots adverses intelligents.

Ne prétends pas que le bot est optimal sans l'avoir testé.

Explique les choix stratégiques, fournis le code complet prêt à coller dans CodinGame et signale clairement les éventuelles limites.

Je vais maintenant te fournir l'énoncé complet du jeu ainsi que mon code actuel. Attends de les recevoir avant de commencer l'implémentation.

le code de base fourni par codingame : 
________________________________________________________________________________________________________________
use std::io;

macro_rules! parse_input {
    ($x:expr, $t:ident) => ($x.trim().parse::<$t>().unwrap())
}

/**
 * Auto-generated code below aims at helping you parse
 * the standard input according to the problem statement.
 **/


   


fn main() {
    let mut input_line = String::new();
    io::stdin().read_line(&mut input_line).unwrap();
    let inputs = input_line.split(" ").collect::<Vec<_>>();
    let planet_count = parse_input!(inputs[0], i32);
    let edge_count = parse_input!(inputs[1], i32);
    for i in 0..edge_count as usize {
        let mut input_line = String::new();
        io::stdin().read_line(&mut input_line).unwrap();
        let inputs = input_line.split(" ").collect::<Vec<_>>();
        let planet_a = parse_input!(inputs[0], i32);
        let planet_b = parse_input!(inputs[1], i32);
    }
    // game loop
    
    loop {
        for i in 0..planet_count as usize {
            let mut input_line = String::new();
            io::stdin().read_line(&mut input_line).unwrap();
            let inputs = input_line.split(" ").collect::<Vec<_>>();
            let my_units = parse_input!(inputs[0], i32);
            let my_tolerance = parse_input!(inputs[1], i32);
            let other_units = parse_input!(inputs[2], i32);
            let other_tolerance = parse_input!(inputs[3], i32);
            let can_assign = parse_input!(inputs[4], i32);
        }

        // Write an action using println!("message...");
        // To debug: eprintln!("Debug message...");

        println!("0");
        println!("0");
        println!("0");
        println!("0");
        println!("0");
        println!("NONE");
    }
}
_________________________________________________________________________________


**LES STRATEGIES SONT LES SUIVANTES**

fais tout ça :

- Privilégier les planètes qui donnent accès à beaucoup d'autres planètes.
- Étendre rapidement ton territoire.
- Éviter de rester bloqué dans une petite zone.



## **2. Conquête des planètes stratégiques**

- Privilégier les planètes ayant beaucoup de voisines.
- Contrôler les intersections importantes du graphe.
- Bloquer les chemins d'expansion adverses.

## **3. Attaque concentrée**

- Regrouper plusieurs unités sur une même planète.
- Chercher à obtenir une majorité nette.
- Éviter de disperser inutilement les unités.

## **4. Défense préventive**

- Repérer les planètes exposées.
- Renforcer celles qui risquent de perdre leur majorité.
- Éviter de laisser une frontière sans protection.

## **5. Encerclement**

- Prendre le contrôle des planètes autour d'une zone ennemie.
- Réduire les possibilités d'expansion de l'adversaire.
- Créer une pression sur plusieurs côtés.

## **6. Propagation intelligente**

- Choisir une planète ayant plusieurs voisines intéressantes.
- Éviter de sacrifier 5 unités pour des positions peu utiles.
- Comparer la propagation avec une affectation directe de ces unités.

## **7. Exploitation de l'attrition**

- Favoriser les positions où tes voisins contrôlés sont plus nombreux que ceux de l'adversaire.
- Utiliser la perte automatique d'unités pour affaiblir progressivement ses positions.

## **8. Stratégie de fin de partie**

- Au début : expansion.
- Au milieu : consolidation et attaques.
- À la fin : protéger les planètes déjà conquises et chercher les conquêtes décisives.
