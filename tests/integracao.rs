use ara183::grafico::grafico_svg;
use ara183::nucleo::{
    demo, formatar, pedido_de_json, recomendacao_json, recomendar, tempos_referencia, Pedido,
};

fn pedido(tarefa: &str, material: &str, exp: &str) -> Pedido {
    Pedido {
        tarefa: tarefa.into(),
        material: material.into(),
        experiencia: exp.into(),
    }
}

#[test]
fn demo_quadro_alvenaria() {
    let r = demo();
    assert_eq!(r.tempo_min, 28);
    assert!(r.ferramenta.contains("Furadeira"));
    assert!(r.acessorio.contains("vídea 6 mm"));
    assert_eq!(r.passos.len(), 5);
}

#[test]
fn drywall_pede_bucha_especifica() {
    let r = recomendar(&pedido("furar_parede", "drywall", "intermediario")).unwrap();
    assert!(r.dica_material.contains("drywall"));
    assert!(r.epi.iter().any(|e| e.contains("óculos")));
}

#[test]
fn experiencia_afeta_tempo() {
    let ini = recomendar(&pedido("montar_movel", "madeira", "iniciante")).unwrap();
    let ava = recomendar(&pedido("montar_movel", "madeira", "avancado")).unwrap();
    assert!(ini.tempo_min > ava.tempo_min);
}

#[test]
fn validacoes() {
    assert!(recomendar(&pedido("soldar", "metal", "iniciante")).is_err());
    assert!(recomendar(&pedido("cortar_madeira", "vidro", "iniciante")).is_err());
    assert!(recomendar(&pedido("cortar_madeira", "madeira", "mestre")).is_err());
    assert!(pedido_de_json("{}").is_err());
}

#[test]
fn json_de_entrada_e_saida() {
    let p = pedido_de_json(
        r#"{"tarefa": "trocar_torneira", "material": "metal", "experiencia": "intermediario"}"#,
    )
    .unwrap();
    let r = recomendar(&p).unwrap();
    let json = recomendacao_json(&r);
    assert!(json.contains("\"ferramenta\""));
    assert!(json.contains("Chave inglesa"));
    assert!(json.contains("\"tempo_min\":40"));
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#fb923c"));
    assert_eq!(tempos_referencia().len(), 5);
}

#[test]
fn formatar_contem_epi_e_erros() {
    let txt = formatar(&demo());
    assert!(txt.contains("EPI:"));
    assert!(txt.contains("erros comuns"));
    assert!(txt.contains("28 min"));
}

#[test]
fn servidor_health_demo_post_pagina() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::process::{Child, Command};
    use std::time::Duration;

    struct Guarda(Child);
    impl Drop for Guarda {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let filho = Command::new(env!("CARGO_BIN_EXE_ara183"))
        .arg("serve")
        .spawn()
        .expect("sobe o servidor");
    let _guarda = Guarda(filho);

    fn requisitar(pedido: &str) -> String {
        for _ in 0..50 {
            if let Ok(mut s) = TcpStream::connect("127.0.0.1:1830") {
                let _ = s.write_all(pedido.as_bytes());
                let mut resp = String::new();
                let _ = s.read_to_string(&mut resp);
                if !resp.is_empty() {
                    return resp;
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        String::new()
    }

    let health = requisitar("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara183\""), "health: {health}");
    assert!(health.contains("\"porta\":1830"));

    let demo_resp = requisitar("GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(demo_resp.contains("pendurar_quadro"), "demo: {demo_resp}");

    let corpo = r#"{"tarefa":"cortar_madeira","material":"madeira","experiencia":"intermediario"}"#;
    let post = requisitar(&format!(
        "POST /api/recomendar HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(post.contains("tico-tico"), "post: {post}");

    let pagina = requisitar("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("Ferramentas Essenciais"));
    assert!(pagina.contains("#fb923c"));
}
