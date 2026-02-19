/// Test edge cases to ensure the app doesn't crash
use bip39::Mnemonic;
use bitcoin::bip32::Xpriv;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;

fn get_fingerprint_safe(words: &[String]) -> Option<String> {
    if words.is_empty() {
        return None;
    }

    let mnemonic_str = words.join(" ");

    if mnemonic_str.is_empty() || mnemonic_str.len() > 10000 {
        return None;
    }

    let mnemonic = match Mnemonic::parse(&mnemonic_str) {
        Ok(m) => m,
        Err(_) => return None,
    };

    let seed = mnemonic.to_seed("");

    if seed.len() != 64 {
        return None;
    }

    let secp = Secp256k1::new();

    let xpriv = match Xpriv::new_master(Network::Bitcoin, &seed) {
        Ok(x) => x,
        Err(_) => return None,
    };

    let fingerprint = xpriv.fingerprint(&secp);
    Some(format!("{:x}", fingerprint))
}

fn main() {
    println!("Testing Edge Cases");
    println!("==================\n");

    // Test 1: Empty words
    println!("Test 1: Empty words");
    let result = get_fingerprint_safe(&[]);
    println!("Result: {:?} ✓\n", result);

    // Test 2: Invalid words
    println!("Test 2: Invalid words");
    let invalid_words: Vec<String> = vec!["invalid".to_string(), "words".to_string(), "here".to_string()];
    let result = get_fingerprint_safe(&invalid_words);
    println!("Result: {:?} ✓\n", result);

    // Test 3: Valid mnemonic
    println!("Test 3: Valid mnemonic");
    let valid_words: Vec<String> = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
        .split_whitespace()
        .map(String::from)
        .collect();
    let result = get_fingerprint_safe(&valid_words);
    println!("Result: {:?} ✓\n", result);

    // Test 4: Incomplete mnemonic
    println!("Test 4: Incomplete mnemonic");
    let incomplete_words: Vec<String> = "abandon abandon abandon"
        .split_whitespace()
        .map(String::from)
        .collect();
    let result = get_fingerprint_safe(&incomplete_words);
    println!("Result: {:?} ✓\n", result);

    // Test 5: Wrong word count but valid checksum
    println!("Test 5: Testing with 24-word mnemonic");
    let words_24: Vec<String> = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art"
        .split_whitespace()
        .map(String::from)
        .collect();
    let result = get_fingerprint_safe(&words_24);
    println!("Result: {:?} ✓\n", result);

    println!("All edge case tests passed! App should handle these gracefully without crashing.");
}
