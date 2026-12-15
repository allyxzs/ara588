//! Gráfico SVG dos km por treino da demo, gerado pelo próprio código
//! do agente (determinístico byte a byte).

use crate::exemplo::resumo_demo;
use crate::nucleo::fmt1;

pub fn grafico_svg() -> String {
    let resumo = resumo_demo();
    let maior = resumo.maior_km.max(1.0);
    let cores = ["#1d6f5f", "#2a9d8f", "#e9c46a", "#e76f51"];
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"380\" \
         viewBox=\"0 0 820 380\">\n",
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#f7f3e8\"/>\n");
    svg.push_str(
        "<text x=\"410\" y=\"34\" text-anchor=\"middle\" \
         font-family=\"Verdana,sans-serif\" font-size=\"22\" font-weight=\"bold\" \
         fill=\"#173f35\">ARA 588 Ciclismo — km por treino</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"56\" text-anchor=\"middle\" \
         font-family=\"Verdana,sans-serif\" font-size=\"13\" fill=\"#5b6b62\">\
         {} treinos · {} km no total · velocidade média {} km/h · \
         gerado pelo próprio código</text>\n",
        resumo.total_treinos,
        fmt1(resumo.total_km),
        fmt1(resumo.velocidade_media_kmh)
    ));
    // linha do asfalto
    svg.push_str("<rect x=\"60\" y=\"316\" width=\"700\" height=\"10\" fill=\"#3c4043\"/>\n");
    for x in (80..740).step_by(56) {
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"319\" width=\"28\" height=\"4\" fill=\"#f7f3e8\"/>\n"
        ));
    }
    let n = resumo.treinos.len().max(1);
    let passo = 700.0 / n as f64;
    for (i, t) in resumo.treinos.iter().enumerate() {
        let largura = passo * 0.58;
        let x = 60.0 + passo * i as f64 + (passo - largura) / 2.0;
        let altura = 220.0 * t.distancia_km / maior;
        let y = 316.0 - altura;
        let cor = cores[i % cores.len()];
        svg.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{largura:.1}\" \
             height=\"{altura:.1}\" rx=\"5\" fill=\"{cor}\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" \
             font-family=\"Verdana,sans-serif\" font-size=\"14\" \
             font-weight=\"bold\" fill=\"#173f35\">{}</text>\n",
            x + largura / 2.0,
            y - 8.0,
            fmt1(t.distancia_km)
        ));
        // data dd/mm embaixo do asfalto
        let rotulo = format!("{}/{}", &t.data[8..10], &t.data[5..7]);
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"346\" text-anchor=\"middle\" \
             font-family=\"Verdana,sans-serif\" font-size=\"13\" \
             fill=\"#5b6b62\">{rotulo}</text>\n",
            x + largura / 2.0
        ));
    }
    svg.push_str(
        "<text x=\"410\" y=\"370\" text-anchor=\"middle\" \
         font-family=\"Verdana,sans-serif\" font-size=\"12\" fill=\"#5b6b62\">\
         distância de cada treino da demo, em ordem cronológica</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}
