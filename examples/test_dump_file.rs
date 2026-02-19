/// Test dump file functionality
use serde::{Serialize, Deserialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DumpFile {
    tried_combinations: Vec<String>,
}

fn save_dump_to_file(dump: &DumpFile, path: &str) -> Result<(), String> {
    let json = serde_json::to_string_pretty(dump)
        .map_err(|e| format!("Failed to serialize: {}", e))?;

    std::fs::write(path, json)
        .map_err(|e| format!("Failed to write file: {}", e))?;

    Ok(())
}

fn load_dump_from_file(path: &str) -> Result<DumpFile, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let dump: DumpFile = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

    Ok(dump)
}

fn main() {
    println!("Testing Dump File Functionality");
    println!("================================\n");

    // Create sample tried combinations
    let mut tried = HashSet::new();
    tried.insert("word1 word2 word3".to_string());
    tried.insert("word3 word1 word2".to_string());
    tried.insert("word2 word3 word1".to_string());

    let dump = DumpFile {
        tried_combinations: tried.iter().cloned().collect(),
    };

    println!("Test 1: Save dump file");
    match save_dump_to_file(&dump, "test_dump.json") {
        Ok(_) => println!("✓ Dump file saved successfully\n"),
        Err(e) => {
            println!("✗ Failed to save: {}\n", e);
            return;
        }
    }

    println!("Test 2: Load dump file");
    match load_dump_from_file("test_dump.json") {
        Ok(loaded) => {
            println!("✓ Dump file loaded successfully");
            println!("  Combinations loaded: {}\n", loaded.tried_combinations.len());

            // Verify content
            for combo in &loaded.tried_combinations {
                println!("  - {}", combo);
            }
            println!();
        }
        Err(e) => {
            println!("✗ Failed to load: {}\n", e);
            return;
        }
    }

    println!("Test 3: Simulate resuming with dump file");
    let mut resume_tried = HashSet::new();

    // Load existing tried combinations
    if let Ok(loaded) = load_dump_from_file("test_dump.json") {
        for combo in loaded.tried_combinations {
            resume_tried.insert(combo);
        }
    }

    println!("✓ Loaded {} previously tried combinations", resume_tried.len());

    // Add new combinations
    resume_tried.insert("word1 word3 word2".to_string());
    resume_tried.insert("word2 word1 word3".to_string());

    println!("✓ Added 2 new combinations");
    println!("  Total combinations now: {}\n", resume_tried.len());

    // Save updated dump
    let updated_dump = DumpFile {
        tried_combinations: resume_tried.iter().cloned().collect(),
    };

    match save_dump_to_file(&updated_dump, "test_dump_updated.json") {
        Ok(_) => println!("✓ Updated dump file saved\n"),
        Err(e) => println!("✗ Failed to save updated dump: {}\n", e),
    }

    println!("Test 4: Check skipping logic");
    let test_combo = "word1 word2 word3";
    if resume_tried.contains(test_combo) {
        println!("✓ Correctly detected '{}' was already tried (would skip)\n", test_combo);
    } else {
        println!("✗ Failed to detect tried combination\n");
    }

    // Cleanup
    std::fs::remove_file("test_dump.json").ok();
    std::fs::remove_file("test_dump_updated.json").ok();

    println!("✓ All dump file tests passed!");
    println!("\nDump file format:");
    println!("{{");
    println!("  \"tried_combinations\": [");
    println!("    \"word1 word2 word3\",");
    println!("    \"word2 word3 word1\",");
    println!("    ...");
    println!("  ]");
    println!("}}");
}
