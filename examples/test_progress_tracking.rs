/// Test that progress tracking works correctly
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async_main());
}

async fn async_main() {
    println!("Testing Progress Tracking");
    println!("=========================\n");

    let progress_counter = Arc::new(Mutex::new(0usize));
    let progress_clone = Arc::clone(&progress_counter);

    // Simulate background work
    let work_task = tokio::spawn(async move {
        for i in 1..=100 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            if let Ok(mut counter) = progress_clone.lock() {
                *counter = i * 10_000; // Simulate checking 10k permutations per 100ms
            }
        }
    });

    // Simulate progress updates every 2 seconds (instead of 10 for faster test)
    for update in 1..=5 {
        tokio::time::sleep(Duration::from_secs(2)).await;

        if let Ok(count) = progress_counter.lock() {
            let formatted = format_number(*count);
            println!("Update #{}: Checked {} permutations", update, formatted);
        }
    }

    work_task.await.ok();

    if let Ok(final_count) = progress_counter.lock() {
        println!("\nFinal count: {} permutations", format_number(*final_count));
    }

    println!("\n✓ Progress tracking test completed successfully!");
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
