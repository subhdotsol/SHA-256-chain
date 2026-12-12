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

| Component    | Description                                                                                           |
| ------------ | ----------------------------------------------------------------------------------------------------- |
| `sha_256`    | The hashing algorithm implementation.                                                                 |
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

| Step | Topic                           | Goal                                           |
| ---- | ------------------------------- | ---------------------------------------------- |
| 1    | Bits and bytes                  | Binary and hex converter                       |
| 2    | Integers and bitwise operations | XOR, AND, NOT                                  |
| 3    | Bit rotations and shifts        | ROTR and SHR                                   |
| 4    | Modular arithmetic              | 32-bit wrapping addition                       |
| 5    | Boolean functions               | Ch and Maj                                     |
| 6    | Message padding                 | SHA-256 padding function                       |
| 7    | Message parsing                 | Split into 512-bit blocks                      |
| 8    | Message schedule                | Generate 64 words                              |
| 9    | Initial hash values             | Initialize eight `u32` values                  |
| 10   | Compression function            | Implement the 64 rounds of SHA-256 compression |
| 11   | Finalization                    | Produce the 32-byte digest                     |
| 12   | Testing                         | Compare against known SHA-256 test vectors     |
| 13   | Hash chains                     | Repeatedly hash the previous state             |

## how rotation and shift works

lets say we have a 32 bit number
00000000 00000000 00000000 00000101
a right shift by one : the bit that leaves the right side is discarded
00000000 00000000 00000000 00000010
a right roation by one : the bit that leaves the right side returns on the left
10000000 00000000 00000000 00000010

Shift = Moving people out of a circular room and replacing them with empty seats.
Rotate = Everyone moves one seat around the circle, so nobody leaves.

## Why SHA-256 Uses Rotation and Shifting

SHA-256 processes data as 32-bit words, for example:

```text
10110100 11001010 10101101 01101001
```

During computation these words are repeatedly mixed using XOR (`^`), AND (`&`), NOT (`!`), right rotation (`rotate_right`) and right shift (`>>`).

### Rotation preserves information

Rotation is used instead of plain shifting because it keeps all 32 bits. Bits that leave the right side return on the left, so their positions change but none are lost. This lets SHA-256 mix information from different bit positions.

```text
Original:
10110010 11001010 10101101 01101001

Rotate right by 5:
01001101 10010110 01010101 01101011
```

### Shifting loses information

Repeated shifting discards bits and eventually produces zero. Repeated rotation keeps the bits circulating.

```text
Shift right by 1, repeatedly:    Rotate right by 1, repeatedly:
10110010                         10110010
01011001                         01011001
00101100                         10101100
00010110                         01010110
```

### Where SHA-256 uses them

Rotation and shifting appear in four functions: the big sigma functions used in compression, and the small sigma functions used in the message schedule.

Big sigma (compression):

$$
\Sigma_0(x) = ROTR^{2}(x) \oplus ROTR^{13}(x) \oplus ROTR^{22}(x)
$$

$$
\Sigma_1(x) = ROTR^{6}(x) \oplus ROTR^{11}(x) \oplus ROTR^{25}(x)
$$

Small sigma (message schedule):

$$
\sigma_0(x) = ROTR^{7}(x) \oplus ROTR^{18}(x) \oplus SHR^{3}(x)
$$

$$
\sigma_1(x) = ROTR^{17}(x) \oplus ROTR^{19}(x) \oplus SHR^{10}(x)
$$

Where `ROTR` is rotate right, `SHR` is shift right and `⊕` is XOR.

Rust implementation of the small sigma functions:

```rust
fn small_sigma0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

fn small_sigma1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}
```

Each function combines two rotations and one shift with XOR.

### Roles of each operation

| Operation | Effect on bits | Role in SHA-256                                          |
| --------- | -------------- | -------------------------------------------------------- |
| Rotation  | Preserves bits | Moves bits around to mix their positions.                |
| Shifting  | Discards bits  | Introduces zeros, contributing a different bit pattern.  |
| XOR       | Combines bits  | Merges the rotated and shifted results into one word.    |

Rotation and shifting produce different transformations, and combining them creates the bit mixing a cryptographic hash needs. Rotation alone does not make SHA-256 secure: security comes from the complete construction, including its nonlinear operations, message schedule, constants and repeated compression rounds.

`ROTR`, `SHR` and XOR appear throughout the algorithm, so they should be well understood before implementing it.

## Step 4: Modular Addition

SHA-256 uses addition modulo $2^{32}$. When a result exceeds the maximum `u32` value, it wraps around.

```rust
fn add(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}
```

```text
0xFFFFFFFF + 1 = 0x00000000
0xFFFFFFFF + 2 = 0x00000001
```

Ordinary checked addition (`checked_add`, or `+` in a debug build) must not be used for the algorithm. It reports overflow as `None` or a panic, but the specification defines the arithmetic as modulo $2^{32}$, so wrapping is the required behavior.

## Step 5: Boolean Functions

The operations from the previous steps combine into two functions used inside the 64 compression rounds.

### Choice (Ch)

$$
Ch(x,y,z) = (x \land y) \oplus (\lnot x \land z)
$$

For each bit position, `x` chooses between `y` and `z`: if the bit of `x` is 1 the result takes the bit from `y`, otherwise from `z`.

### Majority (Maj)

$$
Maj(x,y,z) = (x \land y) \oplus (x \land z) \oplus (y \land z)
$$

For each bit position, the result is the value held by at least two of the three inputs.

```rust
fn ch(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (!x & z)
}

fn maj(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
}
```

Truth tables for a single bit:

| x | y | z | Ch | Maj |
| - | - | - | -- | --- |
| 0 | 0 | 0 | 0  | 0   |
| 0 | 0 | 1 | 1  | 0   |
| 0 | 1 | 0 | 0  | 0   |
| 0 | 1 | 1 | 1  | 1   |
| 1 | 0 | 0 | 0  | 0   |
| 1 | 0 | 1 | 0  | 1   |
| 1 | 1 | 0 | 1  | 1   |
| 1 | 1 | 1 | 1  | 1   |

These five operations (bitwise logic, rotation, shifting, modular addition, and Ch/Maj) are the foundation for the rest of the implementation. Make sure they are understood before moving on to message padding in Step 6.
