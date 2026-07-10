use std::collections::HashMap;
use std::fs::{File, read_to_string};
use std::io::Result;
use std::io::Write;

fn read_lines(filename: &str) -> Result<Vec<String>> {
    let mut result = Vec::new();

    for line in read_to_string(filename)?.lines() {
        result.push(line.to_string());
    }

    Ok(result)
}

fn write_line(line: &str, parsed: &mut File) -> Result<()> {
    parsed.write_all(line.as_bytes());
    parsed.write_all(b"\n");

    Ok(())
}

fn create_hash() -> HashMap<&'static str, bool> {
    let mut map = HashMap::new();

    map.insert("[main/WARN]:", true);
    map.insert("[main/ERROR]:", true);
    map.insert("Done", true);
    map.insert("thread/WARN]:", true);
    map.insert("thread/ERROR]:", true);

    map
}
fn main() -> Result<()> {
    let result = read_lines("error.txt")?;
    let log_dict = create_hash();

    let mut parsed = File::create("parsed.txt")?;

    for line in result {
        for word in line.split_whitespace() {
            if log_dict.contains_key(word) {
                write_line(&line, &mut parsed)?;
            }
        }
    }

    Ok(())
}
