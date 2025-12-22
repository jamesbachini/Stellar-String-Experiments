#![no_std]

use soroban_sdk::{contract, contractimpl, Bytes, Env, String, Symbol};

#[contract]
pub struct StringDemo;

#[contractimpl]
impl StringDemo {
    pub fn from_str_demo(env: Env) -> String {
        String::from_str(&env, "Hello, Soroban — emoji test: 🚀🌍")
    }

    pub fn from_bytes_demo(env: Env) -> String {
        let raw = "raw-bytes: \u{1F680} (rocket)";
        String::from_bytes(&env, raw.as_bytes())
    }

    pub fn to_bytes_and_len(_env: Env, input: String) -> (Bytes, u32) {
        let b: Bytes = input.to_bytes();
        let len: u32 = input.len();
        (b, len)
    }

    pub fn bytes_prefix(_env: Env, input: String, max_len: u32) -> Bytes {
        let src = input.to_bytes();
        let n = core::cmp::min(src.len(), max_len);
        src.slice(0..n)
    }

    pub fn store_and_read_back(env: Env, key: Symbol, value: String) -> String {
        env.storage().persistent().set(&key, &value);
        env.storage().persistent().get::<_, String>(&key).unwrap()
    }
}
