use bagz_rs::BagzReader;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!(
            "Usage: {} <file>",
            args.first().unwrap_or(&"bagz-cli".to_string())
        );
        process::exit(1);
    }

    let filepath = &args[1];

    // Attempt to open the file
    let reader = match BagzReader::new(filepath) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error opening file '{}': {}", filepath, e);
            process::exit(1);
        }
    };

    // Collect accessors for easier handling (assuming iterator is cheap/referenced)
    // Note: This relies on the implementation of IntoIterator for &BagzReader
    let entries: Vec<&[u8]> = (&reader).into_iter().collect();
    let count = entries.len();

    println!("Total entries: {}", count);
    println!("--------------------------------------------------");

    if count < 3 {
        // Less than 3 entries: print all of them without sections
        for (i, entry) in entries.iter().enumerate() {
            print_hexdump(i, entry);
        }
    } else {
        // 3 or more entries: print first 3 and last 3
        println!("First 3 entries:");
        for i in 0..3 {
            if let Some(entry) = entries.get(i) {
                print_hexdump(i, entry);
            }
        }

        println!("\nLast 3 entries:");
        // Avoid overflow subtraction if count is somehow unstable, though count >= 3 here
        let start_index = count.saturating_sub(3);
        for i in start_index..count {
            if let Some(entry) = entries.get(i) {
                print_hexdump(i, entry);
            }
        }
    }
}

fn print_hexdump(index: usize, data: &[u8]) {
    const MAX_LEN: usize = 64;

    print!("[{:03}] ", index);

    // Print up to MAX_LEN bytes
    for (i, byte) in data.iter().take(MAX_LEN).enumerate() {
        print!("{:02x}", byte);
        if i < data.len().min(MAX_LEN) - 1 {
            print!(" "); // Space separation for readability
        }
    }

    // Indicate truncation
    if data.len() > MAX_LEN {
        print!(" ... ({} bytes total)", data.len());
    }

    println!();
}
