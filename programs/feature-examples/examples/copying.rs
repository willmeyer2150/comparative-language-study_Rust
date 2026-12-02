// Shows automatic copying using i32 and explicit copying using clone().

fn main() {
    // This integer literal is inferred as i32 here.
    let original = 10;

    // i32 implements Copy, so original remains usable.
    let duplicate = original;

    // Both variables can be printed without ownership error.
    println!("{}", original);
    println!("{}", duplicate);

    // Create an owned String with an explicit String type.
    let original_name: String = String::from("Ana");
    
    // clone() creates a separate owned String.
    let duplicate_name: String = original_name.clone();

    // Both String values remain usable after cloning and can be printed.
    println!("{}", original_name);
    println!("{}", duplicate_name);
}