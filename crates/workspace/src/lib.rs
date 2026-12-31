//! Workspace identity and path validation primitives.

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
    /// This is a lexical guard, not a substitute for canonical-path checks
    /// when following symlinks or accessing untrusted files.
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_normal_relative_paths() {
        let workspace = Workspace::new("/project");
        assert_eq!(
            workspace.resolve_relative(Path::new("src/main.rs")),
            Some(PathBuf::from("/project/src/main.rs"))
        );
    }

    #[test]
    fn rejects_parent_traversal_and_absolute_paths() {
        let workspace = Workspace::new("/project");
        assert!(workspace.resolve_relative(Path::new("../secret")).is_none());
        assert!(workspace.resolve_relative(Path::new("/etc/passwd")).is_none());
    }
}
