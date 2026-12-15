//! CLI do ARA 588 Ciclismo: demo, resumo, grafico, serve.

use std::process::ExitCode;

use ara588::exemplo::demo_json;
use ara588::grafico::grafico_svg;
use ara588::json;
use ara588::nucleo::{dados_do_json, fmt1, resumir, VERSAO};
use ara588::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 588 · Ciclismo — treinos, rotas, manutenção da bike e eventos
A bicicleta desenhada com odômetro: quanto você pedalou, o que a bike
precisa e qual é o próximo evento — 100% local.

Uso:
  ara588 demo                    demonstração determinística offline (JSON)
  ara588 resumo <arquivo.json> [--hoje AAAA-MM-DD]
                                 treinos, rotas, manutenção e eventos do arquivo
  ara588 grafico [caminho]       gera o SVG de km por treino (padrão: assets/grafico.svg)
  ara588 serve [porta]           a bike com odômetro em http://127.0.0.1:5880/
  ara588 --version | --help

Exemplo:
  ara588 resumo exemplo/ciclismo.json --hoje 2026-12-15

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1, não há GPS,
mapa nem evento \"ao vivo\" — os dados são os que você guarda no arquivo.
Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara588 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "resumo" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara588 resumo <arquivo.json> [--hoje AAAA-MM-DD]");
            };
            let hoje = args
                .windows(2)
                .find(|j| j[0] == "--hoje")
                .map(|j| j[1].as_str());
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| dados_do_json(&v, hoje))
                .and_then(|d| resumir(&d));
            match resultado {
                Ok(r) => {
                    println!(
                        "Ciclismo ({}) · odômetro {} km",
                        r.hoje,
                        fmt1(r.km_atual)
                    );
                    println!(
                        "treinos: {} · {} km no total · média {} km · maior {} km",
                        r.total_treinos,
                        fmt1(r.total_km),
                        fmt1(r.media_km),
                        fmt1(r.maior_km)
                    );
                    println!(
                        "tempo {} min · elevação {} m · velocidade média {} km/h",
                        fmt1(r.tempo_total_min),
                        fmt1(r.elevacao_total_m),
                        fmt1(r.velocidade_media_kmh)
                    );
                    println!(
                        "últimos 7 dias: {} km · últimos 28 dias: {} km",
                        fmt1(r.km_ultimos_7d),
                        fmt1(r.km_ultimos_28d)
                    );
                    for (tipo, n, km) in &r.por_tipo {
                        println!("  {tipo}: {} km em {n} treino(s)", fmt1(*km));
                    }
                    println!("rotas (da mais inclinada para a mais plana):");
                    for rota in &r.rotas {
                        println!(
                            "  {} — {} km, {} m ({} m/km, {}), ≈{} min na sua média",
                            rota.nome,
                            fmt1(rota.distancia_km),
                            fmt1(rota.elevacao_m),
                            fmt1(rota.elevacao_por_km),
                            rota.dificuldade,
                            fmt1(rota.tempo_estimado_min)
                        );
                    }
                    println!("manutenção (pelo km informado):");
                    for m in &r.manutencao {
                        if m.restante_km >= 0.0 {
                            println!(
                                "  {} [{}]: rodou {} de {} km, restam {} km",
                                m.item,
                                m.status,
                                fmt1(m.rodado_km),
                                fmt1(m.intervalo_km),
                                fmt1(m.restante_km)
                            );
                        } else {
                            println!(
                                "  {} [{}]: rodou {} de {} km, {} km além do intervalo",
                                m.item,
                                m.status,
                                fmt1(m.rodado_km),
                                fmt1(m.intervalo_km),
                                fmt1(-m.restante_km)
                            );
                        }
                    }
                    println!("eventos:");
                    for e in &r.eventos {
                        println!(
                            "  {} ({}) — {} km, {} [{}]",
                            e.nome,
                            e.data,
                            fmt1(e.distancia_km),
                            if e.dias_ate < 0 {
                                "já passou".to_string()
                            } else if e.dias_ate == 0 {
                                "é hoje".to_string()
                            } else {
                                format!("em {} dias", e.dias_ate)
                            },
                            e.status
                        );
                    }
                    for alerta in &r.alertas {
                        println!("⚠ {alerta}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
