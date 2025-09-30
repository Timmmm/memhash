use std::fmt::Display;

use rand::{Rng, seq::SliceRandom};

#[derive(Default)]
struct MemHash {
    xor: u32,
    add: u32,
    bitcount: u8,
    bitcount_even: u8,
    bitcount_odd: u8,
}

impl MemHash {
    pub fn add(&mut self, value: u32) {
        self.xor ^= value;
        self.add = self.add.wrapping_add(value);
        self.bitcount = self.bitcount.wrapping_add(value.count_ones() as u8);
        self.bitcount_even = self.bitcount_even.wrapping_add((value & 0x55555555).count_ones() as u8);
        self.bitcount_odd = self.bitcount_odd.wrapping_add((value & 0xAAAAAAAA).count_ones() as u8);
    }
    pub fn remove(&mut self, value: u32) {
        self.xor ^= value;
        self.add = self.add.wrapping_sub(value);
        self.bitcount = self.bitcount.wrapping_sub(value.count_ones() as u8);
        self.bitcount_even = self.bitcount_even.wrapping_sub((value & 0x55555555).count_ones() as u8);
        self.bitcount_odd = self.bitcount_odd.wrapping_sub((value & 0xAAAAAAAA).count_ones() as u8);
    }
    pub fn value(&self) -> u128 {
        (self.xor as u128) | ((self.add as u128) << 32) | ((self.bitcount as u128) << 64) | ((self.bitcount_even as u128) << 72) | ((self.bitcount_odd as u128) << 80)
    }
}

impl Display for MemHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.value()))
    }
}

fn main() {
    // Make a random vector of values.
    let mut rng = rand::thread_rng();

    let vals: Vec<u32> = (0..100).map(|_| rng.gen()).collect();

    for _ in 0..20 {
        let mut indexes = Vec::<usize>::new();
        for i in 0..vals.len() {
            // How many times to remove it.
            let remove_times = rng.gen_range(0..3);
            for _ in 0..(remove_times * 2 + 1) {
                indexes.push(i);
            }
        }

        // Shuffle the indexes.
        indexes.shuffle(&mut rng);

        // Ok now execute them.
        let mut hash = MemHash::default();

        let mut in_hash: Vec<bool> = vals.iter().map(|_| false).collect();

        for &index in indexes.iter() {
            if in_hash[index] {
                hash.add(vals[index]);
            } else {
                hash.remove(vals[index]);
            }
            in_hash[index] = !in_hash[index];
        }

        println!("{}", hash);
    }
}
