//! macOS et Linux : relance de l'application une fois ce processus terminé. Un `sh`
//! détaché attend la fin du PID courant (l'application a le temps d'enregistrer son état
//! et de libérer ses fichiers), puis exécute la commande donnée.
use crate::Error;
use std::{
    ffi::OsString,
    path::Path,
    process::{Command, Stdio},
};

/// `$0` : PID à attendre ; `$@` : la commande, sans passer par l'interprétation du shell.
/// Programme introuvable ou non exécutable : signalé sur la sortie d'erreur.
const SCRIPT: &str = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done
[ -x "$1" ] && exec "$@" 2>/dev/null
echo "update: the application could not be restarted, $1 cannot be run" >&2"#;

/// Exécute `program arguments…` quand le processus courant sera terminé.
pub(crate) fn after_exit(program: OsString, arguments: Vec<OsString>) -> Result<(), Error> {
    if !Path::new(&program).is_file() {
        let name = program.to_string_lossy();
        return Err(Error::Restart(format!("{name} does not exist")));
    }
    Command::new("/bin/sh")
        .arg("-c")
        .arg(SCRIPT)
        .arg(std::process::id().to_string())
        .arg(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .map(drop)
        .map_err(|e| Error::Restart(format!("/bin/sh did not start ({e})")))
}

/// Arguments de l'application en cours (sans le programme).
pub(crate) fn current_arguments() -> Vec<OsString> {
    std::env::args_os().skip(1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_program_is_reported() {
        let error = after_exit("/nonexistent/app".into(), Vec::new()).unwrap_err();
        assert!(matches!(error, Error::Restart(reason) if reason.contains("/nonexistent/app")));
    }
}
