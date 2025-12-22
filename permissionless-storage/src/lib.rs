#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Bytes, BytesN, Env, String};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Data(BytesN<32>),
}

#[contract]
pub struct KeyValueStore;

#[contractimpl]
impl KeyValueStore {
    pub fn hash_of(env: Env, text: String) -> String {
        let hash = Self::sha256_bytes32(&env, &text);
        Self::bytes32_to_hex(&env, &hash)
    }

    pub fn store(env: Env, text: String) -> String {
        let hash = Self::sha256_bytes32(&env, &text);
        env.storage()
            .persistent()
            .set(&DataKey::Data(hash.clone()), &text);
        Self::bytes32_to_hex(&env, &hash)
    }

    pub fn get(env: Env, hash_hex: String) -> Option<String> {
        let hash = Self::hex_to_bytes32(&env, &hash_hex);
        env.storage().persistent().get(&DataKey::Data(hash))
    }

    pub fn has(env: Env, hash_hex: String) -> bool {
        let hash = Self::hex_to_bytes32(&env, &hash_hex);
        env.storage().persistent().has(&DataKey::Data(hash))
    }

    fn sha256_bytes32(env: &Env, text: &String) -> BytesN<32> {
        let bytes = text.to_bytes();
        env.crypto().sha256(&bytes).into()
    }

    fn bytes32_to_hex(env: &Env, b: &BytesN<32>) -> String {
        let bytes: Bytes = b.clone().into();
        let mut out = Bytes::new(env);
        for i in 0..32u32 {
            let v: u8 = bytes.get(i).unwrap();
            out.push_back(Self::nibble_to_hex_ascii((v >> 4) & 0x0f));
            out.push_back(Self::nibble_to_hex_ascii(v & 0x0f));
        }
        String::from(out)
    }

    fn hex_to_bytes32(env: &Env, hex: &String) -> BytesN<32> {
        let raw = hex.to_bytes();
        if raw.len() != 64 {
            panic!("hash_hex must be 64 hex chars");
        }
        let mut out = Bytes::new(env);
        let mut i = 0u32;
        while i < 64u32 {
            let hi = Self::hex_ascii_to_nibble(raw.get(i).unwrap());
            let lo = Self::hex_ascii_to_nibble(raw.get(i + 1).unwrap());
            out.push_back((hi << 4) | lo);
            i += 2;
        }
        out.try_into().unwrap()
    }

    fn nibble_to_hex_ascii(n: u8) -> u8 {
        if n < 10 { b'0' + n } else { b'a' + (n - 10) }
    }

    fn hex_ascii_to_nibble(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => 10 + (c - b'a'),
            b'A'..=b'F' => 10 + (c - b'A'),
            _ => panic!("non-hex char"),
        }
    }
}
