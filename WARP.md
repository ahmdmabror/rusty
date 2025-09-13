# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

# rusty — Bit manipulation playground

A learning-focused Rust project that demonstrates low-level bit manipulation techniques and patterns. Built with Rust edition 2024 and zero external dependencies.

## Why this project?
- Practice core bit operations (AND/OR/XOR/NOT), shifts, masks, and common tricks
- Understand how to set, clear, toggle, and test bits
- See idiomatic Rust for bit-heavy code while staying close to the metal

## Project structure
```
rusty/
├─ Cargo.toml        # edition = "2024", no external dependencies
├─ src/
│  └─ main.rs        # examples and utilities (Bit enum, set_bit, demos)
└─ notes.md          # extensive bit manipulation examples (reference material)
```

## Code tour

### Bit enum
Represents a binary digit as a type-safe value (zero or one). This clarifies intent when manipulating bits.

```rust path=/Users/roor/proj/rusty/src/main.rs start=1
#[derive(Debug)]
enum Bit {
    Zero,
    One,
}
```

### set_bit function
Sets or clears a bit at a given position based on the provided Bit value.

Conceptually:
- Set to 1: `value | (1 << position)`
- Set to 0: `value & !(1 << position)`

```rust path=/Users/roor/proj/rusty/src/main.rs start=24
fn set_bit(memory: u8, what: Bit, position: u8) -> u8 {
    match what {
        Bit::Zero => memory & !(1 << position),  // Clear bit
        Bit::One => memory | (1 << position),    // Set bit
    }
}
```

**Notes:**
- Time complexity: O(1)
- Ensure the bit position is within the width of the integer type (0-7 for u8)
- Uses bitwise AND with NOT for clearing, OR for setting

### Binary file I/O functions

Three new functions handle single u8 persistence:

**save_memory(path, value)** - Saves a single byte to disk
```rust path=null start=null
// Creates or truncates file, writes exactly 1 byte
save_memory("memory.bin", 0b10000101)?;
```

**load_memory(path)** - Loads a single byte from disk  
```rust path=null start=null
// Reads exactly 1 byte; returns UnexpectedEof if file too short
let value: u8 = load_memory("memory.bin")?;
```

**preview_file(path)** - Shows binary file contents as bit strings
```rust path=null start=null
// Returns "10000101" for a single-byte file containing 0x85
let binary_view = preview_file("memory.bin")?;
println!("File contents: {}", binary_view);
```

- All functions use `io::Result<T>` for proper error handling
- Relative paths resolve to project root when using `cargo run`
- The constant `MEMORY_FILE` defaults to `"memory.bin"`

## Development commands

Prerequisites:
- Latest stable Rust toolchain with edition 2024 support
- rustfmt and clippy components

Setup and common tasks:
```bash
# Update Rust toolchain
rustup update
rustup component add rustfmt clippy

# Fast type-check
cargo check

# Build (debug) and run
cargo build
cargo run

# Tests
cargo test

# Lint and enforce warnings
cargo clippy --all-targets --all-features -- -D warnings

# Format check (or run without --check to format)
cargo fmt --check

# Generate and open documentation
cargo doc --no-deps --open
```

## Examples

Current program output demonstrates bit manipulation and binary file I/O:
```bash
cargo run
```
Output:
```
memory: 00000001
memory: 00000101
memory: 00010101
memory: 00000101
Saving memory to memory.bin...
Saved.
memory.bin contents (binary): 00000101
Loaded memory: 00000101
Modified memory: 10000101
memory.bin updated (binary): 10000101
```

**Bit manipulation demo** (first 4 lines):
1. Starting with `0b00000001` (bit 0 set)
2. Setting bit 2: `0b00000101`
3. Setting bit 4: `0b00010101` 
4. Clearing bit 4: `0b00000101`

**Binary file I/O demo** (remaining lines):
5. Save the final memory state (`0b00000101`) to `memory.bin`
6. Preview the binary file contents (matches saved value)
7. Load the value back from file (round-trip verification)
8. Modify the loaded value (set bit 7: `0b10000101`)
9. Save and preview the updated value

Basic usage pattern:
```rust path=null start=null
let mut memory: u8 = 0b0000_0001;

// Set bit 2 to 1
memory = set_bit(memory, Bit::One, 2);

// Clear bit 4 (set to 0)
memory = set_bit(memory, Bit::Zero, 4);

// Print as 8-bit binary with leading zeros
println!("memory: {:08b}", memory);
```

## Bit manipulation cheat sheet

Key patterns derived from `notes.md` (see that file for extensive examples and explanations):

**Basic operations:**
- Test bit k: `(x >> k) & 1`
- Set bit k: `x | (1 << k)`
- Clear bit k: `x & !(1 << k)`
- Toggle bit k: `x ^ (1 << k)`

**Common tricks:**
- Check power of two (x > 0): `(x & (x - 1)) == 0`
- Isolate least-significant 1-bit: `x & -x`
- Clear least-significant 1-bit: `x & (x - 1)`
- Turn on lowest zero bit: `x | (x + 1)`

**Rust built-ins:**
- `.count_ones()` - count set bits
- `.count_zeros()` - count unset bits  
- `.leading_zeros()` - count leading zero bits
- `.trailing_zeros()` - count trailing zero bits

**Packing techniques:**
- Multiple booleans in single byte
- Small numbers in bit fields
- Bit masks for extracting ranges

Read the complete guide with detailed examples in [notes.md](./notes.md).

## Contributing and validation

Local development checklist:
```bash
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```

Project constraints:
- Rust edition: 2024
- External dependencies: none
- Focus on educational bit manipulation patterns

## Architecture notes

This is a simple single-file learning project with:
- **Type safety**: `Bit` enum prevents confusion between 0/1 values and positions
- **Functional style**: Pure functions that return new values rather than mutating
- **Clear examples**: Main function demonstrates the API with visual binary output
- **Reference material**: `notes.md` contains comprehensive bit manipulation techniques

The codebase intentionally stays minimal to focus on core concepts without external complexity.