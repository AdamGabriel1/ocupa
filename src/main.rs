use std::path::PathBuf;
use std::process::ExitCode;

const AJUDA: &str = "uso: ocupa [pasta] [-n N]\n\nmostra os N maiores itens (padrão 15) dentro da pasta (padrão: atual)";

fn main() -> ExitCode {
    let mut pasta = PathBuf::from(".");
    let mut n = 15usize;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{AJUDA}");
                return ExitCode::SUCCESS;
            }
            "-n" => match args.next().and_then(|v| v.parse().ok()) {
                Some(v) => n = v,
                None => {
                    eprintln!("ocupa: -n precisa de um número");
                    return ExitCode::FAILURE;
                }
            },
            outro => pasta = PathBuf::from(outro),
        }
    }
    match ocupa::relatorio(&pasta, n) {
        Ok(texto) => {
            print!("{texto}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ocupa: {}: {e}", pasta.display());
            ExitCode::FAILURE
        }
    }
}
