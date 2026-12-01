use std::{fs::read_to_string, io, path::PathBuf};

// REVIEW: a struct holding only a path is arguably overkill; a free function
// `read_lines(path, delimiter)` would do the same job with less ceremony.
pub struct FileReader {
    file_path: PathBuf,
}

impl FileReader {
    pub fn new(file_path: impl Into<PathBuf>) -> Self {
        FileReader {
            file_path: file_path.into(),
        }
    }

    pub fn read(&self, delimiter: &str) -> io::Result<Vec<String>> {
        Ok(read_to_string(&self.file_path)?
            .trim_end() // drop trailing newline(s) so the last element isn't empty/"3\n"
            .split(delimiter)
            .map(String::from)
            .collect())
    }
}
