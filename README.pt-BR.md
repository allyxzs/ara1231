![ARA 1231 demo](assets/demo.gif)

# ARA 1231 · Consultor de Qualidade de Fábrica

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

<img src="assets/logo.svg" width="84" alt="ARA 1231 logo">

> Diagnostique gargalos de qualidade e receba sugestões de melhoria priorizadas.

Parte da família ARA 12xx — Trabalho, Negócios & Produção. Local e privado por desenho. Paleta/layout: verde sálvia sobre verde profundo, herói etapas de diagnóstico.

## O que faz

Lê tempos de ciclo/espera, defeitos por 1000, capacidade e demanda por estação, mais contagens de causas de defeitos. Encontra o gargalo (maior lead time), aponta estações acima da capacidade, monta o Pareto de causas com percentual acumulado e emite recomendações de melhoria priorizadas baseadas em regras.

## Recursos

- Detecção do gargalo pelo lead time (ciclo + espera)
- Pressão de capacidade: demanda vs capacidade por estação
- Pareto de causas de defeitos com percentual acumulado
- Interface web trilíngue (EN/PT/ES) com preferência de idioma salva
- Local/private server on `127.0.0.1:12310`, Rust (std only, zero crates)
- CLI: `demo`, `diagnose`, `grafico`, `serve`, `--version` (accepts `--lang en|pt|es`)
- Deterministic offline demo with fictional data (reference date 2026-12-17)

## Demo offline (determinística, dados fictícios)

```bash
./bin/ara1231 demo
./bin/ara1231 diagnose exemplo/linha.json
```

```json
{
  "agent": "ara1231",
  "bottleneck": "Welding",
  "metrics": [
    23,
    46,
    2,
    5
  ],
  "pareto": [
    {
      "cause": "Misalignment",
      "count": 46,
      "cumulativePct": 46,
      "sharePct": 46
    },
    {
      "cause": "Porosity",
      "count": 28,
      "cumulativePct": 74,
      "sharePct": 28
    },
    {
      "cause": "Scratches",
      "count": 15,
      "cumulativePct": 89,
      "sharePct": 15
    },
    {
      "cause": "Missing parts",
      "count": 7,
      "cumulativePct": 96,
      "sharePct": 7
    },
    {
      "cause": "Other",
      "count": 4,
      "cumulativePct": 100,
      "sharePct": 4
    }
  ],
  "recommendations": [
    "Welding: demand is 138% of capacity — add capacity, overtime or rebalance work.",
    "Welding: waiting (14 min) exceeds cycle (9 min) — review flow, batch sizes and handoffs.",
    "Welding: 18 defects/1000 — add in-process checks or poka-yoke at the source.",
    "Painting: demand is 112% of capacity — add capacity, overtime or rebalance work.",
    "Pareto: 'Misalignment' is 46% of defects — attack this cause first."
  ],
  "referenceDate": "2026-12-17",
  "stations": [
    {
      "defectsPer1000": 6,
      "leadMinutes": 6,
      "name": "Cutting",
      "utilizationPct": 80
    },
    {
      "defectsPer1000": 18,
      "leadMinutes": 23,
      "name": "Welding",
      "utilizationPct": 138.46
    },
    {
      "defectsPer1000": 11,
      "leadMinutes": 12,
      "name": "Painting",
      "utilizationPct": 112.5
    },
    {
      "defectsPer1000": 4,
      "leadMinutes": 9,
      "name": "Assembly",
      "utilizationPct": 90
    }
  ]
}
```

## Print da interface

![ARA 1231 interface](assets/print.png)

## Gráfico gerado

![ARA 1231 chart](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1231 serve        # http://127.0.0.1:12310  (EN default; PT/ES selector, saved preference)
./bin/ara1231 --version
make check                # tests + deterministic chart diff + demo + example
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1231","porta":12310}`
- `GET /api/demo` → demo input + result
- `POST /api/diagnose` → JSON body like `exemplo/linha.json`, returns the analysis with `metrics`

## Testes

```bash
make test
```

Tests cover the core calculations, the trilingual UI (EN/PT/ES key parity, selector, localStorage, English default), the three READMEs, the HTTP endpoints and the deterministic chart.

## Privacidade

Roda só em `127.0.0.1:12310`. Sem nuvem, sem telemetria, sem requisições externas, zero dependências — os dados da sua fábrica nunca saem desta máquina.

## Limites honestos

Orientação heurística baseada em regras a partir dos números informados — não substitui observação no chão de fábrica, estudos de tempos, análise de engenharia ou avaliação de segurança. Valide cada recomendação com sua equipe antes de mudar processo, layout ou quadro de pessoal.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
