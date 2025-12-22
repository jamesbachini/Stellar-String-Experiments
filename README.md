# Stellar String Experiments

Small Soroban (Stellar) smart-contract experiments focused on working with `soroban_sdk::String`: creating strings, inspecting raw bytes, validating UTF‑8, and persisting string data in contract storage.

## What’s in this repo

- `src/lib.rs` — `StringTests`: minimal “set/get” contract that stores a `String` under a fixed key in persistent storage.
- `src/demo.rs` — `StringDemo`: a grab-bag of string/bytes demos (creating from `&str` and bytes, getting byte length, copying bytes out, UTF‑8 validation, and storage round-trips).
- `permissionless-storage/src/lib.rs` — `KeyValueStore`: a content-addressed store that hashes a `String` (SHA‑256) and stores the text under its hash (useful for “permissionless” writes keyed by content).
- `random_data_100kb.json`, `max_data_size.json` — sample payloads for experimenting with size limits and storage/cost behavior.

## Notes / gotchas

- Soroban `String` is a host-managed byte container; `len()` is **bytes**, not “characters”.
- Not all byte sequences are valid UTF‑8. If you accept arbitrary bytes, validate before treating them as UTF‑8 text.
- `src/demo.rs` includes examples that copy into a Rust `Vec<u8>` and use `std` APIs; those patterns are typically best suited for off-chain tests/tooling (or contracts built with allocation support).

## Using the code

This repository is primarily a set of focused examples/snippets. The easiest way to use them is to copy the contract you care about into a Soroban contract crate, then build/deploy/invoke with your usual workflow.

Typical Soroban CLI flow (commands vary by your setup/network):

```bash
# Build a contract (from within a Soroban contract crate)
soroban contract build

# Deploy and invoke (placeholders shown)
CONTRACT_ID="$(soroban contract deploy --wasm target/wasm32-unknown-unknown/release/<contract>.wasm)"
soroban contract invoke --id "$CONTRACT_ID" -- set_string --text "Hello, Stellar!"
soroban contract invoke --id "$CONTRACT_ID" -- get_string
```

## License

MIT — see `LICENSE`.
