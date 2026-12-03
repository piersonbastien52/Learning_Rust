fn main() {
    let nom = "Rust";
    let a = 10;
    let b = 32;
    println!("Bonjour {}", nom);
    println!("{}", a + b);

    let mut x = 5;
    println!("x = {}", x);
    x = 6;
    println!("x = {}", x);

    let mut y = 0;
    y += 1;
    y += 1;
    y += 1;
    println!("y = {}", y);
    y = 0;

    for i in 0..3 {
        y += 1;
        println!("y = {}", y);
    }

    let name: &str = "Alice";
    let age = 30;
    println!("{name} a {age} ans");
    println!("{} a {} ans", name, age);
}
