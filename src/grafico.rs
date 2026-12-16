//! Gráfico SVG determinístico: valor material por tipo de peça (inicial).
use crate::nucleo::{valor, Posicao, FEN_INICIAL};

pub fn grafico_svg() -> String {
    let pos = Posicao::de_fen(FEN_INICIAL).expect("FEN inicial válida");
    let tipos = [
        ('p', "peões"),
        ('n', "cavalos"),
        ('b', "bispos"),
        ('r', "torres"),
        ('q', "damas"),
    ];
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 400\" role=\"img\" aria-label=\"Material por tipo de peça\">\n");
    s += "<rect width=\"880\" height=\"400\" fill=\"#14100a\"/>\n";
    s += "<text x=\"40\" y=\"46\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"700\" fill=\"#fdf6e3\">ARA 191 · quanto vale cada peça (posição inicial)</text>\n";
    s += "<text x=\"40\" y=\"74\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#cbb98a\">pontos de material somando as duas cores · peão 1 · cavalo/bispo 3 · torre 5 · dama 9</text>\n";
    for (i, (tipo, nome)) in tipos.iter().enumerate() {
        let qtd = pos
            .casas
            .iter()
            .flatten()
            .filter(|p| p.tipo == *tipo)
            .count() as i32;
        let pontos = qtd * valor(*tipo);
        let y = 104 + i * 54;
        let larg = pontos * 26;
        s += &format!("<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#f3e9cf\">{nome} ({qtd})</text>\n", y + 21);
        s += &format!("<rect x=\"230\" y=\"{y}\" width=\"{larg}\" height=\"28\" rx=\"14\" fill=\"#d4a017\"/>\n");
        s += &format!("<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"700\" fill=\"#fdf6e3\">{pontos} pts</text>\n", 242 + larg, y + 20);
    }
    s += "</svg>\n";
    s
}
