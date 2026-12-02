// Ownership

// This function takes ownership of the entire vector and prints its contents.
fn receive_inventory(inventory: Vec<String>) {
    println!("{:?}", inventory);
}

fn main() {
    let fruits: Vec<String> = 
    vec![
        String::from("apples"),
        String::from("bananas"),
        String::from("oranges"),
    ];
    receive_inventory(fruits);

    // Uncomment this line to cause compile time error due to ownership error.
    // println!("{:?}", fruits);
}