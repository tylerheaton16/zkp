# MSM Test Vector Generator

A Rust-based tool for generating test vectors for Multi-Scalar Multiplication (MSM) operations on elliptic curves, specifically designed for the BN254 curve.

## Overview

This tool reads scalar values and elliptic curve points from CSV files, performs Multi-Scalar Multiplication for each scalar-point pair, and outputs the results in projective coordinates (x, y, z).

## Prerequisites

- Rust (edition 2024)
- Cargo

## Installation

Clone the repository and build the project:

```bash
cargo build
```

## Usage

Run the MSM computation with the following command:

```bash
cargo run -- msm --points vectors/input/points/points.csv --scalars vectors/input/scalars/scalars.csv --output ./projective.csv
```

### Command Arguments

- `--points`: Path to CSV file containing elliptic curve points (x, y coordinates in binary format)
- `--scalars`: Path to CSV file containing scalar values (in binary format)
- `--output`: Path to output CSV file for results (default: `./output.csv`)

## Input Format

### Scalars CSV (`scalars.csv`)
Contains scalar values in binary format:
```csv
scalars,
10110001010101001,
1010001100101,
101010,
```

### Points CSV (`points.csv`)
Contains elliptic curve points with x and y coordinates in binary format:
```csv
x,y
0000000000000000000000000000000000001, 00000000000000010
00000000000001, 000010
000000000000000000000000000000000000000000000001, 00000010
```

## Output Format

The tool generates a CSV file with projective coordinates (x, y, z) in decimal format:

```csv
index,x,y,z
0,17437330248916775119271932365829659054766987746739775299837304237802848671052,19666824543967213348041618336850241099051320428473673329053876204503220047938,4511601983213975723323456684621617177735128668577505667615445782557319864408
...
```

## Dependencies

- `ark-bls12-381`: BLS12-381 elliptic curve implementation
- `ark-bn254`: BN254 elliptic curve implementation
- `ark-ec`: Elliptic curve operations
- `ark-ff`: Finite field arithmetic
- `clap`: Command-line argument parsing
- `csv`: CSV file I/O
- `serde`: Serialization/deserialization
- `rand`: Random number generation

## License

[Add your license information here]
