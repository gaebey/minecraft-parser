use std::io;
use std::io::prelude::*;
use std::fs::File;

fn main() -> io::Result<()> {
    
    println!("reading...");

    let mut f = File::open("error.txt")?;
    let mut buffer = [0; 4000];

    let mut buffer = String::new();
    f.read_to_string(&mut buffer)?;
    
    println!("{:?}", buffer);

    Ok(())
}