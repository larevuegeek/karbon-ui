//! Chemin du programme en cours, encore valable quand son fichier a été remplacé.
use std::path::{Path, PathBuf};

/// Suffixe du chemin donné par Linux quand le fichier du programme a été remplacé.
const DELETED: &str = " (deleted)";

/// Fichier du programme en cours.
pub(crate) fn current() -> std::io::Result<PathBuf> {
    std::env::current_exe().map(|path| replaced(path, Path::exists))
}

/// Retire « (deleted) » si ce chemin n'existe pas et que le nom sans suffixe existe.
fn replaced(path: PathBuf, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let clean = path
        .to_str()
        .and_then(|text| text.strip_suffix(DELETED))
        .map(PathBuf::from);
    match clean {
        Some(clean) if !exists(&path) && exists(&clean) => clean,
        _ => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chemin retenu quand seuls `files` existent.
    fn resolve(path: &str, files: &[&str]) -> PathBuf {
        replaced(path.into(), |file| {
            files.iter().any(|f| Path::new(f) == file)
        })
    }

    #[test]
    fn an_untouched_program_keeps_its_path() {
        assert_eq!(
            resolve("/usr/bin/app", &["/usr/bin/app"]),
            Path::new("/usr/bin/app")
        );
    }

    #[test]
    fn a_replaced_program_is_the_new_file() {
        assert_eq!(
            resolve("/usr/bin/app (deleted)", &["/usr/bin/app"]),
            Path::new("/usr/bin/app")
        );
    }

    #[test]
    fn a_removed_program_keeps_the_path_of_the_system() {
        assert_eq!(
            resolve("/usr/bin/app (deleted)", &[]),
            Path::new("/usr/bin/app (deleted)")
        );
    }

    #[test]
    fn a_file_really_named_that_way_is_kept() {
        assert_eq!(
            resolve("/opt/app (deleted)", &["/opt/app (deleted)", "/opt/app"]),
            Path::new("/opt/app (deleted)")
        );
    }

    #[test]
    fn the_test_program_exists() {
        assert!(current().is_ok_and(|path| path.exists()));
    }
}
