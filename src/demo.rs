use soroban_sdk::{contractimpl, Env, String, Bytes, Symbol};

pub struct StringDemo;

#[contractimpl]
impl StringDemo {
    /// Create a Soroban `String` directly from a Rust `&str` (convenience constructor).
    /// Returns the created SDK String so the caller can inspect it.
    pub fn from_str_demo(env: Env) -> String {
        // This will store the UTF-8 bytes of the &str in Host-managed storage
        String::from_str(&env, "Hello, Soroban — emoji test: 🚀🌍")
    }

    /// Create a Soroban `String` from raw bytes. This demonstrates building the
    /// SDK String from a byte slice (no UTF-8 checks performed here).
    pub fn from_bytes_demo(env: Env) -> String {
        // build the raw bytes from a Rust &str's bytes (could be arbitrary bytes)
        let raw = "raw-bytes: \u{1F680} (rocket)"; // contains a unicode codepoint
        String::from_bytes(&env, raw.as_bytes())
    }

    /// Return the SDK-`Bytes` backing the String and its length (in bytes).
    /// `to_bytes()` yields a `Bytes` object (host-managed byte container).
    pub fn to_bytes_and_len(env: Env, input: String) -> (Bytes, i32) {
        let b: Bytes = input.to_bytes();
        // len() returns i32 (length in bytes). Return as i32 to keep ABI clear.
        let len = input.len();
        (b, len)
    }

    /// Demonstrates `copy_into_slice()` by copying SDK string bytes into a guest-owned
    /// `Vec<u8>` and returning that Vec. NOTE: returning a `Vec<u8>` requires the
    /// `alloc` feature (so this helper is primarily useful in off-chain tests or
    /// when the SDK is built with allocation support).
    pub fn copy_into_vec_demo(env: Env, input: String) -> Vec<u8> {
        // allocate a Rust Vec<u8> of the correct length
        let len = input.len() as usize;
        let mut buf = vec![0u8; len];
        // copy the SDK string bytes into our buffer
        input.copy_into_slice(&mut buf);
        // return the plain Vec<u8> (useful for tests or debug inspection)
        buf
    }

    /// Validate that the SDK String contains valid UTF-8. If valid, return `true`.
    /// If not valid UTF-8, return `false`.
    pub fn is_valid_utf8(env: Env, input: String) -> bool {
        // easiest portability: copy into a Vec<u8> and call std::str::from_utf8
        let len = input.len() as usize;
        let mut buf = vec![0u8; len];
        input.copy_into_slice(&mut buf);
        std::str::from_utf8(&buf).is_ok()
    }

    /// Try to return the SDK string as a Rust `String` (only when valid UTF-8).
    /// Returns an `Option<String>` on the guest ABI (None if invalid UTF-8).
    pub fn to_rust_string_if_valid(env: Env, input: String) -> Option<String> {
        let len = input.len() as usize;
        let mut buf = vec![0u8; len];
        input.copy_into_slice(&mut buf);
        match String::from_utf8(buf) {
            Ok(s) => Some(s),
            Err(_) => None,
        }
    }

    /// Store a value under a Symbol-key in contract storage, then read it back.
    /// Demonstrates storing an SDK String into contract storage. This is a
    /// common pattern for persisting string-like data in Soroban contracts.
    pub fn store_and_read_back(env: Env, key: Symbol, value: String) -> String {
        // store in host storage
        env.storage().set(&key, &value);
        // read back (returns the stored String)
        env.storage().get::<_, String>(&key).unwrap()
    }
}
