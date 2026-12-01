use std::{fs::read_to_string, io, path::PathBuf};

pub struct FileReader {
    file_path: PathBuf,
}

impl FileReader {
    pub fn new(file_path: impl Into<PathBuf>) -> Self {
        FileReader {
            file_path: file_path.into(),
        }
    }

    pub fn read(&self, delimiter: &str) -> Result<Vec<String>, io::Error> {
        let mut res: Vec<String> = Vec::new();
        let input = read_to_string(&self.file_path)?;
        for elem in input.split(delimiter) {
            res.push(elem.to_string());
        }
        Ok(res)
    }
}
