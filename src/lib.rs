//! ARA 588 · Ciclismo — treinos, rotas, manutenção da bike e eventos.
//! Só stdlib: nenhuma crate externa, nenhuma rede externa (o servidor
//! escuta apenas em 127.0.0.1). Nenhum GPS, mapa ou evento "ao vivo"
//! é fingido: os dados são os que o ciclista guarda no arquivo JSON.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
