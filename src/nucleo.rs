//! Núcleo de xadrez didático: FEN, movimentos legais (com roque e
//! promoção; sem captura en passant), material, xeque-mate e mate em 1.

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 1910;
pub const FEN_INICIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
pub const FEN_PUZZLE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Peca {
    pub branca: bool,
    pub tipo: char, // p n b r q k
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Movimento {
    pub de: usize,
    pub para: usize,
    pub promocao: Option<char>,
}

impl Movimento {
    pub fn nota(&self) -> String {
        let mut s = format!("{}{}", coord(self.de), coord(self.para));
        if let Some(p) = self.promocao {
            s.push(p);
        }
        s
    }
}

pub fn indice(coluna: i32, fileira: i32) -> Option<usize> {
    if (0..8).contains(&coluna) && (0..8).contains(&fileira) {
        Some((fileira * 8 + coluna) as usize)
    } else {
        None
    }
}

/// fileira 0 = fileira 1 (brancas), 7 = fileira 8.
pub fn coord(idx: usize) -> String {
    let coluna = (b'a' + (idx % 8) as u8) as char;
    format!("{}{}", coluna, idx / 8 + 1)
}

#[derive(Clone, Debug)]
pub struct Posicao {
    pub casas: [Option<Peca>; 64],
    pub brancas_jogam: bool,
    pub roque: String,
}

pub fn valor(tipo: char) -> i32 {
    match tipo {
        'p' => 1,
        'n' | 'b' => 3,
        'r' => 5,
        'q' => 9,
        _ => 0,
    }
}

impl Posicao {
    pub fn de_fen(fen: &str) -> Result<Posicao, String> {
        let partes: Vec<&str> = fen.trim().split_whitespace().collect();
        if partes.is_empty() {
            return Err("FEN vazia".into());
        }
        let fileiras: Vec<&str> = partes[0].split('/').collect();
        if fileiras.len() != 8 {
            return Err(format!("FEN deve ter 8 fileiras, veio {}", fileiras.len()));
        }
        let mut casas = [None; 64];
        for (i, fileira_txt) in fileiras.iter().enumerate() {
            let fileira = 7 - i as i32;
            let mut coluna = 0i32;
            for ch in fileira_txt.chars() {
                if let Some(d) = ch.to_digit(10) {
                    coluna += d as i32;
                } else if "pnbrqkPNBRQK".contains(ch) {
                    let idx = indice(coluna, fileira).ok_or("FEN: casa fora do tabuleiro")?;
                    casas[idx] = Some(Peca {
                        branca: ch.is_uppercase(),
                        tipo: ch.to_ascii_lowercase(),
                    });
                    coluna += 1;
                } else {
                    return Err(format!("FEN: caractere inválido '{ch}'"));
                }
            }
            if coluna != 8 {
                return Err(format!("FEN: fileira {} soma {coluna}, não 8", 8 - i));
            }
        }
        let brancas_jogam = partes.get(1).map(|s| *s != "b").unwrap_or(true);
        let roque = partes
            .get(2)
            .map(|s| s.to_string())
            .unwrap_or_else(|| "-".into());
        let pos = Posicao {
            casas,
            brancas_jogam,
            roque,
        };
        if pos.rei(true).is_none() || pos.rei(false).is_none() {
            return Err("FEN sem os dois reis".into());
        }
        Ok(pos)
    }

    pub fn rei(&self, branca: bool) -> Option<usize> {
        self.casas
            .iter()
            .position(|c| matches!(c, Some(p) if p.tipo == 'k' && p.branca == branca))
    }

    pub fn material(&self) -> (i32, i32) {
        let mut b = 0;
        let mut p = 0;
        for c in self.casas.iter().flatten() {
            if c.branca {
                b += valor(c.tipo)
            } else {
                p += valor(c.tipo)
            }
        }
        (b, p)
    }

    pub fn contagem(&self, branca: bool) -> usize {
        self.casas
            .iter()
            .flatten()
            .filter(|p| p.branca == branca)
            .count()
    }

    /// A casa está sob ataque de alguma peça da cor indicada?
    pub fn atacada(&self, alvo: usize, por_brancas: bool) -> bool {
        let (ac, af) = ((alvo % 8) as i32, (alvo / 8) as i32);
        // peões
        let dir = if por_brancas { 1 } else { -1 };
        for dc in [-1, 1] {
            if let Some(i) = indice(ac + dc, af - dir) {
                if matches!(self.casas[i], Some(p) if p.branca == por_brancas && p.tipo == 'p') {
                    return true;
                }
            }
        }
        // cavalos e rei
        for (dc, df, tipo) in [
            (1, 2, 'n'),
            (2, 1, 'n'),
            (-1, 2, 'n'),
            (-2, 1, 'n'),
            (1, -2, 'n'),
            (2, -1, 'n'),
            (-1, -2, 'n'),
            (-2, -1, 'n'),
            (1, 0, 'k'),
            (-1, 0, 'k'),
            (0, 1, 'k'),
            (0, -1, 'k'),
            (1, 1, 'k'),
            (1, -1, 'k'),
            (-1, 1, 'k'),
            (-1, -1, 'k'),
        ] {
            if let Some(i) = indice(ac + dc, af + df) {
                if matches!(self.casas[i], Some(p) if p.branca == por_brancas && p.tipo == tipo) {
                    return true;
                }
            }
        }
        // deslizantes: bispo/dama nas diagonais, torre/dama nas retas
        for (dc, df, tipos) in [
            (1, 1, "bq"),
            (1, -1, "bq"),
            (-1, 1, "bq"),
            (-1, -1, "bq"),
            (1, 0, "rq"),
            (-1, 0, "rq"),
            (0, 1, "rq"),
            (0, -1, "rq"),
        ] {
            let (mut c, mut f) = (ac + dc, af + df);
            while let Some(i) = indice(c, f) {
                match self.casas[i] {
                    Some(p) => {
                        if p.branca == por_brancas && tipos.contains(p.tipo) {
                            return true;
                        }
                        break;
                    }
                    None => {
                        c += dc;
                        f += df;
                    }
                }
            }
        }
        false
    }

    pub fn em_xeque(&self, branca: bool) -> bool {
        match self.rei(branca) {
            Some(r) => self.atacada(r, !branca),
            None => false,
        }
    }

    fn pseudo(&self) -> Vec<Movimento> {
        let mut movs = Vec::new();
        let branca = self.brancas_jogam;
        let mut empurra = |de: usize, para: usize, promocao: Option<char>| {
            movs.push(Movimento { de, para, promocao });
        };
        for de in 0..64 {
            let Some(peca) = self.casas[de] else { continue };
            if peca.branca != branca {
                continue;
            }
            let (c, f) = ((de % 8) as i32, (de / 8) as i32);
            let livre_ou_captura = |pos: &Posicao, i: usize| match pos.casas[i] {
                None => true,
                Some(p) => p.branca != branca && p.tipo != 'k',
            };
            match peca.tipo {
                'p' => {
                    let dir = if branca { 1 } else { -1 };
                    let inicio = if branca { 1 } else { 6 };
                    let ultima = if branca { 7 } else { 0 };
                    if let Some(i) = indice(c, f + dir) {
                        if self.casas[i].is_none() {
                            if f + dir == ultima {
                                for promo in ['q', 'r', 'b', 'n'] {
                                    empurra(de, i, Some(promo));
                                }
                            } else {
                                empurra(de, i, None);
                                if f == inicio {
                                    if let Some(i2) = indice(c, f + 2 * dir) {
                                        if self.casas[i2].is_none() {
                                            empurra(de, i2, None);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    for dc in [-1, 1] {
                        if let Some(i) = indice(c + dc, f + dir) {
                            if matches!(self.casas[i], Some(p) if p.branca != branca && p.tipo != 'k')
                            {
                                if f + dir == ultima {
                                    for promo in ['q', 'r', 'b', 'n'] {
                                        empurra(de, i, Some(promo));
                                    }
                                } else {
                                    empurra(de, i, None);
                                }
                            }
                        }
                    }
                }
                'n' | 'k' => {
                    let saltos: &[(i32, i32)] = if peca.tipo == 'n' {
                        &[
                            (1, 2),
                            (2, 1),
                            (-1, 2),
                            (-2, 1),
                            (1, -2),
                            (2, -1),
                            (-1, -2),
                            (-2, -1),
                        ]
                    } else {
                        &[
                            (1, 0),
                            (-1, 0),
                            (0, 1),
                            (0, -1),
                            (1, 1),
                            (1, -1),
                            (-1, 1),
                            (-1, -1),
                        ]
                    };
                    for (dc, df) in saltos {
                        if let Some(i) = indice(c + dc, f + df) {
                            if livre_ou_captura(self, i) {
                                empurra(de, i, None);
                            }
                        }
                    }
                }
                'b' | 'r' | 'q' => {
                    let dirs: &[(i32, i32)] = match peca.tipo {
                        'b' => &[(1, 1), (1, -1), (-1, 1), (-1, -1)],
                        'r' => &[(1, 0), (-1, 0), (0, 1), (0, -1)],
                        _ => &[
                            (1, 1),
                            (1, -1),
                            (-1, 1),
                            (-1, -1),
                            (1, 0),
                            (-1, 0),
                            (0, 1),
                            (0, -1),
                        ],
                    };
                    for (dc, df) in dirs {
                        let (mut cc, mut ff) = (c + dc, f + df);
                        while let Some(i) = indice(cc, ff) {
                            if self.casas[i].is_none() {
                                empurra(de, i, None);
                            } else {
                                if livre_ou_captura(self, i) {
                                    empurra(de, i, None);
                                }
                                break;
                            }
                            cc += dc;
                            ff += df;
                        }
                    }
                }
                _ => {}
            }
        }
        // roque
        let fileira = if branca { 0 } else { 7 };
        let rei_de = indice(4, fileira).unwrap();
        if matches!(self.casas[rei_de], Some(p) if p.tipo == 'k' && p.branca == branca)
            && !self.em_xeque(branca)
        {
            let (lado_rei, lado_dama) = if branca { ('K', 'Q') } else { ('k', 'q') };
            if self.roque.contains(lado_rei)
                && [5, 6]
                    .iter()
                    .all(|&c| self.casas[indice(c, fileira).unwrap()].is_none())
                && [5, 6]
                    .iter()
                    .all(|&c| !self.atacada(indice(c, fileira).unwrap(), !branca))
            {
                empurra(rei_de, indice(6, fileira).unwrap(), None);
            }
            if self.roque.contains(lado_dama)
                && [1, 2, 3]
                    .iter()
                    .all(|&c| self.casas[indice(c, fileira).unwrap()].is_none())
                && [2, 3]
                    .iter()
                    .all(|&c| !self.atacada(indice(c, fileira).unwrap(), !branca))
            {
                empurra(rei_de, indice(2, fileira).unwrap(), None);
            }
        }
        movs
    }

    pub fn aplica(&self, m: Movimento) -> Posicao {
        let mut nova = self.clone();
        let peca = nova.casas[m.de].take();
        if let Some(mut p) = peca {
            // roque: rei anda duas casas, torre acompanha
            if p.tipo == 'k' && (m.para as i32 - m.de as i32).abs() == 2 {
                let fileira = (m.de / 8) as i32;
                let (torre_de, torre_para) = if m.para > m.de { (7, 5) } else { (0, 3) };
                let t = nova.casas[indice(torre_de, fileira).unwrap()].take();
                nova.casas[indice(torre_para, fileira).unwrap()] = t;
            }
            if let Some(promo) = m.promocao {
                p.tipo = promo;
            }
            nova.casas[m.para] = Some(p);
        }
        nova.brancas_jogam = !self.brancas_jogam;
        nova.roque = "-".into(); // simplificação didática após o 1º lance analisado
        nova
    }

    /// Movimentos legais: pseudo-legais que não deixam o próprio rei em xeque.
    pub fn movimentos_legais(&self) -> Vec<Movimento> {
        let branca = self.brancas_jogam;
        self.pseudo()
            .into_iter()
            .filter(|m| !self.aplica(*m).em_xeque(branca))
            .collect()
    }

    pub fn xeque_mate(&self) -> bool {
        self.em_xeque(self.brancas_jogam) && self.movimentos_legais().is_empty()
    }

    pub fn afogado(&self) -> bool {
        !self.em_xeque(self.brancas_jogam) && self.movimentos_legais().is_empty()
    }

    /// Lances que dão xeque-mate imediato (tática nº 1 de quem começa).
    pub fn mates_em_um(&self) -> Vec<Movimento> {
        self.movimentos_legais()
            .into_iter()
            .filter(|m| self.aplica(*m).xeque_mate())
            .collect()
    }
}

#[derive(Debug)]
pub struct Analise {
    pub fen: String,
    pub turno: String,
    pub material_brancas: i32,
    pub material_pretas: i32,
    pub vantagem: String,
    pub pecas_brancas: usize,
    pub pecas_pretas: usize,
    pub movimentos_legais: usize,
    pub em_xeque: bool,
    pub xeque_mate: bool,
    pub afogado: bool,
    pub mates_em_um: Vec<String>,
    pub fase: String,
    pub dicas: Vec<String>,
}

pub fn analisa_fen(fen: &str) -> Result<Analise, String> {
    let pos = Posicao::de_fen(fen)?;
    let (mb, mp) = pos.material();
    let vantagem = match mb.cmp(&mp) {
        std::cmp::Ordering::Greater => format!("brancas +{} em material", mb - mp),
        std::cmp::Ordering::Less => format!("pretas +{} em material", mp - mb),
        std::cmp::Ordering::Equal => "material igual".into(),
    };
    let damas = pos.casas.iter().flatten().filter(|p| p.tipo == 'q').count();
    let fase = if mb + mp >= 60 {
        "abertura — desenvolva peças, controle o centro, faça o roque"
    } else if damas == 0 || mb + mp <= 26 {
        "final — rei ativo, peões passados e oposição decidem"
    } else {
        "meio-jogo — planos, casas fracas e táticas (garfos, cravadas, espetos)"
    }
    .to_string();
    let mates: Vec<String> = pos.mates_em_um().iter().map(|m| m.nota()).collect();
    let mut dicas = Vec::new();
    if !mates.is_empty() {
        dicas.push(format!(
            "Há mate em 1: {} — antes de jogar, sempre procure xeques, capturas e ameaças.",
            mates.join(", ")
        ));
    }
    if pos.em_xeque(pos.brancas_jogam) {
        dicas.push("Rei em xeque: só valem lances que saem do xeque (mover o rei, capturar o atacante ou bloquear).".into());
    }
    // primeiro final clássico: rei + peão contra rei (regra do quadrado)
    let so_reis_e_peoes = pos
        .casas
        .iter()
        .flatten()
        .all(|p| p.tipo == 'k' || p.tipo == 'p');
    if so_reis_e_peoes {
        dicas.push("Final de rei e peões: avance o rei junto do peão e busque a oposição (reis frente a frente com uma casa entre eles).".into());
        dicas.push("Regra do quadrado: trace o quadrado do peão até a promoção; se o rei defensor não entra nele, o peão coroa.".into());
    }
    if dicas.is_empty() {
        dicas.push("Valores de referência: peão 1, cavalo/bispo 3, torre 5, dama 9 — atividade e segurança do rei pesam junto.".into());
    }
    Ok(Analise {
        fen: fen.trim().to_string(),
        turno: if pos.brancas_jogam {
            "brancas".into()
        } else {
            "pretas".into()
        },
        material_brancas: mb,
        material_pretas: mp,
        vantagem,
        pecas_brancas: pos.contagem(true),
        pecas_pretas: pos.contagem(false),
        movimentos_legais: pos.movimentos_legais().len(),
        em_xeque: pos.em_xeque(pos.brancas_jogam),
        xeque_mate: pos.xeque_mate(),
        afogado: pos.afogado(),
        mates_em_um: mates,
        fase,
        dicas,
    })
}

pub fn texto_analise(a: &Analise) -> String {
    let mut s = format!(
        "Vez das {} · material brancas {} × pretas {} ({})\n",
        a.turno, a.material_brancas, a.material_pretas, a.vantagem
    );
    s += &format!(
        "Peças: {} brancas, {} pretas · {} movimentos legais\n",
        a.pecas_brancas, a.pecas_pretas, a.movimentos_legais
    );
    if a.xeque_mate {
        s += "XEQUE-MATE — fim de jogo.\n";
    } else if a.afogado {
        s += "Rei afogado (stalemate) — empate.\n";
    } else if a.em_xeque {
        s += "Rei em xeque!\n";
    }
    if !a.mates_em_um.is_empty() {
        s += &format!("Mate em 1 disponível: {}\n", a.mates_em_um.join(", "));
    }
    s += &format!("Fase: {}\n", a.fase);
    for d in &a.dicas {
        s += &format!("  - {d}\n");
    }
    s
}

pub fn texto_demo() -> String {
    let inicial = analisa_fen(FEN_INICIAL).expect("FEN inicial válida");
    let puzzle = analisa_fen(FEN_PUZZLE).expect("FEN do puzzle válida");
    let mut s = String::from("Demonstração determinística (referência 2026-12-16)\n");
    s += "ARA 191 · Xadrez Essencial\n\nPosição inicial:\n";
    s += &texto_analise(&inicial);
    s += "\nPuzzle — brancas jogam e dão mate em 1:\n";
    s += &texto_analise(&puzzle);
    s
}
