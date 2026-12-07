pub const EXE_NAME: &str = "Risen3.exe";
pub const CHUNK_SIZE: usize = 1024 * 1024;
pub const BASE_OFFSET: usize = 0x1003610;
pub const GOLD_CHAIN: [usize; 4] = [0x38, 0x10, 0x48, 0xF8];
pub const GLORY_CHAIN: [usize; 3] = [0x38, 0x18, 0x324];
pub const HEALTH_CHAIN: [usize; 3] = [0x38, 0x38, 0x48];
pub const HEALTH_SIGNATURE: [Option<u8>; 32] = [
    Some(0x48),
    Some(0x8B),
    Some(0x40),
    Some(0x08),
    Some(0x48),
    Some(0x8B),
    Some(0xD7),
    Some(0x48),
    Some(0x8B),
    Some(0x08),
    Some(0x48),
    Some(0x85),
    Some(0xC9),
    Some(0x48),
    Some(0x0F),
    Some(0x45),
    Some(0xD1),
    Some(0x48),
    Some(0x8D),
    Some(0x0D),
    None,
    None,
    None,
    None,
    Some(0xE8),
    None,
    None,
    None,
    None,
    Some(0x41),
    Some(0x89),
    Some(0x2E),
];
pub const HEALTH_FUNCTION_ORIGINAL: [u8; 3] = [0x41, 0x89, 0x2E];
pub const HEALTH_FUNCTION_OFFSET: usize = 0x1D;
