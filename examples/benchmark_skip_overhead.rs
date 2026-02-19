/// Benchmark: HashSet lookup vs fingerprint calculation
use std::collections::HashSet;
use std::time::Instant;
use bip39::Mnemonic;
use bitcoin::bip32::Xpriv;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;

fn get_fingerprint(words: &[String]) -> Option<String> {
    let mnemonic_str = words.join(" ");
    let mnemonic = Mnemonic::parse(&mnemonic_str).ok()?;
    let seed = mnemonic.to_seed("");
    let secp = Secp256k1::new();
    let xpriv = Xpriv::new_master(Network::Bitcoin, &seed).ok()?;
    let fingerprint = xpriv.fingerprint(&secp);
    Some(format!("{:x}", fingerprint))
}

fn main() {
    println!("Benchmarking Skip Overhead vs Fingerprint Calculation");
    println!("======================================================\n");

    // Test words
    let words: Vec<String> = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
        .split_whitespace()
        .map(String::from)
        .collect();

    // Create a HashSet with 1 million entries
    let mut tried = HashSet::new();
    println!("Creating HashSet with 1,000,000 entries...");
    for i in 0..1_000_000 {
        tried.insert(format!("dummy combination {}", i));
    }
    println!("✓ HashSet created\n");

    // Test 1: HashSet lookup time
    println!("Test 1: HashSet Lookup Performance");
    println!("-----------------------------------");
    let combo_key = words.join(" ");
    let iterations = 100_000;

    let start = Instant::now();
    for _ in 0..iterations {
        let _ = tried.contains(&combo_key);
    }
    let lookup_time = start.elapsed();
    println!("HashSet lookups: {} iterations in {:?}", iterations, lookup_time);
    println!("Average per lookup: {:?}\n", lookup_time / iterations);

    // Test 2: Fingerprint calculation time
    println!("Test 2: Fingerprint Calculation Performance");
    println!("--------------------------------------------");
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = get_fingerprint(&words);
    }
    let fingerprint_time = start.elapsed();
    println!("Fingerprint calculations: 1,000 iterations in {:?}", fingerprint_time);
    println!("Average per calculation: {:?}\n", fingerprint_time / 1000);

    // Test 3: Combined overhead (realistic scenario)
    println!("Test 3: Combined Operation (Skip Check + Fingerprint)");
    println!("------------------------------------------------------");
    let start = Instant::now();
    let mut skip_count = 0;
    let mut calc_count = 0;

    for i in 0..10000 {
        let test_combo = if i % 100 == 0 {
            // 1% hit rate (should skip)
            format!("dummy combination {}", i / 100)
        } else {
            // 99% miss rate (need to calculate)
            words.join(" ")
        };

        if tried.contains(&test_combo) {
            skip_count += 1;
        } else {
            let _ = get_fingerprint(&words);
            calc_count += 1;
        }
    }
    let combined_time = start.elapsed();
    println!("Combined: 10,000 operations in {:?}", combined_time);
    println!("  - Skipped: {}", skip_count);
    println!("  - Calculated: {}", calc_count);
    println!("Average per operation: {:?}\n", combined_time / 10000);

    // Analysis
    println!("Analysis");
    println!("--------");
    let lookup_avg_ns = lookup_time.as_nanos() / iterations as u128;
    let fingerprint_avg_ns = fingerprint_time.as_nanos() / 1000;

    println!("HashSet lookup: ~{} ns", lookup_avg_ns);
    println!("Fingerprint calc: ~{} ns", fingerprint_avg_ns);
    println!("Ratio: Fingerprint is {}x slower than lookup",
        fingerprint_avg_ns / lookup_avg_ns.max(1));

    println!("\nConclusion:");
    if fingerprint_avg_ns > lookup_avg_ns * 100 {
        println!("✓ Skip check is WORTH IT - saves significant time");
        println!("  Even with overhead, skipping is ~{}x faster",
            fingerprint_avg_ns / lookup_avg_ns.max(1));
    } else if fingerprint_avg_ns > lookup_avg_ns * 10 {
        println!("~ Skip check is MARGINALLY USEFUL");
        println!("  Only helps if many combinations are skipped");
    } else {
        println!("✗ Skip check overhead NOT WORTH IT");
        println!("  Better to just calculate fingerprint directly");
    }

    // Memory analysis
    println!("\nMemory Overhead:");
    let bytes_per_entry = std::mem::size_of::<String>() + 100; // rough estimate
    let total_mb = (tried.len() * bytes_per_entry) / 1_000_000;
    println!("HashSet with 1M entries: ~{} MB", total_mb);
    println!("For 12-word search (479M max): ~{} GB maximum", total_mb * 479);
}
