# sha-256-chain

A from-scratch implementation of the SHA-256 cryptographic hash function and a SHA-256 hash chain, written in Rust with no external dependencies.

## Overview

This project has two goals:

1. **SHA-256** – implement the hashing algorithm directly from its specification (FIPS 180-4), without relying on existing cryptographic libraries.
2. **Hash chain** – build a data structure on top of the SHA-256 implementation in which each hash is derived from the previous one, so that altering any earlier value invalidates every subsequent hash.

## SHA-256 Pipeline

The implementation follows the standard stages of the algorithm:

1. **Input conversion** – interpret the message as bytes and bits.
2. **Padding** – extend the message so its length is a multiple of 512 bits.
3. **Parsing** – split the padded message into 512-bit blocks.
4. **Message schedule** – expand each block's 16 words into 64 words.
5. **Compression** – apply 64 rounds of bitwise and modular arithmetic operations to the working state.
6. **Finalization** – combine the internal state and serialize it into a 32-byte digest.

## Hash Chain

Starting from an initial input, each link is the SHA-256 digest of the previous link:

```
input -> H1 = SHA-256(input) -> H2 = SHA-256(H1) -> H3 = SHA-256(H2) -> ...
```

Because every hash depends on its predecessor, tampering with any earlier value changes all later hashes and is therefore easy to detect.

## Project Structure

The project is under active development. The layout below reflects the planned modules.

| Path                  | Purpose                                         |
| --------------------- | ----------------------------------------------- |
| `src/bits.rs`         | Bitwise primitives (rotations, shifts, modular addition, Ch, Maj) |
| `src/padding.rs`      | Message padding                                 |
| `src/schedule.rs`     | Message schedule generation                     |
| `src/constants.rs`    | Initial hash values and round constants         |
| `src/compression.rs`  | Compression function                            |
| `src/sha256.rs`       | SHA-256 entry point                             |
| `src/hash-chain.rs`   | Hash chain built on SHA-256                     |
| `tests/`              | Integration tests for SHA-256 and the hash chain |

## Building and Testing

```
cargo build
cargo test
```

SHA-256 correctness will be verified against known test vectors.

## Notes

Background material and the step-by-step learning plan are documented in [notes.md](notes.md).
