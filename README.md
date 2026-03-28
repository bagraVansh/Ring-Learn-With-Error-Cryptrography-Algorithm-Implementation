# Ring Learning With Errors (RLWE) Cryptography — Implementation in Rust

A from-scratch implementation of the **Ring Learning With Errors (RLWE)** cryptographic scheme in Rust, built as a learning and portfolio project.

> **Status:** Work in progress. Key generation is functional. Encryption and decryption are under active development.

---

## What is RLWE?

Ring Learning With Errors (RLWE) is a post-quantum cryptographic primitive. It operates over polynomial rings rather than integers, making it both efficient and resistant to attacks by quantum computers. RLWE forms the mathematical foundation of several modern cryptographic standards, including **Kyber (CRYSTALS-Kyber)** and **NewHope**.

The hardness assumption: given `(a, b = a·s + e)` in a polynomial ring, it is computationally infeasible to recover the secret polynomial `s` — even for a quantum adversary — when `e` is a small error polynomial sampled from a suitable distribution.

---

## Current Implementation Status

| Component         | Status          |
|-------------------|-----------------|
| Key Generation    | ✅ Implemented  |
| Encryption        | 🔧 In Progress  |
| Decryption        | 🔧 In Progress  |

### Key Generation
The key generation module produces a **public/private key pair** using the RLWE construction:
- Samples a public polynomial `a` uniformly at random from the ring `R_q = Z_q[x] / (x^n + 1)`
- Samples a secret polynomial `s` and error polynomial `e` from a discrete Gaussian (or binomial) distribution
- Computes the public key as `b = a·s + e (mod q)`
- Returns the key pair `(pk = (a, b), sk = s)`

---

## Project Structure

```
Ring-Learn-With-Error-Cryptography-Algorithm-Implementation/
├── src/
│   ├── main.rs          # Entry point
│   ├── keygen.rs        # Key generation (implemented)
│   ├── encrypt.rs       # Encryption (in progress)
│   └── decrypt.rs       # Decryption (in progress)
├── Cargo.toml
└── README.md
```

> **Note:** Directory structure may evolve as encryption/decryption are completed.

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- Cargo (bundled with Rust)

### Dependencies

See `Cargo.toml` for the full dependency list.

### Build

```bash
git clone https://github.com/<your-username>/Ring-Learn-With-Error-Cryptography-Algorithm-Implementation.git
cd Ring-Learn-With-Error-Cryptography-Algorithm-Implementation
cargo build
```

### Run

```bash
cargo run
```

<!-- TODO: Add specific CLI flags or example usage once encryption/decryption are complete -->

---

## Parameters

| Parameter | Description                          | Example Value |
|-----------|--------------------------------------|---------------|
| `n`       | Degree of the polynomial ring        | 1024          |
| `q`       | Modulus                              | 12289         |
| `σ`       | Std. deviation of error distribution | 8.0           |


---

## Roadmap

- [x] RLWE key generation
- [ ] Encryption function
- [ ] Decryption function
- [ ] End-to-end test: encrypt → decrypt round-trip
- [ ] Parameter benchmarking

---

## References

- Lyubashevsky, V., Peikert, C., Regev, O. — *On Ideal Lattices and Learning with Errors over Rings* (2010)
- [NIST Post-Quantum Cryptography Standardization](https://csrc.nist.gov/projects/post-quantum-cryptography)
- [CRYSTALS-Kyber Specification](https://pq-crystals.org/kyber/)

---