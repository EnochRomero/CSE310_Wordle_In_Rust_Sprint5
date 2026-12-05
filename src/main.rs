use std::io::{self, Write};

const MAX_ATTEMPTS: usize = 6;
const WORD_LENGTH: usize = 5;
const VALID_WORDS: &str = include_str!("words.txt");

#[derive(Clone, Copy)]
enum LetterResult {
    Correct,
    Misplaced,
    Absent,
}

fn main() {
    let secret_word = String::from("crane");

    let mut attempts = 0;
    let mut previous_guesses: Vec<String> = Vec::new();
    let mut won = false;

    println!("=== Rust Word Guess ===");
    println!("Guess the five-letter word in {MAX_ATTEMPTS} attempts.");
    println!("G = correct spot, Y = wrong spot, X = not in the word");

    while attempts < MAX_ATTEMPTS && !won {
        println!("\nAttempt {}/{}", attempts + 1, MAX_ATTEMPTS);
        let guess = read_guess(VALID_WORDS);

        let results = check_guess(&secret_word, &guess);
        display_result(&guess, &results);

        previous_guesses.push(guess);
        attempts += 1;
        won = is_winner(&results);
    }

    if won {
        println!("\nYou won in {attempts} attempt(s)!");
    } else {
        println!("\nGame over! The word was {secret_word}.");
    }

    println!("Guesses played: {}", previous_guesses.len());
}

fn read_guess(valid_words: &str) -> String {
    loop {
        print!("Enter a five-letter word: ");
        io::stdout().flush().expect("Could not flush output");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Could not read input");

        let guess = input.trim().to_lowercase();

        if guess.len() != WORD_LENGTH {
            println!("Your guess must contain exactly five letters.");
            continue;
        }

        if valid_words.lines().any(|word| word == guess) {
            return guess;
        }

        println!("That word is not in the game's word list.");
    }
}

fn check_guess(secret: &str, guess: &str) -> Vec<LetterResult> {
    let secret_letters: Vec<char> = secret.chars().collect();
    let guess_letters: Vec<char> = guess.chars().collect();
    let mut results = vec![LetterResult::Absent; WORD_LENGTH];
    let mut remaining_secret: Vec<char> = Vec::new();

    for index in 0..WORD_LENGTH {
        if guess_letters[index] == secret_letters[index] {
            results[index] = LetterResult::Correct;
        } else {
            remaining_secret.push(secret_letters[index]);
        }
    }

    for index in 0..WORD_LENGTH {
        if matches!(results[index], LetterResult::Correct) {
            continue;
        }

        if let Some(found_index) = remaining_secret
            .iter()
            .position(|letter| *letter == guess_letters[index])
        {
            results[index] = LetterResult::Misplaced;
            remaining_secret.remove(found_index);
        }
    }

    results
}

fn display_result(guess: &str, results: &[LetterResult]) {
    print!("Result: ");

    for (letter, result) in guess.chars().zip(results.iter()) {
        let symbol = match result {
            LetterResult::Correct => 'G',
            LetterResult::Misplaced => 'Y',
            LetterResult::Absent => 'X',
        };
        print!("{letter}{symbol} ");
    }

    println!();
}

fn is_winner(results: &[LetterResult]) -> bool {
    results
        .iter()
        .all(|result| matches!(result, LetterResult::Correct))
}
