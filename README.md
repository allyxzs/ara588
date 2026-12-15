# ARA 588 — Ciclismo

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 588: bicicleta com odômetro marcando 588">

**Treinos, rotas, manutenção da bike e eventos — com a bicicleta desenhada e o odômetro no guidão.**

Agente de domínio de ciclismo da família ARA: quanto você pedalou
(totais, média, velocidade média), quais rotas combinam com a sua
perna (dificuldade pela elevação por km e tempo estimado na sua
média), o que a bike precisa pelo km que você informa no odômetro
(manutenção vencida, próxima ou em dia, por intervalo) e quantos dias
faltam para cada evento — tudo na sua máquina, em Rust só com a
biblioteca padrão. Nenhum GPS, mapa ou evento "ao vivo" é fingido:
os dados são o arquivo JSON que você mantém.

![print da interface](assets/print.png)

## O que ele faz

- **Treinos**: total de km, média por treino, maior treino, tempo
  total, elevação acumulada, **velocidade média ponderada** (km totais
  ÷ horas totais — não é a média das velocidades), km dos últimos 7 e
  28 dias, km por tipo (estrada, longão, intervalado…) e a velocidade
  de cada treino.
- **Rotas**: dificuldade pela elevação média por km — **leve** abaixo
  de 8 m/km, **moderada** de 8 a 15 m/km, **dura** acima de 15 m/km —
  e tempo estimado usando a sua velocidade média dos treinos (sem
  treino registrado, usa 20 km/h de referência, dito abertamente).
  A lista vem da rota mais inclinada para a mais plana.
- **Manutenção da bike pelo km informado**: cada item guarda o km da
  última vez e o intervalo; contra o `km_atual` do odômetro, o agente
  diz quanto já rodou, quanto resta e o status — **vencida** (restante
  ≤ 0), **próxima** (restam até 20% do intervalo) ou **em dia** —
  ordenado do mais urgente para o menos urgente, com alertas.
- **Eventos**: contagem de dias até cada um (passado, hoje, próximo
  em até 30 dias, futuro), próximo evento em destaque e alerta quando
  um evento em que você está inscrito cai nos próximos 7 dias.

## Exemplo real (demo determinística, 2026-12-15)

Com odômetro em **4.250 km** e os 8 treinos de `exemplo/ciclismo.json`:
**354,7 km** no total, média de **44,3 km** por treino, maior treino de
**78 km**, 867 minutos, 2.820 m de elevação e velocidade média de
**24,5 km/h**. Nos últimos 7 dias foram 103,2 km; nos últimos 28,
274,2 km. Por tipo: longão 150,4 km, estrada 65,5 km, intervalado
49,2 km, subida 48 km e gravel 41,6 km.

| rota | km | elevação | m/km | dificuldade | tempo na sua média |
|---|---|---|---|---|---|
| Rampa do Mirante | 18 | 360 m | 20,0 | **dura** | ≈44 min |
| Serra Leve | 48 | 640 m | 13,3 | moderada | ≈117 min |
| Trilha do Cascalho | 41,6 | 520 m | 12,5 | moderada | ≈102 min |
| Circuito do Parque | 33 | 215 m | 6,5 | leve | ≈81 min |
| Longão do Rio | 78 | 505 m | 6,5 | leve | ≈191 min |

A manutenção acende dois alertas: **trocar a corrente está vencida**
(rodou 550 km de um intervalo de 500 km — 50 km além) e **revisar os
pneus está próxima** (restam 50 km). E o **Pedal Beneficente de
Natal** é em **5 dias** (20/12, 40 km).

![km por treino](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código do agente
(`./bin/ara588 grafico`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara588 demo                                     # demonstração offline (JSON)
./bin/ara588 serve                                    # interface web local
./bin/ara588 resumo exemplo/ciclismo.json --hoje 2026-12-15
./bin/ara588 grafico assets/grafico.svg
make test                                             # 17 testes, 100% offline
```

## Interface web

`./bin/ara588 serve` abre a **bicicleta desenhada em SVG** em
<http://127.0.0.1:5880> (só localhost), com ciclocomputador/odômetro
no guidão mostrando o km informado, a velocidade média e o total em
treinos:

- **Pedalar**: as rodas e a pedivela giram e as faixas do asfalto passam;
- **Odômetro hoje**: informe o km atual e recalcule a manutenção na
  hora, pela API local;
- **Placas de estrada** de treinos, manutenção (com barra de quanto já
  rodou do intervalo), rotas e eventos;
- **Registrar treino**: data, rota, km e minutos entram no cálculo
  sem sair da máquina (nada é gravado em disco pela interface — para
  guardar, edite o seu JSON).

## API JSON (local)

| rota | o que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara588","porta":5880}` |
| `GET /api/demo` | demo completa: dados crus + resumo calculado |
| `POST /api/resumo` | dados do ciclista (o JSON inteiro) → resumo recalculado |

## Formato dos seus dados

Veja `exemplo/ciclismo.json`: `hoje` (data de referência), `km_atual`
(o odômetro), `treinos` (data, rota, tipo, `distancia_km`,
`duracao_min`, `elevacao_m`), `rotas` (nome, distância, elevação,
superfície), `manutencao` (item, `ultimo_km`, `intervalo_km`) e
`eventos` (nome, data, distância, local, `inscrito`). Copie, edite com
os seus pedais reais e aponte a CLI para o seu arquivo. Sem `hoje` no
arquivo nem `--hoje` na CLI, vale a data fixa da demo — o agente nunca
lê o relógio escondido.

## Privacidade

Tudo local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, telemetria nem dependências além da biblioteca padrão do
Rust. Seus treinos e suas rotas não saem da sua máquina — e nenhuma
rota sua é publicada em lugar nenhum.

## Testes

```bash
make test    # cargo test: núcleo, JSON, demo, gráfico e servidor
make check   # testes + gráfico conferido byte a byte
```

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
