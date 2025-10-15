use ark_bn254::{Fq, Fr, G1Affine, G1Projective};
use ark_ec::scalar_mul::variable_base::VariableBaseMSM;
use ark_ff::{BigInteger256, PrimeField};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::File;
#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = "Test vector output generation for MSM for a given curve"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    Msm {
        #[arg(long, help = "Path to CSV file containing points")]
        points: String,
        #[arg(long, help = "Path to CSV file containing scalars")]
        scalars: String,
        #[arg(long, default_value = "./output.csv", help = "Path to output CSV file for results")]
        output: String,
    },
}

#[derive(Deserialize)]
struct PointRecord {
    x: String,
    y: String,
}
#[derive(Deserialize)]
struct ScalarRecord {
    scalars: String,
}

#[derive(Serialize)]
struct OutputRecord {
    index: usize,
    x: String,
    y: String,
    z: String,
}

// Helper function to convert BigInt<4> to 256-bit binary string
fn main() {
    println!("=== Start MSM ===");
    let cli = Cli::parse();

    match cli.cmd {
        Commands::Msm { points, scalars, output } => {
            let scalars = read_scalars(scalars.as_str()).expect("Failed to read scalars");
            let points = read_points(points.as_str()).expect("Failed to read points");

            // Ensure we have the same number of scalars and points
            assert_eq!(
                scalars.len(),
                points.len(),
                "Number of scalars and points must match"
            );

            // Perform MSM for each scalar-point pair
            let mut msm_products = Vec::new();
            for (scalar, point) in scalars.iter().zip(points.iter()) {
                let product: G1Projective =
                    <G1Projective as VariableBaseMSM>::msm(&[*point], &[*scalar])
                        .expect("Failed MSM multiply");
                msm_products.push(product);
            }

            // Write results to CSV
            write_results_to_csv(output.as_str(), &msm_products)
                .expect("Failed to write results to CSV");

            println!("=== MSM computation complete. Results written to: {} ===", output);
        }
    };
}

fn read_scalars(file: &str) -> Result<Vec<Fr>, Box<dyn Error>> {
    let file = File::open(file)?;
    let mut reader = csv::Reader::from_reader(file);
    let mut scalars = Vec::new();

    for result in reader.deserialize() {
        let record: ScalarRecord = result?;
        let binary_str = record.scalars.trim();
        let padded = format!("{:0>256}", binary_str);

        //TODO: make the number of limbs dependent on the scalar size for a curve
        //For bn_254, extract 4 limbs from a 254 bit scalar
        let limb0 = u64::from_str_radix(&padded[192..256], 2)?; // bits [0..63]
        let limb1 = u64::from_str_radix(&padded[128..192], 2)?; // bits [64..127]
        let limb2 = u64::from_str_radix(&padded[64..128], 2)?; // bits [128..191]
        let limb3 = u64::from_str_radix(&padded[0..64], 2)?; // bits [192..255]

        let big_int = BigInteger256::new([limb0, limb1, limb2, limb3]);
        scalars.push(Fr::new(big_int));
    }

    Ok(scalars)
}
fn read_points(file_path: &str) -> Result<Vec<G1Affine>, Box<dyn Error>> {
    let file = File::open(file_path)?;
    let mut reader = csv::Reader::from_reader(file);
    let mut points = Vec::new();

    for result in reader.deserialize() {
        let record: PointRecord = result?;
        let x_str = record.x.trim();
        let y_str = record.y.trim();
        let x_padded = format!("{:0>256}", x_str);
        let y_padded = format!("{:0>256}", y_str);

        //x
        let limb_x0 = u64::from_str_radix(&x_padded[192..256], 2)?; // bits [0..63]
        let limb_x1 = u64::from_str_radix(&x_padded[128..192], 2)?; // bits [64..127]
        let limb_x2 = u64::from_str_radix(&x_padded[64..128], 2)?; // bits [128..191]
        let limb_x3 = u64::from_str_radix(&x_padded[0..64], 2)?; // bits [192..255]
        //y
        let limb_y0 = u64::from_str_radix(&y_padded[192..256], 2)?; // bits [0..63]
        let limb_y1 = u64::from_str_radix(&y_padded[128..192], 2)?; // bits [64..127]
        let limb_y2 = u64::from_str_radix(&y_padded[64..128], 2)?; // bits [128..191]
        let limb_y3 = u64::from_str_radix(&y_padded[0..64], 2)?; // bits [192..255]

        let x = Fq::new(BigInteger256::new([limb_x0, limb_x1, limb_x2, limb_x3]));
        let y = Fq::new(BigInteger256::new([limb_y0, limb_y1, limb_y2, limb_y3]));
        points.push(G1Affine::new(x, y));
    }

    Ok(points)
}

fn write_results_to_csv(file_path: &str, products: &[G1Projective]) -> Result<(), Box<dyn Error>> {
    let file = File::create(file_path)?;
    let mut writer = csv::Writer::from_writer(file);

    for (i, product) in products.iter().enumerate() {
        // Convert projective coordinates to binary string format
        let x_bigint = product.x.into_bigint();
        let y_bigint = product.y.into_bigint();
        let z_bigint = product.z.into_bigint();

        let record = OutputRecord {
            index: i,
            //x: bigint_to_binary_string(x_bigint),
            //y: bigint_to_binary_string(y_bigint),
            //z: bigint_to_binary_string(z_bigint),
            x: x_bigint.to_string(),
            y: y_bigint.to_string(),
            z: z_bigint.to_string(),
        };
        writer.serialize(record)?;
    }

    writer.flush()?;
    Ok(())
}
//fn needed to convert BigInt<4> to binary in text file
#[allow(dead_code)]
fn bigint_to_binary_string(bigint: ark_ff::BigInt<4>) -> String {
    // Get the 4 limbs (u64 values in little-endian order)
    let limbs = bigint.0;

    // Format each limb as 64-bit binary, concatenating from highest to lowest
    // limbs[3] is most significant, limbs[0] is least significant
    format!("{:064b}{:064b}{:064b}{:064b}",
            limbs[3], limbs[2], limbs[1], limbs[0])
}
