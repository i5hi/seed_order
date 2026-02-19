use iced::{
    widget::{button, column, container, row, scrollable, text, text_input, Space},
    Element, Length, Task,
    alignment,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::collections::HashSet;
use std::path::PathBuf;
use bitcoin::bip32::Xpriv;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::Network;
use serde::{Serialize, Deserialize};

use std::process::{Child, Command};
use tokio::sync::mpsc;

// Platform-specific sleep prevention using caffeinate (macOS) or similar tools
#[cfg(target_os = "macos")]
fn prevent_sleep() -> Option<Child> {
    match Command::new("caffeinate")
        .arg("-d") // Prevent display sleep
        .arg("-i") // Prevent idle sleep
        .spawn()
    {
        Ok(child) => {
            println!("✓ Sleep prevention enabled (caffeinate running)");
            Some(child)
        }
        Err(e) => {
            println!("⚠️  Failed to start caffeinate: {}", e);
            println!("⚠️  Please disable sleep manually in system settings");
            None
        }
    }
}

#[cfg(target_os = "macos")]
fn allow_sleep(mut child: Child) {
    match child.kill() {
        Ok(_) => println!("✓ Sleep prevention disabled"),
        Err(e) => eprintln!("Failed to stop caffeinate: {}", e),
    }
}

#[cfg(target_os = "linux")]
fn prevent_sleep() -> Option<Child> {
    // Try systemd-inhibit on Linux
    match Command::new("systemd-inhibit")
        .arg("--what=idle:sleep")
        .arg("--who=mnemonic-search")
        .arg("--why=Bitcoin mnemonic search in progress")
        .arg("sleep")
        .arg("infinity")
        .spawn()
    {
        Ok(child) => {
            println!("✓ Sleep prevention enabled (systemd-inhibit running)");
            Some(child)
        }
        Err(_) => {
            println!("⚠️  Sleep prevention not available");
            println!("⚠️  Please disable sleep manually in system settings");
            None
        }
    }
}

#[cfg(target_os = "linux")]
fn allow_sleep(mut child: Child) {
    match child.kill() {
        Ok(_) => println!("✓ Sleep prevention disabled"),
        Err(e) => eprintln!("Failed to stop systemd-inhibit: {}", e),
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn prevent_sleep() -> Option<Child> {
    println!("⚠️  Sleep prevention not implemented for this platform");
    println!("⚠️  Please disable sleep manually in system settings");
    None
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn allow_sleep(_: Child) {}

fn main() -> iced::Result {
    iced::application("Bitcoin Mnemonic Order Finder", SeedOrder::update, SeedOrder::view)
        .run_with(SeedOrder::new)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DumpFile {
    tried_combinations: Vec<String>,
}

#[derive(Default)]
struct SeedOrder {
    words_input: String,
    fingerprint_input: String,
    words: Vec<String>,
    status: String,
    found_order: Option<Vec<String>>,
    is_searching: bool,
    progress_counter: Arc<Mutex<usize>>,
    current_progress: usize,
    logs: Vec<String>,
    tried_combinations: Arc<Mutex<HashSet<String>>>,
    dump_file_path: Option<PathBuf>,
    total_permutations: usize,
    average_rate: f64,
    eta_seconds: usize,
    sleep_process: Option<Child>,
    initial_skipped_count: usize,
    is_importing_dump: bool,
}

#[derive(Debug, Clone)]
enum Message {
    WordsInputChanged(String),
    FingerprintInputChanged(String),
    FindOrder,
    SearchComplete(Option<Vec<String>>),
    ClearLogs,
    UpdateProgress,
    ImportDump,
    DumpImported(Result<usize, String>),
    DumpSaved(usize, String),
}

impl SeedOrder {
    fn new() -> (Self, Task<Message>) {
        (Self::default(), Task::none())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WordsInputChanged(value) => {
                self.words_input = value;
                Task::none()
            }
            Message::FingerprintInputChanged(value) => {
                self.fingerprint_input = value;
                Task::none()
            }
            Message::FindOrder => {
                // Parse and validate words
                let input = self.words_input.trim();
                if input.is_empty() {
                    self.status = "Please enter mnemonic words".to_string();
                    return Task::none();
                }

                // Split by whitespace and filter empty strings
                self.words = input
                    .split_whitespace()
                    .map(|w| w.to_lowercase())
                    .filter(|w| !w.is_empty())
                    .collect();

                let word_count = self.words.len();
                if word_count == 0 {
                    self.status = "No valid words found".to_string();
                    return Task::none();
                } else if word_count != 12 && word_count != 15 && word_count != 18 && word_count != 21 && word_count != 24 {
                    self.status = format!(
                        "Invalid word count: {}. Must be 12, 15, 18, 21, or 24 words",
                        word_count
                    );
                    return Task::none();
                }

                let fingerprint = self.fingerprint_input.trim().to_lowercase();
                if fingerprint.is_empty() {
                    self.status = "Please enter a fingerprint".to_string();
                    return Task::none();
                }

                // Validate fingerprint format (should be 8 hex characters)
                if fingerprint.len() != 8 || !fingerprint.chars().all(|c| c.is_ascii_hexdigit()) {
                    self.status = "Fingerprint must be 8 hexadecimal characters (e.g., a1b2c3d4)".to_string();
                    return Task::none();
                }

                let word_count = self.words.len();
                if word_count > 12 {
                    self.status = format!(
                        "Too many words ({}). Bruteforcing is only feasible for 12 words or less.",
                        word_count
                    );
                    return Task::none();
                }

                if word_count == 0 {
                    self.status = "No words to search".to_string();
                    return Task::none();
                }

                self.is_searching = true;
                self.status = format!("Searching through permutations for fingerprint {}...", fingerprint);
                self.found_order = None;
                self.current_progress = 0;
                self.average_rate = 1000.0; // Initial estimate: 1000 orders/second

                // Prevent computer from sleeping
                self.sleep_process = prevent_sleep();

                // Calculate total permutations (factorial)
                self.total_permutations = factorial(word_count);

                // Initial ETA estimate based on 1000/sec
                self.eta_seconds = self.total_permutations / 1000;

                // Insert at beginning to show latest on top
                let skipped = if let Ok(tried) = self.tried_combinations.lock() {
                    tried.len()
                } else {
                    0
                };

                // Store the initial skipped count (from dump file)
                self.initial_skipped_count = skipped;

                if skipped > 0 {
                    self.logs.insert(0, format!("[{}] Resuming search (skipping {} already tried combinations)",
                        format_timestamp(), format_number(skipped)));
                } else {
                    self.logs.insert(0, format!("[{}] Search started", format_timestamp()));
                }

                // Log start message with total permutations
                self.logs.insert(0, format!("[{}] Starting search with {} total permutations",
                    format_timestamp(),
                    format_number(self.total_permutations)));

                // Log sleep prevention status
                if self.sleep_process.is_some() {
                    self.logs.insert(0, format!("[{}] Sleep prevention enabled - Keep your laptop plugged in",
                        format_timestamp()));
                }

                // Reset progress counter
                self.progress_counter = Arc::new(Mutex::new(0));

                let words = self.words.clone();
                let target_fingerprint = fingerprint.clone();
                let progress_counter = Arc::clone(&self.progress_counter);
                let tried_combinations = Arc::clone(&self.tried_combinations);

                // Set dump file path to home directory or temp directory
                let dump_file_path = get_dump_file_path();
                self.dump_file_path = Some(dump_file_path.clone());
                let dump_path = Some(dump_file_path);

                // Create channel for dump save notifications
                let (dump_tx, dump_rx) = mpsc::unbounded_channel();

                // Start task to receive dump notifications and convert to stream
                let dump_stream = futures::stream::unfold(dump_rx, |mut rx| async move {
                    rx.recv().await.map(|(count, path)| {
                        (Message::DumpSaved(count, path), rx)
                    })
                });
                let dump_task = Task::run(dump_stream, |msg| msg);

                // Start the search task
                let search_task = Task::perform(
                    async move {
                        find_matching_order(
                            words,
                            target_fingerprint,
                            progress_counter,
                            tried_combinations,
                            dump_path,
                            dump_tx
                        ).await
                    },
                    |result| Message::SearchComplete(result),
                );

                // Start the progress update task
                let progress_task = Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_secs(10)).await;
                    },
                    |_| Message::UpdateProgress,
                );

                Task::batch(vec![dump_task, search_task, progress_task])
            }
            Message::UpdateProgress => {
                if self.is_searching {
                    // Read current progress
                    if let Ok(count) = self.progress_counter.lock() {
                        let new_count = *count;
                        if new_count > self.current_progress {
                            let rate = ((new_count - self.current_progress) / 10) as f64; // per second

                            // Update average rate (exponential moving average)
                            if rate > 0.0 {
                                self.average_rate = self.average_rate * 0.7 + rate * 0.3;
                            }

                            // Calculate remaining permutations and ETA (including initial skipped)
                            let total_checked = new_count + self.initial_skipped_count;
                            let remaining = if self.total_permutations > total_checked {
                                self.total_permutations - total_checked
                            } else {
                                0
                            };

                            self.eta_seconds = if self.average_rate > 0.0 {
                                (remaining as f64 / self.average_rate) as usize
                            } else {
                                0
                            };

                            // Insert at beginning to show latest on top
                            self.logs.insert(0, format!(
                                "[{}] Checked {} permutations ({}/sec, {} skipped)",
                                format_timestamp(),
                                format_number(new_count),
                                format_number(rate as usize),
                                format_number(self.initial_skipped_count)
                            ));
                            self.current_progress = new_count;

                            // Keep only last 50 log entries
                            if self.logs.len() > 50 {
                                self.logs.truncate(50);
                            }
                        }
                    }

                    // Schedule next update
                    return Task::perform(
                        async {
                            tokio::time::sleep(Duration::from_secs(10)).await;
                        },
                        |_| Message::UpdateProgress,
                    );
                }
                Task::none()
            }
            Message::SearchComplete(result) => {
                self.is_searching = false;

                // Allow computer to sleep again
                if let Some(process) = self.sleep_process.take() {
                    allow_sleep(process);
                }

                // Final progress update
                if let Ok(count) = self.progress_counter.lock() {
                    self.current_progress = *count;
                }

                if let Some(order) = result {
                    self.status = "✓ Found matching order! (shown below)".to_string();
                    // Insert at beginning to show latest on top
                    self.logs.insert(0, format!("[{}] ✓ Match found after {} permutations!",
                        format_timestamp(),
                        format_number(self.current_progress)));
                    self.found_order = Some(order);
                } else {
                    self.status = "✗ No matching order found. Check your words and fingerprint.".to_string();
                    // Insert at beginning to show latest on top
                    self.logs.insert(0, format!("[{}] ✗ Search completed. No match found.", format_timestamp()));
                }
                Task::none()
            }
            Message::ImportDump => {
                self.is_importing_dump = true;
                Task::perform(
                    async {
                        import_dump_file().await
                    },
                    Message::DumpImported,
                )
            }
            Message::DumpImported(result) => {
                self.is_importing_dump = false;
                match result {
                    Ok(count) => {
                        let dump_path = get_dump_file_path();
                        if let Ok(dump) = load_dump_from_file(dump_path.to_str().unwrap_or("mnemonic_search_dump.json")) {
                            if let Ok(mut tried) = self.tried_combinations.lock() {
                                for combo in dump.tried_combinations {
                                    tried.insert(combo);
                                }
                            }
                        }
                        self.logs.insert(0, format!("[{}] ✓ Imported {} tried combinations from {}",
                            format_timestamp(), format_number(count), dump_path.display()));
                        self.status = format!("✓ Imported dump file with {} combinations", format_number(count));
                    }
                    Err(e) => {
                        self.logs.insert(0, format!("[{}] ✗ Failed to import dump file: {}", format_timestamp(), e));
                        self.status = format!("✗ Import failed: {}", e);
                    }
                }
                Task::none()
            }
            Message::ClearLogs => {
                self.logs.clear();
                Task::none()
            }
            Message::DumpSaved(count, path) => {
                self.logs.insert(0, format!(
                    "[{}] 💾 Dump saved: {} combinations → {}",
                    format_timestamp(),
                    format_number(count),
                    path
                ));
                // Keep only last 50 log entries
                if self.logs.len() > 50 {
                    self.logs.truncate(50);
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let title = text("Bitcoin Mnemonic Order Finder")
            .size(24)
            .width(Length::Fill);

        let subtitle = text("Enter all your mnemonic words at once (space-separated) and the master key fingerprint. The tool will find the correct order.")
            .size(14)
            .width(Length::Fill);

        let words_input = column![
            text("Mnemonic Words (space-separated):"),
            text_input("Enter all words separated by spaces...", &self.words_input)
                .on_input(Message::WordsInputChanged)
                .padding(8)
                .width(Length::Fill),
        ]
        .spacing(3);

        let fingerprint_input = column![
            text("Master Key Fingerprint (8 hex characters):"),
            text_input("e.g., a1b2c3d4", &self.fingerprint_input)
                .on_input(Message::FingerprintInputChanged)
                .padding(8)
                .width(Length::Fill),
        ]
        .spacing(3);

        let words_display: Element<Message> = if self.words.is_empty() {
            text("").into()
        } else {
            column![
                text(format!("Words ({}): {}", self.words.len(), self.words.join(", "))),
            ]
            .spacing(5)
            .into()
        };

        // Dump file button - disabled during search or import
        let dump_button = button("Import Dump File")
            .on_press_maybe(if self.is_searching || self.is_importing_dump {
                None
            } else {
                Some(Message::ImportDump)
            })
            .padding(8);

        let button_row = button("Find Correct Order")
            .on_press_maybe(if self.is_searching {
                None
            } else {
                Some(Message::FindOrder)
            })
            .padding(8);

        let status_text = text(&self.status).size(16);

        // Stats display (top right)
        let stats_display: Element<Message> = if self.is_searching || self.total_permutations > 0 {
            let total_checked = self.current_progress + self.initial_skipped_count;
            let progress_pct = if self.total_permutations > 0 {
                (total_checked as f64 / self.total_permutations as f64 * 100.0) as usize
            } else {
                0
            };

            column![
                row![
                    text("Progress:").size(14),
                    Space::with_width(Length::Fixed(10.0)),
                    text(format!("{} / {} ({}%)",
                        format_number(total_checked),
                        format_number(self.total_permutations),
                        progress_pct
                    )).size(14),
                ],
                row![
                    text("Rate:").size(14),
                    Space::with_width(Length::Fixed(10.0)),
                    text(format!("{}/sec", format_number(self.average_rate as usize))).size(14),
                ],
                row![
                    text("Skipped:").size(14),
                    Space::with_width(Length::Fixed(10.0)),
                    text(format_number(self.initial_skipped_count)).size(14),
                ],
                row![
                    text("ETA:").size(14),
                    Space::with_width(Length::Fixed(10.0)),
                    text(format_duration(self.eta_seconds)).size(14),
                ],
            ]
            .spacing(3)
            .into()
        } else {
            text("").into()
        };

        let found_order_view: Element<Message> = if let Some(order) = &self.found_order {
            let order_str = order
                .iter()
                .enumerate()
                .map(|(i, w)| format!("{}. {}", i + 1, w))
                .collect::<Vec<_>>()
                .join("\n");

            let mnemonic_str = order.join(" ");

            column![
                text("Correct Order:").size(18),
                text(order_str).size(14),
                text(""),
                text("Full Mnemonic:").size(16),
                text(mnemonic_str).size(14),
            ]
            .spacing(5)
            .into()
        } else {
            text("").into()
        };

        // Logs section (full width with scrollbar on the right)
        let header_row = row![
            text("Search Progress Logs").size(18),
            Space::with_width(Length::Fill),
            button(text("Clear Logs"))
                .on_press(Message::ClearLogs)
                .padding(5),
        ]
        .spacing(10)
        .align_y(alignment::Vertical::Center);

        let log_content = if self.logs.is_empty() {
            column![text("No logs yet...").size(14)]
        } else {
            let mut log_items = column![].spacing(2);
            for log in &self.logs {
                log_items = log_items.push(text(log).size(13));
            }
            log_items
        };

        let logs_scrollable = scrollable(log_content)
            .height(Length::Fixed(250.0))
            .width(Length::Fill);

        let logs_section = column![header_row, logs_scrollable].spacing(5);

        // Create a row for status and stats
        let status_row = row![
            status_text,
            Space::with_width(Length::Fill),
            stats_display,
        ]
        .spacing(10)
        .align_y(alignment::Vertical::Top);

        let content = column![
            title,
            subtitle,
            words_input,
            fingerprint_input,
            words_display,
            dump_button,
            button_row,
            status_row,
            found_order_view,
            logs_section,
        ]
        .spacing(8)
        .padding(15);

        container(scrollable(content))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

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

fn format_timestamp() -> String {
    use std::time::SystemTime;
    let duration = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    let seconds = duration.as_secs();
    let hours = (seconds / 3600) % 24;
    let minutes = (seconds / 60) % 60;
    let secs = seconds % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, secs)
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

async fn import_dump_file() -> Result<usize, String> {
    tokio::task::spawn_blocking(|| {
        let dump_path = get_dump_file_path();
        let dump = load_dump_from_file(dump_path.to_str().unwrap_or("mnemonic_search_dump.json"))?;
        Ok(dump.tried_combinations.len())
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

fn load_dump_from_file(path: &str) -> Result<DumpFile, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let dump: DumpFile = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

    Ok(dump)
}

fn save_dump_to_file(dump: &DumpFile, path: &str) -> Result<(), String> {
    let json = serde_json::to_string_pretty(dump)
        .map_err(|e| format!("Failed to serialize: {}", e))?;

    std::fs::write(path, json)
        .map_err(|e| format!("Failed to write file: {}", e))?;

    Ok(())
}

async fn find_matching_order(
    words: Vec<String>,
    target_fingerprint: String,
    progress_counter: Arc<Mutex<usize>>,
    tried_combinations: Arc<Mutex<HashSet<String>>>,
    dump_path: Option<PathBuf>,
    dump_tx: mpsc::UnboundedSender<(usize, String)>,
) -> Option<Vec<String>> {
    // Validate input before spawning thread
    if words.is_empty() {
        return None;
    }

    let result = Arc::new(Mutex::new(None));
    let result_clone = Arc::clone(&result);
    let tried_clone = Arc::clone(&tried_combinations);

    // Start periodic dump writer
    let dump_writer_tried = Arc::clone(&tried_combinations);
    let dump_writer_path = dump_path.clone();
    let dump_writer_tx = dump_tx.clone();
    let dump_writer_handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        loop {
            interval.tick().await;

            if let Some(ref path) = dump_writer_path {
                let (combinations, count) = if let Ok(tried) = dump_writer_tried.lock() {
                    let count = tried.len();
                    let combinations = tried.iter().cloned().collect();
                    (combinations, count)
                } else {
                    continue;
                };

                let dump = DumpFile {
                    tried_combinations: combinations,
                };

                let file_path = path.to_str().unwrap_or("mnemonic_search_dump.json");
                match save_dump_to_file(&dump, file_path) {
                    Ok(_) => {
                        // Get absolute path for better logging
                        let abs_path = std::env::current_dir()
                            .ok()
                            .and_then(|p| p.join(file_path).canonicalize().ok())
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| file_path.to_string());

                        println!("✓ Dump saved: {} combinations → {}",
                            format_number(count), &abs_path);

                        // Send dump save notification to UI
                        let _ = dump_writer_tx.send((count, abs_path));
                    }
                    Err(e) => {
                        eprintln!("✗ Failed to write dump file: {}", e);
                    }
                }
            }
        }
    });

    // Wrap in panic handler
    let task_result = tokio::task::spawn_blocking(move || {
        // Use catch_unwind to prevent panics from crashing the app
        let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            check_permutations_for_fingerprint(
                &words,
                &target_fingerprint,
                result_clone,
                progress_counter,
                tried_clone
            );
        }));

        if panic_result.is_err() {
            eprintln!("Error during permutation checking - search terminated");
        }
    })
    .await;

    // Stop dump writer
    dump_writer_handle.abort();

    if task_result.is_err() {
        eprintln!("Task execution failed");
        return None;
    }

    // Safely extract result
    match result.lock() {
        Ok(guard) => guard.clone(),
        Err(_) => {
            eprintln!("Failed to acquire result lock");
            None
        }
    }
}

fn check_permutations_for_fingerprint(
    words: &[String],
    target_fingerprint: &str,
    result: Arc<Mutex<Option<Vec<String>>>>,
    progress_counter: Arc<Mutex<usize>>,
    tried_combinations: Arc<Mutex<HashSet<String>>>,
) {
    if words.is_empty() {
        return;
    }

    let mut indices: Vec<usize> = (0..words.len()).collect();

    fn heaps_algorithm(
        k: usize,
        indices: &mut [usize],
        words: &[String],
        target_fingerprint: &str,
        result: &Arc<Mutex<Option<Vec<String>>>>,
        progress_counter: &Arc<Mutex<usize>>,
        tried_combinations: &Arc<Mutex<HashSet<String>>>,
        found: &Arc<Mutex<bool>>,
    ) {
        // Check if we already found a match
        if let Ok(found_guard) = found.lock() {
            if *found_guard {
                return;
            }
        }

        if k == 1 {
            let permutation: Vec<String> = indices.iter().map(|&i| words[i].clone()).collect();
            let combo_key = permutation.join(" ");

            // Check if we've already tried this combination
            if let Ok(tried) = tried_combinations.lock() {
                if tried.contains(&combo_key) {
                    // Skip this combination
                    return;
                }
            }

            // Safely update counter
            let count = if let Ok(mut c) = progress_counter.lock() {
                *c += 1;
                *c
            } else {
                return;
            };

            if count % 100_000 == 0 {
                println!("Checked {} permutations...", count);
            }

            // Check if this permutation matches the fingerprint
            if let Some(fingerprint) = get_fingerprint(&permutation) {
                if fingerprint == target_fingerprint {
                    println!("✓ FOUND MATCHING ORDER: {}", combo_key);
                    println!("✓ Fingerprint: {}", fingerprint);

                    // Safely update result
                    if let Ok(mut res) = result.lock() {
                        *res = Some(permutation);
                    }
                    if let Ok(mut f) = found.lock() {
                        *f = true;
                    }
                    return;
                }
            }

            // Add to tried combinations
            if let Ok(mut tried) = tried_combinations.lock() {
                tried.insert(combo_key);
            }

            return;
        }

        for i in 0..k {
            heaps_algorithm(
                k - 1,
                indices,
                words,
                target_fingerprint,
                result,
                progress_counter,
                tried_combinations,
                found
            );

            // Early exit if found
            if let Ok(found_guard) = found.lock() {
                if *found_guard {
                    return;
                }
            }

            if k % 2 == 0 {
                indices.swap(i, k - 1);
            } else {
                indices.swap(0, k - 1);
            }
        }
    }

    let found = Arc::new(Mutex::new(false));
    heaps_algorithm(
        indices.len(),
        &mut indices,
        words,
        target_fingerprint,
        &result,
        &progress_counter,
        &tried_combinations,
        &found,
    );

    if let Ok(total) = progress_counter.lock() {
        println!("Checked {} total permutations", *total);
    }
}

fn get_fingerprint(words: &[String]) -> Option<String> {
    // Validate input
    if words.is_empty() {
        return None;
    }

    let mnemonic_str = words.join(" ");

    // Validate mnemonic string length to prevent issues
    if mnemonic_str.is_empty() || mnemonic_str.len() > 10000 {
        return None;
    }

    // Parse the mnemonic with error handling
    let mnemonic = match bip39::Mnemonic::parse(&mnemonic_str) {
        Ok(m) => m,
        Err(_) => return None,
    };

    // Generate seed from mnemonic (with no passphrase)
    let seed = mnemonic.to_seed("");

    // Validate seed length
    if seed.len() != 64 {
        return None;
    }

    // Create secp context
    let secp = Secp256k1::new();

    // Create master extended private key with error handling
    let xpriv = match Xpriv::new_master(Network::Bitcoin, &seed) {
        Ok(x) => x,
        Err(_) => return None,
    };

    // Get the fingerprint (first 4 bytes of Hash160 of the public key)
    let fingerprint = xpriv.fingerprint(&secp);

    // Convert to hex string
    Some(format!("{:x}", fingerprint))
}
