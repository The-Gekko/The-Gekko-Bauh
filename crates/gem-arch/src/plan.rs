//! Cálculo de una transacción antes de pedirle nada al helper: qué entra, qué se actualiza y qué se
//! quita. Se hace como usuario con libalpm (`TransFlag::NO_LOCK`, sin `commit`), así que no escribe
//! nada en el sistema. Es lo que se le muestra al usuario para que confirme.
//!
//! Bloqueante, como todo `db.rs`: se llama dentro de `spawn_blocking`.

use crate::db::{DbError, DbResult};
use alpm::{Alpm, PrepareData, Question, TransFlag};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPkg {
    pub name: String,
    pub version: String,
    /// Repositorio de donde se instala; `None` para lo que se quita.
    pub repo: Option<String>,
    /// Versión instalada hoy, si la hay (actualización o quitar).
    pub installed: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub install: Vec<PlanPkg>,
    pub remove: Vec<PlanPkg>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.install.is_empty() && self.remove.is_empty()
    }
}

pub enum Request<'a> {
    Install(&'a [String]),
    Remove(&'a [String]),
    SysUpgrade { ignore: &'a [String] },
}

/// Responde las preguntas de libalpm igual que lo hará pacman con `--noconfirm --ask 6` en el
/// helper: acepta quitar paquetes en conflicto y reemplazos, no instala lo que está en IgnorePkg y
/// elige el primer proveedor. Así el plan coincide con lo que pacman va a hacer.
fn answer_like_helper(handle: &Alpm) {
    handle.set_question_cb((), |question, _| match question.question() {
        Question::Conflict(mut q) => q.set_remove(true),
        Question::Replace(q) => q.set_replace(true),
        Question::InstallIgnorepkg(mut q) => q.set_install(false),
        Question::SelectProvider(mut q) => q.set_index(0),
        Question::RemovePkgs(mut q) => q.set_skip(true),
        Question::Corrupted(mut q) => q.set_remove(false),
        Question::ImportKey(mut q) => q.set_import(false),
    });
}

fn find_in_repos<'h>(handle: &'h Alpm, name: &str) -> Option<&'h alpm::Package> {
    handle.syncdbs().iter().find_map(|db| db.pkg(name).ok())
}

fn describe_prepare_error(err: &alpm::PrepareError<'_>) -> String {
    match err.data() {
        Some(PrepareData::UnsatisfiedDeps(deps)) => {
            let lines: Vec<String> = deps
                .iter()
                .map(|d| {
                    gekko_i18n::t!(
                        "arch-plan-needs",
                        package = d.target().to_string(),
                        dependency = d.depend().to_string()
                    )
                })
                .collect();
            gekko_i18n::t!("arch-plan-unresolved", details = lines.join("; "))
        }
        Some(PrepareData::ConflictingDeps(conflicts)) => {
            let lines: Vec<String> = conflicts
                .iter()
                .map(|c| {
                    gekko_i18n::t!(
                        "arch-plan-conflict",
                        package = c.package1().name(),
                        other = c.package2().name()
                    )
                })
                .collect();
            gekko_i18n::t!("arch-plan-conflicts", details = lines.join("; "))
        }
        Some(PrepareData::PkgInvalidArch(pkgs)) => {
            let names: Vec<&str> = pkgs.iter().map(|p| p.name()).collect();
            gekko_i18n::t!("arch-plan-invalid-arch", names = names.join(", "))
        }
        None => format!("libalpm: {err}"),
    }
}

/// Calcula el plan. `handle` debe ser el que verá pacman: el del sistema para instalar y quitar
/// (`pacman -S`/`-R` no sincroniza), y la copia fresca para `-Syu` (sí sincroniza).
pub fn compute(handle: &mut Alpm, request: Request<'_>) -> DbResult<Plan> {
    if let Request::SysUpgrade { ignore } = &request {
        for name in *ignore {
            handle.add_ignorepkg(name.as_str())?;
        }
    }
    answer_like_helper(handle);
    handle.trans_init(TransFlag::NO_LOCK)?;
    let result = fill_and_prepare(handle, &request);
    let plan = result.map(|()| read_plan(handle));
    // Liberar siempre, también si falló: si no, la próxima transacción en este handle fallaría.
    let _ = handle.trans_release();
    plan
}

fn fill_and_prepare(handle: &mut Alpm, request: &Request<'_>) -> DbResult<()> {
    match request {
        Request::Install(names) => {
            for name in *names {
                let pkg = find_in_repos(handle, name).ok_or_else(|| {
                    DbError(gekko_i18n::t!("arch-not-in-repos", name = name.as_str()))
                })?;
                handle
                    .trans_add_pkg(pkg)
                    .map_err(|err| DbError(format!("{name}: {}", err.error)))?;
            }
        }
        Request::Remove(names) => {
            for name in *names {
                let pkg = handle.localdb().pkg(name.as_str()).map_err(|_| {
                    DbError(gekko_i18n::t!("arch-not-installed", name = name.as_str()))
                })?;
                handle.trans_remove_pkg(pkg)?;
            }
        }
        Request::SysUpgrade { .. } => handle.sync_sysupgrade(false)?,
    }
    handle
        .trans_prepare()
        .map_err(|err| DbError(describe_prepare_error(&err)))
}

fn read_plan(handle: &Alpm) -> Plan {
    let installed = |name: &str| {
        handle
            .localdb()
            .pkg(name)
            .ok()
            .map(|p| p.version().to_string())
    };
    let mut plan = Plan {
        install: handle
            .trans_add()
            .iter()
            .map(|p| PlanPkg {
                name: p.name().to_string(),
                version: p.version().to_string(),
                repo: p.db().map(|db| db.name().to_string()),
                installed: installed(p.name()),
            })
            .collect(),
        remove: handle
            .trans_remove()
            .iter()
            .map(|p| PlanPkg {
                name: p.name().to_string(),
                version: p.version().to_string(),
                repo: None,
                installed: Some(p.version().to_string()),
            })
            .collect(),
    };
    plan.install.sort_by(|a, b| a.name.cmp(&b.name));
    plan.remove.sort_by(|a, b| a.name.cmp(&b.name));
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    /// Contra el sistema real, sin escribir nada: `cargo test -p gem-arch -- --ignored`.
    #[test]
    #[ignore = "lee la base de pacman del sistema"]
    fn plans_against_the_real_system_without_writing() {
        let conf = db::load_config().unwrap();
        let mut handle = db::system_handle(&conf).unwrap();

        let reinstall = compute(&mut handle, Request::Install(&["pacman".to_string()])).unwrap();
        assert!(reinstall.install.iter().any(|p| p.name == "pacman"));
        assert!(reinstall.remove.is_empty());

        let err = compute(&mut handle, Request::Remove(&["glibc".to_string()])).unwrap_err();
        assert!(err.0.contains("necesita glibc"), "{}", err.0);

        let missing = compute(
            &mut handle,
            Request::Install(&["no-existe-este-paquete".into()]),
        )
        .unwrap_err();
        assert!(missing.0.contains("no está en los repositorios"));

        // El handle sigue usable después de los errores.
        compute(&mut handle, Request::SysUpgrade { ignore: &[] }).unwrap();
    }
}
