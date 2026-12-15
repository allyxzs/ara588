//! UI-objeto do ARA 588: a bicicleta desenhada em SVG próprio, com
//! ciclocomputador/odômetro no guidão, rodas que giram ao pedalar e
//! placas de estrada para treinos, manutenção, rotas e eventos.
//! Servidor HTTP mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{dados_do_json, resumir};

pub const PORTA_PADRAO: u16 = 5880;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 588 — Ciclismo · a bike e o odômetro</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Verdana,Geneva,sans-serif;
background:#2e3436;color:#173f35;min-height:100vh;padding:22px 14px 40px}
h1{color:#f7f3e8;text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#cfd8cf;text-align:center;margin:6px 0 18px}
.cena{max-width:920px;margin:0 auto;background:linear-gradient(#bfe3ea 0 62%,#8fbf7f 62% 78%,#3c4043 78% 100%);
border:4px solid #173f35;border-radius:16px;position:relative;overflow:hidden;
box-shadow:0 18px 42px rgba(0,0,0,.5);padding:10px 10px 0}
.sol{position:absolute;top:26px;right:44px;width:64px;height:64px;border-radius:50%;
background:#f4c542;border:4px solid #e0a81e}
.nuvem{position:absolute;background:#fff;border-radius:30px;opacity:.92}
.bike{display:block;width:100%;height:auto;position:relative}
.roda{transform-box:fill-box;transform-origin:center}
.pedalando .roda{animation:girar .55s linear infinite}
.pedalando .pedivela{animation:girar .9s linear infinite}
.pedivela{transform-box:fill-box;transform-origin:center}
@keyframes girar{to{transform:rotate(360deg)}}
.estrada{height:34px;background:#3c4043;position:relative;margin:0 -10px;
border-top:5px solid #f7f3e8}
.estrada i{position:absolute;top:13px;width:54px;height:7px;background:#f4c542}
.pedalando .estrada i{animation:passar .5s linear infinite}
@keyframes passar{to{transform:translateX(-108px)}}
.odo{position:absolute;top:16px;left:18px;background:#14201c;color:#9fe8b1;
border:3px solid #0b1512;border-radius:10px;padding:10px 16px;
font-family:'Courier New',monospace;box-shadow:0 6px 16px rgba(0,0,0,.4)}
.odo small{display:block;color:#6fae82;letter-spacing:2px;font-size:10px}
.odo b{font-size:34px;letter-spacing:3px}
.odo span{font-size:13px;color:#c9f2d4}
.controles{max-width:920px;margin:14px auto 0;display:flex;gap:10px;flex-wrap:wrap;
align-items:center;justify-content:center;color:#f7f3e8}
button{font:inherit;font-weight:bold;padding:10px 22px;border-radius:24px;cursor:pointer;
background:#e76f51;color:#fff;border:3px solid #b34a2e}
button.sec{background:#1d6f5f;border-color:#12463c}
input,select{font:inherit;padding:8px 10px;border-radius:8px;border:2px solid #173f35}
.placas{max-width:920px;margin:16px auto 0;display:grid;
grid-template-columns:repeat(auto-fit,minmax(400px,1fr));gap:16px}
.placa{background:#f7f3e8;border:4px solid #1d6f5f;border-radius:14px;padding:16px 20px;
box-shadow:0 10px 24px rgba(0,0,0,.35)}
.placa h2{margin:0 0 10px;font-size:17px;letter-spacing:1px;text-transform:uppercase;
color:#fff;background:#1d6f5f;margin:-16px -20px 12px;padding:10px 20px;
border-radius:9px 9px 0 0}
.linha{display:flex;justify-content:space-between;gap:14px;padding:6px 2px;
border-bottom:2px dashed #cfd8cf;font-size:14px}
.grande{font-size:30px;font-weight:bold;color:#1d6f5f}
.selo{font-size:11px;font-weight:bold;padding:2px 9px;border-radius:10px;color:#fff;
text-transform:uppercase;letter-spacing:1px}
.vencida{background:#c0392b}.proxima{background:#e09f1e}.emdia{background:#2a9d8f}
.leve{background:#2a9d8f}.moderada{background:#e09f1e}.dura{background:#c0392b}
.barra{background:#e3e8e0;border:1px solid #b9c6b9;height:12px;border-radius:6px;
overflow:hidden;margin:3px 0 8px}.barra i{display:block;height:100%;background:#1d6f5f}
.alerta{background:#fdecea;border:2px solid #c0392b;color:#7c241a;border-radius:10px;
padding:9px 14px;margin:8px 0;font-size:14px;font-weight:bold}
form{display:flex;gap:8px;flex-wrap:wrap;margin-top:10px}
form input{width:128px}
.rodape{text-align:center;color:#aebbb0;margin-top:22px;font-size:13px}
@media(max-width:560px){.placas{grid-template-columns:1fr}.odo b{font-size:24px}}
</style></head><body>
<h1>ARA 588 — Ciclismo</h1>
<p class="sub">treinos, rotas, manutenção da bike e eventos · 100% local, sem GPS fingido</p>
<div class="cena" id="cena">
  <div class="sol"></div>
  <div class="nuvem" style="top:34px;left:300px;width:120px;height:34px"></div>
  <div class="nuvem" style="top:70px;left:560px;width:90px;height:26px"></div>
  <div class="odo"><small>ODÔMETRO</small><b id="odo-km">·····</b> <span>km</span>
    <div><span id="odo-vel">— km/h média</span> · <span id="odo-total">— km em treinos</span></div></div>
  <svg class="bike" viewBox="0 0 820 400" role="img"
       aria-label="bicicleta desenhada com odômetro">
    <!-- rodas -->
    <g class="roda">
      <circle cx="190" cy="292" r="96" fill="none" stroke="#22282a" stroke-width="13"/>
      <circle cx="190" cy="292" r="82" fill="none" stroke="#c7ced1" stroke-width="4"/>
      <g stroke="#9aa6ab" stroke-width="2.5">
        <line x1="190" y1="210" x2="190" y2="374"/><line x1="108" y1="292" x2="272" y2="292"/>
        <line x1="132" y1="234" x2="248" y2="350"/><line x1="248" y1="234" x2="132" y2="350"/>
        <line x1="155" y1="217" x2="225" y2="367"/><line x1="225" y1="217" x2="155" y2="367"/>
      </g>
      <circle cx="190" cy="292" r="10" fill="#5b6b62"/>
    </g>
    <g class="roda">
      <circle cx="640" cy="292" r="96" fill="none" stroke="#22282a" stroke-width="13"/>
      <circle cx="640" cy="292" r="82" fill="none" stroke="#c7ced1" stroke-width="4"/>
      <g stroke="#9aa6ab" stroke-width="2.5">
        <line x1="640" y1="210" x2="640" y2="374"/><line x1="558" y1="292" x2="722" y2="292"/>
        <line x1="582" y1="234" x2="698" y2="350"/><line x1="698" y1="234" x2="582" y2="350"/>
        <line x1="605" y1="217" x2="675" y2="367"/><line x1="675" y1="217" x2="605" y2="367"/>
      </g>
      <circle cx="640" cy="292" r="10" fill="#5b6b62"/>
    </g>
    <!-- quadro -->
    <g stroke="#1d6f5f" stroke-width="11" stroke-linecap="round" fill="none">
      <line x1="190" y1="292" x2="318" y2="168"/>
      <line x1="318" y1="168" x2="566" y2="182"/>
      <line x1="566" y1="182" x2="420" y2="300"/>
      <line x1="420" y1="300" x2="318" y2="168"/>
      <line x1="420" y1="300" x2="190" y2="292"/>
    </g>
    <line x1="566" y1="182" x2="640" y2="292" stroke="#12463c" stroke-width="9"
          stroke-linecap="round"/>
    <!-- corrente e pedivela -->
    <line x1="420" y1="282" x2="196" y2="284" stroke="#3c4043" stroke-width="4"/>
    <line x1="420" y1="318" x2="196" y2="300" stroke="#3c4043" stroke-width="4"/>
    <g class="pedivela">
      <circle cx="420" cy="300" r="27" fill="none" stroke="#5b6b62" stroke-width="6"/>
      <line x1="420" y1="300" x2="452" y2="332" stroke="#22282a" stroke-width="7"
            stroke-linecap="round"/>
      <line x1="420" y1="300" x2="388" y2="268" stroke="#22282a" stroke-width="7"
            stroke-linecap="round"/>
      <rect x="438" y="330" width="34" height="9" rx="4" fill="#22282a"/>
      <rect x="368" y="261" width="34" height="9" rx="4" fill="#22282a"/>
    </g>
    <!-- selim e guidão -->
    <line x1="318" y1="168" x2="306" y2="140" stroke="#5b6b62" stroke-width="8"
          stroke-linecap="round"/>
    <path d="M262 140 Q306 126 344 138 Q348 150 330 152 L282 152 Q260 150 262 140Z"
          fill="#7a4a2b"/>
    <line x1="566" y1="182" x2="584" y2="138" stroke="#5b6b62" stroke-width="8"
          stroke-linecap="round"/>
    <path d="M584 138 Q624 124 630 152 Q632 176 606 178" fill="none"
          stroke="#22282a" stroke-width="9" stroke-linecap="round"/>
    <!-- garrafa no quadro -->
    <g transform="rotate(24 492 238)">
      <rect x="478" y="206" width="28" height="62" rx="10" fill="#e9c46a"
            stroke="#b34a2e" stroke-width="3"/>
      <rect x="486" y="194" width="12" height="14" rx="3" fill="#b34a2e"/>
    </g>
    <text x="415" y="222" text-anchor="middle" font-family="Verdana,sans-serif"
          font-size="21" font-weight="bold" fill="#f7f3e8"
          transform="rotate(4 415 222)">ARA 588</text>
  </svg>
  <div class="estrada" id="estrada"></div>
</div>
<div class="controles">
  <button id="pedalar">Pedalar</button>
  <label>odômetro hoje:
    <input id="km-atual" type="number" step="0.1" min="0" style="width:120px"> km</label>
  <button class="sec" id="recalcular">Recalcular manutenção</button>
</div>
<div id="alertas" style="max-width:920px;margin:12px auto 0"></div>
<div class="placas">
  <section class="placa"><h2>Treinos</h2><div id="treinos">carregando…</div>
    <form id="novo-treino">
      <input name="data" type="date" required>
      <input name="rota" placeholder="rota" required>
      <input name="distancia_km" type="number" step="0.1" min="0.1"
             placeholder="km" required>
      <input name="duracao_min" type="number" step="1" min="1"
             placeholder="minutos" required>
      <button class="sec" type="submit">Registrar treino</button>
    </form>
  </section>
  <section class="placa"><h2>Manutenção da bike</h2><div id="manutencao"></div></section>
  <section class="placa"><h2>Rotas</h2><div id="rotas"></div></section>
  <section class="placa"><h2>Eventos</h2><div id="eventos"></div></section>
</div>
<p class="rodape">nenhum GPS, mapa ou evento “ao vivo”: os dados são os do seu
arquivo, nesta máquina</p>
<script>
let dados=null, resumo=null;
const $=id=>document.getElementById(id);
const fmt=v=>String(v).replace(".",",");
const classeStatus=s=>s==="vencida"?"vencida":s==="próxima"?"proxima":"emdia";
for(let x=0;x<10;x++){const i=document.createElement("i");
  i.style.left=(x*108)+"px";$("estrada").appendChild(i);}
async function carregar(){
  const demo=await (await fetch("/api/demo")).json();
  dados=demo.dados; resumo=demo.resumo; mostrar();
}
async function recalcular(){
  dados.km_atual=parseFloat($("km-atual").value)||dados.km_atual;
  const r=await fetch("/api/resumo",{method:"POST",
    headers:{"Content-Type":"application/json"},body:JSON.stringify(dados)});
  const corpo=await r.json();
  if(r.ok){resumo=corpo;mostrar();}
  else alert(corpo.erro||"erro ao recalcular");
}
function mostrar(){
  $("odo-km").textContent=fmt(resumo.km_atual);
  $("odo-vel").textContent=fmt(resumo.velocidade_media_kmh)+" km/h média";
  $("odo-total").textContent=fmt(resumo.total_km)+" km em treinos";
  $("km-atual").value=resumo.km_atual;
  $("alertas").innerHTML=resumo.alertas.map(a=>
    `<div class="alerta">⚠ ${a}</div>`).join("");
  $("treinos").innerHTML=
    `<div class="linha"><span>total</span><span class="grande">${fmt(resumo.total_km)} km</span></div>
     <div class="linha"><span>${resumo.total_treinos} treinos · média por treino</span><b>${fmt(resumo.media_km)} km</b></div>
     <div class="linha"><span>maior treino</span><b>${fmt(resumo.maior_km)} km</b></div>
     <div class="linha"><span>tempo total</span><b>${fmt(resumo.tempo_total_min)} min</b></div>
     <div class="linha"><span>elevação acumulada</span><b>${fmt(resumo.elevacao_total_m)} m</b></div>
     <div class="linha"><span>últimos 7 dias / 28 dias</span><b>${fmt(resumo.km_ultimos_7d)} / ${fmt(resumo.km_ultimos_28d)} km</b></div>
     ${resumo.por_tipo.map(t=>`<div class="linha"><span>${t.tipo}</span><b>${fmt(t.km)} km em ${t.treinos}</b></div>`).join("")}
     ${resumo.treinos.slice().reverse().map(t=>
       `<div class="linha"><span>${t.data} · ${t.rota}</span><b>${fmt(t.distancia_km)} km · ${fmt(t.velocidade_kmh)} km/h</b></div>`).join("")}`;
  $("manutencao").innerHTML=resumo.manutencao.map(m=>{
    const pct=Math.min(100,100*m.rodado_km/m.intervalo_km);
    const resto=m.restante_km>=0?`restam ${fmt(m.restante_km)} km`
      :`${fmt(-m.restante_km)} km além do intervalo`;
    return `<div class="linha"><span>${m.item}</span>
      <span class="selo ${classeStatus(m.status)}">${m.status}</span></div>
      <div class="barra"><i style="width:${pct}%"></i></div>
      <div class="linha"><span>rodou ${fmt(m.rodado_km)} de ${fmt(m.intervalo_km)} km</span><b>${resto}</b></div>`;
  }).join("");
  $("rotas").innerHTML=resumo.rotas.map(r=>
    `<div class="linha"><span><b>${r.nome}</b><br><small>${fmt(r.distancia_km)} km ·
     ${fmt(r.elevacao_m)} m · ${r.superficie} · ${fmt(r.elevacao_por_km)} m/km ·
     ≈${fmt(r.tempo_estimado_min)} min na sua média</small></span>
     <span class="selo ${r.dificuldade}">${r.dificuldade}</span></div>`).join("");
  $("eventos").innerHTML=resumo.eventos.map(e=>
    `<div class="linha"><span><b>${e.nome}</b><br><small>${e.data} · ${e.local} ·
     ${fmt(e.distancia_km)} km${e.inscrito?" · inscrito":""}</small></span>
     <b>${e.dias_ate<0?"já passou":e.dias_ate===0?"é hoje!":"em "+e.dias_ate+" dias"}</b></div>`
    ).join("");
}
$("pedalar").onclick=()=>{
  const cena=$("cena"), ligando=!cena.classList.contains("pedalando");
  cena.classList.toggle("pedalando",ligando);
  $("pedalar").textContent=ligando?"Parar":"Pedalar";
};
$("recalcular").onclick=recalcular;
$("novo-treino").onsubmit=async ev=>{
  ev.preventDefault();
  const f=new FormData(ev.target);
  dados.treinos.push({data:f.get("data"),rota:f.get("rota"),tipo:"estrada",
    distancia_km:parseFloat(f.get("distancia_km")),
    duracao_min:parseFloat(f.get("duracao_min")),elevacao_m:0});
  await recalcular(); ev.target.reset();
};
carregar();
</script></body></html>
"##;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        404 => "404 Not Found",
        _ => "400 Bad Request",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos =
                            String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes
        .next()
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara588\",\"porta\":5880}",
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/resumo") => {
            let resultado = json::analisar(corpo).and_then(|v| {
                // aceita os dados direto ou embrulhados em {"dados": {...}}
                let dados_valor = v.get("dados").cloned().unwrap_or(v);
                dados_do_json(&dados_valor, None).and_then(|d| resumir(&d))
            });
            match resultado {
                Ok(resumo) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &resumo.json(),
                ),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 588 Ciclismo em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
