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
# Development build
cargo build

# Release build (optimized)
cargo build --release
```

The release build will create an executable at `target/release/msm-gen`.

## Usage

### Running with Cargo

Run the MSM computation with the following command:

```bash
# Development mode
cargo run -- msm --input vectors/input/msm_samples_1_1.csv --output ./output.csv

# Release mode (faster performance)
cargo run --release -- msm --input vectors/input/msm_samples_1_1.csv --output ./output.csv
```

### Running the Executable Directly

After building in release mode, you can run the executable directly:

```bash
./target/release/msm-gen msm --input vectors/input/msm_samples_1_1.csv --output ./output.csv
```

### Command Arguments

- `--input`: Path to CSV file containing scalars and points for MSM computation (in decimal format)
- `--output`: Path to output CSV file for results (default: `./output.csv`)

## Input Format

The input CSV file contains scalar-point pairs where each row represents one MSM test vector. Columns are formatted as `k0, X0, Y0, k1, X1, Y1, k2, X2, Y2, ...` where:
- `k{i}`: Scalar values in decimal format
- `X{i}, Y{i}`: Elliptic curve point coordinates in decimal format

Example:
```csv
k0,X0,Y0,k1,X1,Y1,k2,X2,Y2,result_X,result_Y
21693578651548381979141200148041646953973497300960005916876909323217081145668,15383269022517357967857906651763843009006741095875956932945789332955861116695,2347102322100112885369072592478781201302534015215051203278020332567601256880,17565043111222171268525475650729601069403961670770376568117166303885379433349,3921343721359205808984340417343588333950209357411049755029232829583049570515,7930254364260237752855118029070641502329469130603898857393929364534878978134,8417937420248289914342906072599049794810201320887646310896008721162218001739,16541362933326415582212791125448463195242550326623175906295444118886607710273,3863467881911574857506664093995568040992031857057612376826707525206653308765,9790169458991440100668175055520505853294815254157783344294785818726340613166,18004838942762190089054994900202915643523962292409234885651538106289531731565
```

Note: The `result_X` and `result_Y` columns are optional and can be used for verification purposes.

## Output Format

The tool generates a CSV file with affine coordinates (x, y) in decimal format:

```csv
index,x,y
0,9790169458991440100668175055520505853294815254157783344294785818726340613166,18004838942762190089054994900202915643523962292409234885651538106289531731565
1,...,...
```

Each row contains:
- `index`: The test vector index
- `x`: The x-coordinate of the resulting point in decimal format
- `y`: The y-coordinate of the resulting point in decimal format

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
