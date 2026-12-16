use std::process::ExitCode;

use ara191::grafico::grafico_svg;
use ara191::nucleo::{analisa_fen, texto_analise, texto_demo, VERSAO};
use ara191::web::{campo_json, serve};

fn uso() {
    println!("ARA 191 · Xadrez Essencial {VERSAO}");
    println!("Uso:");
    println!("  ara191 demo                        posição inicial + puzzle de mate em 1");
    println!("  ara191 analisar exemplo/posicao.json   analisa uma posição (JSON com fen)");
    println!("  ara191 mate \"<FEN>\"                procura mate em 1");
    println!("  ara191 grafico assets/grafico.svg  gera o gráfico SVG");
    println!("  ara191 serve                       http://127.0.0.1:1910");
    println!("  ara191 --version");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    match comando {
        "" => {
            uso();
            ExitCode::SUCCESS
        }
        "--version" | "versao" => {
            println!("ara191 {VERSAO}");
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", texto_demo());
            ExitCode::SUCCESS
        }
        "analisar" => {
            let Some(arquivo) = args.get(1) else {
                eprintln!("informe o arquivo JSON");
                return ExitCode::from(2);
            };
            let conteudo = match std::fs::read_to_string(arquivo) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let fen = campo_json(&conteudo, "fen").unwrap_or_default();
            if let Some(titulo) = campo_json(&conteudo, "titulo") {
                println!("ARA 191 · Xadrez Essencial — {titulo}");
            }
            match analisa_fen(&fen) {
                Ok(a) => {
                    print!("{}", texto_analise(&a));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "mate" => {
            if args.len() < 2 {
                eprintln!("informe a FEN entre aspas");
                return ExitCode::from(2);
            }
            match analisa_fen(&args[1..].join(" ")) {
                Ok(a) => {
                    if a.mates_em_um.is_empty() {
                        println!("Nenhum mate em 1 nesta posição.");
                    } else {
                        println!("Mate em 1: {}", a.mates_em_um.join(", "));
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let destino = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico escrito em {destino}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            uso();
            ExitCode::from(2)
        }
    }
}
