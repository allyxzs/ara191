//! Servidor HTTP só em 127.0.0.1:1910 (std) + página do tabuleiro-herói.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{analisa_fen, texto_demo, Analise, FEN_PUZZLE, PORTA};

pub fn escapa_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// Extrai um campo string simples de um JSON (suficiente p/ {"fen": "..."}).
pub fn campo_json(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let ini = corpo.find(&chave)? + chave.len();
    let resto = corpo[ini..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut saida = String::new();
    let mut chars = resto.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(saida),
            '\\' => {
                if let Some(esc) = chars.next() {
                    saida.push(match esc {
                        'n' => '\n',
                        't' => '\t',
                        outro => outro,
                    });
                }
            }
            outro => saida.push(outro),
        }
    }
    None
}

pub fn analise_json(a: &Analise) -> String {
    let mates: Vec<String> = a.mates_em_um.iter().map(|m| format!("\"{m}\"")).collect();
    let dicas: Vec<String> = a
        .dicas
        .iter()
        .map(|d| format!("\"{}\"", escapa_json(d)))
        .collect();
    format!(
        "{{\"fen\":\"{}\",\"turno\":\"{}\",\"material_brancas\":{},\"material_pretas\":{},\"vantagem\":\"{}\",\"pecas_brancas\":{},\"pecas_pretas\":{},\"movimentos_legais\":{},\"em_xeque\":{},\"xeque_mate\":{},\"afogado\":{},\"mates_em_um\":[{}],\"fase\":\"{}\",\"dicas\":[{}]}}",
        escapa_json(&a.fen), a.turno, a.material_brancas, a.material_pretas,
        escapa_json(&a.vantagem), a.pecas_brancas, a.pecas_pretas, a.movimentos_legais,
        a.em_xeque, a.xeque_mate, a.afogado, mates.join(","), escapa_json(&a.fase), dicas.join(",")
    )
}

fn responde(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let cab = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    );
    let _ = stream.write_all(cab.as_bytes());
    let _ = stream.write_all(corpo.as_bytes());
}

pub fn atende(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let lidos = stream.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/") => responde(&mut stream, "200 OK", "text/html", PAGINA),
        ("GET", "/api/health") => responde(
            &mut stream,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara191\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => {
            let a = analisa_fen(FEN_PUZZLE).expect("puzzle válido");
            responde(
                &mut stream,
                "200 OK",
                "application/json",
                &format!(
                    "{{\"fen\":\"{FEN_PUZZLE}\",\"resumo\":{},\"texto\":\"{}\"}}",
                    analise_json(&a),
                    escapa_json(&texto_demo())
                ),
            );
        }
        ("POST", "/api/analisar") => {
            let fen = campo_json(corpo, "fen").unwrap_or_default();
            match analisa_fen(&fen) {
                Ok(a) => responde(&mut stream, "200 OK", "application/json", &analise_json(&a)),
                Err(e) => responde(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"erro\":\"{}\"}}", escapa_json(&e)),
                ),
            }
        }
        _ => responde(
            &mut stream,
            "404 Not Found",
            "application/json",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 191 · Xadrez Essencial em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atende(s));
        }
    }
    Ok(())
}

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 191 · Xadrez Essencial</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#fdf6e3;background:radial-gradient(900px 500px at 88% -10%,#4a3505,transparent),radial-gradient(700px 500px at -10% 110%,#33270a,transparent),#14100a;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:34px 22px 60px}
.eyebrow{color:#f2c94c;font-weight:800;letter-spacing:.18em;font-size:13px}
h1{font-size:50px;margin:6px 0 4px}.sub{color:#cbb98a;font-size:18px;margin:0 0 20px}
.pills{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:22px}
.pill{border:1px solid #7a5c14;background:rgba(58,42,10,.55);color:#ffe9b0;padding:9px 18px;border-radius:999px;font-weight:700;cursor:pointer}
.pill.on{background:#f2c94c;color:#3a2a02;border-color:#f2c94c}
.grid{display:grid;grid-template-columns:minmax(320px,560px) 1fr;gap:22px}@media(max-width:900px){.grid{grid-template-columns:1fr}}
.tabuleiro{display:grid;grid-template-columns:repeat(8,1fr);border:6px solid #7a5c14;border-radius:18px;overflow:hidden;box-shadow:0 24px 60px rgba(0,0,0,.55)}
.casa{aspect-ratio:1;display:flex;align-items:center;justify-content:center;font-size:clamp(26px,5vw,46px);cursor:pointer;position:relative;user-select:none}
.clara{background:#eedcb4;color:#241a08}.escura{background:#6b4f2a;color:#fdf6e3}
.casa.sel{outline:4px solid #f2c94c;outline-offset:-4px}
.casa small{position:absolute;left:4px;bottom:2px;font-size:11px;font-weight:800;opacity:.75}
.card{background:rgba(46,34,12,.58);border:1px solid rgba(242,201,76,.3);border-radius:26px;padding:24px;backdrop-filter:blur(10px)}
.rotulo{color:#cbb98a;font-weight:700;letter-spacing:.08em;text-transform:uppercase;font-size:13px}
.big{font-size:76px;font-weight:900;line-height:1;color:#f2c94c}
.nums{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:16px}
.num{background:rgba(28,20,6,.75);border-radius:20px;padding:16px}.num b{font-size:30px;display:block}
input{width:100%;background:#1c1406;color:#ffefc4;border:1px solid #7a5c14;border-radius:14px;padding:13px;font-family:ui-monospace,monospace}
button.acao{background:#f2c94c;color:#3a2a02;border:0;padding:13px 24px;border-radius:999px;font-weight:900;cursor:pointer;font-size:16px;margin-top:12px}
pre{white-space:pre-wrap;background:#1c1406;border-radius:16px;padding:16px;color:#ffe9b0}
</style></head><body><div class="wrap">
<div class="eyebrow">ARA 191 · FUNDAMENTOS &amp; APRENDIZADO</div>
<h1>Xadrez Essencial</h1>
<p class="sub">Regras, táticas e primeiros finais — tabuleiro-herói interativo, sem sair da sua máquina. Clique numa casa para inspecionar.</p>
<nav class="pills"><button class="pill on" onclick="carrega('6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1')">Puzzle: mate em 1</button>
<button class="pill" onclick="carrega('rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1')">Posição inicial</button>
<button class="pill" onclick="carrega('8/8/4k3/8/8/3K4/3P4/8 w - - 0 1')">Final rei + peão</button></nav>
<div class="grid">
<div class="tabuleiro" id="tabuleiro"></div>
<section class="card"><div class="rotulo">Movimentos legais</div>
<div class="big" id="movs">—</div>
<div class="nums">
<div class="num"><span class="rotulo">Material</span><b id="material">—</b></div>
<div class="num"><span class="rotulo">Vez de</span><b id="turno">—</b></div>
<div class="num"><span class="rotulo">Mate em 1</span><b id="mate">—</b></div>
</div>
<p id="fase" style="color:#ffe9b0;font-size:17px"></p>
<label class="rotulo" for="fen">Posição em FEN</label>
<input id="fen">
<button class="acao" onclick="analisar()">Analisar posição</button>
<pre id="saida">Carregando o puzzle…</pre></section>
</div></div>
<script>
var GLIFOS={K:'♔',Q:'♕',R:'♖',B:'♗',N:'♘',P:'♙',k:'♚',q:'♛',r:'♜',b:'♝',n:'♞',p:'♟'};
function desenha(fen){
 var fileiras=fen.split(' ')[0].split('/'), tab=document.getElementById('tabuleiro');
 tab.innerHTML='';
 fileiras.forEach(function(linha,i){
  var coluna=0;
  linha.split('').forEach(function(ch){
   if(/\d/.test(ch)){for(var k=0;k<Number(ch);k++){casa(tab,coluna++,i,'');}}
   else{casa(tab,coluna++,i,GLIFOS[ch]||'');}
  });
 });
}
function casa(tab,coluna,i,glifo){
 var d=document.createElement('div');
 var coord='abcdefgh'[coluna]+(8-i);
 d.className='casa '+(((coluna+i)%2===0)?'clara':'escura');
 d.innerHTML=glifo+'<small>'+coord+'</small>';
 d.onclick=function(){
  tab.querySelectorAll('.casa').forEach(function(c){c.classList.remove('sel')});
  d.classList.add('sel');
  document.getElementById('saida').textContent='Casa '+coord+(glifo?': peça '+glifo:' vazia')+'. Dica: antes de mover, procure xeques, capturas e ameaças dos dois lados.';
 };
 tab.appendChild(d);
}
function mostra(j){
 document.getElementById('movs').textContent=j.movimentos_legais;
 document.getElementById('material').textContent=j.material_brancas+' × '+j.material_pretas;
 document.getElementById('turno').textContent=j.turno;
 document.getElementById('mate').textContent=j.mates_em_um.length?j.mates_em_um.join(', '):'—';
 document.getElementById('fase').textContent='Fase: '+j.fase+'. '+j.vantagem+'.';
 document.getElementById('saida').textContent=(j.xeque_mate?'XEQUE-MATE!\n':j.afogado?'Rei afogado: empate.\n':j.em_xeque?'Rei em xeque!\n':'')+'- '+j.dicas.join('\n- ');
}
function analisar(){
 var fen=document.getElementById('fen').value;
 desenha(fen);
 fetch('/api/analisar',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({fen:fen})})
 .then(function(r){return r.json()}).then(function(j){
  if(j.erro){document.getElementById('saida').textContent='Erro: '+j.erro;return;} mostra(j);});
}
function carrega(fen){document.getElementById('fen').value=fen; analisar();}
carrega('6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1');
</script></body></html>
"##;
