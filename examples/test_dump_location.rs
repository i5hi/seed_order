/// Test where dump file will be saved
use std::path::PathBuf;

fn get_dump_file_path() -> PathBuf {
    // Try to use home directory first, fall back to temp directory
    if let Some(home_dir) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
    {
        PathBuf::from(home_dir).join("mnemonic_search_dump.json")
    } else if let Ok(temp_dir) = std::env::temp_dir().canonicalize() {
        temp_dir.join("mnemonic_search_dump.json")
    } else {
        // Last resort: current directory
        PathBuf::from("mnemonic_search_dump.json")
    }
}

fn main() {
    println!("Dump File Location Test");
    println!("========================\n");

    let dump_path = get_dump_file_path();

    println!("Dump file will be saved to:");
    println!("  {}\n", dump_path.display());

    // Check if directory exists and is writable
    if let Some(parent) = dump_path.parent() {
        if parent.exists() {
            println!("✓ Directory exists");

            // Test write permissions by attempting to create a test file
            let test_file = parent.join(".test_write_permissions");
            match std::fs::write(&test_file, "test") {
                Ok(_) => {
                    println!("✓ Directory is writable");
                    let _ = std::fs::remove_file(test_file);
                }
                Err(e) => {
                    println!("✗ Directory is NOT writable: {}", e);
                }
            }
        } else {
            println!("✗ Directory does not exist");
        }
    }

    println!("\nPlatform details:");
    println!("  HOME: {:?}", std::env::var_os("HOME"));
    println!("  USERPROFILE: {:?}", std::env::var_os("USERPROFILE"));
    println!("  TEMP: {:?}", std::env::temp_dir());
}
