use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

// Binary file to store a single u8. Relative path means it will be created in the project root
// when running with `cargo run`, because Cargo sets the CWD to the crate root.
const MEMORY_FILE: &str = "memory.bin";

#[derive(Debug)]
enum Bit {
    Zero,
    One,
}

fn main() -> std::io::Result<()> {
    // Existing bit manipulation demo
    let mut memory: u8 = 0b0000_0001;
    println!("memory: {:08b}", memory);

    // Set bit 2 to 1
    memory = set_bit(memory, Bit::One, 2);
    println!("memory: {:08b}", memory);

    // Set bit 4 to 1
    memory = set_bit(memory, Bit::One, 4);
    println!("memory: {:08b}", memory);

    memory = set_bit(memory, Bit::Zero, 4);
    println!("memory: {:08b}", memory);

    // New: file I/O demo using memory.bin in the project root
    println!("Saving memory to {}...", MEMORY_FILE);
    save_memory(MEMORY_FILE, memory)?;
    println!("Saved.");

    let preview = preview_file(MEMORY_FILE)?;
    println!("{} contents (binary): {}", MEMORY_FILE, preview);

    let loaded = load_memory(MEMORY_FILE)?;
    println!("Loaded memory: {:08b}", loaded);

    // Modify the loaded value to show a round-trip edit and re-save
    let modified = set_bit(loaded, Bit::One, 7); // set the highest bit
    println!("Modified memory: {:08b}", modified);

    save_memory(MEMORY_FILE, modified)?;
    let preview2 = preview_file(MEMORY_FILE)?;
    println!("{} updated (binary): {}", MEMORY_FILE, preview2);

    Ok(())
}

fn set_bit(memory: u8, what: Bit, position: u8) -> u8 {
    match what {
        Bit::Zero => memory & !(1 << position),
        Bit::One => memory | (1 << position),
    }
}

/// Save a single u8 to a binary file.
///
/// Uses std::fs::File::create which opens (or creates) the file in write mode and truncates
/// any existing contents. Common errors: PermissionDenied, NotFound (parent dir missing).
///
/// - Opens (or creates) the file in write mode
/// - Truncates any existing contents to ensure the file contains exactly one byte
/// - Writes the given u8
fn save_memory<P: AsRef<Path>>(path: P, value: u8) -> io::Result<()> {
    // File::create truncates by default; equivalent to "write-only, create, truncate"
    let mut file = File::create(path)?;
    // write_all guarantees all bytes are written (unlike write which may be partial)
    file.write_all(&[value])?;
    // flush() ensures data is passed to OS buffers (good practice for critical data)
    file.flush()?;
    Ok(())
}

/// Load a single u8 from a binary file.
///
/// Uses std::fs::File::open (read-only) and read_exact for stronger guarantees.
/// Common errors: NotFound, PermissionDenied, UnexpectedEof (file too short).
///
/// - Opens the file in read mode
/// - Reads exactly one byte; if the file is empty, returns an UnexpectedEof error
fn load_memory<P: AsRef<Path>>(path: P) -> io::Result<u8> {
    let mut file = File::open(path)?; // read-only mode
    let mut buf = [0u8; 1];
    // read_exact ensures exactly 1 byte is read (UnexpectedEof if file < 1 byte)
    // This is stronger than read() which might return 0 bytes on a valid file
    file.read_exact(&mut buf)?;
    Ok(buf[0])
}

/// Preview a binary file's contents as 8-bit binary strings (e.g., "00010101").
///
/// - Reads the entire file
/// - Formats each byte as an 8-character binary string with leading zeros
/// - Returns them joined by spaces (e.g., "00010101 11110000")
fn preview_file<P: AsRef<Path>>(path: P) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;

    if bytes.is_empty() {
        return Ok(String::from("(empty file)"));
    }

    let mut out = String::new();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&format!("{:08b}", b));
    }
    Ok(out)
}
