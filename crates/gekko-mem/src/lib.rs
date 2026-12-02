//! Devolver al sistema la memoria que glibc ya liberó.
//!
//! libalpm y libflatpak (código C) cargan las bases de datos de los repos en cada consulta y las
//! liberan al terminar, pero glibc se queda con esas páginas por fragmentación: medido con datos
//! reales, el proceso pasaba de 149 MB a 41 MB tras `malloc_trim(0)`.
//!
//! Es la **única** excepción a `unsafe_code = forbid` del proyecto: una llamada a una función de
//! glibc sin argumentos peligrosos. Fuera de glibc (musl…) no hace nada.

/// Pide a glibc que devuelva al sistema las páginas libres de todas sus arenas. Seguro de llamar en
/// cualquier momento y desde cualquier hilo (glibc toma sus propios candados). Tarda unos ms.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[allow(unsafe_code)]
pub fn release_freed_memory() {
    // SAFETY: `malloc_trim` solo recorre el heap de glibc con sus propios candados y devuelve
    // páginas ya libres; no toca memoria en uso, no recibe punteros y su único argumento (el margen
    // que se deja en la cima del heap) es un entero.
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn release_freed_memory() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn rss_kb() -> Option<u64> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
        line.split_whitespace().nth(1)?.parse().ok()
    }

    /// Muchos bloques chicos liberados dejan el heap fragmentado; después del trim el proceso no
    /// debe ocupar más que antes (y en glibc, normalmente bastante menos).
    #[test]
    fn trimming_never_grows_the_process() {
        let blocks: Vec<Vec<u8>> = (0..200_000).map(|i| vec![(i % 251) as u8; 256]).collect();
        let keep: Vec<Vec<u8>> = blocks.iter().step_by(1000).cloned().collect();
        drop(blocks);
        let before = rss_kb();
        release_freed_memory();
        let after = rss_kb();
        if let (Some(before), Some(after)) = (before, after) {
            assert!(after <= before, "{after} kB > {before} kB");
        }
        assert_eq!(keep.len(), 200);
    }
}
