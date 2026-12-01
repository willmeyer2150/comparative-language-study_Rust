fn main() {
    // create variable scores and store a vector of integers in it.
    let scores = vec![72, 85, 91, 64, 88];

    let passing_scores: Vec<i32> = scores
        .iter() // visits the score in the vector
    
        .copied() // gives the next steps integer values instead of reference to the integers
    
        .filter(|score| *score >= 70) // keeps only values that pass the condition    
        /*|score| *score >= 70 is the closure: it tells filter what "passing" means. filter gives the closure
        a reference to each value, so *score accesses the integer itself. */

        .collect(); // gathers the values that passed into a new vector

    let average = passing_scores.iter().sum::<i32>() as f64 / passing_scores.len() as f64;

    // {:?} asks println! to display the vector in a debugging format.
    println!("Scores: {:?}", scores);

    println!("Passing scores: {:?}", passing_scores);

    println!("Passing average: {:?}", average);
}