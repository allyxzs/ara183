//! Servidor local (só 127.0.0.1:1830) e página da bancada/pegboard.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{demo, pedido_de_json, recomendacao_json, recomendar};

pub const PORTA: u16 = 1830;

const PAGINA: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 183 · Ferramentas Essenciais</title>
<style>
:root{--acc:#fb923c;--bg:#120d0a;--card:rgba(255,255,255,.06);--line:rgba(255,255,255,.12);--txt:#f8fafc;--mut:#a8a29e}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--txt);
background:radial-gradient(900px 520px at 85% -10%,rgba(251,146,60,.25),transparent),var(--bg)}
main{max-width:1080px;margin:0 auto;padding:28px 20px 60px}
h1{font-size:44px;margin:6px 0 4px}h1 b{color:var(--acc)}
.sub{color:var(--mut);font-size:18px;margin:0 0 20px}
.pegboard{border:1px solid var(--line);border-radius:26px;padding:24px;
background-color:#1a130e;background-image:radial-gradient(circle,#4a3728 3px,transparent 3.5px);
background-size:36px 36px;background-position:18px 18px}
.pills{display:flex;flex-wrap:wrap;gap:10px}
.pill{border:1px solid var(--line);background:rgba(20,14,10,.85);color:var(--txt);padding:10px 20px;border-radius:999px;cursor:pointer;font-size:16px}
.pill.on{background:var(--acc);color:#241105;font-weight:800;border-color:var(--acc);box-shadow:0 0 24px rgba(251,146,60,.55)}
.ferramentas{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px;margin-top:18px}
.ferr{background:rgba(20,14,10,.88);border:1px solid var(--line);border-radius:18px;padding:18px;position:relative}
.ferr::before{content:"";position:absolute;top:-7px;left:50%;width:12px;height:12px;border-radius:50%;
background:#0b0f1a;border:2px solid var(--acc);transform:translateX(-50%)}
.ferr h3{margin:4px 0 4px}.ferr p{margin:0;color:var(--mut)}
.ferr strong{font-size:26px;color:var(--acc);display:block}
.painel{margin-top:22px;background:var(--card);border:1px solid var(--line);border-radius:26px;padding:24px;backdrop-filter:blur(12px)}
label{display:block;color:var(--mut);font-size:14px;margin:12px 0 6px}
select{width:100%;padding:12px 14px;border-radius:14px;border:1px solid var(--line);background:#1c1410;color:var(--txt);font-size:16px}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:16px}
button.go{margin-top:20px;background:var(--acc);color:#241105;border:0;padding:14px 30px;border-radius:999px;font-size:17px;font-weight:800;cursor:pointer;box-shadow:0 0 28px rgba(251,146,60,.5)}
.nums{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:16px;margin:20px 0}
.num{background:rgba(255,255,255,.05);border:1px solid var(--line);border-radius:20px;padding:18px}
.num small{color:var(--acc);font-weight:800;letter-spacing:.08em;text-transform:uppercase}
.num strong{display:block;font-size:34px;margin-top:4px}
ol,ul{line-height:1.65}footer{color:#78716c;margin-top:34px}
</style></head><body>
<main>
<h1>ARA 183 · <b>Ferramentas Essenciais</b></h1>
<p class="sub">Uso seguro das ferramentas mais comuns — a certa para cada tarefa e material.</p>
<section class="pegboard">
 <div class="pills" id="pills"></div>
 <div class="ferramentas">
  <div class="ferr"><h3>Furadeira de impacto</h3><strong>650 W+</strong><p>alvenaria e concreto, broca de vídea</p></div>
  <div class="ferr"><h3>Parafusadeira</h3><strong>torque 4–6</strong><p>móveis e MDF sem espanar</p></div>
  <div class="ferr"><h3>Serra tico-tico</h3><strong>10 TPI</strong><p>madeira, curvas e cortes curtos</p></div>
  <div class="ferr"><h3>Chave inglesa</h3><strong>10"</strong><p>torneiras e porcas em geral</p></div>
  <div class="ferr"><h3>Kit de EPI</h3><strong>óculos</strong><p>+ máscara, luvas e protetor auricular</p></div>
 </div>
</section>
<section class="painel">
 <h2>Qual ferramenta para esta tarefa?</h2>
 <div class="cols">
  <div><label for="material">Material</label><select id="material">
   <option value="alvenaria">Alvenaria / tijolo</option><option value="concreto">Concreto</option>
   <option value="madeira">Madeira</option><option value="drywall">Drywall</option>
   <option value="metal">Metal</option><option value="plastico">Plástico</option></select></div>
  <div><label for="exp">Experiência</label><select id="exp">
   <option value="iniciante">Iniciante</option><option value="intermediario">Intermediária</option>
   <option value="avancado">Avançada</option></select></div>
 </div>
 <button class="go" id="go">Recomendar ferramenta</button>
 <div id="saida"></div>
</section>
<footer>127.0.0.1:1830 · local e privado · leia o manual da ferramenta e use EPI</footer>
</main>
<script>
const tarefas=[["pendurar_quadro","Pendurar quadro"],["furar_parede","Furar parede"],
["montar_movel","Montar móvel"],["cortar_madeira","Cortar madeira"],["trocar_torneira","Trocar torneira"]];
let atual="pendurar_quadro";
const pills=document.getElementById("pills");
tarefas.forEach(([v,n])=>{const b=document.createElement("button");
 b.className="pill"+(v===atual?" on":"");b.textContent=n;
 b.onclick=()=>{atual=v;document.querySelectorAll(".pill").forEach(p=>p.classList.remove("on"));b.classList.add("on")};
 pills.appendChild(b)});
async function recomendar(){
 const corpo={tarefa:atual,material:document.getElementById("material").value,
  experiencia:document.getElementById("exp").value};
 const r=await fetch("/api/recomendar",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
 const d=await r.json();const s=document.getElementById("saida");
 if(!r.ok){s.innerHTML="<p>"+d.erro+"</p>";return}
 s.innerHTML='<div class="nums">'
  +'<div class="num"><small>Ferramenta</small><strong style="font-size:22px">'+d.ferramenta+"</strong></div>"
  +'<div class="num"><small>Tempo</small><strong>'+d.tempo_min+' min</strong></div>'
  +'<div class="num"><small>Dificuldade</small><strong style="font-size:24px">'+d.dificuldade+"</strong></div></div>"
  +"<p><b>Acessório:</b> "+d.acessorio+"<br><b>EPI:</b> "+d.epi.join(", ")
  +"<br><b>Dica do material:</b> "+d.dica_material+"</p>"
  +"<h3>Passo a passo seguro</h3><ol>"+d.passos.map(x=>"<li>"+x+"</li>").join("")+"</ol>"
  +"<h3>Erros comuns de iniciante</h3><ul>"+d.erros_comuns.map(x=>"<li>"+x+"</li>").join("")+"</ul>"
  +"<h3>Alternativas</h3><ul>"+d.alternativas.map(x=>"<li>"+x+"</li>").join("")+"</ul>";
}
document.getElementById("go").onclick=recomendar;recomendar();
</script></body></html>
"#;

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn tratar(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = req.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara183\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &recomendacao_json(&demo()),
        ),
        ("POST", "/api/recomendar") => {
            let corpo = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match pedido_de_json(corpo).and_then(|p| recomendar(&p)) {
                Ok(r) => responder(
                    &mut stream,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &recomendacao_json(&r),
                ),
                Err(e) => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":\"{}\"}}", e.replace('"', "'")),
                ),
            }
        }
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA),
        _ => responder(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!(
        "ARA 183 Ferramentas Essenciais em http://127.0.0.1:{PORTA} (só local, Ctrl+C para sair)"
    );
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            tratar(s);
        }
    }
    Ok(())
}
