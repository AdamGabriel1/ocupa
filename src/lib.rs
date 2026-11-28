//! Calcula o tamanho de pastas e monta um relatório com as maiores.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub caminho: PathBuf,
    pub bytes: u64,
}

/// Soma o tamanho de todos os arquivos dentro de `dir` (não segue links simbólicos).
pub fn tamanho(dir: &Path) -> io::Result<u64> {
    let meta = fs::symlink_metadata(dir)?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    let mut total = 0;
    for e in fs::read_dir(dir)? {
        let e = match e {
            Ok(e) => e,
            Err(_) => continue, // ignora entradas sem permissão
        };
        let m = match fs::symlink_metadata(e.path()) {
            Ok(m) => m,
            Err(_) => continue,
        };
        total += if m.is_dir() { tamanho(&e.path()).unwrap_or(0) } else { m.len() };
    }
    Ok(total)
}

/// Lista os filhos diretos de `dir` ordenados do maior para o menor.
pub fn maiores(dir: &Path, n: usize) -> io::Result<Vec<Entrada>> {
    let mut itens = Vec::new();
    for e in fs::read_dir(dir)? {
        let Ok(e) = e else { continue };
        let caminho = e.path();
        let bytes = tamanho(&caminho).unwrap_or(0);
        itens.push(Entrada { caminho, bytes });
    }
    itens.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.caminho.cmp(&b.caminho)));
    itens.truncate(n);
    Ok(itens)
}

/// Formata bytes em unidade legível (base 1024).
pub fn formatar(bytes: u64) -> String {
    const UNIDADES: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNIDADES.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNIDADES[i])
    }
}

/// Barra proporcional ao valor (`largura` caracteres no máximo).
pub fn barra(valor: u64, maximo: u64, largura: usize) -> String {
    if maximo == 0 {
        return String::new();
    }
    let cheios = ((valor as f64 / maximo as f64) * largura as f64).round() as usize;
    "█".repeat(cheios.min(largura))
}

pub fn relatorio(dir: &Path, n: usize) -> io::Result<String> {
    let itens = maiores(dir, n)?;
    let max = itens.first().map(|e| e.bytes).unwrap_or(0);
    let mut out = format!("{}\n", dir.display());
    for e in &itens {
        let nome = e.caminho.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        out.push_str(&format!("{:>10}  {:<30} {}\n", formatar(e.bytes), barra(e.bytes, max, 30), nome));
    }
    Ok(out)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formata_unidades() {
        assert_eq!(formatar(512), "512 B");
        assert_eq!(formatar(1024), "1.0 KiB");
        assert_eq!(formatar(1536), "1.5 KiB");
        assert_eq!(formatar(5 * 1024 * 1024 * 1024), "5.0 GiB");
    }

    #[test]
    fn barra_proporcional() {
        assert_eq!(barra(50, 100, 10).chars().count(), 5);
        assert_eq!(barra(0, 0, 10), "");
    }

    #[test]
    fn ordena_do_maior_para_o_menor() {
        let dir = std::env::temp_dir().join(format!("ocupa-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("pequena")).unwrap();
        fs::create_dir_all(dir.join("grande/sub")).unwrap();
        fs::write(dir.join("pequena/a.txt"), vec![0u8; 10]).unwrap();
        fs::write(dir.join("grande/sub/b.bin"), vec![0u8; 1000]).unwrap();

        let itens = maiores(&dir, 10).unwrap();
        assert_eq!(itens[0].caminho.file_name().unwrap(), "grande");
        assert_eq!(itens[0].bytes, 1000);
        assert_eq!(itens[1].bytes, 10);
        fs::remove_dir_all(&dir).unwrap();
    }
}
