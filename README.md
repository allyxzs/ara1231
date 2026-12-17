![ARA 1231 demo](assets/demo.gif)

# ARA 1231 · Factory Quality Consultant

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

<img src="assets/logo.svg" width="84" alt="ARA 1231 logo">

> Diagnose quality bottlenecks and get prioritized improvement suggestions.

Part of the ARA 12xx family — Work, Business & Production. Local and private by design. Palette/layout: sage green on deep green, diagnostic-steps hero.

## What it does

Reads station cycle/wait times, defects per 1000, capacity and demand, plus defect-cause counts. It finds the bottleneck (longest lead time), flags stations over capacity, builds a Pareto of defect causes with cumulative share, and emits prioritized, rule-based improvement recommendations.

## Features

- Bottleneck detection by lead time (cycle + wait)
- Capacity pressure: demand vs capacity per station
- Pareto of defect causes with cumulative percentage
- Trilingual web UI (EN/PT/ES) with saved language preference
- Local/private server on `127.0.0.1:12310`, Rust (std only, zero crates)
- CLI: `demo`, `diagnose`, `grafico`, `serve`, `--version` (accepts `--lang en|pt|es`)
- Deterministic offline demo with fictional data (reference date 2026-12-17)

## Offline demo (deterministic, fictional data)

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

## Screenshot

![ARA 1231 interface](assets/print.png)

## Generated chart

![ARA 1231 chart](assets/grafico.svg)

## Run it

```bash
./bin/ara1231 serve        # http://127.0.0.1:12310  (EN default; PT/ES selector, saved preference)
./bin/ara1231 --version
make check                # tests + deterministic chart diff + demo + example
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1231","porta":12310}`
- `GET /api/demo` → demo input + result
- `POST /api/diagnose` → JSON body like `exemplo/linha.json`, returns the analysis with `metrics`

## Tests

```bash
make test
```

Tests cover the core calculations, the trilingual UI (EN/PT/ES key parity, selector, localStorage, English default), the three READMEs, the HTTP endpoints and the deterministic chart.

## Privacy

Runs only on `127.0.0.1:12310`. No cloud, no telemetry, no external requests, zero dependencies — your factory data never leaves this machine.

## Honest limits

Heuristic, rule-based guidance from the numbers you provide — not a substitute for floor observation, time studies, engineering analysis or safety assessment. Validate every recommendation with your team before changing the process, layout or staffing.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
