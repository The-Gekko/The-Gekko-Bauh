//! Qué puede pedir un cliente y cómo se traduce a argumentos de `pacman`.
//!
//! Esta es la frontera de seguridad del helper: corre como root, así que solo acepta operaciones
//! cerradas y nombres o rutas que pasan la validación. Nunca se usa un shell, cada objetivo va
//! después de `--` (un nombre como `--config=/tmp/x` no puede colarse como opción) y no se reenvía
//! ninguna opción que venga del cliente.

use std::fmt;
use std::path::{Component, Path};

/// Máximo de objetivos por transacción: de sobra para un uso real y corta peticiones abusivas.
pub const MAX_TARGETS: usize = 1024;
/// Longitud máxima de un nombre de paquete.
const MAX_NAME_LEN: usize = 256;
/// Extensiones que `pacman -U` acepta para paquetes construidos.
const PKG_EXTENSIONS: [&str; 4] = [".pkg.tar.zst", ".pkg.tar.xz", ".pkg.tar.gz", ".pkg.tar.bz2"];

/// Bits de `--ask` (ver `alpm_question_type_t`): invierten la respuesta por defecto. Se usan solo
/// cuando el usuario ya confirmó en la interfaz que se quitan o reemplazan paquetes.
const ASK_REPLACE_PKG: u32 = 1 << 1;
const ASK_CONFLICT_PKG: u32 = 1 << 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// `pacman -S --needed`: instala desde los repos con las bases de sync actuales del sistema.
    /// Con `as_deps`, marca lo instalado como dependencia (`--asdeps`).
    Install { names: Vec<String>, as_deps: bool },
    /// `pacman -R`.
    Remove { names: Vec<String> },
    /// `pacman -Syu`, opcionalmente con `--ignore` para dejar fuera paquetes no elegidos.
    SysUpgrade { ignore: Vec<String> },
    /// `pacman -U`: paquetes ya construidos (AUR), con ruta absoluta. Con `as_deps`, `--asdeps`.
    InstallFiles { paths: Vec<String>, as_deps: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpError {
    NoTargets,
    TooManyTargets(usize),
    InvalidName(String),
    InvalidPath(String),
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpError::NoTargets => write!(f, "no se indicó ningún paquete"),
            OpError::TooManyTargets(n) => {
                write!(f, "demasiados paquetes ({n}; máximo {MAX_TARGETS})")
            }
            OpError::InvalidName(name) => write!(f, "nombre de paquete no válido: {name:?}"),
            OpError::InvalidPath(path) => write!(f, "ruta de paquete no válida: {path:?}"),
        }
    }
}

impl std::error::Error for OpError {}

/// Nombre de paquete según las reglas de `makepkg`: letras, números y `@._+-`, sin empezar por
/// `-` ni por `.`.
pub fn validate_name(name: &str) -> Result<(), OpError> {
    let invalid = || OpError::InvalidName(name.to_string());
    let first = name.chars().next().ok_or_else(invalid)?;
    if name.len() > MAX_NAME_LEN || first == '-' || first == '.' {
        return Err(invalid());
    }
    if name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '+' | '-'))
    {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// Ruta absoluta, sin `..`, a un archivo con extensión de paquete. Que exista y sea un archivo
/// normal se comprueba en el momento de ejecutar (`check_files_exist`).
pub fn validate_path(path: &str) -> Result<(), OpError> {
    let invalid = || OpError::InvalidPath(path.to_string());
    let p = Path::new(path);
    if !p.is_absolute() || path.contains('\0') {
        return Err(invalid());
    }
    if p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(invalid());
    }
    if PKG_EXTENSIONS.iter().any(|ext| path.ends_with(ext)) {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// Comprueba que cada ruta sea un archivo normal (no un enlace, un directorio ni un dispositivo).
pub fn check_files_exist(paths: &[String]) -> Result<(), OpError> {
    for path in paths {
        let regular = std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file());
        if !regular {
            return Err(OpError::InvalidPath(path.clone()));
        }
    }
    Ok(())
}

fn check_count(targets: &[String], allow_empty: bool) -> Result<(), OpError> {
    if targets.is_empty() && !allow_empty {
        return Err(OpError::NoTargets);
    }
    if targets.len() > MAX_TARGETS {
        return Err(OpError::TooManyTargets(targets.len()));
    }
    Ok(())
}

/// Argumentos para `/usr/bin/pacman` (sin el propio ejecutable).
pub fn pacman_args(op: &Op, allow_removals: bool) -> Result<Vec<String>, OpError> {
    let mut args: Vec<String> = match op {
        Op::Install { names, as_deps } => {
            check_count(names, false)?;
            names.iter().try_for_each(|n| validate_name(n))?;
            let mut args = vec!["-S".to_string(), "--needed".to_string()];
            if *as_deps {
                args.push("--asdeps".into());
            }
            args
        }
        Op::Remove { names } => {
            check_count(names, false)?;
            names.iter().try_for_each(|n| validate_name(n))?;
            vec!["-R".into()]
        }
        Op::SysUpgrade { ignore } => {
            check_count(ignore, true)?;
            ignore.iter().try_for_each(|n| validate_name(n))?;
            let mut args = vec!["-Syu".to_string()];
            if !ignore.is_empty() {
                args.push("--ignore".into());
                args.push(ignore.join(","));
            }
            args
        }
        Op::InstallFiles { paths, as_deps } => {
            check_count(paths, false)?;
            paths.iter().try_for_each(|p| validate_path(p))?;
            let mut args = vec!["-U".to_string()];
            if *as_deps {
                args.push("--asdeps".into());
            }
            args
        }
    };

    args.extend(["--noconfirm", "--noprogressbar", "--color", "never"].map(String::from));
    if allow_removals {
        args.push("--ask".into());
        args.push((ASK_REPLACE_PKG | ASK_CONFLICT_PKG).to_string());
    }

    match op {
        Op::Install { names, .. } | Op::Remove { names } => {
            args.push("--".into());
            args.extend(names.iter().cloned());
        }
        Op::InstallFiles { paths, .. } => {
            args.push("--".into());
            args.extend(paths.iter().cloned());
        }
        Op::SysUpgrade { .. } => {}
    }
    Ok(args)
}

/// Operaciones de `eopkg` (Solus). La desinstalación es siempre `rmf`: quita el paquete y las
/// dependencias que quedan huérfanas, en orden (regla heredada de la versión Python).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EopkgOp {
    /// `eopkg ur`: sincroniza el índice de los repositorios.
    Sync,
    /// `eopkg it -y`.
    Install { names: Vec<String> },
    /// `eopkg rmf -y`.
    Remove { names: Vec<String> },
    /// `eopkg up -y`: una sola transacción para todos (Solus solo admite actualizaciones completas
    /// bien resueltas así).
    Upgrade { names: Vec<String> },
}

/// Argumentos para `/usr/bin/eopkg`. `--no-color` solo quita el color; `-y` es lo que evita la
/// pregunta «Do you want to continue?».
pub fn eopkg_args(op: &EopkgOp) -> Result<Vec<String>, OpError> {
    let (sub, names): (&str, &[String]) = match op {
        EopkgOp::Sync => return Ok(vec!["ur".into(), "--no-color".into()]),
        EopkgOp::Install { names } => ("it", names),
        EopkgOp::Remove { names } => ("rmf", names),
        EopkgOp::Upgrade { names } => ("up", names),
    };
    check_count(names, false)?;
    names.iter().try_for_each(|n| validate_name(n))?;
    let mut args: Vec<String> = [sub, "--no-color", "-y", "--"].map(String::from).to_vec();
    args.extend(names.iter().cloned());
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn accepts_real_package_names() {
        for name in [
            "firefox",
            "lib32-mesa",
            "python-pyqt5",
            "gtk+",
            "r8168-dkms",
            "c++utilities",
            "yay-bin",
            "xorg-server@git",
            "foo_bar.baz",
        ] {
            assert!(validate_name(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn rejects_names_that_could_become_options_or_shell() {
        for name in [
            "",
            "-Rdd",
            "--config=/tmp/x",
            ".hidden",
            "a b",
            "a;rm -rf /",
            "a/b",
            "$(id)",
            "ñandú",
            &"a".repeat(300),
        ] {
            assert!(validate_name(name).is_err(), "{name:?}");
        }
    }

    #[test]
    fn install_puts_targets_after_double_dash() {
        let args = pacman_args(
            &Op::Install {
                names: names(&["firefox", "gimp"]),
                as_deps: false,
            },
            false,
        )
        .unwrap();
        assert_eq!(
            args,
            [
                "-S",
                "--needed",
                "--noconfirm",
                "--noprogressbar",
                "--color",
                "never",
                "--",
                "firefox",
                "gimp"
            ]
        );
    }

    #[test]
    fn eopkg_commands_are_closed_and_validated() {
        assert_eq!(eopkg_args(&EopkgOp::Sync).unwrap(), ["ur", "--no-color"]);
        assert_eq!(
            eopkg_args(&EopkgOp::Remove {
                names: names(&["discord"])
            })
            .unwrap(),
            ["rmf", "--no-color", "-y", "--", "discord"]
        );
        assert_eq!(
            eopkg_args(&EopkgOp::Install {
                names: names(&["vlc"])
            })
            .unwrap()[0],
            "it"
        );
        assert_eq!(
            eopkg_args(&EopkgOp::Upgrade {
                names: names(&["vlc"])
            })
            .unwrap()[0],
            "up"
        );
        assert!(
            eopkg_args(&EopkgOp::Install {
                names: names(&["--reinstall"])
            })
            .is_err()
        );
        assert!(eopkg_args(&EopkgOp::Upgrade { names: vec![] }).is_err());
    }

    #[test]
    fn as_deps_marks_dependencies() {
        let repo = pacman_args(
            &Op::Install {
                names: names(&["go"]),
                as_deps: true,
            },
            false,
        )
        .unwrap();
        assert_eq!(&repo[..3], ["-S", "--needed", "--asdeps"]);
        let built = pacman_args(
            &Op::InstallFiles {
                paths: names(&["/tmp/aur/x-1-1-x86_64.pkg.tar.zst"]),
                as_deps: true,
            },
            false,
        )
        .unwrap();
        assert_eq!(&built[..2], ["-U", "--asdeps"]);
    }

    #[test]
    fn allow_removals_adds_ask_bits() {
        let args = pacman_args(
            &Op::Remove {
                names: names(&["foo"]),
            },
            true,
        )
        .unwrap();
        let ask = args.iter().position(|a| a == "--ask").unwrap();
        assert_eq!(args[ask + 1], "6");
        assert!(ask < args.iter().position(|a| a == "--").unwrap());
    }

    #[test]
    fn sysupgrade_with_ignored_packages() {
        let all = pacman_args(&Op::SysUpgrade { ignore: vec![] }, false).unwrap();
        assert_eq!(all[0], "-Syu");
        assert!(!all.contains(&"--ignore".to_string()));
        let some = pacman_args(
            &Op::SysUpgrade {
                ignore: names(&["linux", "mesa"]),
            },
            false,
        )
        .unwrap();
        let i = some.iter().position(|a| a == "--ignore").unwrap();
        assert_eq!(some[i + 1], "linux,mesa");
        assert!(
            pacman_args(
                &Op::SysUpgrade {
                    ignore: names(&["linux,-Rdd"])
                },
                false
            )
            .is_err()
        );
    }

    #[test]
    fn empty_and_oversized_requests_are_rejected() {
        assert_eq!(
            pacman_args(
                &Op::Install {
                    names: vec![],
                    as_deps: false
                },
                false
            ),
            Err(OpError::NoTargets)
        );
        let many: Vec<String> = (0..=MAX_TARGETS).map(|i| format!("p{i}")).collect();
        assert!(matches!(
            pacman_args(&Op::Remove { names: many }, false),
            Err(OpError::TooManyTargets(_))
        ));
    }

    #[test]
    fn package_paths_must_be_absolute_package_files() {
        assert!(
            validate_path(
                "/home/u/.cache/gekko-bauh/aur/yay-bin/yay-bin-13.1.0-1-x86_64.pkg.tar.zst"
            )
            .is_ok()
        );
        for path in [
            "relative/x.pkg.tar.zst",
            "/tmp/../etc/shadow.pkg.tar.zst",
            "/tmp/x.tar.zst",
            "/etc/shadow",
            "/tmp/a\0.pkg.tar.zst",
        ] {
            assert!(validate_path(path).is_err(), "{path:?}");
        }
    }

    #[test]
    fn existing_paths_must_be_regular_files() {
        assert!(check_files_exist(&["/etc".to_string()]).is_err());
        assert!(check_files_exist(&["/nonexistent/x.pkg.tar.zst".to_string()]).is_err());
        assert!(check_files_exist(&["/etc/pacman.conf".to_string()]).is_ok());
    }
}
