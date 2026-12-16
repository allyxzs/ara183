use std::process::ExitCode;

use ara183::grafico::grafico_svg;
use ara183::nucleo::{demo, formatar, pedido_de_json, recomendar};
use ara183::web::servir;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--version" | "version" => {
            println!("ara183 1.0.0");
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", formatar(&demo()));
            ExitCode::SUCCESS
        }
        "recomendar" => {
            let Some(arquivo) = args.get(1) else {
                eprintln!("uso: ara183 recomendar <arquivo.json>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(arquivo)
                .map_err(|e| e.to_string())
                .and_then(|txt| pedido_de_json(&txt))
                .and_then(|p| recomendar(&p))
            {
                Ok(r) => {
                    print!("{}", formatar(&r));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let Some(saida) = args.get(1) else {
                eprintln!("uso: ara183 grafico <saida.svg>");
                return ExitCode::from(2);
            };
            match std::fs::write(saida, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {saida}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => match servir() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("erro: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            println!("ARA 183 · Ferramentas Essenciais — uso seguro das ferramentas mais comuns");
            println!(
                "uso: ara183 <demo|recomendar <arquivo.json>|grafico <saida.svg>|serve|--version>"
            );
            ExitCode::from(2)
        }
    }
}
