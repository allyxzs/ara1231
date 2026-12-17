![ARA 1231 demo](assets/demo.gif)

# ARA 1231 · Consultor de Calidad de Fábrica

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

<img src="assets/logo.svg" width="84" alt="ARA 1231 logo">

> Diagnostica cuellos de botella de calidad y recibe sugerencias de mejora priorizadas.

Parte de la familia ARA 12xx — Trabajo, Negocios y Producción. Local y privado por diseño. Paleta/diseño: verde salvia sobre verde profundo, héroe pasos de diagnóstico.

## Qué hace

Lee tiempos de ciclo/espera, defectos por 1000, capacidad y demanda por estación, más conteos de causas de defectos. Encuentra el cuello de botella (mayor lead time), señala estaciones sobre capacidad, construye el Pareto de causas con porcentaje acumulado y emite recomendaciones de mejora priorizadas basadas en reglas.

## Características

- Detección del cuello de botella por lead time (ciclo + espera)
- Presión de capacidad: demanda vs capacidad por estación
- Pareto de causas de defectos con porcentaje acumulado
- Interfaz web trilingüe (EN/PT/ES) con preferencia de idioma guardada
- Local/private server on `127.0.0.1:12310`, Rust (std only, zero crates)
- CLI: `demo`, `diagnose`, `grafico`, `serve`, `--version` (accepts `--lang en|pt|es`)
- Deterministic offline demo with fictional data (reference date 2026-12-17)

## Demo sin conexión (determinista, datos ficticios)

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

## Captura de la interfaz

![ARA 1231 interface](assets/print.png)

## Gráfico generado

![ARA 1231 chart](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1231 serve        # http://127.0.0.1:12310  (EN default; PT/ES selector, saved preference)
./bin/ara1231 --version
make check                # tests + deterministic chart diff + demo + example
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1231","porta":12310}`
- `GET /api/demo` → demo input + result
- `POST /api/diagnose` → JSON body like `exemplo/linha.json`, returns the analysis with `metrics`

## Pruebas

```bash
make test
```

Tests cover the core calculations, the trilingual UI (EN/PT/ES key parity, selector, localStorage, English default), the three READMEs, the HTTP endpoints and the deterministic chart.

## Privacidad

Se ejecuta solo en `127.0.0.1:12310`. Sin nube, sin telemetría, sin peticiones externas, cero dependencias: los datos de tu fábrica nunca salen de esta máquina.

## Límites honestos

Orientación heurística basada en reglas desde los números que aportes: no sustituye la observación en planta, estudios de tiempos, análisis de ingeniería ni evaluación de seguridad. Valida cada recomendación con tu equipo antes de cambiar proceso, layout o plantilla.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
