# ARA 191 · Xadrez Essencial

![Demonstração do ARA 191](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="96" alt="Logo do ARA 191"></p>

> **Do primeiro lance ao primeiro final — com um puzzle de mate em 1 para aquecer.**

**Regras, táticas e primeiros finais** com um núcleo de xadrez de verdade: lê posições em FEN, gera movimentos legais (inclui roque e promoção, filtra lances que expõem o rei), detecta xeque, xeque-mate e rei afogado, soma material e encontra mates em 1.

Local e privado por desenho: roda só na sua máquina, em `127.0.0.1:1910`, sem rede externa, sem CDN, sem telemetria e sem dependências além da biblioteca padrão. Nenhum dado sai do seu computador.

## O que ele faz

- Análise de posição por FEN: material, vantagem, lances legais, fase (abertura/meio-jogo/final) e dicas.
- Buscador de mate em 1 (`mate "<FEN>"`) — a tática que todo iniciante deve caçar primeiro.
- Primeiros finais: rei + peão contra rei, oposição e regra do quadrado explicadas na análise.
- Valores das peças (1/3/3/5/9) e gráfico do material da posição inicial.
- Tabuleiro escuro dourado como herói interativo: clique nas casas, troque de posição pelas pílulas ou cole sua FEN.

## Demonstração (saída real, determinística e offline)

A demo usa dados fictícios fixos e data de referência fixa (2026-12-16), então a saída é sempre a mesma:

```text
Demonstração determinística (referência 2026-12-16)
ARA 191 · Xadrez Essencial

Posição inicial:
Vez das brancas · material brancas 39 × pretas 39 (material igual)
Peças: 16 brancas, 16 pretas · 20 movimentos legais
Fase: abertura — desenvolva peças, controle o centro, faça o roque
  - Valores de referência: peão 1, cavalo/bispo 3, torre 5, dama 9 — atividade e segurança do rei pesam junto.

Puzzle — brancas jogam e dão mate em 1:
Vez das brancas · material brancas 5 × pretas 3 (brancas +2 em material)
Peças: 2 brancas, 4 pretas · 17 movimentos legais
Mate em 1 disponível: a1a8
Fase: final — rei ativo, peões passados e oposição decidem
  - Há mate em 1: a1a8 — antes de jogar, sempre procure xeques, capturas e ameaças.
```

## A interface

![Print da interface do ARA 191](assets/print.png)

## Gráfico

Gerado pelo próprio código (comando `grafico`), byte a byte determinístico — o `make check` confere com `diff`:

![Gráfico do ARA 191](assets/grafico.svg)

## Como rodar

```sh
./bin/ara191 demo
./bin/ara191 analisar exemplo/posicao.json
./bin/ara191 mate "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1"
./bin/ara191 serve
```

Depois abra <http://127.0.0.1:1910> no navegador. Para parar, `Ctrl+C`.

## API JSON (só localhost)

- `GET /api/health` → `{"ok":true,"agente":"ara191","porta":1910}`
- `GET /api/demo` → puzzle + análise
- `POST /api/analisar` → corpo `{"fen":"..."}`, devolve a análise

## Testes

```sh
make check
```

Testes Rust (`cargo test`) cobrem 20 lances iniciais, mate em 1 do puzzle, xeque-mate/afogado, roque, promoção, cravada (lance ilegal filtrado), FEN inválida, final de peões, determinismo e o servidor (health, página, demo, POST válido/inválido).

## Privacidade

- Servidor preso a `127.0.0.1:1910` — não escuta na rede local nem na internet.
- Zero dependências externas, zero chamadas de rede, zero telemetria.
- Os dados que você digita ficam na memória do processo e somem ao fechar.

> **Ressalva honesta:** é um núcleo didático, não uma engine: não gera captura *en passant*, não avalia posição além do material e não joga contra você. Para estudar a sério, combine com um tabuleiro de análise completo — aqui o foco é entender regras, táticas e finais.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
