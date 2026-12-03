fn main() {
    //PARTIE 1 :
    // exercice 1 et 2 :
    println!("\nPartie 1 :\n");
    println!("\nexercices 1 et 2 :\n");

    let nom = "Rust";
    let a = 10;
    let b = 32;
    println!("Bonjour {}", nom);
    println!("{}", a + b);

    // exercice 3 :
    println!("\nexercice 3 :\n");

    let mut x = 5;
    println!("x = {}", x);
    x = 6;
    println!("x = {}", x);

    //exercice 4 :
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

    // exercice 5 :
    println!("\nexercice 5 :\n");
    let name: &str = "Alice";
    let age = 30;
    println!("{name} a {age} ans");
    println!("{} a {} ans", name, age);

    // exercice 6 :
    println!("\nexercice 6 :\n");

    let mut z = 5;
    println!("z = {z}");
    z += 1;
    println!("z = {z}");
    z *= 2;
    println!("z = {z}");

    // PARTIE 2 :
    //exercice 7 :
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

    //exercice 8 :
    println!("\nexercice 8 :\n");
    let espaces = "   ";
    let espaces = espaces.len();
    println!("il y a {} caratères", espaces);

    //exercice 9:
    println!("\nexercice 9 :\n");
    /*
    let mut espaces = "   ";
    espaces = espaces.len();
    println!("il y a {} caratères", espaces);
    */
    println!(
        "il y a une erreur car le type de donnée ne correspond pas, espace = str, len= bytes not char"
    );

    //exercice 10:
    println!("\nexercice 10 :\n");

    let c = 1;
    {
        let c = 2;
        println!("{c}");
    }
    println!("{c}");
}
