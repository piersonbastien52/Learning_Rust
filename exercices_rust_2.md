# 30 exercices Rust : opérateurs, conditions et boucles

**Rappel :** crée un projet avec `cargo new exos2`, écris chaque exercice dans `src/main.rs` et lance `cargo run`. Les solutions sont à la fin. Ces exercices réutilisent ce que tu as déjà vu (variables, `mut`, shadowing, types, tuples, tableaux).

---

## Partie 1 : Les opérateurs

**Exo 1 : Arithmétique de base**
Avec `a = 17` et `b = 5`, affiche `a + b`, `a - b`, `a * b`, `a / b` et `a % b`.
Attendu : `22`, `12`, `85`, `3`, `2`

**Exo 2 : Opérateurs composés**
Crée `let mut x = 10;`, puis applique dans l'ordre `+= 5`, `-= 3`, `*= 2`, `/= 4`, `%= 4`. Affiche `x` après chaque opération.
Attendu : `15`, `12`, `24`, `6`, `2`

**Exo 3 : Comparaisons**
Avec `a = 5` et `b = 8`, affiche le résultat de `==`, `!=`, `<`, `>`, `<=`, `>=`.
Attendu : `false`, `true`, `true`, `false`, `true`, `false`

**Exo 4 : Opérateurs logiques**
Avec `age = 20` et `a_permis = true`, crée un booléen `peut_conduire` (majeur **et** a le permis) et affiche-le. Affiche aussi `!a_permis`.
Attendu : `true`, `false`

**Exo 5 : Priorité des opérateurs**
Devine le résultat avant de lancer le code, puis vérifie :
`2 + 3 * 4`, `(2 + 3) * 4`, `10 - 4 - 3`, `2 * 3 % 4`
Attendu : `14`, `20`, `3`, `2`

**Exo 6 : Opérateurs sur les flottants**
Affiche `10.0 / 4.0`, `10.0 % 4.0`, `2.0_f64.powi(3)` et `16.0_f64.sqrt()`.
Attendu : `2.5`, `2`, `8`, `4`

**Exo 7 : Opérateurs bit à bit**
Affiche `6 & 3`, `6 | 3`, `6 ^ 3`, `1 << 4` et `16 >> 2`.
Attendu : `2`, `7`, `5`, `16`, `4`
Bonus : écris `6` et `3` en binaire sur papier pour comprendre chaque résultat.

**Exo 8 : Types incompatibles**
Ce code ne compile pas. Lis l'erreur, puis corrige-le avec `as`.
```rust
fn main() {
    let a: i32 = 5;
    let b: f64 = 2.5;
    println!("{}", a * b);
}
```
Attendu : `12.5`

---

## Partie 2 : Les conditions

**Exo 9 : if / else**
Avec `n = -3`, affiche `positif` si `n >= 0`, sinon `négatif`.
Attendu : `négatif`

**Exo 10 : if / else if / else**
Avec `note = 13`, affiche une mention :
`>= 16` → `Très bien`, `>= 12` → `Bien`, `>= 10` → `Passable`, sinon `Insuffisant`.
Attendu : `Bien`

**Exo 11 : Pair ou impair**
Avec `n = 7`, affiche si `n` est pair ou impair (utilise `%`).
Attendu : `impair`

**Exo 12 : if est une expression**
Avec `age = 20`, stocke dans une variable `statut` la valeur `"majeur"` ou `"mineur"` en utilisant directement `let statut = if ... { ... } else { ... };`. Affiche `statut`.

**Exo 13 : Pas de « truthy » en Rust**
Ce code ne compile pas. Lis l'erreur et corrige-le.
```rust
fn main() {
    let x = 1;
    if x {
        println!("x est vrai");
    }
}
```
Pourquoi Rust refuse-t-il ?

**Exo 14 : Le plus grand de trois**
Avec `a = 7`, `b = 12`, `c = 9`, trouve et affiche le maximum sans utiliser de fonction toute faite.
Attendu : `12`

**Exo 15 : match sur un entier**
Avec `jour = 3`, utilise `match` pour obtenir le nom du jour (1 = Lundi … 7 = Dimanche). Utilise `_` pour les autres valeurs (`Jour invalide`).
Attendu : `Mercredi`

**Exo 16 : match avec intervalles**
Avec `age: u32 = 25`, utilise `match` :
`0..=12` → `enfant`, `13..=17` → `adolescent`, `18..=64` → `adulte`, sinon `senior`.
Attendu : `adulte`

**Exo 17 : Année bissextile**
Une année est bissextile si elle est divisible par 4 **et** pas par 100, **ou** si elle est divisible par 400. Teste `2024`, `1900` et `2000` (un `bool` pour chacune).
Attendu : `true`, `false`, `true`

---

## Partie 3 : Les boucles

**Exo 18 : loop et break**
Avec `let mut compteur = 0;`, utilise `loop` pour afficher `compteur` de 1 à 5, puis sors avec `break`.
Bonus : `loop` peut renvoyer une valeur. Écris `let resultat = loop { ... break compteur * 2; };` (avec `compteur` qui s'arrête à 10) et affiche `resultat`.

**Exo 19 : while**
Fais un compte à rebours de 5 à 1 avec `while`, puis affiche `Décollage !`.
Attendu : `5 4 3 2 1 Décollage !` (un par ligne)

**Exo 20 : for sur un intervalle**
Affiche les nombres de 1 à 5 avec `for i in 1..=5`.

**Exo 21 : Variantes d'intervalles**
Affiche successivement :
- `1..5` (que remarques-tu sur le 5 ?)
- les nombres pairs de 0 à 10 avec `(0..=10).step_by(2)`
- les nombres de 5 à 1 avec `(1..=5).rev()`

**Exo 22 : Somme des nombres de 1 à 100**
Utilise une variable mutable et une boucle `for`.
Attendu : `5050`

**Exo 23 : Table de multiplication**
Affiche la table de 7 de `7 x 1 = 7` jusqu'à `7 x 10 = 70`.

**Exo 24 : Factorielle**
Calcule `5!` (1 × 2 × 3 × 4 × 5) avec une variable `u64`.
Attendu : `120`
Bonus : essaie `20!` puis `21!`. Que se passe-t-il pour `21!` et pourquoi ?

**Exo 25 : Parcourir un tableau**
Avec `let tab = [3, 8, 1, 9, 4];`, calcule avec une boucle `for` la somme et le maximum.
Attendu : `25` et `9`

**Exo 26 : Parcourir avec l'indice**
Avec le même tableau, affiche `tab[0] = 3`, `tab[1] = 8`, etc. en utilisant `.iter().enumerate()` :
`for (i, valeur) in tab.iter().enumerate() { ... }`
(Tu retrouves la déstructuration de tuple vue avant.)

**Exo 27 : continue et break**
Parcours `1..=10`. Ignore les nombres pairs avec `continue`, et arrête la boucle avec `break` dès que `i > 7`.
Attendu : `1`, `3`, `5`, `7`

**Exo 28 : Boucles imbriquées**
Affiche ce triangle avec deux boucles `for` (utilise `print!` et `println!()`) :
```
*
**
***
****
```

**Exo 29 : FizzBuzz**
Pour `i` de 1 à 15 : affiche `FizzBuzz` si `i` est divisible par 3 et 5, `Fizz` si divisible par 3, `Buzz` si divisible par 5, sinon le nombre.

**Exo 30 : Mini-projet, deviner le nombre**
Le nombre secret est `42`. Les tentatives sont dans le tableau `[10, 80, 42, 5]`. Parcours-les et, pour chacune, affiche `Trop petit` ou `Trop grand`. Quand tu trouves, affiche le nombre d'essais et arrête la boucle (même s'il reste des tentatives).
Attendu :
```
10 -> Trop petit
80 -> Trop grand
42 -> Trouvé en 3 essais !
```

---
---

# Solutions

**Exo 1**
```rust
fn main() {
    let a = 17;
    let b = 5;
    println!("{}", a + b);
    println!("{}", a - b);
    println!("{}", a * b);
    println!("{}", a / b);
    println!("{}", a % b);
}
```

**Exo 2**
```rust
fn main() {
    let mut x = 10;
    x += 5;
    println!("{}", x); // 15
    x -= 3;
    println!("{}", x); // 12
    x *= 2;
    println!("{}", x); // 24
    x /= 4;
    println!("{}", x); // 6
    x %= 4;
    println!("{}", x); // 2
}
```

**Exo 3**
```rust
fn main() {
    let a = 5;
    let b = 8;
    println!("{}", a == b);
    println!("{}", a != b);
    println!("{}", a < b);
    println!("{}", a > b);
    println!("{}", a <= b);
    println!("{}", a >= b);
}
```

**Exo 4**
```rust
fn main() {
    let age = 20;
    let a_permis = true;
    let peut_conduire = age >= 18 && a_permis;
    println!("{}", peut_conduire); // true
    println!("{}", !a_permis);     // false
}
```

**Exo 5**
```rust
fn main() {
    println!("{}", 2 + 3 * 4);   // 14 : * avant +
    println!("{}", (2 + 3) * 4); // 20 : les parenthèses d'abord
    println!("{}", 10 - 4 - 3);  // 3  : de gauche à droite
    println!("{}", 2 * 3 % 4);   // 2  : * et % ont la même priorité, de gauche à droite
}
```

**Exo 6**
```rust
fn main() {
    println!("{}", 10.0 / 4.0);          // 2.5
    println!("{}", 10.0 % 4.0);          // 2
    println!("{}", 2.0_f64.powi(3));     // 8
    println!("{}", 16.0_f64.sqrt());     // 4
}
// Un f64 sans partie décimale s'affiche sans ".0" avec {}.
// Avec {:?} on verrait 2.0, 8.0 et 4.0.
```

**Exo 7**
```rust
fn main() {
    // 6 = 110, 3 = 011
    println!("{}", 6 & 3);  // 010 = 2 (ET)
    println!("{}", 6 | 3);  // 111 = 7 (OU)
    println!("{}", 6 ^ 3);  // 101 = 5 (OU exclusif)
    println!("{}", 1 << 4); // 16 (décalage à gauche = x2 à chaque pas)
    println!("{}", 16 >> 2); // 4 (décalage à droite = /2 à chaque pas)
}
```

**Exo 8**
```rust
fn main() {
    let a: i32 = 5;
    let b: f64 = 2.5;
    println!("{}", a as f64 * b); // 12.5
}
// Rust ne convertit jamais automatiquement entre i32 et f64.
```

**Exo 9**
```rust
fn main() {
    let n = -3;
    if n >= 0 {
        println!("positif");
    } else {
        println!("négatif");
    }
}
```

**Exo 10**
```rust
fn main() {
    let note = 13;
    if note >= 16 {
        println!("Très bien");
    } else if note >= 12 {
        println!("Bien");
    } else if note >= 10 {
        println!("Passable");
    } else {
        println!("Insuffisant");
    }
}
```

**Exo 11**
```rust
fn main() {
    let n = 7;
    if n % 2 == 0 {
        println!("pair");
    } else {
        println!("impair");
    }
}
```

**Exo 12**
```rust
fn main() {
    let age = 20;
    let statut = if age >= 18 { "majeur" } else { "mineur" };
    println!("{}", statut);
}
// Pas de point-virgule dans les blocs : la valeur du bloc est celle de la
// dernière expression. Les deux branches doivent avoir le même type.
```

**Exo 13**
```rust
fn main() {
    let x = 1;
    if x != 0 {
        println!("x est vrai");
    }
}
// Une condition doit être un bool. Rust ne convertit pas un entier en bool,
// ce qui évite beaucoup d'erreurs (comme `if (x = 1)` en C).
```

**Exo 14**
```rust
fn main() {
    let a = 7;
    let b = 12;
    let c = 9;
    let mut max = a;
    if b > max {
        max = b;
    }
    if c > max {
        max = c;
    }
    println!("{}", max); // 12
}
```

**Exo 15**
```rust
fn main() {
    let jour = 3;
    let nom = match jour {
        1 => "Lundi",
        2 => "Mardi",
        3 => "Mercredi",
        4 => "Jeudi",
        5 => "Vendredi",
        6 => "Samedi",
        7 => "Dimanche",
        _ => "Jour invalide",
    };
    println!("{}", nom);
}
// match doit couvrir tous les cas : le `_` est obligatoire ici.
```

**Exo 16**
```rust
fn main() {
    let age: u32 = 25;
    let categorie = match age {
        0..=12 => "enfant",
        13..=17 => "adolescent",
        18..=64 => "adulte",
        _ => "senior",
    };
    println!("{}", categorie);
}
```

**Exo 17**
```rust
fn main() {
    let a = 2024;
    let b = 1900;
    let c = 2000;
    println!("{}", (a % 4 == 0 && a % 100 != 0) || a % 400 == 0); // true
    println!("{}", (b % 4 == 0 && b % 100 != 0) || b % 400 == 0); // false
    println!("{}", (c % 4 == 0 && c % 100 != 0) || c % 400 == 0); // true
}
```

**Exo 18**
```rust
fn main() {
    let mut compteur = 0;
    loop {
        compteur += 1;
        println!("{}", compteur);
        if compteur == 5 {
            break;
        }
    }

    // Bonus : loop renvoie une valeur
    let mut c = 0;
    let resultat = loop {
        c += 1;
        if c == 10 {
            break c * 2;
        }
    };
    println!("{}", resultat); // 20
}
```

**Exo 19**
```rust
fn main() {
    let mut n = 5;
    while n > 0 {
        println!("{}", n);
        n -= 1;
    }
    println!("Décollage !");
}
```

**Exo 20**
```rust
fn main() {
    for i in 1..=5 {
        println!("{}", i);
    }
}
```

**Exo 21**
```rust
fn main() {
    for i in 1..5 {
        println!("{}", i); // 1 2 3 4 : le 5 est exclu
    }
    for i in (0..=10).step_by(2) {
        println!("{}", i); // 0 2 4 6 8 10
    }
    for i in (1..=5).rev() {
        println!("{}", i); // 5 4 3 2 1
    }
}
```

**Exo 22**
```rust
fn main() {
    let mut somme = 0;
    for i in 1..=100 {
        somme += i;
    }
    println!("{}", somme); // 5050
}
```

**Exo 23**
```rust
fn main() {
    for i in 1..=10 {
        println!("7 x {} = {}", i, 7 * i);
    }
}
```

**Exo 24**
```rust
fn main() {
    let mut fact: u64 = 1;
    for i in 1..=5 {
        fact *= i;
    }
    println!("{}", fact); // 120
}
// Bonus : 20! = 2432902008176640000 tient dans un u64.
// 21! dépasse u64::MAX : en mode debug le programme panique avec
// "attempt to multiply with overflow".
```

**Exo 25**
```rust
fn main() {
    let tab = [3, 8, 1, 9, 4];
    let mut somme = 0;
    let mut max = tab[0];
    for n in tab {
        somme += n;
        if n > max {
            max = n;
        }
    }
    println!("{}", somme); // 25
    println!("{}", max);   // 9
}
```

**Exo 26**
```rust
fn main() {
    let tab = [3, 8, 1, 9, 4];
    for (i, valeur) in tab.iter().enumerate() {
        println!("tab[{}] = {}", i, valeur);
    }
}
```

**Exo 27**
```rust
fn main() {
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // passe directement à l'itération suivante
        }
        if i > 7 {
            break; // quitte la boucle
        }
        println!("{}", i);
    }
}
```

**Exo 28**
```rust
fn main() {
    for i in 1..=4 {
        for _ in 0..i {
            print!("*");
        }
        println!();
    }
}
```

**Exo 29**
```rust
fn main() {
    for i in 1..=15 {
        if i % 3 == 0 && i % 5 == 0 {
            println!("FizzBuzz");
        } else if i % 3 == 0 {
            println!("Fizz");
        } else if i % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{}", i);
        }
    }
}
// Il faut tester le cas "3 et 5" en premier.
```

**Exo 30**
```rust
fn main() {
    let secret = 42;
    let tentatives = [10, 80, 42, 5];
    let mut essais = 0;

    for t in tentatives {
        essais += 1;
        if t < secret {
            println!("{} -> Trop petit", t);
        } else if t > secret {
            println!("{} -> Trop grand", t);
        } else {
            println!("{} -> Trouvé en {} essais !", t, essais);
            break;
        }
    }
}
```
