/* This program covers user-defined datatypes including a struct, 
fields that define it and an impl method.*/

// House is a user-defined type storing square footage and selling price.
struct House {
    square_feet: i32,
    selling_price: i32,
}

// Implementation block containing methods for House.
impl House {
    // Calculates the price per square foot by converting both integers to f32.
    // &self means the method borrows the current House so it can read its fields without taking ownership
    fn price_per_square_foot(&self) -> f32 {
        // Convert the integer fields to f32 so division produces a decimal result.
        self.selling_price as f32 / self.square_feet as f32
    }
}

fn main() {
    // mut makes the small_house binding mutable so its fields can be changed.
    let mut small_house = House {
        square_feet: 1800,
        selling_price: 450000,
    };

    // Reassign the selling price.
    small_house.selling_price = 425000;

    // Output the house's square footage
    println!("{}", small_house.square_feet);
    
    // Output the house's selling price
    println!("{}", small_house.selling_price);

    // Output the price per square foot by calling the House method.
    println!("{}", small_house.price_per_square_foot());
}
