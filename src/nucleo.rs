//! Núcleo do ARA 588 Ciclismo: treinos (totais, média e velocidade
//! média), rotas (dificuldade pela elevação por km e tempo estimado),
//! manutenção da bike pelo km informado no odômetro (vencida, próxima
//! ou em dia, por intervalo) e eventos (quantos dias faltam).
//! Tudo local e determinístico — nenhum GPS, mapa ou evento "ao vivo"
//! é fingido: os dados são os que o ciclista guarda no arquivo JSON.

use crate::json::{escapar, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";
/// Velocidade de referência (km/h) para estimar o tempo de uma rota
/// quando ainda não há treino registrado para tirar a média.
pub const VELOCIDADE_REFERENCIA: f64 = 20.0;

pub fn arred1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// 354.7 -> "354,7" (para texto em pt-BR).
pub fn fmt1(x: f64) -> String {
    let v = arred1(x);
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v:.1}").replace('.', ",")
    }
}

/// Número para JSON: uma casa decimal, sem ".0" desnecessário.
pub fn num(x: f64) -> String {
    let v = arred1(x);
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v:.1}")
    }
}

// ------------------------------------------------------------------- datas

/// Dias desde 1970-01-01 para uma data "AAAA-MM-DD" (algoritmo civil
/// de Howard Hinnant), com validação de mês/dia e ano bissexto.
pub fn dias_desde_epoch(data: &str) -> Result<i64, String> {
    let partes: Vec<&str> = data.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida: {data:?} (esperado AAAA-MM-DD)"));
    }
    let ano: i64 = partes[0]
        .parse()
        .map_err(|_| format!("data inválida: {data:?}"))?;
    let mes: i64 = partes[1]
        .parse()
        .map_err(|_| format!("data inválida: {data:?}"))?;
    let dia: i64 = partes[2]
        .parse()
        .map_err(|_| format!("data inválida: {data:?}"))?;
    let bissexto = (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0;
    let dias_no_mes = [31, if bissexto { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&mes) || dia < 1 || dia > dias_no_mes[(mes - 1) as usize] {
        return Err(format!("data inválida: {data:?}"));
    }
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

// ------------------------------------------------------------------- dados

#[derive(Debug, Clone, PartialEq)]
pub struct Treino {
    pub data: String,
    pub rota: String,
    pub tipo: String,
    pub distancia_km: f64,
    pub duracao_min: f64,
    pub elevacao_m: f64,
}

impl Treino {
    pub fn velocidade_kmh(&self) -> f64 {
        if self.duracao_min > 0.0 {
            self.distancia_km / (self.duracao_min / 60.0)
        } else {
            0.0
        }
    }
    fn json(&self) -> String {
        format!(
            "{{\"data\":{},\"rota\":{},\"tipo\":{},\"distancia_km\":{},\"duracao_min\":{},\"elevacao_m\":{},\"velocidade_kmh\":{}}}",
            escapar(&self.data),
            escapar(&self.rota),
            escapar(&self.tipo),
            num(self.distancia_km),
            num(self.duracao_min),
            num(self.elevacao_m),
            num(self.velocidade_kmh()),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rota {
    pub nome: String,
    pub distancia_km: f64,
    pub elevacao_m: f64,
    pub superficie: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Manutencao {
    pub item: String,
    pub ultimo_km: f64,
    pub intervalo_km: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub nome: String,
    pub data: String,
    pub distancia_km: f64,
    pub local: String,
    pub inscrito: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dados {
    pub hoje: String,
    pub km_atual: f64,
    pub treinos: Vec<Treino>,
    pub rotas: Vec<Rota>,
    pub manutencao: Vec<Manutencao>,
    pub eventos: Vec<Evento>,
}

fn texto_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .map(str::to_string)
        .ok_or_else(|| format!("{contexto}: falta o texto \"{chave}\""))
}

fn numero_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<f64, String> {
    v.get(chave)
        .and_then(|x| x.numero())
        .ok_or_else(|| format!("{contexto}: falta o número \"{chave}\""))
}

fn lista_opcional<'a>(v: &'a Valor, chave: &str) -> Result<&'a [Valor], String> {
    match v.get(chave) {
        None => Ok(&[]),
        Some(x) => x
            .lista()
            .ok_or_else(|| format!("\"{chave}\" precisa ser uma lista")),
    }
}

/// Lê os dados do JSON do ciclista. `hoje` pode vir do arquivo ou ser
/// imposto por quem chama (CLI `--hoje`); sem nenhum dos dois, vale a
/// data fixa da demo — nunca o relógio escondido.
pub fn dados_do_json(v: &Valor, hoje_imposto: Option<&str>) -> Result<Dados, String> {
    let hoje = match hoje_imposto {
        Some(h) => h.to_string(),
        None => v
            .get("hoje")
            .and_then(|x| x.texto())
            .unwrap_or(HOJE_DEMO)
            .to_string(),
    };
    dias_desde_epoch(&hoje)?;
    let km_atual = numero_obrigatorio(v, "km_atual", "dados")?;
    if km_atual < 0.0 {
        return Err("km_atual não pode ser negativo".into());
    }

    let mut treinos = Vec::new();
    for (i, t) in lista_opcional(v, "treinos")?.iter().enumerate() {
        let ctx = format!("treinos[{i}]");
        let treino = Treino {
            data: texto_obrigatorio(t, "data", &ctx)?,
            rota: texto_obrigatorio(t, "rota", &ctx)?,
            tipo: t
                .get("tipo")
                .and_then(|x| x.texto())
                .unwrap_or("estrada")
                .to_string(),
            distancia_km: numero_obrigatorio(t, "distancia_km", &ctx)?,
            duracao_min: numero_obrigatorio(t, "duracao_min", &ctx)?,
            elevacao_m: t.get("elevacao_m").and_then(|x| x.numero()).unwrap_or(0.0),
        };
        dias_desde_epoch(&treino.data)?;
        if treino.distancia_km <= 0.0 || treino.duracao_min <= 0.0 {
            return Err(format!("{ctx}: distancia_km e duracao_min precisam ser > 0"));
        }
        if treino.elevacao_m < 0.0 {
            return Err(format!("{ctx}: elevacao_m não pode ser negativa"));
        }
        treinos.push(treino);
    }

    let mut rotas = Vec::new();
    for (i, r) in lista_opcional(v, "rotas")?.iter().enumerate() {
        let ctx = format!("rotas[{i}]");
        let rota = Rota {
            nome: texto_obrigatorio(r, "nome", &ctx)?,
            distancia_km: numero_obrigatorio(r, "distancia_km", &ctx)?,
            elevacao_m: r.get("elevacao_m").and_then(|x| x.numero()).unwrap_or(0.0),
            superficie: r
                .get("superficie")
                .and_then(|x| x.texto())
                .unwrap_or("asfalto")
                .to_string(),
        };
        if rota.distancia_km <= 0.0 || rota.elevacao_m < 0.0 {
            return Err(format!("{ctx}: distancia_km > 0 e elevacao_m >= 0"));
        }
        rotas.push(rota);
    }

    let mut manutencao = Vec::new();
    for (i, m) in lista_opcional(v, "manutencao")?.iter().enumerate() {
        let ctx = format!("manutencao[{i}]");
        let item = Manutencao {
            item: texto_obrigatorio(m, "item", &ctx)?,
            ultimo_km: numero_obrigatorio(m, "ultimo_km", &ctx)?,
            intervalo_km: numero_obrigatorio(m, "intervalo_km", &ctx)?,
        };
        if item.intervalo_km <= 0.0 {
            return Err(format!("{ctx}: intervalo_km precisa ser > 0"));
        }
        if item.ultimo_km < 0.0 || item.ultimo_km > km_atual {
            return Err(format!(
                "{ctx}: ultimo_km ({}) fora do odômetro informado ({})",
                num(item.ultimo_km),
                num(km_atual)
            ));
        }
        manutencao.push(item);
    }

    let mut eventos = Vec::new();
    for (i, e) in lista_opcional(v, "eventos")?.iter().enumerate() {
        let ctx = format!("eventos[{i}]");
        let evento = Evento {
            nome: texto_obrigatorio(e, "nome", &ctx)?,
            data: texto_obrigatorio(e, "data", &ctx)?,
            distancia_km: numero_obrigatorio(e, "distancia_km", &ctx)?,
            local: e
                .get("local")
                .and_then(|x| x.texto())
                .unwrap_or("")
                .to_string(),
            inscrito: e.get("inscrito").and_then(|x| x.booleano()).unwrap_or(false),
        };
        dias_desde_epoch(&evento.data)?;
        if evento.distancia_km <= 0.0 {
            return Err(format!("{ctx}: distancia_km precisa ser > 0"));
        }
        eventos.push(evento);
    }

    Ok(Dados {
        hoje,
        km_atual,
        treinos,
        rotas,
        manutencao,
        eventos,
    })
}

// --------------------------------------------------------------- avaliação

/// Dificuldade de uma rota pela elevação média por km:
/// leve < 8 m/km · moderada de 8 a 15 m/km · dura > 15 m/km.
pub fn dificuldade(elevacao_por_km: f64) -> &'static str {
    if elevacao_por_km < 8.0 {
        "leve"
    } else if elevacao_por_km <= 15.0 {
        "moderada"
    } else {
        "dura"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RotaAvaliada {
    pub nome: String,
    pub distancia_km: f64,
    pub elevacao_m: f64,
    pub superficie: String,
    pub elevacao_por_km: f64,
    pub dificuldade: &'static str,
    pub tempo_estimado_min: f64,
}

impl RotaAvaliada {
    fn json(&self) -> String {
        format!(
            "{{\"nome\":{},\"distancia_km\":{},\"elevacao_m\":{},\"superficie\":{},\"elevacao_por_km\":{},\"dificuldade\":{},\"tempo_estimado_min\":{}}}",
            escapar(&self.nome),
            num(self.distancia_km),
            num(self.elevacao_m),
            escapar(&self.superficie),
            num(self.elevacao_por_km),
            escapar(self.dificuldade),
            num(self.tempo_estimado_min),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ManutencaoAvaliada {
    pub item: String,
    pub ultimo_km: f64,
    pub intervalo_km: f64,
    pub rodado_km: f64,
    pub restante_km: f64,
    pub proximo_km: f64,
    /// "vencida" (restante <= 0) · "próxima" (restam até 20% do
    /// intervalo) · "em dia" (o resto).
    pub status: &'static str,
}

/// Avalia um item de manutenção contra o km informado do odômetro.
pub fn avaliar_manutencao(km_atual: f64, m: &Manutencao) -> ManutencaoAvaliada {
    let rodado = km_atual - m.ultimo_km;
    let restante = m.intervalo_km - rodado;
    let status = if restante <= 0.0 {
        "vencida"
    } else if restante <= 0.2 * m.intervalo_km {
        "próxima"
    } else {
        "em dia"
    };
    ManutencaoAvaliada {
        item: m.item.clone(),
        ultimo_km: m.ultimo_km,
        intervalo_km: m.intervalo_km,
        rodado_km: rodado,
        restante_km: restante,
        proximo_km: m.ultimo_km + m.intervalo_km,
        status,
    }
}

impl ManutencaoAvaliada {
    fn json(&self) -> String {
        format!(
            "{{\"item\":{},\"ultimo_km\":{},\"intervalo_km\":{},\"rodado_km\":{},\"restante_km\":{},\"proximo_km\":{},\"status\":{}}}",
            escapar(&self.item),
            num(self.ultimo_km),
            num(self.intervalo_km),
            num(self.rodado_km),
            num(self.restante_km),
            num(self.proximo_km),
            escapar(self.status),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventoAvaliado {
    pub nome: String,
    pub data: String,
    pub distancia_km: f64,
    pub local: String,
    pub inscrito: bool,
    pub dias_ate: i64,
    /// "passado" (< 0) · "hoje" (0) · "próximo" (1–30 dias) ·
    /// "futuro" (> 30 dias).
    pub status: &'static str,
}

impl EventoAvaliado {
    fn json(&self) -> String {
        format!(
            "{{\"nome\":{},\"data\":{},\"distancia_km\":{},\"local\":{},\"inscrito\":{},\"dias_ate\":{},\"status\":{}}}",
            escapar(&self.nome),
            escapar(&self.data),
            num(self.distancia_km),
            escapar(&self.local),
            self.inscrito,
            self.dias_ate,
            escapar(self.status),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub hoje: String,
    pub km_atual: f64,
    pub total_treinos: usize,
    pub total_km: f64,
    pub media_km: f64,
    pub maior_km: f64,
    pub tempo_total_min: f64,
    pub elevacao_total_m: f64,
    /// Velocidade média ponderada: km totais ÷ horas totais.
    pub velocidade_media_kmh: f64,
    pub km_ultimos_7d: f64,
    pub km_ultimos_28d: f64,
    pub por_tipo: Vec<(String, usize, f64)>,
    pub treinos: Vec<Treino>,
    pub rotas: Vec<RotaAvaliada>,
    pub manutencao: Vec<ManutencaoAvaliada>,
    pub eventos: Vec<EventoAvaliado>,
    pub proximo_evento: Option<String>,
    pub alertas: Vec<String>,
}

pub fn resumir(dados: &Dados) -> Result<Resumo, String> {
    let hoje_dias = dias_desde_epoch(&dados.hoje)?;
    let mut treinos = dados.treinos.clone();
    treinos.sort_by(|a, b| a.data.cmp(&b.data));

    let total_km: f64 = treinos.iter().map(|t| t.distancia_km).sum();
    let tempo_total_min: f64 = treinos.iter().map(|t| t.duracao_min).sum();
    let velocidade_media_kmh = if tempo_total_min > 0.0 {
        total_km / (tempo_total_min / 60.0)
    } else {
        0.0
    };
    let velocidade_ref = if velocidade_media_kmh > 0.0 {
        velocidade_media_kmh
    } else {
        VELOCIDADE_REFERENCIA
    };

    let mut km_ultimos_7d = 0.0;
    let mut km_ultimos_28d = 0.0;
    for t in &treinos {
        let idade = hoje_dias - dias_desde_epoch(&t.data)?;
        if (0..7).contains(&idade) {
            km_ultimos_7d += t.distancia_km;
        }
        if (0..28).contains(&idade) {
            km_ultimos_28d += t.distancia_km;
        }
    }

    let mut por_tipo: Vec<(String, usize, f64)> = Vec::new();
    for t in &treinos {
        match por_tipo.iter_mut().find(|(tipo, _, _)| *tipo == t.tipo) {
            Some((_, n, km)) => {
                *n += 1;
                *km += t.distancia_km;
            }
            None => por_tipo.push((t.tipo.clone(), 1, t.distancia_km)),
        }
    }
    por_tipo.sort_by(|a, b| {
        b.2.partial_cmp(&a.2)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });

    let mut rotas: Vec<RotaAvaliada> = dados
        .rotas
        .iter()
        .map(|r| {
            let por_km = r.elevacao_m / r.distancia_km;
            RotaAvaliada {
                nome: r.nome.clone(),
                distancia_km: r.distancia_km,
                elevacao_m: r.elevacao_m,
                superficie: r.superficie.clone(),
                elevacao_por_km: por_km,
                dificuldade: dificuldade(por_km),
                tempo_estimado_min: (r.distancia_km / velocidade_ref * 60.0).round(),
            }
        })
        .collect();
    rotas.sort_by(|a, b| {
        b.elevacao_por_km
            .partial_cmp(&a.elevacao_por_km)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.nome.cmp(&b.nome))
    });

    let mut manutencao: Vec<ManutencaoAvaliada> = dados
        .manutencao
        .iter()
        .map(|m| avaliar_manutencao(dados.km_atual, m))
        .collect();
    manutencao.sort_by(|a, b| {
        a.restante_km
            .partial_cmp(&b.restante_km)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.item.cmp(&b.item))
    });

    let mut eventos: Vec<EventoAvaliado> = Vec::new();
    for e in &dados.eventos {
        let dias_ate = dias_desde_epoch(&e.data)? - hoje_dias;
        let status = if dias_ate < 0 {
            "passado"
        } else if dias_ate == 0 {
            "hoje"
        } else if dias_ate <= 30 {
            "próximo"
        } else {
            "futuro"
        };
        eventos.push(EventoAvaliado {
            nome: e.nome.clone(),
            data: e.data.clone(),
            distancia_km: e.distancia_km,
            local: e.local.clone(),
            inscrito: e.inscrito,
            dias_ate,
            status,
        });
    }
    eventos.sort_by(|a, b| a.data.cmp(&b.data).then_with(|| a.nome.cmp(&b.nome)));
    let proximo_evento = eventos
        .iter()
        .find(|e| e.dias_ate >= 0)
        .map(|e| e.nome.clone());

    let mut alertas = Vec::new();
    for m in &manutencao {
        match m.status {
            "vencida" => alertas.push(format!(
                "manutenção vencida: {} ({} km além do intervalo de {} km)",
                m.item,
                fmt1(-m.restante_km),
                fmt1(m.intervalo_km)
            )),
            "próxima" => alertas.push(format!(
                "manutenção próxima: {} (restam {} km)",
                m.item,
                fmt1(m.restante_km)
            )),
            _ => {}
        }
    }
    for e in &eventos {
        if e.inscrito && (0..=7).contains(&e.dias_ate) {
            alertas.push(format!(
                "evento em {} dia(s): {} ({} km)",
                e.dias_ate,
                e.nome,
                fmt1(e.distancia_km)
            ));
        }
    }

    Ok(Resumo {
        hoje: dados.hoje.clone(),
        km_atual: dados.km_atual,
        total_treinos: treinos.len(),
        total_km,
        media_km: if treinos.is_empty() {
            0.0
        } else {
            total_km / treinos.len() as f64
        },
        maior_km: treinos.iter().map(|t| t.distancia_km).fold(0.0, f64::max),
        tempo_total_min,
        elevacao_total_m: treinos.iter().map(|t| t.elevacao_m).sum(),
        velocidade_media_kmh,
        km_ultimos_7d,
        km_ultimos_28d,
        por_tipo,
        treinos,
        rotas,
        manutencao,
        eventos,
        proximo_evento,
        alertas,
    })
}

impl Resumo {
    pub fn json(&self) -> String {
        let por_tipo: Vec<String> = self
            .por_tipo
            .iter()
            .map(|(tipo, n, km)| {
                format!(
                    "{{\"tipo\":{},\"treinos\":{},\"km\":{}}}",
                    escapar(tipo),
                    n,
                    num(*km)
                )
            })
            .collect();
        let treinos: Vec<String> = self.treinos.iter().map(|t| t.json()).collect();
        let rotas: Vec<String> = self.rotas.iter().map(|r| r.json()).collect();
        let manutencao: Vec<String> = self.manutencao.iter().map(|m| m.json()).collect();
        let eventos: Vec<String> = self.eventos.iter().map(|e| e.json()).collect();
        let alertas: Vec<String> = self.alertas.iter().map(|a| escapar(a)).collect();
        format!(
            "{{\"hoje\":{},\"km_atual\":{},\"total_treinos\":{},\"total_km\":{},\"media_km\":{},\"maior_km\":{},\"tempo_total_min\":{},\"elevacao_total_m\":{},\"velocidade_media_kmh\":{},\"km_ultimos_7d\":{},\"km_ultimos_28d\":{},\"por_tipo\":[{}],\"treinos\":[{}],\"rotas\":[{}],\"manutencao\":[{}],\"eventos\":[{}],\"proximo_evento\":{},\"alertas\":[{}]}}",
            escapar(&self.hoje),
            num(self.km_atual),
            self.total_treinos,
            num(self.total_km),
            num(self.media_km),
            num(self.maior_km),
            num(self.tempo_total_min),
            num(self.elevacao_total_m),
            num(self.velocidade_media_kmh),
            num(self.km_ultimos_7d),
            num(self.km_ultimos_28d),
            por_tipo.join(","),
            treinos.join(","),
            rotas.join(","),
            manutencao.join(","),
            eventos.join(","),
            self.proximo_evento
                .as_ref()
                .map(|n| escapar(n))
                .unwrap_or_else(|| "null".to_string()),
            alertas.join(","),
        )
    }
}
