# Notes

## What is SHA-256?

SHA-256 is a cryptographic hash function. It accepts input of almost any length and produces a fixed-size output of 256 bits (32 bytes).

### Properties

1. **Deterministic** – the same input always produces the same hash.
2. **Fixed output** – the digest is always 32 bytes.
3. **Avalanche effect** – a tiny change in the input produces a dramatically different hash.
4. **One-way** – it is computationally infeasible to recover the original input from the hash.
5. **Collision resistant** – it is computationally difficult to find two different inputs that produce the same hash.

## Hash Chain

A hash chain is built by hashing an input to produce H1, hashing H1 to produce H2, hashing H2 to produce H3, and so on. Each value contains a dependency on the one before it.

```
"Hazel" -> H1 = SHA-256("Hazel") -> H2 = SHA-256(H1) -> H3 = SHA-256(H2) -> ...
```

The key property: changing an earlier value changes every subsequent hash in the chain, which makes tampering easy to detect.

## Components to Build

| Component    | Description                                                                                         |
| ------------ | --------------------------------------------------------------------------------------------------- |
| `sha_256`    | The hashing algorithm implementation.                                                               |
| `hash_chain` | A data structure built on SHA-256 that creates a chain of hashes, each dependent on the previous one. |

## SHA-256 Processing Pipeline

What happens between giving SHA-256 the input `"Hazel"` and receiving the hash output:

```
input "Hazel" (5 bytes = 40 bits)
  -> convert to binary (bytes and bits)
  -> padding            (fit the message to the SHA-256 block format)
  -> message schedule   (expand 16 words into 64 words)
  -> compression        (64 rounds of bitwise and arithmetic operations)
  -> finalize           (combine internal state and serialize to 32 bytes)
  -> output hash        (32 bytes = 256 bits)
```

## Build Plan

| Step | Topic                             | Goal                                              |
| ---- | --------------------------------- | ------------------------------------------------- |
| 1    | Bits and bytes                    | Binary and hex converter                          |
| 2    | Integers and bitwise operations   | XOR, AND, NOT                                     |
| 3    | Bit rotations and shifts          | ROTR and SHR                                      |
| 4    | Modular arithmetic                | 32-bit wrapping addition                          |
| 5    | Boolean functions                 | Ch and Maj                                        |
| 6    | Message padding                   | SHA-256 padding function                          |
| 7    | Message parsing                   | Split into 512-bit blocks                         |
| 8    | Message schedule                  | Generate 64 words                                 |
| 9    | Initial hash values               | Initialize eight `u32` values                     |
| 10   | Compression function              | Implement the 64 rounds of SHA-256 compression    |
| 11   | Finalization                      | Produce the 32-byte digest                        |
| 12   | Testing                           | Compare against known SHA-256 test vectors        |
| 13   | Hash chains                       | Repeatedly hash the previous state                |
