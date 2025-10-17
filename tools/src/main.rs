use ark_bn254::{Fq, Fr, G1Affine, G1Projective};
use ark_ec::scalar_mul::variable_base::VariableBaseMSM;
use ark_ff::{BigInt, PrimeField};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::str::FromStr;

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
        #[arg(
            long,
            help = "Path to CSV file containing scalars and points for MSM computation"
        )]
        input: String,
        #[arg(
            long,
            default_value = "./output.csv",
            help = "Path to output CSV file for results"
        )]
        output: String,
    },
}

#[derive(Deserialize, Debug)]
struct MsmRecord {
    #[serde(flatten)]
    fields: HashMap<String, String>,
}

impl MsmRecord {
    fn get_scalars(&self) -> Vec<String> {
        let mut scalars = Vec::new();
        let mut i = 0;
        while let Some(scalar) = self.fields.get(&format!("k{}", i)) {
            scalars.push(scalar.clone());
            i += 1;
        }
        scalars
    }

    fn get_point(&self, index: usize) -> Option<(String, String)> {
        let x = self.fields.get(&format!("X{}", index))?;
        let y = self.fields.get(&format!("Y{}", index))?;
        Some((x.clone(), y.clone()))
    }

    fn get_all_points(&self) -> Vec<(String, String)> {
        let mut points = Vec::new();
        let mut i = 0;
        while let Some(point) = self.get_point(i) {
            points.push(point);
            i += 1;
        }
        points
    }
}

#[derive(Serialize)]
struct OutputRecord {
    index: usize,
    x: String,
    y: String,
}

// Helper function to convert BigInt<4> to 256-bit binary string
fn main() {
    println!("=== Start MSM ===");
    let cli = Cli::parse();

    match cli.cmd {
        Commands::Msm { input, output } => {
            let records = read_inputs(input.as_str()).expect("Failed to read input file");
            let mut all_results = Vec::new();

            println!("Processing {} MSM test vectors...", records.len());

            for (test_idx, record) in records.iter().enumerate() {
                println!("\n=== Processing test vector {} ===", test_idx);

                // Get scalar strings and point coordinate strings
                let scalar_strings = record.get_scalars();
                let point_strings = record.get_all_points();

                // Ensure we have the same number of scalars and points
                assert_eq!(
                    scalar_strings.len(),
                    point_strings.len(),
                    "Number of scalars and points must match"
                );

                println!(
                    "  Converting {} scalar-point pairs to field elements...",
                    scalar_strings.len()
                );

                // Convert strings to field elements
                let scalars: Vec<Fr> = scalar_strings
                    .iter()
                    .map(|s| Fr::new(BigInt::<4>::from_str(s).expect("Failed to parse scalar")))
                    .collect();
                println!("SCALARS: {scalars:?}");

                // Convert Jacobian coordinates to affine points
                let points: Vec<G1Affine> = point_strings
                    .iter()
                    .map(|(x, y)| convert_to_big_int(x, y).expect("Failed to convert point"))
                    .collect();
                println!("POINTS: {points:?}");

                println!("  Performing MSM computation...");

                // Perform MSM: k0*P0 + k1*P1 + k2*P2 + ... + kn*Pn
                let result: G1Projective =
                    <G1Projective as VariableBaseMSM>::msm(&points, &scalars)
                        .expect("MSM computation failed");
                println!("RESULT_proj: {result:?}");

                println!("  MSM result computed successfully");

                all_results.push(result);
            }

            // Write results to CSV
            println!("\nWriting results to: {}", output);
            write_results_to_csv(output.as_str(), &all_results)
                .expect("Failed to write results to CSV");

            println!(
                "=== MSM computation complete. Results written to: {} ===",
                output
            );
        }
    };
}

// We need to convert: Jacobian to Projective, then Projective to Affine
fn convert_to_big_int(x_str: &str, y_str: &str) -> Result<G1Affine, Box<dyn Error>> {
    let x_aff = Fq::new(BigInt::<4>::from_str(x_str).expect("Failed to parse decimal string"));
    let y_aff = Fq::new(BigInt::<4>::from_str(y_str).expect("Failed to parse decimal string"));
    println!("x_aff is: {x_aff:?}");
    println!("y_aff is: {y_aff:?}");

    let affine = G1Affine::new(x_aff, y_aff);
    //let projective: G1Projective = affine.into();

    Ok(affine)
}

fn read_inputs(file: &str) -> Result<Vec<MsmRecord>, Box<dyn Error>> {
    let file = File::open(file)?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(file);

    let headers = reader.headers()?.clone();
    let mut records = Vec::new();

    for result in reader.records() {
        let string_record = result?;
        let mut fields = HashMap::new();

        // Manually build HashMap from StringRecord to ensure everything is a string
        for (header, value) in headers.iter().zip(string_record.iter()) {
            fields.insert(header.to_string(), value.to_string());
        }

        let record = MsmRecord { fields };
        records.push(record);
    }

    Ok(records)
}

fn write_results_to_csv(file_path: &str, products: &[G1Projective]) -> Result<(), Box<dyn Error>> {
    let file = File::create(file_path)?;
    let mut writer = csv::Writer::from_writer(file);

    for (i, product) in products.iter().enumerate() {
        //convert projective to affine
        let affine: G1Affine = (*product).into();
        println!("RESULT_aff {affine:?}");

        let record = OutputRecord {
            index: i,
            x: affine.x.into_bigint().to_string(),
            y: affine.y.into_bigint().to_string(),
        };
        writer.serialize(record)?;
    }

    writer.flush()?;
    Ok(())
}
