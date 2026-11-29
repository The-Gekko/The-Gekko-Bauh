//! La información de actualización de una AppImage: la sección `.upd_info` de su ELF.
//!
//! Se lee del archivo, sin ejecutarlo (`--appimage-updateinformation` correría el runtime de la
//! AppImage en cada revisión). Solo ELF de 64 bits little-endian: x86_64 y aarch64.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const SECTION: &[u8] = b".upd_info";
/// La sección mide 1 KiB en el runtime oficial; nada razonable pasa de 64 KiB.
const MAX_SECTION: u64 = 64 * 1024;
const MAX_SECTIONS: u16 = 512;

fn u16_at(buf: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(buf.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(buf: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(buf: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(buf.get(at..at + 8)?.try_into().ok()?))
}

fn read_at(file: &mut (impl Read + Seek), offset: u64, len: u64) -> Option<Vec<u8>> {
    if len > MAX_SECTION {
        return None;
    }
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0; usize::try_from(len).ok()?];
    file.read_exact(&mut buf).ok()?;
    Some(buf)
}

/// El texto de `.upd_info`, sin los ceros de relleno. `None` si no es un ELF que entendamos, no
/// tiene la sección o la sección está vacía (muchas AppImage no traen cómo actualizarse).
pub fn update_information(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    read_update_information(&mut file)
}

pub fn read_update_information(file: &mut (impl Read + Seek)) -> Option<String> {
    let header = read_at(file, 0, 64)?;
    // \x7fELF, clase 2 (64 bits), datos 1 (little-endian).
    if header[..4] != *b"\x7fELF" || header[4] != 2 || header[5] != 1 {
        return None;
    }
    let sh_off = u64_at(&header, 0x28)?;
    let sh_entsize = u64::from(u16_at(&header, 0x3A)?);
    let sh_num = u16_at(&header, 0x3C)?;
    let sh_strndx = u16_at(&header, 0x3E)?;
    if sh_entsize < 64 || sh_num == 0 || sh_num > MAX_SECTIONS || sh_strndx >= sh_num {
        return None;
    }
    let table = read_at(file, sh_off, sh_entsize * u64::from(sh_num))?;
    let entry = |i: u16| {
        let base = usize::try_from(u64::from(i) * sh_entsize).ok()?;
        Some((
            u32_at(&table, base)?,
            u64_at(&table, base + 0x18)?,
            u64_at(&table, base + 0x20)?,
        ))
    };

    let (_, names_off, names_size) = entry(sh_strndx)?;
    let names = read_at(file, names_off, names_size)?;
    for i in 0..sh_num {
        let (name, offset, size) = entry(i)?;
        let name = names.get(usize::try_from(name).ok()?..)?;
        let name = &name[..name.iter().position(|&b| b == 0).unwrap_or(name.len())];
        if name == SECTION {
            let data = read_at(file, offset, size)?;
            let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
            let text = String::from_utf8_lossy(&data[..end]).trim().to_owned();
            return (!text.is_empty()).then_some(text);
        }
    }
    None
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Cursor;

    /// ELF64 mínimo: cabecera, una sección `.upd_info` con `info` y la tabla de nombres.
    pub fn fake_elf(info: &[u8]) -> Vec<u8> {
        let names = b"\0.shstrtab\0.upd_info\0";
        let mut upd = info.to_vec();
        upd.resize(1024, 0);
        let names_off = 64u64;
        let upd_off = names_off + names.len() as u64;
        let sh_off = upd_off + upd.len() as u64;

        let mut elf = vec![0u8; 64];
        elf[..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2;
        elf[5] = 1;
        elf[0x28..0x30].copy_from_slice(&sh_off.to_le_bytes());
        elf[0x3A..0x3C].copy_from_slice(&64u16.to_le_bytes());
        elf[0x3C..0x3E].copy_from_slice(&3u16.to_le_bytes());
        elf[0x3E..0x40].copy_from_slice(&1u16.to_le_bytes());
        elf.extend_from_slice(names);
        elf.extend_from_slice(&upd);

        let section = |name: u32, offset: u64, size: u64| {
            let mut sh = vec![0u8; 64];
            sh[..4].copy_from_slice(&name.to_le_bytes());
            sh[0x18..0x20].copy_from_slice(&offset.to_le_bytes());
            sh[0x20..0x28].copy_from_slice(&size.to_le_bytes());
            sh
        };
        elf.extend(section(0, 0, 0));
        elf.extend(section(1, names_off, names.len() as u64));
        elf.extend(section(11, upd_off, upd.len() as u64));
        elf
    }

    #[test]
    fn reads_the_section_without_padding() {
        let info =
            b"gh-releases-zsync|obsidianmd|obsidian-releases|latest|Obsidian-*.AppImage.zsync";
        let elf = fake_elf(info);
        assert_eq!(
            read_update_information(&mut Cursor::new(elf)).as_deref(),
            Some(std::str::from_utf8(info).unwrap())
        );
    }

    #[test]
    fn empty_section_or_not_an_elf_is_none() {
        assert_eq!(
            read_update_information(&mut Cursor::new(fake_elf(b""))),
            None
        );
        assert_eq!(
            read_update_information(&mut Cursor::new(b"#!/bin/sh\n".to_vec())),
            None
        );
        let mut truncated = fake_elf(b"zsync|https://x/y.zsync");
        truncated.truncate(100);
        assert_eq!(read_update_information(&mut Cursor::new(truncated)), None);
    }
}
