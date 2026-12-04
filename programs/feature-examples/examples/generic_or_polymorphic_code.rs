
// This trait says that every SoundMaker must provide a make_sound method.
trait SoundMaker {
    fn make_sound(&self);
}

struct Dog;

// Trait implementation for Dog
impl SoundMaker for Dog {
    fn make_sound(&self) {
        println!("Woof!");
    }
}

struct Cat;

impl SoundMaker for Cat {
    fn make_sound(&self) {
        println!("Meow!");
    }
}

struct Bird;

impl SoundMaker for Bird {
    fn make_sound(&self) {
        println!("Tweet!");
    }
}

// generic function for SoundMaker
fn make_it_speak<T: SoundMaker>(animal: &T) {
    animal.make_sound();
}

fn main() {
    let dog = Dog;
    let cat = Cat;
    let bird = Bird;

    make_it_speak(&dog);
    make_it_speak(&cat);
    make_it_speak(&bird);
    
    // Trait objects with dynamic dispatch
    // Each Box<dyn SoundMaker> holds a value of a type that implements the trait.
    let animals: Vec<Box<dyn SoundMaker>> = vec![
        Box::new(Dog),
        Box::new(Cat),
        Box::new(Bird),
    ];

    for animal in animals {
        animal.make_sound();
    }
}