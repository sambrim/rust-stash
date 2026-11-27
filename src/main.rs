use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::process;

fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn main() {
    let photoname = prompt("Source image (example: photo.png): ");
    if !Path::new(&photoname).is_file() {
        eprintln!("File does not exist.");
        process::exit(1);
    }
    println!("File selected.");

    println!("If you are putting multiple files inside the image, make sure it's in a compressed file.");
    let zipfolder = prompt("File name, with file extension (example: file.zip): ");
    if !Path::new(&zipfolder).is_file() {
        eprintln!("File does not exist.");
        process::exit(1);
    }
    println!("File selected.");

    println!("Make the new image the same file extension as the original.");
    let newimagename = prompt("New image name, with extension (example: photo2.png): ");

    // Open input files and create the output file
    let mut photo_file = File::open(&photoname).expect("Failed to open source image");
    let mut zip_file = File::open(&zipfolder).expect("Failed to open archive file");
    let mut out_file = File::create(&newimagename).expect("Failed to create output image");

    // Stream binary contents sequentially (memory-safe even for large files)
    io::copy(&mut photo_file, &mut out_file).expect("Failed to write image data");
    io::copy(&mut zip_file, &mut out_file).expect("Failed to write archive data");

    println!("Done.");
    let _ = prompt("");
}
