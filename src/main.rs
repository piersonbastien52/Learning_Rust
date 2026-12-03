fn main() {
    //PARTIE 1 :
    // exercice 1 et 2 :
    println!("Partie 1 :");
    println!("exercices 1 et 2 :");

    let nom = "Rust";
    let a = 10;
    let b = 32;
    println!("Bonjour {}", nom);
    println!("{}", a + b);

    // exercice 3 :
    println!("exercice 3 :");

    let mut x = 5;
    println!("x = {}", x);
    x = 6;
    println!("x = {}", x);

    //exercice 4 :
    println!("exercice 4 :");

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
    println!("exercice 5 :");
    let name: &str = "Alice";
    let age = 30;
    println!("{name} a {age} ans");
    println!("{} a {} ans", name, age);

    // exercice 6 :
    println!("exercice 6 :");

    let mut z = 5;
    println!("z = {z}");
    z += 1;
    println!("z = {z}");
    z *= 2;
    println!("z = {z}");

    // PARTIE 2 :
    //exercice 7 :
    println!("Partie 2 :");
    println!("exercice 7 :");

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
    println!("exercice 8 :");
    let espaces = "   ";
    let espaces = espaces.len();
    println!("il y a {} caratères", espaces);

    //exercice 9:
    println!("exercice 9 :");
    /*
    let mut espaces = "   ";
    espaces = espaces.len();
    println!("il y a {} caratères", espaces);
    */
    println!("")
}
