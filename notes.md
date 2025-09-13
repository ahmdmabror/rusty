use std::mem;

fn main() {
    println!("=== BIT MANIPULATION TECHNIQUES ===\n");
    
    // 1. BASIC BITWISE OPERATORS
    println!("1. BASIC BITWISE OPERATORS:");
    let a: u8 = 0b1010_1010;  // 170
    let b: u8 = 0b1100_1100;  // 204
    
    println!("  a = {:08b} ({})", a, a);
    println!("  b = {:08b} ({})", b, b);
    println!("  a & b = {:08b} ({}) - AND", a & b, a & b);
    println!("  a | b = {:08b} ({}) - OR", a | b, a | b);
    println!("  a ^ b = {:08b} ({}) - XOR", a ^ b, a ^ b);
    println!("  !a = {:08b} ({}) - NOT", !a, !a);
    println!();
    
    // 2. BIT SHIFTING
    println!("2. BIT SHIFTING:");
    let value: u8 = 0b0000_1111;  // 15
    println!("  Original: {:08b} ({})", value, value);
    println!("  Left shift << 2: {:08b} ({})", value << 2, value << 2);
    println!("  Right shift >> 2: {:08b} ({})", value >> 2, value >> 2);
    println!();
    
    // 3. SETTING BITS
    println!("3. SETTING BITS:");
    let mut flags: u8 = 0b0000_0000;
    println!("  Initial: {:08b}", flags);
    
    // Set bit 3 (0-indexed)
    flags |= 1 << 3;
    println!("  Set bit 3: {:08b}", flags);
    
    // Set bit 7
    flags |= 1 << 7;
    println!("  Set bit 7: {:08b}", flags);
    println!();
    
    // 4. CLEARING BITS
    println!("4. CLEARING BITS:");
    let mut flags: u8 = 0b1111_1111;
    println!("  Initial: {:08b}", flags);
    
    // Clear bit 2
    flags &= !(1 << 2);
    println!("  Clear bit 2: {:08b}", flags);
    
    // Clear bit 5
    flags &= !(1 << 5);
    println!("  Clear bit 5: {:08b}", flags);
    println!();
    
    // 5. TOGGLING BITS
    println!("5. TOGGLING BITS:");
    let mut flags: u8 = 0b1010_1010;
    println!("  Initial: {:08b}", flags);
    
    // Toggle bit 1
    flags ^= 1 << 1;
    println!("  Toggle bit 1: {:08b}", flags);
    
    // Toggle bit 4
    flags ^= 1 << 4;
    println!("  Toggle bit 4: {:08b}", flags);
    println!();
    
    // 6. CHECKING BITS
    println!("6. CHECKING BITS:");
    let flags: u8 = 0b1010_1010;
    println!("  Value: {:08b}", flags);
    
    for i in 0..8 {
        let bit_set = (flags & (1 << i)) != 0;
        println!("  Bit {}: {}", i, if bit_set { "SET" } else { "CLEAR" });
    }
    println!();
    
    // 7. PACKING MULTIPLE VALUES
    println!("7. PACKING MULTIPLE VALUES:");
    
    // Pack 4 boolean flags into a single u8
    let flag1 = true;   // bit 0
    let flag2 = false;  // bit 1
    let flag3 = true;   // bit 2
    let flag4 = false;  // bit 3
    
    let mut packed: u8 = 0;
    if flag1 { packed |= 1 << 0; }
    if flag2 { packed |= 1 << 1; }
    if flag3 { packed |= 1 << 2; }
    if flag4 { packed |= 1 << 3; }
    
    println!("  Packed flags: {:08b} ({})", packed, packed);
    println!("  Size: {} bytes (instead of 4 bytes for 4 bools)", mem::size_of::<u8>());
    
    // Extract flags back
    let extracted_flag1 = (packed & (1 << 0)) != 0;
    let extracted_flag2 = (packed & (1 << 1)) != 0;
    let extracted_flag3 = (packed & (1 << 2)) != 0;
    let extracted_flag4 = (packed & (1 << 3)) != 0;
    
    println!("  Extracted: flag1={}, flag2={}, flag3={}, flag4={}", 
             extracted_flag1, extracted_flag2, extracted_flag3, extracted_flag4);
    println!();
    
    // 8. PACKING SMALL NUMBERS
    println!("8. PACKING SMALL NUMBERS:");
    
    // Pack two 4-bit numbers into one u8
    let num1: u8 = 5;   // 4 bits: 0101
    let num2: u8 = 12;  // 4 bits: 1100
    
    let packed_nums: u8 = (num1 & 0x0F) | ((num2 & 0x0F) << 4);
    println!("  num1: {:04b} ({})", num1, num1);
    println!("  num2: {:04b} ({})", num2, num2);
    println!("  Packed: {:08b} ({})", packed_nums, packed_nums);
    
    // Extract back
    let extracted_num1 = packed_nums & 0x0F;
    let extracted_num2 = (packed_nums >> 4) & 0x0F;
    println!("  Extracted num1: {} ({:04b})", extracted_num1, extracted_num1);
    println!("  Extracted num2: {} ({:04b})", extracted_num2, extracted_num2);
    println!();
    
    // 9. BIT MASKS
    println!("9. BIT MASKS:");
    let data: u16 = 0b1010_1100_1111_0000;
    println!("  Original: {:016b}", data);
    
    // Extract lower 8 bits
    let lower_8 = data & 0x00FF;
    println!("  Lower 8 bits: {:08b} ({})", lower_8, lower_8);
    
    // Extract upper 8 bits
    let upper_8 = (data >> 8) & 0x00FF;
    println!("  Upper 8 bits: {:08b} ({})", upper_8, upper_8);
    
    // Extract middle 4 bits (bits 4-7)
    let middle_4 = (data >> 4) & 0x0F;
    println!("  Middle 4 bits: {:04b} ({})", middle_4, middle_4);
    println!();
    
    // 10. COUNTING BITS
    println!("10. COUNTING BITS:");
    let value: u8 = 0b1010_1010;
    let bit_count = value.count_ones();
    println!("  Value: {:08b}", value);
    println!("  Number of set bits: {}", bit_count);
    println!("  Number of clear bits: {}", value.count_zeros());
}