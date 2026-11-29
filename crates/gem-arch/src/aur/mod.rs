//! Paquetes del AUR: resolver dependencias (`resolve`), descargar y compilar (`build`), y el
//! puente entre el resolvedor y el sistema real (`SystemEnv`).

pub mod build;
pub mod resolve;

use alpm::Alpm;
use raur::{Raur, SearchBy};
use resolve::{AurPkg, Env, Satisfied};

fn to_aur_pkg(pkg: raur::Package) -> AurPkg {
    AurPkg {
        name: pkg.name,
        base: pkg.package_base,
        version: pkg.version,
        depends: pkg.depends,
        make_depends: pkg.make_depends,
        provides: pkg.provides,
    }
}

/// `Env` sobre libalpm (base local y repos del sistema) y la RPC del AUR. Se usa dentro de
/// `spawn_blocking`: alpm no es `Send` y las llamadas al AUR se esperan con `block_on`.
pub struct SystemEnv<'h> {
    pub handle: &'h Alpm,
    pub aur: raur::Handle,
    pub runtime: tokio::runtime::Handle,
}

impl Env for SystemEnv<'_> {
    fn satisfied(&self, dep: &str) -> Satisfied {
        if self.handle.localdb().pkgs().find_satisfier(dep).is_some() {
            return Satisfied::Installed;
        }
        match self.handle.syncdbs().find_satisfier(dep) {
            Some(pkg) => Satisfied::Repo(pkg.name().to_string()),
            None => Satisfied::No,
        }
    }

    fn aur_info(&mut self, names: &[String]) -> Result<Vec<AurPkg>, String> {
        self.runtime
            .block_on(self.aur.info(names))
            .map(|pkgs| pkgs.into_iter().map(to_aur_pkg).collect())
            .map_err(|err| err.to_string())
    }

    fn aur_provider(&mut self, name: &str) -> Result<Option<AurPkg>, String> {
        let mut found = self
            .runtime
            .block_on(self.aur.search_by(name, SearchBy::Provides))
            .map_err(|err| err.to_string())?;
        // Entre los que lo proveen, el más usado. La búsqueda no trae dependencias: se piden aparte.
        found.sort_by(|a, b| b.popularity.total_cmp(&a.popularity));
        let Some(best) = found.into_iter().next() else {
            return Ok(None);
        };
        Ok(self.aur_info(&[best.name])?.into_iter().next())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resuelve paquetes reales contra el sistema y el AUR, sin instalar nada:
    /// `cargo test -p gem-arch -- --ignored --nocapture`.
    #[test]
    #[ignore = "lee la base de pacman y consulta el AUR"]
    fn resolves_real_aur_packages() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let conf = crate::db::load_config().unwrap();
        let handle = crate::db::system_handle(&conf).unwrap();
        let mut env = SystemEnv {
            handle: &handle,
            aur: raur::Handle::new(),
            runtime: runtime.handle().clone(),
        };
        for target in ["yay", "pfetch"] {
            let plan = resolve::resolve(&[target.to_string()], &mut env).unwrap();
            println!("{target}: repos {:?}", plan.repo_deps);
            for step in &plan.steps {
                println!(
                    "  compila {} {} (explícitos {:?}, deps {:?})",
                    step.base, step.version, step.explicit, step.deps
                );
            }
            assert_eq!(plan.steps.last().unwrap().explicit, [target]);
        }
    }
}
