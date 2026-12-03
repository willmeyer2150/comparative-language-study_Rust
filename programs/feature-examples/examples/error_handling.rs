// Option to represent whether item_name value exists.
fn find_price(item_name: &str) -> Option<i32> {

    if item_name == "apples" {
        Some(450)
    } else {
        None
    }
    
}

fn parse_quantity(input: &str) -> Result<i32, std::num::ParseIntError> {
    input.parse::<i32>()
}

fn require_inventory(inventory: &[String]) {
    if inventory.is_empty() {
        panic!("Inventory must contain at least one item.");
    }
}

fn main() {
    let inventory = vec![String::from("apples")];
    
    // Uncomment this line to confirm panic behavior.
    // let inventory: Vec<String> = vec![];
    require_inventory(&inventory);

    match find_price("apples") {
        Some(price) => println!("Price: {price}"),
        None => println!("Item not found"),
    }

    match find_price("bananas") {
        Some(price) => println!("Price: {price}"),
        None => println!("Item not found"),
    }

    match parse_quantity("3") {
        Ok(quantity) => println!("Quantity: {quantity}"),
        Err(error) => println!("Invalid quantity: {error}"),
    }

    match parse_quantity("many") {
        Ok(quantity) => println!("Quantity: {quantity}"),
        Err(error) => println!("Invalid quantity: {error}"),
    }
}