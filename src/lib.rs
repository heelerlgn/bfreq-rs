use std::fs;
use std::io;
use std::path::Path;

pub const TABLE_SIZE: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct ByteFrequency {
    counts: [u64; TABLE_SIZE],
    total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TopByte {
    pub byte: u8,
    pub count: u64,
    pub probability: f64,
}

impl ByteFrequency {
    pub fn from_bytes(data: &[u8]) -> Self {
        let mut counts = [0u64; TABLE_SIZE];
        for &byte in data {
            counts[byte as usize] += 1;
        }
        Self { counts, total: data.len() as u64 }
    }

    pub fn from_file(path: impl AsRef<Path>) -> io::Result<Self> {
        let data = fs::read(path)?;
        Ok(Self::from_bytes(&data))
    }

    pub fn count(&self, byte: u8) -> u64 {
        self.counts[byte as usize]
    }

    pub fn total(&self) -> u64 {
        self.total
    }

    pub fn distinct_count(&self) -> usize {
        self.counts.iter().filter(|&&count| count > 0).count()
    }

    pub fn probability(&self, byte: u8) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.count(byte) as f64 / self.total as f64
        }
    }

    pub fn entropy(&self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        self.counts
            .iter()
            .filter(|&&count| count > 0)
            .map(|&count| {
                let p = count as f64 / self.total as f64;
                -p * p.log2()
            })
            .sum()
    }

    pub fn top(&self, limit: usize) -> Vec<TopByte> {
        let mut rows = Vec::new();
        for (byte, &count) in self.counts.iter().enumerate() {
            if count > 0 {
                rows.push(TopByte {
                    byte: byte as u8,
                    count,
                    probability: count as f64 / self.total as f64,
                });
            }
        }
        rows.sort_by(|left, right| {
            right
                .count
                .cmp(&left.count)
                .then_with(|| left.byte.cmp(&right.byte))
        });
        rows.truncate(limit);
        rows
    }
}

pub fn format_byte(byte: u8) -> String {
    match byte {
        9 => "tab".to_string(),
        10 => "lf".to_string(),
        13 => "cr".to_string(),
        32 => "space".to_string(),
        33..=126 => format!("'{}'", byte as char),
        _ => format!("0x{:02x}", byte),
    }
}
