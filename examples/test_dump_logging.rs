use tokio::sync::mpsc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    println!("Testing dump save notification system...\n");

    // Create channel for dump save notifications
    let (dump_tx, mut dump_rx) = mpsc::unbounded_channel();

    // Simulate periodic dump saves
    let writer = tokio::spawn(async move {
        for i in 1..=5 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let count = i * 1000;
            let path = format!("/Users/test/dump_{}.json", i);
            println!("[Writer] Saving dump: {} combinations → {}", count, path);

            // Send notification
            if dump_tx.send((count, path)).is_err() {
                println!("[Writer] Channel closed");
                break;
            }
        }
        println!("[Writer] Finished");
    });

    // Simulate UI receiving notifications
    let receiver = tokio::spawn(async move {
        while let Some((count, path)) = dump_rx.recv().await {
            println!("[UI] 💾 Dump saved: {} combinations → {}", count, path);
        }
        println!("[UI] Channel closed");
    });

    // Wait for both tasks
    let _ = tokio::join!(writer, receiver);

    println!("\n✓ Test completed successfully!");
}
