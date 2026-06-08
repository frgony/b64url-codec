# b64url-codec

A small Rust base64 codec that speaks both standard and URL-safe alphabets without dependencies.

```sh
cargo run -- encode --url-safe "hello"
```

URL-safe mode uses `-` and `_` and drops padding. Decoding accepts padded or unpadded input for the selected alphabet.

```sh
cargo test
```
