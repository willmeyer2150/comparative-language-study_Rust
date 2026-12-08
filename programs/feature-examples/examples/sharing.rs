fn main() {
    let mut name = String::from("Rust");

    let first = &name;
    let second = &name;

    println!("{first} and {second}");

    name.push_str(" programming");
    println!("{name}");
}
