// Imports Rust's single threaded reference counting smart pointer
use std::rc::Rc;

// Defines the possible shapes of a linked list
#[allow(dead_code)]
enum List {
    // End of the list
    Nil,
    
    // Stores an integer and a reference counted pointer to the rest of the list.
    Cons(i32, Rc<List>),
}

// Brings the enum variants into scope so we can write
// Cons and Nill instead of List::Cons and List::Nil
use List::{Cons, Nil};

fn main() {
    // Creates the shared list. The Rc pointer stored in a is the first owner.
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));

    // At this point, only a owns the list beginning with 5.
    println!("after creating a: {}", Rc::strong_count(&a));

    // Creates a new list beginning with 3.
    // Rc::clone does not copy the shared list. It creates another owner of the list
    // beginning with 5.
    let _b = Cons(3, Rc::clone(&a));

    // There are now two owners of the shared list:
    // a and the tail of _b
    println!("after creating b: {}", Rc::strong_count(&a));

    {
        // Creates another list beginning with 4.
        // Its tail also shares the list beginning with 5.
        let _c = Cons(4, Rc::clone(&a));

        // There are now three owners of the shared list.
        println!("after creating c: {}", Rc::strong_count(&a));
    } // _c goes out of scope here so its Rc pointer is dropped.

    // The reference count decreases because _c no longer owns the shared list.
    println!("after c is dropped: {}", Rc::strong_count(&a));
}