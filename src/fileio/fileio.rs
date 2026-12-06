use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader, BufWriter, Write};

pub struct FileData {
    pub file_path: String,
    pub lines: Vec<String>,
}

pub fn read_file(file_path: &String) -> Result<FileData, io::Error> {
    let mut file_data: FileData = FileData {
        file_path: file_path.clone(),
        lines: Vec::new(),
    };

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        file_data.lines.push(line);
    }
    return Ok(file_data);
}

pub fn save_to_file(file_data: &FileData) -> Result<(), io::Error> {
    let file = File::create(&file_data.file_path)?;
    let mut writer = BufWriter::new(file);

    for line in &file_data.lines {
        writeln!(writer, "{}", line)?;
    }
    writer.flush()?;
    return Ok(());
}
