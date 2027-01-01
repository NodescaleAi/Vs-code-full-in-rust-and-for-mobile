//! Filesystem operations for a workspace, with canonical-path boundary checks.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// A workspace rooted at a filesystem directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// Creates a workspace from a root path.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the workspace root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolves a relative path while rejecting parent and root components.
    ///
    /// This is a lexical guard. Filesystem operations below additionally
    /// canonicalize existing paths and their parents to prevent symlink escapes.
    pub fn resolve_relative(&self, relative: &Path) -> Option<PathBuf> {
        if relative.is_absolute()
            || relative.components().any(|part| {
                matches!(part, Component::ParentDir | Component::RootDir | Component::Prefix(_))
            })
        {
            return None;
        }
        Some(self.root.join(relative))
    }

    fn canonical_root(&self) -> io::Result<PathBuf> {
        fs::canonicalize(&self.root)
    }

    fn existing_path(&self, relative: &Path) -> io::Result<PathBuf> {
        let candidate = self.resolve_relative(relative).ok_or_else(invalid_path)?;
        let root = self.canonical_root()?;
        let canonical = fs::canonicalize(candidate)?;
        if canonical == root || canonical.starts_with(&root) {
            Ok(canonical)
        } else {
            Err(permission_denied())
        }
    }

    fn destination_path(&self, relative: &Path) -> io::Result<PathBuf> {
        let candidate = self.resolve_relative(relative).ok_or_else(invalid_path)?;
        let name = candidate.file_name().ok_or_else(invalid_path)?;
        let parent = candidate.parent().ok_or_else(invalid_path)?;
        let root = self.canonical_root()?;
        let canonical_parent = fs::canonicalize(parent)?;
        if canonical_parent != root && !canonical_parent.starts_with(&root) {
            return Err(permission_denied());
        }
        Ok(canonical_parent.join(name))
    }

    /// Reads a UTF-8 file from inside the workspace.
    pub fn read_file(&self, relative: &Path) -> io::Result<String> {
        fs::read_to_string(self.existing_path(relative)?)
    }

    /// Creates all missing directories below the workspace root.
    /// Existing components must be directories and every resolved component
    /// is checked against the canonical workspace root.
    pub fn create_directories(&self, relative: &Path) -> io::Result<()> {
        if relative.as_os_str().is_empty() { return Ok(()); }
        let mut current = self.canonical_root()?;
        for component in relative.components() {
            let Component::Normal(name) = component else { return Err(invalid_path()); };
            current.push(name);
            match fs::create_dir(&current) {
                Ok(()) => {},
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    let metadata = fs::symlink_metadata(&current)?;
                    if metadata.file_type().is_symlink() || !metadata.is_dir() {
                        return Err(permission_denied());
                    }
                },
                Err(error) => return Err(error),
            }
            let canonical = fs::canonicalize(&current)?;
            let root = self.canonical_root()?;
            if canonical != root && !canonical.starts_with(&root) { return Err(permission_denied()); }
            current = canonical;
        }
        Ok(())
    }

    /// Creates a new file and refuses to overwrite an existing file.
    pub fn create_file(&self, relative: &Path, contents: &str) -> io::Result<()> {
        use std::io::Write;
        let path = self.destination_path(relative)?;
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)?;
        file.write_all(contents.as_bytes())
    }

    /// Writes a file, replacing its contents when it already exists.
    pub fn write_file(&self, relative: &Path, contents: &str) -> io::Result<()> {
        fs::write(self.existing_or_new_path(relative)?, contents)
    }

    fn existing_or_new_path(&self, relative: &Path) -> io::Result<PathBuf> {
        let candidate = self.resolve_relative(relative).ok_or_else(invalid_path)?;
        match fs::symlink_metadata(&candidate) {
            Ok(_) => self.existing_path(relative),
            Err(error) if error.kind() == io::ErrorKind::NotFound => self.destination_path(relative),
            Err(error) => Err(error),
        }
    }

    /// Creates one directory inside the workspace.
    pub fn create_directory(&self, relative: &Path) -> io::Result<()> {
        fs::create_dir(self.destination_path(relative)?)
    }

    /// Lists direct children, sorted by file name. Symlinks are identified but never followed.
    pub fn list_directory(&self, relative: &Path) -> io::Result<Vec<WorkspaceEntry>> {
        let directory = if relative.as_os_str().is_empty() {
            self.canonical_root()?
        } else {
            self.existing_path(relative)?
        };
        if !directory.is_dir() {
            return Err(io::Error::new(io::ErrorKind::NotADirectory, "workspace path is not a directory"));
        }

        let mut entries = Vec::new();
        for item in fs::read_dir(directory)? {
            let item = item?;
            let file_type = item.file_type()?;
            let kind = if file_type.is_symlink() {
                EntryKind::Symlink
            } else if file_type.is_dir() {
                EntryKind::Directory
            } else {
                EntryKind::File
            };
            entries.push(WorkspaceEntry {
                name: item.file_name().to_string_lossy().into_owned(),
                relative_path: relative.join(item.file_name()),
                kind,
            });
        }
        entries.sort_by_key(|entry| entry.name.to_lowercase());
        Ok(entries)
    }

    /// Renames or moves a file/directory without allowing either side outside the workspace.
    pub fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let source = self.existing_path(from)?;
        let destination = self.destination_path(to)?;
        fs::rename(source, destination)
    }

    /// Deletes a file, directory, or symlink without following the final symlink.
    pub fn delete(&self, relative: &Path) -> io::Result<()> {
        let candidate = self.resolve_relative(relative).ok_or_else(invalid_path)?;
        let root = self.canonical_root()?;
        let parent = candidate.parent().ok_or_else(invalid_path)?;
        let canonical_parent = fs::canonicalize(parent)?;
        if canonical_parent != root && !canonical_parent.starts_with(&root) {
            return Err(permission_denied());
        }
        if canonical_parent == root && candidate.file_name().is_none() {
            return Err(permission_denied());
        }
        let metadata = fs::symlink_metadata(&candidate)?;
        if metadata.file_type().is_symlink() || metadata.is_file() {
            fs::remove_file(candidate)
        } else if metadata.is_dir() {
            fs::remove_dir_all(candidate)
        } else {
            Err(io::Error::new(io::ErrorKind::InvalidInput, "unsupported filesystem entry"))
        }
    }
}

/// Entry kind shown by the Explorer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
}

/// A direct child in a workspace directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkspaceEntry {
    pub name: String,
    pub relative_path: PathBuf,
    pub kind: EntryKind,
}

fn invalid_path() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "path must be relative and stay inside the workspace")
}

fn permission_denied() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "path escapes workspace boundary")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("nodescale-workspace-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).expect("create test directory");
            Self(path)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn creates_reads_lists_renames_and_deletes_files() {
        let temp = TestDir::new();
        let workspace = Workspace::new(&temp.0);
        workspace.create_directory(Path::new("src")).unwrap();
        workspace.create_file(Path::new("src/main.rs"), "fn main() {}").unwrap();
        assert_eq!(workspace.read_file(Path::new("src/main.rs")).unwrap(), "fn main() {}");
        let entries = workspace.list_directory(Path::new("src")).unwrap();
        assert_eq!(entries[0].name, "main.rs");
        assert_eq!(entries[0].kind, EntryKind::File);
        workspace.write_file(Path::new("src/main.rs"), "fn main() { println!(\"saved\"); }").unwrap();
        assert_eq!(workspace.read_file(Path::new("src/main.rs")).unwrap(), "fn main() { println!(\"saved\"); }");
        workspace.rename(Path::new("src/main.rs"), Path::new("src/app.rs")).unwrap();
        assert_eq!(workspace.read_file(Path::new("src/app.rs")).unwrap(), "fn main() { println!(\"saved\"); }");
        workspace.delete(Path::new("src/app.rs")).unwrap();
        assert!(workspace.read_file(Path::new("src/app.rs")).is_err());
    }

    #[test]
    fn creates_nested_directories_and_rejects_file_components() {
        let temp = TestDir::new();
        let workspace = Workspace::new(&temp.0);
        workspace.create_directories(Path::new("src/nested/modules")).unwrap();
        assert!(temp.0.join("src/nested/modules").is_dir());
        workspace.create_file(Path::new("blocker"), "x").unwrap();
        assert!(workspace.create_directories(Path::new("blocker/child")).is_err());
    }

    #[test]
    fn refuses_parent_traversal_and_absolute_paths() {
        let temp = TestDir::new();
        let workspace = Workspace::new(&temp.0);
        assert!(workspace.read_file(Path::new("../outside")).is_err());
        assert!(workspace.create_file(Path::new("/tmp/outside"), "no").is_err());
    }

    #[test]
    fn refuses_to_overwrite_existing_files_on_create() {
        let temp = TestDir::new();
        let workspace = Workspace::new(&temp.0);
        workspace.create_file(Path::new("a.txt"), "one").unwrap();
        assert!(workspace.create_file(Path::new("a.txt"), "two").is_err());
        assert_eq!(workspace.read_file(Path::new("a.txt")).unwrap(), "one");
    }
}
