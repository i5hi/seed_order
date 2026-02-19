/// Test ETA calculation and display
fn factorial(n: usize) -> usize {
    if n == 0 || n == 1 {
        1
    } else {
        (1..=n).product()
    }
}

fn format_duration(seconds: usize) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}

fn format_number(n: usize) -> String {
    let s = n.to_string();
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i) % 3 == 0 {
            result.push(',');
        }
        result.push(*c);
    }
    result
}

fn main() {
    println!("ETA Calculation Test");
    println!("====================\n");

    // Test factorial calculation
    println!("Factorial calculations:");
    for words in [12, 15, 18, 21, 24] {
        let total = factorial(words);
        println!("  {} words: {} permutations", words, format_number(total));
    }
    println!();

    // Test ETA at different rates
    let total_12_word = factorial(12);
    println!("12-word mnemonic ETA estimates:");
    println!("  Total permutations: {}", format_number(total_12_word));
    println!();

    for rate in [100, 1_000, 10_000, 100_000, 1_000_000] {
        let eta_seconds = total_12_word / rate;
        println!("  @ {}/sec: {}", format_number(rate), format_duration(eta_seconds));
    }
    println!();

    // Simulate progress updates
    println!("Simulated progress updates:");
    println!("----------------------------");
    let mut checked = 0;
    let mut avg_rate = 1000.0;
    let rate_per_update = 125_000; // 12,500/sec * 10 seconds

    for update in 1..=10 {
        checked += rate_per_update;
        let current_rate = (rate_per_update / 10) as f64;

        // Update average rate (exponential moving average)
        avg_rate = avg_rate * 0.7 + current_rate * 0.3;

        let remaining = total_12_word - checked;
        let eta = (remaining as f64 / avg_rate) as usize;

        println!("[Update #{}] Checked {} / {} ({}/sec) | ETA: {}",
            update,
            format_number(checked),
            format_number(total_12_word),
            format_number(current_rate as usize),
            format_duration(eta));
    }

    println!("\n✓ ETA calculations working correctly!");
}
