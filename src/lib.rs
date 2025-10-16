#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, String};

const DATA_KEY: Symbol = Symbol::short("data");

#[contract]
pub struct StringTests;

#[contractimpl]
impl StringTests {

    pub fn set_string(env: Env, text: String) {
        env.storage().persistent().set(&DATA_KEY, &text);
    }

    pub fn get_string(env: Env) -> String {
        env.storage().persistent().get(&DATA_KEY).unwrap()
    }
}
