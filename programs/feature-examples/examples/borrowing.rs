// Borrowing

// show_name() reads a borrowed String without taking ownership of it.
fn show_name(name: &String) {
    println!("{}", name);
}

fn main() {
    let customer_name = String::from("Alex");

    // Borrow customer_name with & so it remains usable afterward.
    show_name(&customer_name);

    // The borrow has ended, so main can still use its owned customer_name.
    println!("{}", customer_name);
}
