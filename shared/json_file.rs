//! Keeps data in a JSON file.

use std::{
    cell::Cell,
    fs::{self, File},
    io::{self, Write},
    path::PathBuf,
};

use serde::{Serialize, de::DeserializeOwned};

pub struct JsonFile {
    path: PathBuf,
    /// Whether the file could not be read and could not be renamed either.
    is_unreadable: Cell<bool>,
}

impl JsonFile {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            is_unreadable: Cell::new(false),
        }
    }

    /// Returns the default if the file does not exist yet. A file that cannot
    /// be read is renamed, so the next write does not overwrite it.
    pub fn read<T: DeserializeOwned + Default>(&self) -> io::Result<T> {
        let result = match fs::read(&self.path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
            Err(error) => Err(error),
            Ok(json) => serde_json::from_slice(&json).map_err(io::Error::from),
        };
        if result.is_err()
            && let Err(error) = self.set_aside()
        {
            tracing::error!("Could not rename {}: {error}", self.path.display());
            self.is_unreadable.set(true);
        }
        result
    }

    fn set_aside(&self) -> io::Result<()> {
        fs::rename(&self.path, self.unused_unreadable_path()?)
    }

    /// `.unreadable`, or `.unreadable-2` and so on if that is taken.
    fn unused_unreadable_path(&self) -> io::Result<PathBuf> {
        let mut path = self.path.with_extension("unreadable");
        let mut number = 1;
        while path.try_exists()? {
            number += 1;
            path = self.path.with_extension(format!("unreadable-{number}"));
        }
        Ok(path)
    }

    /// Writes a second file and swaps it in, so a crash halfway cannot
    /// damage the saved data. Fails if that would replace a file that could
    /// not be read.
    pub fn write<T: Serialize + ?Sized>(&self, data: &T) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let new_path = self.path.with_extension("new");
        let mut file = File::create(&new_path)?;
        file.write_all(&serde_json::to_vec(data)?)?;
        file.sync_all()?;
        if self.is_unreadable.get() {
            self.set_aside()?;
            self.is_unreadable.set(false);
        }
        fs::rename(&new_path, &self.path)
    }
}

/// For tests of anything kept in a `JsonFile`.
#[cfg(test)]
pub mod test_dir {
    use super::*;

    /// A folder that does not exist yet and is removed after the test.
    pub struct TestDir(PathBuf);

    impl TestDir {
        pub fn new() -> Self {
            Self(std::env::temp_dir().join(format!("structure-{}", uuid::Uuid::new_v4())))
        }

        pub fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }

        /// A file that already exists.
        pub fn file(&self, name: &str, contents: &str) -> JsonFile {
            fs::create_dir_all(&self.0).unwrap();
            fs::write(self.path(name), contents).unwrap();
            JsonFile::new(self.path(name))
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs::Permissions, os::unix::fs::PermissionsExt};

    use super::{test_dir::TestDir, *};

    #[test]
    fn is_empty_before_the_first_write() {
        let file = JsonFile::new(TestDir::new().path("data.json"));
        assert_eq!(file.read::<Vec<String>>().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn reads_what_was_written_last() {
        let dir = TestDir::new();
        let file = JsonFile::new(dir.path("data.json"));
        file.write(&["Bench press"]).unwrap();
        let data = ["Bench press", "Développé \"couché\" 🏋️"];
        file.write(&data).unwrap();
        assert_eq!(file.read::<Vec<String>>().unwrap(), data);
    }

    #[test]
    fn every_unreadable_file_is_kept() {
        let dir = TestDir::new();
        for contents in ["first", "second", "third"] {
            let file = dir.file("data.json", contents);
            assert!(file.read::<Vec<String>>().is_err());
            file.write(&["Bench press"]).unwrap();
            assert_eq!(file.read::<Vec<String>>().unwrap(), ["Bench press"]);
        }
        let kept = ["data.unreadable", "data.unreadable-2", "data.unreadable-3"]
            .map(|name| fs::read_to_string(dir.path(name)).unwrap());
        assert_eq!(kept, ["first", "second", "third"]);
    }

    #[test]
    fn an_unreadable_file_that_could_not_be_renamed_is_renamed_before_writing() {
        let dir = TestDir::new();
        let file = dir.file("data.json", "not json");
        let allow_changes = |allow| {
            let mode = if allow { 0o700 } else { 0o500 };
            fs::set_permissions(dir.path(""), Permissions::from_mode(mode)).unwrap();
        };

        allow_changes(false);
        let result = file.read::<Vec<String>>();
        allow_changes(true);
        // The reason it is unreadable, not why it could not be renamed.
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);

        file.write(&["Bench press"]).unwrap();
        file.write(&["Push-up"]).unwrap();
        assert_eq!(file.read::<Vec<String>>().unwrap(), ["Push-up"]);
        let kept = fs::read_to_string(dir.path("data.unreadable")).unwrap();
        assert_eq!(kept, "not json");
        assert!(!dir.path("data.unreadable-2").exists());
    }

    #[test]
    fn an_unreadable_file_that_cannot_be_renamed_is_never_replaced() {
        let dir = TestDir::new();
        // Long enough that only the name ending in `.unreadable` is too long.
        let name = format!("{}.json", "a".repeat(248));
        let file = dir.file(&name, "not json");
        assert!(file.read::<Vec<String>>().is_err());
        for _ in 0..2 {
            assert!(file.write(&["Bench press"]).is_err());
            assert_eq!(fs::read_to_string(dir.path(&name)).unwrap(), "not json");
        }
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_a_missing_file() {
        let dir = TestDir::new();
        // Reading a folder fails with another error than "not found".
        fs::create_dir_all(dir.path("data.json")).unwrap();
        let file = JsonFile::new(dir.path("data.json"));
        assert!(file.read::<Vec<String>>().is_err());
        assert!(dir.path("data.unreadable").is_dir());
    }

    #[test]
    fn a_failed_write_keeps_what_was_written_before() {
        let dir = TestDir::new();
        let file = dir.file("data.json", r#"["Bench press"]"#);
        // Fails halfway: JSON cannot have a list as a key.
        let unwritable = HashMap::from([(vec![1], 1)]);
        assert!(file.write(&unwritable).is_err());
        assert_eq!(file.read::<Vec<String>>().unwrap(), ["Bench press"]);

        // Also when there is no place for the new file.
        fs::remove_file(dir.path("data.new")).unwrap();
        fs::create_dir(dir.path("data.new")).unwrap();
        assert!(file.write(&["Push-up"]).is_err());
        assert_eq!(file.read::<Vec<String>>().unwrap(), ["Bench press"]);
    }
}
