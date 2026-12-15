//! Dados da demo = o arquivo de `exemplo/` (embutido na compilação),
//! para a demonstração ser determinística e 100% offline.

use crate::json;
use crate::nucleo::{dados_do_json, resumir, Resumo};

pub const CICLISMO_JSON: &str = include_str!("../exemplo/ciclismo.json");

pub fn resumo_demo() -> Resumo {
    let valor = json::analisar(CICLISMO_JSON).expect("exemplo/ciclismo.json válido");
    let dados = dados_do_json(&valor, None).expect("dados da demo");
    resumir(&dados).expect("resumo da demo")
}

/// JSON completo da demo: os dados crus (para a interface poder
/// acrescentar um treino e recalcular) + o resumo calculado.
pub fn demo_json() -> String {
    format!(
        "{{\"dados\":{},\"resumo\":{}}}",
        CICLISMO_JSON.trim(),
        resumo_demo().json()
    )
}
