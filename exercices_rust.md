# 30 exercices Rust : variables, mutabilité et types de données

**Comment s'en servir :** crée un projet avec `cargo new exos`, puis écris chaque exercice dans `src/main.rs` et lance `cargo run`. Les solutions sont à la fin : essaie d'abord sans les regarder. Lis aussi les messages d'erreur du compilateur, ils sont très pédagogiques.

---

## Partie 1 : Les variables (bases)

**Exo 1 : Premier affichage**
Crée une variable `nom` contenant `"Rust"` et affiche `Bonjour Rust` avec `println!`.

**Exo 2 : Deux variables**
Crée `a = 10` et `b = 32`, puis affiche leur somme.
Attendu : `42`

**Exo 3 : Corrige l'erreur**
Ce code ne compile pas. Lis l'erreur, puis corrige-le.
```rust
fn main() {
    let x = 5;
    println!("x = {}", x);
    x = 6;
    println!("x = {}", x);
}
```
Attendu : `x = 5` puis `x = 6`

**Exo 4 : Compteur**
Crée un compteur à `0` et incrémente-le 3 fois avec `+= 1`. Affiche le résultat.
Attendu : `3`

**Exo 5 : Formater l'affichage**
Avec `nom = "Alice"` et `age = 30`, affiche `Alice a 30 ans` de deux façons :
avec `{}` classique, puis avec les variables directement dans la chaîne (`{nom}`).

**Exo 6 : Premier shadowing**
Écris `let x = 5;`, puis redéclare `x` avec `x + 1`, puis encore avec `x * 2`. Affiche `x`.
Attendu : `12`

---

## Partie 2 : Mutabilité, constantes, shadowing

**Exo 7 : Constante**
Déclare une constante `SECONDES_PAR_JOUR` de type `u32` valant `24 * 60 * 60` et affiche-la.
Attendu : `86400`
Bonus : essaie d'écrire `const mut`. Que dit le compilateur ?

**Exo 8 : Shadowing qui change le type**
Déclare `let espaces = "   ";` puis redéclare `espaces` avec sa longueur (`.len()`). Affiche-la.
Attendu : `3`

**Exo 9 : `mut` ne change pas le type**
Essaie ceci et lis l'erreur :
```rust
let mut espaces = "   ";
espaces = espaces.len();
```
Explique en commentaire pourquoi ça échoue, puis corrige avec le shadowing.

**Exo 10 : Shadowing dans un bloc**
Déclare `x = 1`. Dans un bloc `{ ... }`, redéclare `x = 2` et affiche-le. Après le bloc, affiche `x` à nouveau.
Attendu : `2` puis `1`

**Exo 11 : Échanger deux valeurs**
Avec `a = 1` et `b = 2` (mutables), échange-les en utilisant une variable temporaire.
Attendu : `a = 2, b = 1`

**Exo 12 : Déclaration différée**
Déclare `let x;` sans valeur, puis assigne `x = 5;` plus tard et affiche-la.
Bonus : essaie d'afficher `x` *avant* de l'assigner. Que se passe-t-il ?

---

## Partie 3 : Les entiers

**Exo 13 : Annotations de type**
Déclare `a: i32 = -42`, `b: u8 = 200`, `c: u64 = 10_000_000_000` et affiche-les.

**Exo 14 : Les limites**
Affiche `i8::MIN`, `i8::MAX`, `u8::MAX`, `i32::MAX` et `u64::MAX`.

**Exo 15 : Opérations entières**
Affiche `17 / 5`, `17 % 5` et `2_i32.pow(10)`.
Attendu : `3`, `2`, `1024`

**Exo 16 : Littéraux**
Affiche ces valeurs : `1_000_000`, `0xff`, `0o77`, `0b1010`, `b'A'`, `42u8`.
Explique en commentaire à quelle base correspond chaque préfixe.

**Exo 17 : Conversions avec `as`**
Affiche :
- un `i32` de valeur 7 converti en `f64`
- `9.99_f64` converti en `i32`
- un `i32` de valeur `300` converti en `u8`
- un `i32` de valeur `-1` converti en `u32`

Que remarques-tu ? Aucune conversion n'est faite automatiquement en Rust.

**Exo 18 : Débordement maîtrisé**
Avec `let a: u8 = 250;`, affiche (avec `{:?}`) les résultats de `a.wrapping_add(10)`, `a.checked_add(10)`, `a.checked_add(5)` et `a.saturating_add(10)`.
Explique la différence entre les quatre.

---

## Partie 4 : Flottants, booléens, caractères

**Exo 19 : Aire d'un cercle**
Avec `rayon: f64 = 2.5` et `std::f64::consts::PI`, calcule et affiche l'aire.
Attendu : environ `19.63`
Bonus : affiche seulement 2 décimales avec `{:.2}`.

**Exo 20 : Division entière vs flottante**
Affiche `7 / 2`, `7.0 / 2.0`, `7 % 2`, `-7 / 2` et `-7 % 2`.
Pourquoi les deux premiers résultats sont-ils différents ?

**Exo 21 : Booléens et comparaisons**
Avec `age = 20`, crée `est_majeur` (un `bool`) grâce à `age >= 18` et affiche-le.
Attendu : `true`

**Exo 22 : Opérateurs logiques**
Avec `a = true` et `b = false`, affiche `a && b`, `a || b` et `!a`.
Puis, avec `age = 30`, affiche si l'âge est compris entre 18 et 65 (exclu).

**Exo 23 : Le type `char`**
Déclare `'a'`, `'Z'`, `'7'` et `'🦀'` dans des variables `char`. Affiche-les, puis affiche la taille en mémoire de l'un d'eux avec `std::mem::size_of_val(&c)`.
Attendu : `4` octets. Pourquoi 4 ?

**Exo 24 : `char` et nombres**
Affiche `'a' as u32` et `'A' as u8`. Puis affiche le caractère qui suit `'a'` : `(b'a' + 1) as char`.
Attendu : `97`, `65`, `b`

---

## Partie 5 : Types composés

**Exo 25 : Premier tuple**
Crée `point: (i32, i32) = (3, 4)` et affiche-le avec `{:?}`.
Attendu : `(3, 4)`

**Exo 26 : Tuple et déstructuration**
Crée `personne = ("Alice", 30, 1.68)`.
Affiche chaque élément avec `.0`, `.1`, `.2`, puis refais-le en déstructurant : `let (nom, age, taille) = personne;`

**Exo 27 : Tableau**
Crée `let tab = [10, 20, 30, 40, 50];`. Affiche le premier élément, le dernier (sans écrire `4` en dur) et la longueur.
Attendu : `10`, `50`, `5`

**Exo 28 : Tableau mutable**
Crée `let mut notes = [0; 5];`, mets `15` à l'indice 2 et affiche le tableau avec `{:?}`.
Attendu : `[0, 0, 15, 0, 0]`
Bonus : écris `notes[10]` et regarde ce qui se passe.

---

## Partie 6 : Chaînes et mini-projet

**Exo 29 : `&str` vs `String`**
Crée un `&str` (`"Bonjour"`) et un `String` mutable (`String::from("Bonjour")`). Ajoute `" le monde"` au `String` avec `push_str` et affiche le résultat et sa longueur.
Attendu : `Bonjour le monde` et `16`
Pourquoi ne peux-tu pas faire `push_str` sur le `&str` ?

**Exo 30 : Mini-projet, fiche récapitulative**
Utilise au moins un `String`, un entier, un `f64`, un `bool`, un `char`, une constante et du shadowing pour afficher :
```
=== Fiche ===
Nom : Alice
Age : 30 ans
Taille : 1.68 m
Initiale : A
Majeur : true
Température : 25°C = 77°F
```
(La conversion se fait avec `f = c * 9.0 / 5.0 + 32.0`.)

---
---

# Solutions

**Exo 1**
```rust
fn main() {
    let nom = "Rust";
    println!("Bonjour {}", nom);
}
```

**Exo 2**
```rust
fn main() {
    let a = 10;
    let b = 32;
    println!("{}", a + b);
}
```

**Exo 3** : il manque `mut`.
```rust
fn main() {
    let mut x = 5;
    println!("x = {}", x);
    x = 6;
    println!("x = {}", x);
}
```

**Exo 4**
```rust
fn main() {
    let mut compteur = 0;
    compteur += 1;
    compteur += 1;
    compteur += 1;
    println!("{}", compteur);
}
```

**Exo 5**
```rust
fn main() {
    let nom = "Alice";
    let age = 30;
    println!("{} a {} ans", nom, age);
    println!("{nom} a {age} ans");
}
```

**Exo 6**
```rust
fn main() {
    let x = 5;
    let x = x + 1;
    let x = x * 2;
    println!("{}", x); // 12
}
```

**Exo 7**
```rust
const SECONDES_PAR_JOUR: u32 = 24 * 60 * 60;

fn main() {
    println!("{}", SECONDES_PAR_JOUR);
}
// `const mut` est interdit : une constante est toujours immuable.
```

**Exo 8**
```rust
fn main() {
    let espaces = "   ";
    let espaces = espaces.len();
    println!("{}", espaces); // 3
}
```

**Exo 9**
```rust
fn main() {
    // Erreur : mismatched types. `mut` permet de changer la valeur,
    // mais jamais le type de la variable.
    // let mut espaces = "   ";
    // espaces = espaces.len();

    let espaces = "   ";
    let espaces = espaces.len(); // OK : shadowing = nouvelle variable
    println!("{}", espaces);
}
```

**Exo 10**
```rust
fn main() {
    let x = 1;
    {
        let x = 2;
        println!("{}", x); // 2
    }
    println!("{}", x); // 1
}
```

**Exo 11**
```rust
fn main() {
    let mut a = 1;
    let mut b = 2;
    let tmp = a;
    a = b;
    b = tmp;
    println!("a = {}, b = {}", a, b);
}
```

**Exo 12**
```rust
fn main() {
    let x;
    x = 5; // une seule assignation suffit, `mut` n'est pas nécessaire
    println!("{}", x);
}
// Afficher x avant l'assignation : erreur "used binding `x` isn't initialized".
```

**Exo 13**
```rust
fn main() {
    let a: i32 = -42;
    let b: u8 = 200;
    let c: u64 = 10_000_000_000;
    println!("{} {} {}", a, b, c);
}
```

**Exo 14**
```rust
fn main() {
    println!("{} {}", i8::MIN, i8::MAX);   // -128 127
    println!("{}", u8::MAX);               // 255
    println!("{}", i32::MAX);              // 2147483647
    println!("{}", u64::MAX);              // 18446744073709551615
}
```

**Exo 15**
```rust
fn main() {
    println!("{}", 17 / 5);        // 3
    println!("{}", 17 % 5);        // 2
    println!("{}", 2_i32.pow(10)); // 1024
}
```

**Exo 16**
```rust
fn main() {
    println!("{}", 1_000_000); // les _ sont juste pour la lisibilité
    println!("{}", 0xff);      // 255 : hexadécimal (0x)
    println!("{}", 0o77);      // 63  : octal (0o)
    println!("{}", 0b1010);    // 10  : binaire (0b)
    println!("{}", b'A');      // 65  : octet ASCII
    println!("{}", 42u8);      // 42  : suffixe de type
}
```

**Exo 17**
```rust
fn main() {
    let a: i32 = 7;
    println!("{}", a as f64);       // 7
    println!("{}", 9.99_f64 as i32); // 9 (troncature, pas d'arrondi)
    let grand: i32 = 300;
    println!("{}", grand as u8);    // 44 (300 - 256)
    let neg: i32 = -1;
    println!("{}", neg as u32);     // 4294967295
}
```

**Exo 18**
```rust
fn main() {
    let a: u8 = 250;
    println!("{:?}", a.wrapping_add(10));   // 4 : repart de 0
    println!("{:?}", a.checked_add(10));    // None : dépassement détecté
    println!("{:?}", a.checked_add(5));     // Some(255)
    println!("{:?}", a.saturating_add(10)); // 255 : bloqué au maximum
}
```

**Exo 19**
```rust
use std::f64::consts::PI;

fn main() {
    let rayon: f64 = 2.5;
    let aire = PI * rayon * rayon;
    println!("{}", aire);
    println!("{:.2}", aire); // 19.63
}
```

**Exo 20**
```rust
fn main() {
    println!("{}", 7 / 2);     // 3   (division entière : deux entiers)
    println!("{}", 7.0 / 2.0); // 3.5 (division flottante)
    println!("{}", 7 % 2);     // 1
    println!("{}", -7 / 2);    // -3  (tronqué vers zéro)
    println!("{}", -7 % 2);    // -1  (le reste prend le signe du dividende)
}
```

**Exo 21**
```rust
fn main() {
    let age = 20;
    let est_majeur: bool = age >= 18;
    println!("{}", est_majeur);
}
```

**Exo 22**
```rust
fn main() {
    let a = true;
    let b = false;
    println!("{}", a && b); // false
    println!("{}", a || b); // true
    println!("{}", !a);     // false

    let age = 30;
    println!("{}", age >= 18 && age < 65); // true
}
```

**Exo 23**
```rust
fn main() {
    let c1 = 'a';
    let c2 = 'Z';
    let c3 = '7';
    let c4 = '🦀';
    println!("{} {} {} {}", c1, c2, c3, c4);
    println!("{}", std::mem::size_of_val(&c4)); // 4
}
// Un char Rust représente une valeur Unicode (« scalar value ») et occupe
// toujours 4 octets, contrairement au char du C (1 octet).
```

**Exo 24**
```rust
fn main() {
    println!("{}", 'a' as u32);          // 97
    println!("{}", 'A' as u8);           // 65
    println!("{}", (b'a' + 1) as char);  // b
}
```

**Exo 25**
```rust
fn main() {
    let point: (i32, i32) = (3, 4);
    println!("{:?}", point);
}
```

**Exo 26**
```rust
fn main() {
    let personne = ("Alice", 30, 1.68);
    println!("{} {} {}", personne.0, personne.1, personne.2);

    let (nom, age, taille) = personne;
    println!("{} {} {}", nom, age, taille);
}
```

**Exo 27**
```rust
fn main() {
    let tab = [10, 20, 30, 40, 50];
    println!("{}", tab[0]);
    println!("{}", tab[tab.len() - 1]);
    println!("{}", tab.len());
}
```

**Exo 28**
```rust
fn main() {
    let mut notes = [0; 5];
    notes[2] = 15;
    println!("{:?}", notes); // [0, 0, 15, 0, 0]
}
// notes[10] : erreur à la compilation si l'indice est une constante,
// et panic à l'exécution si l'indice est calculé. Rust vérifie les bornes.
```

**Exo 29**
```rust
fn main() {
    let s1: &str = "Bonjour";
    let mut s2 = String::from("Bonjour");
    s2.push_str(" le monde");
    println!("{} / {}", s1, s2);
    println!("{}", s2.len()); // 16
}
// Un &str est une vue immuable sur du texte (souvent un littéral figé dans
// le binaire). Un String possède sa mémoire sur le tas et peut grandir.
```

**Exo 30**
```rust
const UNITE: &str = "°C";

fn main() {
    let nom = String::from("Alice");
    let age: u32 = 30;
    let taille: f64 = 1.68;
    let initiale: char = 'A';
    let majeur: bool = age >= 18;

    let temp = 25.0;           // f64
    let temp_f = temp * 9.0 / 5.0 + 32.0;
    let temp = temp as i32;    // shadowing : f64 -> i32

    println!("=== Fiche ===");
    println!("Nom : {}", nom);
    println!("Age : {} ans", age);
    println!("Taille : {} m", taille);
    println!("Initiale : {}", initiale);
    println!("Majeur : {}", majeur);
    println!("Température : {}{} = {}°F", temp, UNITE, temp_f);
}
```
