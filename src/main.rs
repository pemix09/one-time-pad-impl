use clap::Parser;
use std::fs::{self, Metadata};
use rand::{rng, rngs::ThreadRng, Rng};

// usage: cargo run -- <file_path> --key-length <key_length> (if rust is installed)
// ./one-time-pad-impl <file_path> --key-length <key_length> (if compiled binary is used)
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long)]
    pub text_input_file: Option<String>,

    #[arg(long)]
    pub ciphered_output_file: Option<String>,

    #[arg(long)]
    pub key_output_file: Option<String>,

    #[arg(long)]
    pub ciphered_input_file: Option<String>,

    #[arg(long)]
    pub key_input_file: Option<String>,

    #[arg(long)]
    pub text_output_file: Option<String>,

    #[arg(long)]
    pub key_length: Option<u64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    check_program_mode(&args);
    Ok(())
}   

fn check_program_mode(args: &Args) {
    if args.text_input_file.is_some() && args.ciphered_output_file.is_some() && args.key_output_file.is_some() {
        let text_input = args.text_input_file.as_ref().unwrap();
        let ciphered_output = args.ciphered_output_file.as_ref().unwrap();
        let key_output = args.key_output_file.as_ref().unwrap();
        let file_length = get_key_length_from_file(text_input);
        let key_length = args.key_length.unwrap_or(file_length);
        encrypt_file_mode(text_input, ciphered_output, key_output, key_length);
    } else if args.ciphered_input_file.is_some() && args.key_input_file.is_some() && args.text_output_file.is_some() {
        let ciphered_input_file = args.ciphered_input_file.as_ref().unwrap();
        let key_input_file = args.key_input_file.as_ref().unwrap();
        let text_output_file = args.text_output_file.as_ref().unwrap();
        decrypt_file_mode(ciphered_input_file, key_input_file, text_output_file);
    } else {
        panic!("Invalid combination of arguments. Please provide the correct set of arguments for encryption or decryption.");
    }
}

fn encrypt_file_mode(text_input_file: &String, ciphered_output_file: &String, key_output_file: &String, key_length: u64) {
    let random_key: Vec<usize> = generate_random_key(key_length.try_into().unwrap());

    let file_content = fs::read_to_string(text_input_file)
        .expect(&format!("Failed to read input file, please ensure the file: {} exists", text_input_file));

    let input_bytes = file_content
        .bytes()
        .map(|b| b as usize)
        .collect::<Vec<usize>>();

    let ciphered_data = xor_data(
        &input_bytes,
        &random_key,
    );

    let ciphered_bytes: Vec<u8> = ciphered_data.iter().map(|&b| b as u8).collect();
    fs::write(ciphered_output_file, &ciphered_bytes).expect(&format!("Failed to write ciphered file: {}, ensure the path is correct and you have appropriate permissions", ciphered_output_file));
    println!("Ciphered text written to file: {}", ciphered_output_file);

    let key_bytes: Vec<u8> = random_key.iter().map(|&b| b as u8).collect();
    fs::write(key_output_file, &key_bytes).expect(&format!("Failed to write key file: {}, ensure the path is correct and you have appropriate permissions", key_output_file));
    println!("Key written to file: {}", key_output_file);
}

fn decrypt_file_mode(ciphered_input_file: &String, key_input_file: &String, text_output_file: &String) {
    // Read ciphered data
    let ciphered_bytes = fs::read(ciphered_input_file)
        .expect(&format!("Failed to read ciphered file: {}", ciphered_input_file));
    let ciphered_data: Vec<usize> = ciphered_bytes.iter().map(|&b| b as usize).collect();

    // Read key data
    let key_bytes = fs::read(key_input_file)
        .expect(&format!("Failed to read key file: {}", key_input_file));
    let key_data: Vec<usize> = key_bytes.iter().map(|&b| b as usize).collect();

    // Decrypt
    let deciphered_data = xor_data(&ciphered_data, &key_data);

    // Convert to string and write to output file
    let output_string = convert_bytes_to_string(&deciphered_data);
    fs::write(text_output_file, output_string)
        .expect(&format!("Failed to write output file: {}", text_output_file));
    println!("Decrypted text written to file: {}", text_output_file);
}

fn get_key_length_from_file(input_file_path: &String) -> u64 {
    let input_file_metadata: Metadata = match fs::metadata(&input_file_path) {
        Ok(metadata) => metadata,
        Err(e) => {
            panic!("Error retrieving file metadata: {}", e);
        }
    };

    input_file_metadata.len()
}

fn generate_random_key(key_length: usize) -> Vec<usize> {
    let mut rng: ThreadRng = rng();    
    let mut key: Vec<usize> = vec![0usize; key_length];    
    for i in 0..key_length {
        key[i] = rng.random_range(0..=255);
    }
    
    key
}

fn xor_data(data: &[usize], key: &[usize]) -> Vec<usize> {
    data.iter()
        .zip(key.iter())
        .map(|(data_byte, key_byte)| data_byte ^ key_byte)
        .collect()
}

fn convert_bytes_to_string(bytes: &[usize]) -> String {
    bytes.iter()
        .map(|&b| b as u8 as char)
        .collect()
}