# ara1691 — Science Fair Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> A poster board that knows what is missing.

## What it does

Science Fair Planner: science fair project planner with rubric checklist: weighted rubric score, readiness, weak categories to fix and days left. Trilingual interface (English default, Português, Español) with saved preference, dark premium UI (poster board layout, accent #38bdf8), local-first on `127.0.0.1:16910`, standard library only (Rust), zero dependencies.

## Real demo output

```bash
./bin/ara1691 demo
./bin/ara1691 analyze exemplo/exemplo.json
```

```json
{
  "agent": "ara1691",
  "count": 5,
  "score": 73,
  "project": "Solar water filter",
  "days_left": 9,
  "weighted_score": 73,
  "readiness_percent": 73,
  "weak_categories": [
    "Data",
    "Poster"
  ],
  "items": [
    {
      "category": "Question",
      "weight": 20,
      "score": 90,
      "gap_to_100": 10
    },
    {
      "category": "Method",
      "weight": 25,
      "score": 80,
      "gap_to_100": 20
    },
    {
      "category": "Data",
      "weight": 25,
      "score": 65,
      "gap_to_100": 35
    },
    {
      "category": "Poster",
      "weight": 15,
      "score": 55,
      "gap_to_100": 45
    },
    {
      "category": "Presentation",
      "weight": 15,
      "score": 70,
      "gap_to_100": 30
    }
  ],
  "metrics": [
    {
      "label": "weighted score",
      "value": 73
    },
    {
      "label": "readiness %",
      "value": 73
    },
    {
      "label": "weak categories",
      "value": 2
    },
    {
      "label": "days left",
      "value": 9
    },
    {
      "label": "score",
      "value": 73
    }
  ],
  "notes": [
    "weighted score = sum(weight*score)/sum(weight); weak = score < 70"
  ]
}
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run

```bash
./bin/ara1691 serve   # http://127.0.0.1:16910
./bin/ara1691 --version
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1691","porta":16910}`
- `GET /api/demo` → demo input + result
- `POST /api/analyze` → JSON input (see `exemplo/exemplo.json`) → result JSON

## Tests

`make check` runs the test suite (including EN/PT/ES dictionary parity and README links), regenerates the chart and diffs it byte-for-byte, and runs demo + analyze on the example. Offline and deterministic.

## Privacy

Binds only to `127.0.0.1:16910`. No external network, CDN, accounts or telemetry; your JSON never leaves your machine.

## Honest limits

Local educational/organizational tool with deterministic demo data (reference date 2026-12-18). It does not replace professional, laboratory, academic or official guidance; verify inputs and conclusions independently. No external network, accounts or telemetry.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
