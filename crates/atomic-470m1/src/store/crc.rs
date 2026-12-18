//! CRC-32C (Castagnoli), used by record and frame checksums.
//!
//! Reflected polynomial `0x82F63B78`, initial value `0xFFFFFFFF`, xorout
//! `0xFFFFFFFF`; the check value of `"123456789"` is `0xE3069283`.

const POLYNOMIAL: u32 = 0x82F6_3B78;

const TABLE: [u32; 256] = make_table();

const fn make_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ POLYNOMIAL
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

/// A streaming CRC-32C.
pub(crate) struct Hasher {
    crc: u32,
}

impl Hasher {
    pub(crate) fn new() -> Hasher {
        Hasher { crc: 0xFFFF_FFFF }
    }

    pub(crate) fn update(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            let index = ((self.crc ^ u32::from(byte)) & 0xFF) as usize;
            self.crc = TABLE[index] ^ (self.crc >> 8);
        }
    }

    pub(crate) fn finish(self) -> u32 {
        !self.crc
    }
}

/// The CRC-32C of `bytes`.
pub(crate) fn crc32c(bytes: &[u8]) -> u32 {
    let mut hasher = Hasher::new();
    hasher.update(bytes);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::crc32c;

    #[test]
    fn matches_the_castagnoli_check_vector() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
        assert_eq!(crc32c(b""), 0);
    }
}
