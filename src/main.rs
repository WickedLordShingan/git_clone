#[allow(unused_imports)]
use flate2::read::ZlibDecoder;
#[allow(unused_imports)]
use std::fs;
use std::{env, io::Read};

fn decompress_data(hashed_contents: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut decoder = ZlibDecoder::new(&hashed_contents[..]);
    let mut decompressed_data: Vec<u8> = Vec::new();
    decoder.read_to_end(&mut decompressed_data)?;
    Ok(decompressed_data)
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let args: Vec<String> = env::args().collect();
    if args[1] == "init" {
        fs::create_dir(".git").unwrap();
        fs::create_dir(".git/objects").unwrap();
        fs::create_dir(".git/refs").unwrap();
        fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
        println!("Initialized git directory")
    } else if args[1] == "cat-file" {
        if args.len() < 4 {
            panic!("You have not specified the hash")
        }
        let dir: String = args[3].chars().take(2).collect();
        let filepath: String = args[3].chars().skip(2).collect();
        let overallpath = format!(".git/objects/{dir}/{filepath}");
        let hashed_contents: Vec<u8> = fs::read(overallpath).unwrap();

        let decompressed = decompress_data(&hashed_contents).unwrap();
        let data: Vec<u8> = decompressed
            .iter()
            .skip_while(|&b| *b != 0)
            .skip(1)
            .copied()
            .collect();
        let printable = String::from_utf8(data).unwrap();
        print!("{printable}");
    } else {
        println!("unknown command: {}", args[1])
    }
}
