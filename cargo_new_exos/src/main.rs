use std::num::ParseIntError;

fn main() {
    //PARTIE 1 :
    // exercice 1 et 2 :
    {
        println!("\nPartie 1 :\n");
        println!("\nexercices 1 et 2 :\n");

        let nom = "Rust";
        let a = 10;
        let b = 32;
        println!("Bonjour {}", nom);
        println!("{}", a + b);
    }

    // exercice 3 :
    {
        println!("\nexercice 3 :\n");

        let mut x = 5;
        println!("x = {}", x);
        x = 6;
        println!("x = {}", x);
    }

    //exercice 4 :
    {
        println!("\nexercice 4 :\n");

        // 1ere facon de faire :

        let mut y = 0;
        y += 1;
        y += 1;
        y += 1;
        println!("y = {}", y);
        y = 0;

        // 2nd facon de faire :

        for _i in 0..3 {
            y += 1;
            println!("y = {}", y);
        }
    }

    // exercice 5 :
    {
        println!("\nexercice 5 :\n");
        let name: &str = "Alice";
        let age = 30;
        println!("{name} a {age} ans");
        println!("{} a {} ans", name, age);
    }

    // exercice 6 :
    {
        println!("\nexercice 6 :\n");

        let mut z = 5;
        println!("z = {z}");
        z += 1;
        println!("z = {z}");
        z *= 2;
        println!("z = {z}");
    }

    // PARTIE 2 :
    //exercice 7 :
    {
        println!("\nPartie 2 :\n");
        println!("\nexercice 7 :\n");

        //essai par déclaration d'une variable(ce n'est donc pas une constante, puis pas en snake_case, donc ca ne fonctionne pas)
        //let SECONDE_PAR_JOUR= 24 * 60 * 60;
        //println!("{SECONDE_PAR_JOUR}");

        // essai par déclaration de constante simple
        const SECONDE_PAR_JOUR_2: i32 = 24 * 60 * 60;
        println!("il y a {SECONDE_PAR_JOUR_2} secondes dans une journée");

        // essai par déclaration de constante mut( ce qui donc n'est plus une constante, ca ne fonctionne pas)
        //const mut SECONDE_PAR_JOUR_3: i32= 24 * 60 * 60;
        //println!("{SECONDE_PAR_JOUR_3}");
    }

    //exercice 8 :
    {
        println!("\nexercice 8 :\n");
        let espaces = "   ";
        let espaces = espaces.len();
        println!("il y a {} caratères", espaces);
    }

    //exercice 9:
    {
        println!("\nexercice 9 :\n");
        /*
        let mut espaces = "   ";
        espaces = espaces.len();
        println!("il y a {} caratères", espaces);
        */
        println!(
            "il y a une erreur car le type de donnée ne correspond pas, espace = str, len= bytes not char"
        );
    }

    //exercice 10:
    {
        println!("\nexercice 10 :\n");

        let c = 1;
        {
            let c = 2;
            println!("{c}");
        }
        println!("{c}");
    }

    //exercice 11:
    {
        println!("\nexercice 11 :\n");

        let mut a = 1;
        let mut b = 2;

        println!("a = {a}, b = {b}");
        let c = a;
        a = b;
        b = c;
        println!("a = {a}, b = {b}");
    }

    //exercice 12 :
    {
        println!("\nexercice 12 :\n");

        let d;
        //println!("{d}");
        d = 5;
        println!("{d}");
    }

    //PARTIE 3:
    //exercice 13 :
    {
        println!("\nPartie 3 :\n");
        println!("\nexercice 13 :\n");

        let a = -42;
        let b: u8 = 200;
        let c: u64 = 10_000_000_000;
        println!("a = {a}, b = {b}, c = {c}");
        println!("{}", i8::MIN);
        println!("{}", i8::MAX);
        println!("{}", u8::MAX);
        println!("{}", i32::MAX);
        println!("{}", u64::MAX);
    }

    //exercice 15 :
    {
        println!("\nexercice 15 :\n");

        println!("{}", 17 / 5);
        println!("{}", 17 % 5);
        println!("{}", 2_i32.pow(10));
    }

    //exercice 16 :
    {
        println!("\nexercice 16 :\n");

        println!("{}, 1_000_000", 1_000_000);
        println!("les _ sont juste pour la lisibilité\n");
        println!("{}, 0xff", 0xff);
        println!("c'est de l'hexadécimal\n");
        println!("{}, 0o77", 0o77);
        println!("c'est de l'octal\n");
        println!("{}, 0b1010", 0b1010);
        println!("c'est du binaire\n");
        println!("{}, b'A'", b'A');
        println!("c'est de la table ASCII\n");
        println!("{}, 42u8", 42u8);
        println!("suffixe de type\n");
    }

    //exercice 17 :
    {
        println!("\nexercice 17 :\n");

        let a = 7;
        let b = 9.99;
        let c = 300;
        let d = 1; // dans l'exercice il est négatif mais ca génère des erreurs je en sais pas pourquoi 
        println!("a converti de i32 à f64 : {}", a as f64);
        println!("b converti de f64 à i32 : {}", b as i32);
        println!("c converti de i32 à u8 : {}", c as u8);
        println!("d converti de i32 à u32 : {}", d as u32);
    }

    //exercice 18 :
    {
        println!("\nexercice 18 :\n");

        let a: u8 = 250;
        println!("{:?}", a.wrapping_add(10));
        println!("wrapping_add, si overflow renvoi la suite de la valeur au point 0");
        println!("{:?}", a.checked_add(10));
        println!(
            "checked_add, ajoute la valeur à a pour voir si ca dépasse, ici ca dépasse donc checked retourne none"
        );
        println!("{:?}", a.checked_add(5));
        println!("checked_add ajoute 5, ici ca dépasse pas, donc retourne Some(255)");
        println!("{:?}", a.saturating_add(10));
        println!(
            "staurating_add, si il y a overflow, pas de retour, les bit qui dépasse sont supprimé"
        );
    }

    //PARTIE 4 :
    //exercice 19 :
    {
        println!("\nPartie 4 :\n");
        println!("\nexercice 19 :\n");

        let rayon: f64 = 2.5;
        let aire;
        aire = std::f64::consts::PI * rayon.powf(2.0);
        println!("{:.2}", aire);
    }

    //exercice 20 :
    {
        println!("\nexercice 20 :\n");

        println!("{}", 7 / 2);
        println!("{}", 7.0 / 2.0);
        println!("{}", 7 % 2);
        println!("{}", -7 / 2);
        println!("{}", -7 % 2);

        println!(
            " les chiffres significatifs lors des calculs ont une importances sur le résulat, note: dans le cas contraire le résultat est arrondis à l'inférieur"
        );
    }

    //exercice 21 :
    {
        println!("\nexercice 21 :\n");

        let age = 20;
        let mut est_majeur: bool = false;
        if age >= 18 {
            est_majeur = true;
        }
        println!(" est-il majeur : {est_majeur}");
    }

    //exercice 22 :
    {
        println!("\nexercice 22 :\n");
        {
            let a = true;
            let b = false;
            println!("{}", a && b);
            println!("{}", a || b);
            println!("{}", !a);
        }
        {
            let age = 30;
            let a = 18;
            let b = 65;
            let mut exclu = false;
            if age >= a && age <= b {
                exclu = true;
            }
            println!(" exclu : {}, car {}", exclu, age);
        }
    }

    //exercice 23 :
    {
        println!("\nexercice 23 :\n");

        let a: char = 'a';
        let b: char = 'Z';
        let c: char = '7';
        let d = '🦀';

        println!("{}, {}, {}, {}", a, b, c, d);
        println!("{}", std::mem::size_of_val(&a));
        println!("{}", std::mem::size_of_val(&b));
        println!("{}", std::mem::size_of_val(&c));
        println!("{}", std::mem::size_of_val(&d));
        println!("en rust un char occupe par défaut 4 octets");
    }

    //exercice 24 :
    {
        println!("\nexercice 24 :\n");

        println!("{}", 'a' as u32);
        println!("{}", 'A' as u8);
        println!("{}", (b'a' + 1) as char)
    }

    //PARTIE 5 :
    //exercice 25 :
    {
        println!("\nPartie 5 :\n");
        println!("\nexercice 25 :\n");

        let points = (3, 4);
        println!("{:?}", points)
    }

    //exercice 26 :
    {
        println!("\nexercice 26 :\n");

        let personne = ("Alice", 30, 1.68);
        println!("{}, {}, {}", personne.0, personne.1, personne.2);
        let (nom, age, taille) = personne;
        println!("{}, {}, {}", nom, age, taille);
    }

    //exercice 27 :
    {
        println!("\nexercice 27 :\n");

        let tab = [10, 20, 30, 40, 50];
        println!("{}", tab[0]);
        println!("{}", tab[tab.len() - 1]);
        println!("{}", tab.len());
    }

    //exercice 28 :
    {
        println!("\nexercice 28 :\n");

        let mut notes = [0; 5];
        notes[2] = 15;
        println!("{:?}", notes);
    }

    //PARTIE 6 :
    //exercice 29 :
    {
        println!("\nPartie 6 :\n");
        println!("\nexercice 29 :\n");

        let s1: &str = "Bonjour";
        let mut s2 = String::from("Bonjour");
        s2.push_str(" le monde");
        println!("{} / {}", s1, s2);
        println!("{}", s2.len());
    }

    //exercice 30 :
    {
        println!("\nexercice 30 :\n");

        let nom = "Alice";
        let age = 30;
        let taille = 1.68;
        let initial = "A";
        let majeur = false;
        if age >= 18 {
            majeur = true
        }
        let temperature = 25;
    }
}
