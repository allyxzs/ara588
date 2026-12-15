use ara588::exemplo::{demo_json, resumo_demo, CICLISMO_JSON};
use ara588::grafico::grafico_svg;
use ara588::json;
use ara588::nucleo::{
    avaliar_manutencao, dados_do_json, dias_desde_epoch, dificuldade, resumir, Manutencao,
    HOJE_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn datas_civis() {
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(
        dias_desde_epoch("2026-12-20").unwrap() - dias_desde_epoch(HOJE_DEMO).unwrap(),
        5
    );
    // ano bissexto
    assert_eq!(
        dias_desde_epoch("2024-03-01").unwrap() - dias_desde_epoch("2024-02-28").unwrap(),
        2
    );
    assert!(dias_desde_epoch("15/12/2026").is_err());
    assert!(dias_desde_epoch("2026-02-30").is_err());
    assert!(dias_desde_epoch("2026-13-01").is_err());
}

#[test]
fn treinos_da_demo_totais_e_media() {
    let r = resumo_demo();
    assert_eq!(r.total_treinos, 8);
    assert_eq!(r.total_km, 354.7);
    assert!((r.media_km - 44.3375).abs() < 1e-9);
    assert_eq!(r.maior_km, 78.0);
    assert_eq!(r.tempo_total_min, 867.0);
    assert_eq!(r.elevacao_total_m, 2820.0);
    assert_eq!(r.km_atual, 4250.0);
}

#[test]
fn velocidade_media_ponderada() {
    let r = resumo_demo();
    // 354,7 km em 867 min = 24,547... km/h (km totais ÷ horas totais)
    assert!((r.velocidade_media_kmh - 24.547).abs() < 0.001);
    // velocidade de um treino só: 25,2 km em 54 min = 28 km/h
    let intervalado = r.treinos.iter().find(|t| t.data == "2026-12-09").unwrap();
    assert!((intervalado.velocidade_kmh() - 28.0).abs() < 1e-9);
    assert!(r.json().contains("\"velocidade_media_kmh\":24.5"));
}

#[test]
fn janelas_de_7_e_28_dias() {
    let r = resumo_demo();
    // hoje 15/12: últimos 7 dias = 09/12 (25,2) + 13/12 (78)
    assert_eq!(r.km_ultimos_7d, 103.2);
    // últimos 28 dias exclui 10/11 (32,5) e 15/11 (48)
    assert_eq!(r.km_ultimos_28d, 274.2);
}

#[test]
fn km_por_tipo_ordenado() {
    let r = resumo_demo();
    let tipos: Vec<(&str, usize, f64)> = r
        .por_tipo
        .iter()
        .map(|(t, n, km)| (t.as_str(), *n, *km))
        .collect();
    assert_eq!(
        tipos,
        vec![
            ("longão", 2, 150.4),
            ("estrada", 2, 65.5),
            ("intervalado", 2, 49.2),
            ("subida", 1, 48.0),
            ("gravel", 1, 41.6),
        ]
    );
}

#[test]
fn dificuldade_pelos_limites() {
    assert_eq!(dificuldade(0.0), "leve");
    assert_eq!(dificuldade(7.9), "leve");
    assert_eq!(dificuldade(8.0), "moderada");
    assert_eq!(dificuldade(15.0), "moderada");
    assert_eq!(dificuldade(15.1), "dura");
}

#[test]
fn rotas_da_demo_ordenadas_pela_inclinacao() {
    let r = resumo_demo();
    let nomes: Vec<&str> = r.rotas.iter().map(|x| x.nome.as_str()).collect();
    assert_eq!(
        nomes,
        vec![
            "Rampa do Mirante",
            "Serra Leve",
            "Trilha do Cascalho",
            "Circuito do Parque",
            "Longão do Rio",
        ]
    );
    assert_eq!(r.rotas[0].dificuldade, "dura");
    assert_eq!(r.rotas[0].elevacao_por_km, 20.0);
    let parque = r.rotas.iter().find(|x| x.nome == "Circuito do Parque").unwrap();
    assert_eq!(parque.dificuldade, "leve");
    // 33 km na média de 24,547 km/h ≈ 81 min
    assert_eq!(parque.tempo_estimado_min, 81.0);
}

#[test]
fn manutencao_pelos_limites_do_intervalo() {
    let item = Manutencao {
        item: "corrente".into(),
        ultimo_km: 1000.0,
        intervalo_km: 500.0,
    };
    // rodou 400, restam 100 = 20% do intervalo → próxima
    assert_eq!(avaliar_manutencao(1400.0, &item).status, "próxima");
    // restam 101 → em dia
    assert_eq!(avaliar_manutencao(1399.0, &item).status, "em dia");
    // restante zero → vencida
    let vencida = avaliar_manutencao(1500.0, &item);
    assert_eq!(vencida.status, "vencida");
    assert_eq!(vencida.restante_km, 0.0);
    assert_eq!(vencida.proximo_km, 1500.0);
    // além do intervalo
    assert_eq!(avaliar_manutencao(1550.0, &item).restante_km, -50.0);
}

#[test]
fn manutencao_da_demo_pelo_km_informado() {
    let r = resumo_demo();
    let status: Vec<(&str, &str, f64)> = r
        .manutencao
        .iter()
        .map(|m| (m.item.as_str(), m.status, m.restante_km))
        .collect();
    assert_eq!(
        status,
        vec![
            ("trocar a corrente", "vencida", -50.0),
            ("revisar os pneus", "próxima", 50.0),
            ("lubrificar a corrente", "em dia", 100.0),
            ("pastilhas de freio", "em dia", 550.0),
            ("revisão geral", "em dia", 750.0),
        ]
    );
}

#[test]
fn eventos_contagem_e_proximo() {
    let r = resumo_demo();
    let eventos: Vec<(&str, i64, &str)> = r
        .eventos
        .iter()
        .map(|e| (e.nome.as_str(), e.dias_ate, e.status))
        .collect();
    assert_eq!(
        eventos,
        vec![
            ("Prova da Cidade", -15, "passado"),
            ("Pedal Beneficente de Natal", 5, "próximo"),
            ("Gran Fondo da Serra", 33, "futuro"),
            ("Audax 200", 54, "futuro"),
        ]
    );
    assert_eq!(r.proximo_evento.as_deref(), Some("Pedal Beneficente de Natal"));
}

#[test]
fn alertas_da_demo() {
    let r = resumo_demo();
    assert_eq!(r.alertas.len(), 3);
    assert!(r.alertas[0].contains("vencida: trocar a corrente"));
    assert!(r.alertas[1].contains("próxima: revisar os pneus"));
    assert!(r.alertas[2].contains("Pedal Beneficente de Natal"));
}

#[test]
fn sem_treinos_usa_velocidade_de_referencia() {
    let v = json::analisar(
        r#"{"hoje":"2026-12-15","km_atual":100,
            "rotas":[{"nome":"Parque","distancia_km":33,"elevacao_m":215}]}"#,
    )
    .unwrap();
    let r = resumir(&dados_do_json(&v, None).unwrap()).unwrap();
    assert_eq!(r.total_treinos, 0);
    assert_eq!(r.velocidade_media_kmh, 0.0);
    // 33 km a 20 km/h de referência = 99 min
    assert_eq!(r.rotas[0].tempo_estimado_min, 99.0);
    assert_eq!(r.proximo_evento, None);
}

#[test]
fn dados_invalidos_sao_erro() {
    // ultimo_km além do odômetro informado
    let v = json::analisar(
        r#"{"km_atual":100,"manutencao":[{"item":"x","ultimo_km":200,"intervalo_km":50}]}"#,
    )
    .unwrap();
    assert!(dados_do_json(&v, None).is_err());
    // intervalo zero
    let v = json::analisar(
        r#"{"km_atual":100,"manutencao":[{"item":"x","ultimo_km":50,"intervalo_km":0}]}"#,
    )
    .unwrap();
    assert!(dados_do_json(&v, None).is_err());
    // treino com distância zero
    let v = json::analisar(
        r#"{"km_atual":100,"treinos":[{"data":"2026-12-01","rota":"Parque",
            "distancia_km":0,"duracao_min":60}]}"#,
    )
    .unwrap();
    assert!(dados_do_json(&v, None).is_err());
    // falta km_atual
    let v = json::analisar(r#"{"treinos":[]}"#).unwrap();
    assert!(dados_do_json(&v, None).is_err());
    // data de treino inválida
    let v = json::analisar(
        r#"{"km_atual":100,"treinos":[{"data":"2026-02-30","rota":"Parque",
            "distancia_km":10,"duracao_min":30}]}"#,
    )
    .unwrap();
    assert!(dados_do_json(&v, None).is_err());
}

#[test]
fn hoje_imposto_muda_as_janelas() {
    let v = json::analisar(CICLISMO_JSON).unwrap();
    let dados = dados_do_json(&v, Some("2026-11-16")).unwrap();
    let r = resumir(&dados).unwrap();
    // em 16/11 só entram 10/11 (32,5) e 15/11 (48) na janela de 7 dias
    assert_eq!(r.km_ultimos_7d, 80.5);
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
    assert!(json::analisar("[1,2] lixo").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"total_km\":354.7"));
    assert!(demo_json().contains("\"km_atual\":4250"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("km por treino"));
    let asset = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"),
    )
    .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let porta = 15880;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara588"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(
        health.contains("{\"ok\":true,\"agente\":\"ara588\",\"porta\":5880}"),
        "health: {health}"
    );

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("ODÔMETRO"), "página sem odômetro");
    assert!(pagina.contains("bicicleta desenhada"));
    assert!(pagina.contains("Pedalar"));

    let demo = requisicao(
        porta,
        "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(demo.contains("\"total_km\":354.7"), "demo: {demo}");

    // POST principal: mesmo arquivo, mas odômetro em 4310 km —
    // a lubrificação (último 4150, intervalo 200) passa a "próxima".
    let corpo = CICLISMO_JSON.replace("\"km_atual\": 4250.0", "\"km_atual\": 4310.0");
    assert_ne!(corpo, CICLISMO_JSON);
    let pedido = format!(
        "POST /api/resumo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("\"km_atual\":4310"), "resposta: {resposta}");
    assert!(
        resposta.contains("\"item\":\"lubrificar a corrente\",\"ultimo_km\":4150,\"intervalo_km\":200,\"rodado_km\":160,\"restante_km\":40,\"proximo_km\":4350,\"status\":\"próxima\""),
        "resposta: {resposta}"
    );

    // POST inválido devolve 400 com o erro
    let corpo = r#"{"treinos":[]}"#;
    let pedido = format!(
        "POST /api/resumo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("400"), "resposta: {resposta}");
    assert!(resposta.contains("km_atual"));
}
