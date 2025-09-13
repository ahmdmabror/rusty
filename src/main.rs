#[derive(Debug)]
enum Bit {
    Zero,
    One,
}

fn main() {
    // Most memory-efficient storage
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
}

fn set_bit(memory: u8, what: Bit, position: u8) -> u8 {
    match what {
        Bit::Zero => memory & !(1 << position),
        Bit::One => memory | (1 << position),
    }
}
