//! Resolución de dependencias para instalar o actualizar paquetes del AUR.
//!
//! Para cada objetivo se miran sus `depends` y `makedepends` (de la RPC del AUR, que sale del
//! `.SRCINFO`). Cada dependencia termina en uno de tres sitios:
//! - ya instalada (la satisface algo de la base local, contando `provides`): no se hace nada;
//! - en un repositorio de pacman: se instala con el helper antes de compilar;
//! - en el AUR, por nombre o por `provides`: se compila también, antes que quien la necesita.
//!
//! El resultado es el orden de compilación por `pkgbase`, con las dependencias primero.
//! Todo es lógica pura sobre el trait `Env`, así que se prueba sin red ni libalpm.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;

/// Lo que se sabe de un paquete del AUR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AurPkg {
    pub name: String,
    pub base: String,
    pub version: String,
    pub depends: Vec<String>,
    pub make_depends: Vec<String>,
    pub provides: Vec<String>,
}

/// Dónde se satisface una dependencia fuera del AUR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Satisfied {
    Installed,
    /// Nombre del paquete del repositorio que la satisface.
    Repo(String),
    No,
}

/// Lo que necesita el resolvedor del mundo exterior.
pub trait Env {
    /// Si `dep` (con versión, p. ej. `glibc>=2.40`) ya está instalada o la ofrece un repo.
    fn satisfied(&self, dep: &str) -> Satisfied;
    /// Datos del AUR de estos nombres. Los que no existen simplemente no vienen.
    fn aur_info(&mut self, names: &[String]) -> Result<Vec<AurPkg>, String>;
    /// Un paquete del AUR que provea `name` (cuando ninguno se llama así), si lo hay.
    fn aur_provider(&mut self, name: &str) -> Result<Option<AurPkg>, String>;
}

/// Un `pkgbase` que hay que compilar, con los paquetes que interesan de él.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildStep {
    pub base: String,
    /// Paquetes de esta base que pidió el usuario: se instalan como explícitos.
    pub explicit: Vec<String>,
    /// Paquetes de esta base que son dependencia de otro: se instalan con `--asdeps`.
    pub deps: Vec<String>,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildPlan {
    /// Dependencias que vienen de los repos de pacman.
    pub repo_deps: BTreeSet<String>,
    /// Orden de compilación: cada paso solo depende de los anteriores.
    pub steps: Vec<BuildStep>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// Un objetivo que no existe en el AUR.
    NotInAur(String),
    /// Una dependencia que no está instalada ni en los repos ni en el AUR.
    Unsatisfiable {
        dep: String,
        needed_by: String,
    },
    /// Dependencias que se necesitan entre sí (A → B → A).
    Cycle(Vec<String>),
    Aur(String),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::NotInAur(name) => {
                f.write_str(&gekko_i18n::t!("arch-aur-not-found", name = name.as_str()))
            }
            ResolveError::Unsatisfiable { dep, needed_by } => f.write_str(&gekko_i18n::t!(
                "arch-aur-unsatisfiable",
                needed_by = needed_by.as_str(),
                dependency = dep.as_str()
            )),
            ResolveError::Cycle(chain) => {
                f.write_str(&gekko_i18n::t!("arch-aur-cycle", chain = chain.join(" → ")))
            }
            ResolveError::Aur(err) => write!(f, "AUR: {err}"),
        }
    }
}

/// `foo>=1.2` → `foo`. Sirve para buscar en el AUR, que no entiende de versiones.
pub fn dep_name(dep: &str) -> &str {
    dep.split(['<', '>', '=']).next().unwrap_or(dep).trim()
}

/// Si `pkg` satisface `dep` por nombre o por `provides` (sin comparar versiones: el AUR solo
/// ofrece la última).
pub fn provides(pkg: &AurPkg, dep: &str) -> bool {
    let wanted = dep_name(dep);
    pkg.name == wanted || pkg.provides.iter().any(|p| dep_name(p) == wanted)
}

/// Resuelve qué hay que instalar y compilar para `targets` (nombres de paquetes del AUR).
pub fn resolve(targets: &[String], env: &mut dyn Env) -> Result<BuildPlan, ResolveError> {
    let mut known: HashMap<String, AurPkg> = HashMap::new();
    // Para cada paquete del AUR, los paquetes del AUR que necesita (aristas del grafo).
    let mut edges: HashMap<String, Vec<String>> = HashMap::new();
    let mut repo_deps = BTreeSet::new();
    let mut looked_up: HashSet<String> = HashSet::new();
    // (dependencia, quién la pide). Los objetivos no tienen a nadie que los pida.
    let mut pending: Vec<(String, Option<String>)> =
        targets.iter().map(|t| (t.clone(), None)).collect();

    while !pending.is_empty() {
        // Una sola consulta a la RPC por nivel del árbol, no una por paquete.
        let to_fetch: Vec<String> = pending
            .iter()
            .map(|(dep, _)| dep_name(dep).to_string())
            .filter(|name| !known.contains_key(name) && !looked_up.contains(name))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if !to_fetch.is_empty() {
            for pkg in env.aur_info(&to_fetch).map_err(ResolveError::Aur)? {
                known.insert(pkg.name.clone(), pkg);
            }
            looked_up.extend(to_fetch);
        }

        let mut next = Vec::new();
        for (dep, needed_by) in pending.drain(..) {
            let mut found = known
                .get(dep_name(&dep))
                .or_else(|| known.values().find(|pkg| provides(pkg, &dep)))
                .cloned();
            if found.is_none() && needed_by.is_some() {
                found = env
                    .aur_provider(dep_name(&dep))
                    .map_err(ResolveError::Aur)?
                    .inspect(|pkg| {
                        known.insert(pkg.name.clone(), pkg.clone());
                    });
            }
            let Some(pkg) = found else {
                return Err(match needed_by {
                    None => ResolveError::NotInAur(dep),
                    Some(needed_by) => ResolveError::Unsatisfiable { dep, needed_by },
                });
            };
            if let Some(parent) = &needed_by {
                let children = edges.entry(parent.clone()).or_default();
                if !children.contains(&pkg.name) {
                    children.push(pkg.name.clone());
                }
            }
            if edges.contains_key(&pkg.name) && needed_by.is_some() {
                continue; // ya se expandió
            }
            edges.entry(pkg.name.clone()).or_default();
            for child in pkg.depends.iter().chain(&pkg.make_depends) {
                match env.satisfied(child) {
                    Satisfied::Installed => {}
                    Satisfied::Repo(name) => {
                        repo_deps.insert(name);
                    }
                    Satisfied::No => next.push((child.clone(), Some(pkg.name.clone()))),
                }
            }
        }
        pending = next;
    }

    let order = topo_order(targets, &edges)?;
    Ok(BuildPlan {
        repo_deps,
        steps: group_by_base(&order, targets, &known),
    })
}

/// Recorrido en profundidad: cada paquete sale después de todo lo que necesita.
fn topo_order(
    targets: &[String],
    edges: &HashMap<String, Vec<String>>,
) -> Result<Vec<String>, ResolveError> {
    fn visit(
        name: &str,
        edges: &HashMap<String, Vec<String>>,
        done: &mut HashSet<String>,
        path: &mut Vec<String>,
        out: &mut Vec<String>,
    ) -> Result<(), ResolveError> {
        if done.contains(name) {
            return Ok(());
        }
        if let Some(start) = path.iter().position(|p| p == name) {
            let mut chain = path[start..].to_vec();
            chain.push(name.to_string());
            return Err(ResolveError::Cycle(chain));
        }
        path.push(name.to_string());
        for child in edges.get(name).into_iter().flatten() {
            visit(child, edges, done, path, out)?;
        }
        path.pop();
        done.insert(name.to_string());
        out.push(name.to_string());
        Ok(())
    }

    let mut done = HashSet::new();
    let mut out = Vec::new();
    for target in targets {
        visit(target, edges, &mut done, &mut Vec::new(), &mut out)?;
    }
    Ok(out)
}

/// Junta los paquetes por `pkgbase` (un paquete dividido se compila una sola vez), respetando
/// el orden: la base aparece donde aparece su primer paquete.
fn group_by_base(
    order: &[String],
    targets: &[String],
    known: &HashMap<String, AurPkg>,
) -> Vec<BuildStep> {
    let mut steps: Vec<BuildStep> = Vec::new();
    for name in order {
        let Some(pkg) = known.get(name) else { continue };
        let index = match steps.iter().position(|s| s.base == pkg.base) {
            Some(index) => index,
            None => {
                steps.push(BuildStep {
                    base: pkg.base.clone(),
                    explicit: Vec::new(),
                    deps: Vec::new(),
                    version: pkg.version.clone(),
                });
                steps.len() - 1
            }
        };
        let step = &mut steps[index];
        if targets.contains(name) {
            step.explicit.push(name.clone());
        } else {
            step.deps.push(name.clone());
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeEnv {
        installed: HashSet<String>,
        repo: HashMap<String, String>,
        aur: HashMap<String, AurPkg>,
        queries: usize,
    }

    impl FakeEnv {
        fn aur(mut self, name: &str, base: &str, depends: &[&str], make: &[&str]) -> Self {
            self.aur.insert(
                name.into(),
                AurPkg {
                    name: name.into(),
                    base: base.into(),
                    version: "1.0-1".into(),
                    depends: depends.iter().map(|s| s.to_string()).collect(),
                    make_depends: make.iter().map(|s| s.to_string()).collect(),
                    provides: Vec::new(),
                },
            );
            self
        }

        fn provides(mut self, name: &str, what: &str) -> Self {
            self.aur.get_mut(name).unwrap().provides.push(what.into());
            self
        }

        fn installed(mut self, name: &str) -> Self {
            self.installed.insert(name.into());
            self
        }

        fn repo(mut self, dep: &str, pkg: &str) -> Self {
            self.repo.insert(dep.into(), pkg.into());
            self
        }
    }

    impl Env for FakeEnv {
        fn satisfied(&self, dep: &str) -> Satisfied {
            let name = dep_name(dep);
            if self.installed.contains(name) {
                Satisfied::Installed
            } else if let Some(pkg) = self.repo.get(name) {
                Satisfied::Repo(pkg.clone())
            } else {
                Satisfied::No
            }
        }

        fn aur_info(&mut self, names: &[String]) -> Result<Vec<AurPkg>, String> {
            self.queries += 1;
            Ok(names
                .iter()
                .filter_map(|n| self.aur.get(n).cloned())
                .collect())
        }

        fn aur_provider(&mut self, name: &str) -> Result<Option<AurPkg>, String> {
            Ok(self.aur.values().find(|pkg| provides(pkg, name)).cloned())
        }
    }

    fn targets(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    fn bases(plan: &BuildPlan) -> Vec<&str> {
        plan.steps.iter().map(|s| s.base.as_str()).collect()
    }

    #[test]
    fn package_without_aur_deps_builds_alone_and_lists_repo_deps() {
        let mut env = FakeEnv::default()
            .aur("pfetch", "pfetch", &["sh"], &["git"])
            .installed("sh")
            .repo("git", "git");
        let plan = resolve(&targets(&["pfetch"]), &mut env).unwrap();
        assert_eq!(bases(&plan), ["pfetch"]);
        assert_eq!(plan.steps[0].explicit, ["pfetch"]);
        assert!(plan.steps[0].deps.is_empty());
        assert_eq!(plan.repo_deps.iter().collect::<Vec<_>>(), ["git"]);
    }

    #[test]
    fn aur_dependency_chain_builds_dependencies_first() {
        let mut env = FakeEnv::default()
            .aur("app", "app", &["libfoo>=2.0", "glibc"], &[])
            .aur("libfoo", "libfoo", &["libbar"], &["cmake"])
            .aur("libbar", "libbar", &[], &[])
            .installed("glibc")
            .repo("cmake", "cmake");
        let plan = resolve(&targets(&["app"]), &mut env).unwrap();
        assert_eq!(bases(&plan), ["libbar", "libfoo", "app"]);
        assert_eq!(plan.steps[0].deps, ["libbar"]);
        assert_eq!(plan.steps[2].explicit, ["app"]);
        assert!(plan.repo_deps.contains("cmake"));
        assert_eq!(
            env.queries, 3,
            "una consulta al AUR por nivel, no por paquete"
        );
    }

    #[test]
    fn split_packages_share_one_build() {
        let mut env = FakeEnv::default()
            .aur("foo-gui", "foo", &["foo-core"], &[])
            .aur("foo-core", "foo", &[], &[]);
        let plan = resolve(&targets(&["foo-gui"]), &mut env).unwrap();
        assert_eq!(bases(&plan), ["foo"]);
        assert_eq!(plan.steps[0].deps, ["foo-core"]);
        assert_eq!(plan.steps[0].explicit, ["foo-gui"]);
    }

    #[test]
    fn shared_dependency_is_built_once() {
        let mut env = FakeEnv::default()
            .aur("a", "a", &["common"], &[])
            .aur("b", "b", &["common"], &[])
            .aur("common", "common", &[], &[]);
        let plan = resolve(&targets(&["a", "b"]), &mut env).unwrap();
        assert_eq!(bases(&plan), ["common", "a", "b"]);
    }

    #[test]
    fn dependency_satisfied_by_an_aur_provider() {
        // Nadie en el AUR se llama «java-runtime», pero jre-bin lo provee.
        let mut env = FakeEnv::default()
            .aur("app", "app", &["java-runtime>=17"], &[])
            .aur("jre-bin", "jre-bin", &[], &[])
            .provides("jre-bin", "java-runtime=21");
        let plan = resolve(&targets(&["app"]), &mut env).unwrap();
        assert_eq!(bases(&plan), ["jre-bin", "app"]);
        assert_eq!(plan.steps[0].deps, ["jre-bin"]);
    }

    #[test]
    fn unknown_target_and_unsatisfiable_dependency_are_errors() {
        let mut env = FakeEnv::default().aur("app", "app", &["no-existe"], &[]);
        assert_eq!(
            resolve(&targets(&["fantasma"]), &mut env),
            Err(ResolveError::NotInAur("fantasma".into()))
        );
        assert_eq!(
            resolve(&targets(&["app"]), &mut env),
            Err(ResolveError::Unsatisfiable {
                dep: "no-existe".into(),
                needed_by: "app".into()
            })
        );
    }

    #[test]
    fn cycles_are_detected() {
        let mut env = FakeEnv::default()
            .aur("a", "a", &["b"], &[])
            .aur("b", "b", &["a"], &[]);
        let err = resolve(&targets(&["a"]), &mut env).unwrap_err();
        assert_eq!(err, ResolveError::Cycle(targets(&["a", "b", "a"])));
    }

    #[test]
    fn dep_name_strips_version_constraints() {
        assert_eq!(dep_name("glibc>=2.40"), "glibc");
        assert_eq!(dep_name("python<3.14"), "python");
        assert_eq!(dep_name("foo=1:2.0-1"), "foo");
        assert_eq!(dep_name("bar"), "bar");
    }
}
