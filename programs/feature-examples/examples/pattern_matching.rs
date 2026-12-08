fn main() {
    // most basic pattern
    let x = 5;

    // pattern to destructure a tuple
    let (y, z) = (1, 2);

    println!("{}", x + y);
    println!("{}", z);

    // conditional expressions

    let favorite_cookie: Option<&str> = None;
    let is_Friday = true;
    let age: Result<u8, _> = "49".parse();

    // Pattern matching: checks whether the value is Some.
    if let Some(cookie) = favorite_cookie {
        println!("You get an oatmeal-raisin cookie");
    } else if is_Friday {
        println!("Friday is chocolate-chip day!");
    } else if let Ok(age) = age {
        // checks whether the Result is Ok and extracts the age.
        if age > 40 {
            println!("You can have any cookie you want!");
        } else {
            println!("Follow the rules!");
        }
    } else {
        println!("I guess there are no more cookies");
    }
}
