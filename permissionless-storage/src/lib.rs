#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, BytesN, Env, String};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Data(BytesN<32>),
}

#[contract]
pub struct KeyValueStore;

#[contractimpl]
impl KeyValueStore {
    pub fn hash_of(env: Env, text: String) -> BytesN<32> {
        Self::hash_internal(&env, &text)
    }

    pub fn store(env: Env, text: String) -> BytesN<32> {
        let hash = Self::hash_internal(&env, &text);
        env.storage()
            .persistent()
            .set(&DataKey::Data(hash.clone()), &text);
        hash
    }

    pub fn get(env: Env, hash: BytesN<32>) -> Option<String> {
        env.storage().persistent().get(&DataKey::Data(hash))
    }

    pub fn has(env: Env, hash: BytesN<32>) -> bool {
        env.storage().persistent().has(&DataKey::Data(hash))
    }

    fn hash_internal(env: &Env, text: &String) -> BytesN<32> {
        let bytes = text.to_bytes();
        env.crypto().sha256(&bytes).into()
    }
}
