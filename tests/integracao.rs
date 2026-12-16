use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara191::grafico::grafico_svg;
use ara191::nucleo::{analisa_fen, texto_demo, Posicao, FEN_INICIAL, FEN_PUZZLE};
use ara191::web::atende;

#[test]
fn posicao_inicial_tem_20_lances() {
    let pos = Posicao::de_fen(FEN_INICIAL).unwrap();
    assert_eq!(pos.movimentos_legais().len(), 20);
    assert_eq!(pos.material(), (39, 39));
    assert_eq!(pos.contagem(true), 16);
}

#[test]
fn puzzle_tem_mate_em_um() {
    let a = analisa_fen(FEN_PUZZLE).unwrap();
    assert_eq!(a.mates_em_um, vec!["a1a8".to_string()]);
}

#[test]
fn xeque_mate_e_afogado() {
    // mate do pastor já aplicado: pretas sem lance e em xeque
    let mate =
        analisa_fen("r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 1").unwrap();
    assert!(mate.xeque_mate, "esperava mate: {mate:?}");
    let afogado = analisa_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert!(afogado.afogado);
}

#[test]
fn roque_e_promocao() {
    let pos = Posicao::de_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    let notas: Vec<String> = pos.movimentos_legais().iter().map(|m| m.nota()).collect();
    assert!(
        notas.contains(&"e1g1".to_string()),
        "roque pequeno: {notas:?}"
    );
    assert!(
        notas.contains(&"e1c1".to_string()),
        "roque grande: {notas:?}"
    );
    let promo = Posicao::de_fen("8/P7/8/8/8/8/k6K/8 w - - 0 1").unwrap();
    let notas: Vec<String> = promo.movimentos_legais().iter().map(|m| m.nota()).collect();
    assert!(notas.contains(&"a7a8q".to_string()), "promoção: {notas:?}");
}

#[test]
fn lance_ilegal_que_expoe_rei_e_filtrado() {
    // cavalo branco cravado pela torre preta contra o rei: não pode sair da coluna e
    let pos = Posicao::de_fen("4r3/8/8/8/8/8/4N3/4K2k w - - 0 1").unwrap();
    let notas: Vec<String> = pos.movimentos_legais().iter().map(|m| m.nota()).collect();
    assert!(
        !notas.iter().any(|n| n.starts_with("e2")),
        "cavalo cravado moveu: {notas:?}"
    );
}

#[test]
fn fen_invalida_e_final_de_peoes() {
    assert!(Posicao::de_fen("8/8/8 w - -").is_err());
    assert!(Posicao::de_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_err()); // sem reis
    let fim = analisa_fen("8/8/4k3/8/8/3K4/3P4/8 w - - 0 1").unwrap();
    assert!(fim.fase.starts_with("final"));
    assert!(fim.dicas.iter().any(|d| d.contains("quadrado")));
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(texto_demo(), texto_demo());
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
    assert!(texto_demo().contains("a1a8"));
}

fn pedido(caminho: &str, metodo: &str, corpo: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        atende(stream);
    });
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    let req = format!(
        "{metodo} {caminho} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    );
    stream.write_all(req.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    handle.join().unwrap();
    resposta
}

#[test]
fn servidor_health_pagina_demo_e_post() {
    let health = pedido("/api/health", "GET", "");
    assert!(
        health.contains("200")
            && health.contains("\"agente\":\"ara191\"")
            && health.contains("1910"),
        "{health}"
    );
    let pagina = pedido("/", "GET", "");
    assert!(pagina.contains("tabuleiro") && pagina.contains("Xadrez Essencial"));
    let demo = pedido("/api/demo", "GET", "");
    assert!(demo.contains("a1a8"), "{demo}");
    let post = pedido(
        "/api/analisar",
        "POST",
        "{\"fen\":\"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1\"}",
    );
    assert!(post.contains("\"movimentos_legais\":20"), "{post}");
    let mau = pedido("/api/analisar", "POST", "{\"fen\":\"lixo\"}");
    assert!(mau.contains("400"), "{mau}");
}
