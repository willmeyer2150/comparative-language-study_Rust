use std::env;
use std::fs;
use std::collections::HashMap;

struct Statistics {
    total_words: usize,
    unique_words: usize,
    average_word_length: f64,
    longest_word: Option<String>,
    most_frequent_word: Option<String>,
    highest_frequency: usize,
}

fn print_report(filename: &str, statistics: &Statistics){
    println!("Text Analysis Report");
    println!("File: {}", filename);
    println!();
    println!("Total words: {}", statistics.total_words);
    println!("Unique words: {}", statistics.unique_words);
    println!("Average word length: {:.2}", statistics.average_word_length);

    match &statistics.longest_word {
        Some(word) => println!("Longest word: {}", word),
        None => println!("Longest word: none"),
    }

    match &statistics.most_frequent_word {
        Some(word) => println!(
            "Most frequent word: {} ({})",
            word, statistics.highest_frequency
        ),
        None => println!("Most frequent word: none"),
    }
}

// read_to_string() can fail so returntype is Result<String, io::Error>.
fn read_file(filename: &str) -> Result<String, std::io::Error> {
    // reads the whole file into a string.
    fs::read_to_string(filename)
}

// Tokenizes word input.
/* Closures:
    split: decide which characters separate words
    filter: keep only nonempty words
    map: convert each word to lowercase
*/
fn tokenize(text: &str) -> Vec<String> {
    // text.split(|character: char| !character.is_alphabetic())
    //     .filter(|word| !word.is_empty())
    //     .map(|word| word.to_lowercase())
    //     .collect()

    let mut words = Vec::new();
    let mut current_word = String::new();
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        if character.is_alphabetic() {
            current_word.extend(character.to_lowercase());
        } else if character == '\'' {
            let next_is_alphabetic = match characters.peek() {
                Some(next_character) => next_character.is_alphabetic(),
                None => false,
            };

            if !current_word.is_empty() && next_is_alphabetic {
                current_word.push(character);
            } else if !current_word.is_empty() {
                    words.push(std::mem::take(&mut current_word));
                }
        } else {
            if !current_word.is_empty() {
                words.push(std::mem::take(&mut current_word));
            }
        }
    }

    if !current_word.is_empty() {
        words.push(std::mem::take(&mut current_word));
    }
    words
}

// Borrows the word list instead of taking ownership by using clone on each word.
fn count_words(words: &[String]) -> HashMap<String, usize> {
    let mut frequencies = HashMap::new();

    for word in words {
        // counting operations: If the word is new, insert 0, then increment the count.
        let count = frequencies.entry(word.clone()).or_insert(0);
        *count += 1;
    }

    frequencies
}

// ============== Statistics functions ===============

// Average word length
fn average_word_length(words: &[String])-> f64 {
    if words.is_empty() {
        return 0.0;
    }

    let mut character_count: usize = 0;

    for word in words {
        character_count += word.chars().count();
    }
    character_count as f64 /  words.len() as f64
}

// Longest word
fn longest_word(words: &[String]) -> Option<&String> {
    if words.is_empty() {
        return None;
    }

    let mut longest: Option<&String> = None;
    
    for word in words {
        let should_replace = match longest {
            None => true,
            Some(current_longest) => {
                word.chars().count() > current_longest.chars().count()
            }
        };

        if should_replace {
            longest = Some(word);
        }
    }
    longest
}

// Use Option because an empty map has no most frequent word.
fn highest_frequency(
    frequencies: &HashMap<String, usize>
) -> Option<(&String, usize)> {
    // highest count first
    // alphabetically earliest word wins ties

    let mut highest: Option<(&String, usize)> = None;

    for (word,count) in frequencies {
        match highest {
            None => {
                highest = Some((word, *count));
            }

            Some((current_word, current_count))
                if *count > current_count 
                    || (*count == current_count && word < current_word) => 
            {
                highest = Some((word, *count));
            }

            _ => {
                
            }
        }
    }

    highest
}

// ============== Unit Tests ===============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_and_lowercases_words() {
        let words = tokenize("Hello, HELLO!");
        assert_eq!(words, vec!["hello", "hello"]);
    }

    #[test]
    fn ignores_punctuation_only_input() {
        let words = tokenize("!?.,");
        assert!(words.is_empty());
    }

    #[test]
    fn accept_correct_apostrophe_use() {
        let word = tokenize("can't");
        assert_eq!(word, vec!["can't"]);
    }

    #[test]
    fn rejects_leading_apostrophe() {
        assert_eq!(tokenize("'hello"), vec!["hello"]);
    }

    #[test]
    fn rejects_trailing_apostrophe() {
        assert_eq!(tokenize("hello'"), vec!["hello"]);
    }

    #[test]
    fn handles_multiple_words_with_apostrophe() {
        assert_eq!(tokenize("can't stop"), vec!["can't", "stop"]);
    }

    #[test]
    fn rejects_apostrophes_not_between_letters() {
        assert_eq!(tokenize("rock-'n'-roll"), vec!["rock", "n", "roll"]);
    }

    #[test]
    fn calculate_average_word_length() {
        let words = vec![String::from("rust"), String::from("is"),];
        assert_eq!(average_word_length(&words), 3.0);
    }

    #[test]
    fn empty_words_have_zero_average_length() {
        let words: Vec<String> = Vec::new();

        assert_eq!(average_word_length(&words), 0.0);
    }

    #[test]
    fn finds_longest_word() {
        let words = vec![String::from("rust"), String::from("language"),];
        assert_eq!(longest_word(&words), Some(&String::from("language")));
    }

    #[test]
    fn empty_words_have_no_longest_word() {
        let words: Vec<String> = Vec::new();
        assert_eq!(longest_word(&words), None);
    }

    #[test]
    fn counts_repeated_words() {
        let words = vec![
            String::from("rust"), 
            String::from("rust"), 
            String::from("safe"),
        ];

        let frequencies = count_words(&words);

        assert_eq!(frequencies.get("rust"), Some(&2));
        assert_eq!(frequencies.get("safe"), Some(&1));
    }

    #[test]
    fn finds_highest_fequency_word() {
        let words = vec![
            String::from("rust"),
            String::from("rust"),
            String::from("some"),
        ];

        let frequencies = count_words(&words);
        let result = highest_frequency(&frequencies);

        assert_eq!(
            result.map(|(word, count)| (word.as_str(), count)),
            Some(("rust", 2))
        )
    }
}

fn main() {
    // gets the command line arguments and stores them in Vec<String>
    let arguments: Vec<String> = env::args().collect();
    
    // Checks for the program name plus one file name.
    // The filename is at arguments[1]
    if arguments.len() != 2 {
        eprintln!("Usage: common-comparison <input-file>");
        std::process::exit(1);
    }

    let filename = &arguments[1];

    // match makes you handle both possiblities: Ok(contents) and Err(error).
    let contents = match read_file(filename) {
        Ok(contents) => contents,
        Err(error) => {
            eprintln!("Could not read '{}': {}", filename, error);
            std::process::exit(1);
        }
    };

    println!(
        // contents.chars().count() counts Unicode characters.
        "Read {} characters from '{}'.",
        contents.chars().count(), 
        filename
    );

    // tokenize words from input
    let words = tokenize(&contents);

    // count word frequencies
    let frequencies = count_words(&words);

    // most frequent word
    let most_frequent = highest_frequency(&frequencies);

    let (most_frequent_word, highest_frequency) = match most_frequent {
        Some((word, count)) => (Some(word.clone()), count),
        None => (None, 0),
    };

    // Print full statistics report
    let statistics = Statistics {
        total_words: words.len(),
        unique_words: frequencies.len(),
        average_word_length: average_word_length(&words),
        longest_word: longest_word(&words).cloned(), // must be converted into an owned String
        most_frequent_word,
        highest_frequency,
    };

    print_report(filename, &statistics);
}
