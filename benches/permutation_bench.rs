use bip39::Mnemonic;
use std::time::Instant;

fn is_valid_mnemonic(words: &[String]) -> bool {
    let mnemonic_str = words.join(" ");
    match Mnemonic::parse(&mnemonic_str) {
        Ok(_) => true,
        Err(_) => false,
    }
}

fn main() {
    // Test with a known valid 12-word mnemonic
    let test_words = vec![
        "abandon", "abandon", "abandon", "abandon", "abandon", "abandon",
        "abandon", "abandon", "abandon", "abandon", "abandon", "about",
    ];

    let test_words: Vec<String> = test_words.iter().map(|s| s.to_string()).collect();

    println!("Benchmarking BIP39 validation speed...\n");

    // Warm up
    for _ in 0..1000 {
        is_valid_mnemonic(&test_words);
    }

    // Benchmark validation speed
    let iterations = 100_000;
    let start = Instant::now();

    for _ in 0..iterations {
        is_valid_mnemonic(&test_words);
    }

    let elapsed = start.elapsed();
    let per_check = elapsed.as_nanos() as f64 / iterations as f64;
    let checks_per_second = 1_000_000_000.0 / per_check;

    println!("Validation Performance:");
    println!("  - Time per check: {:.2} µs", per_check / 1000.0);
    println!("  - Checks per second: {:.0}", checks_per_second);

    // Calculate time for 12! permutations
    let total_permutations = 479_001_600_u64;
    let estimated_seconds = total_permutations as f64 / checks_per_second;
    let estimated_minutes = estimated_seconds / 60.0;
    let estimated_hours = estimated_minutes / 60.0;

    println!("\nFor 12-word mnemonic (12! = {} permutations):", total_permutations);
    println!("  - Estimated time: {:.2} seconds", estimated_seconds);
    println!("  - Estimated time: {:.2} minutes", estimated_minutes);
    if estimated_hours >= 1.0 {
        println!("  - Estimated time: {:.2} hours", estimated_hours);
    }

    println!("\nNote: This is a single-threaded estimate.");
    println!("With parallel processing, time could be reduced significantly.");

    // Best and worst case scenarios
    println!("\nScenarios:");
    println!("  - Best case: Found immediately (< 1 second)");
    println!("  - Average case: Found at ~50% ({:.2} minutes)", estimated_minutes / 2.0);
    println!("  - Worst case: Last permutation ({:.2} minutes)", estimated_minutes);
}
