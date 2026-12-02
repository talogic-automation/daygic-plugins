//! Writes and reads the named files of a zip archive.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::ZipWriter;

/// Writes a zip archive with `entries`, in their order.
///
/// # Parameters
///
/// - `path`: the archive to write.
/// - `entries`: each file as `(name, bytes)`.
///
/// # Errors
///
/// Returns why the archive could not be written.
pub fn write_entries(path: &Path, entries: &[(&str, &[u8])]) -> Result<(), String> {
    let file = File::create(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut zip = ZipWriter::new(file);
    for (name, bytes) in entries {
        zip.start_file(*name, SimpleFileOptions::default())
            .and_then(|()| zip.write_all(bytes).map_err(Into::into))
            .map_err(|error| format!("{name}: {error}"))?;
    }
    zip.finish().map_err(|error| error.to_string())?;
    Ok(())
}

/// Reads every file of a zip archive.
///
/// # Parameters
///
/// - `path`: the archive.
///
/// # Returns
///
/// Each file's bytes by name.
///
/// # Errors
///
/// Returns why the archive could not be read.
#[cfg(test)]
pub fn read_entries(path: &Path) -> Result<std::collections::BTreeMap<String, Vec<u8>>, String> {
    use std::io::Read;
    use zip::ZipArchive;
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut zip = ZipArchive::new(file).map_err(|error| error.to_string())?;
    let mut entries = std::collections::BTreeMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| error.to_string())?;
        let name = entry.name().map_err(|error| error.to_string())?.to_string();
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        entries.insert(name, bytes);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_wrote() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("p.zip");
        write_entries(&path, &[("a.txt", b"one"), ("b.bin", &[0, 1, 2])]).unwrap();
        let entries = read_entries(&path).unwrap();
        assert_eq!(entries["a.txt"], b"one");
        assert_eq!(entries["b.bin"], [0, 1, 2]);
    }
}
