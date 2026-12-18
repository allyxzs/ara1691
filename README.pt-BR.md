# ara1691 — Planejador de Feira de Ciências

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Um painel que sabe o que falta.

## O que faz

Planejador de Feira de Ciências: planejador de projeto de feira de ciências com checklist de rubrica: nota ponderada da rubrica, prontidão, categorias fracas a corrigir e dias restantes. Trilingual interface (English default, Português, Español) with saved preference, dark premium UI (poster board layout, accent #38bdf8), local-first on `127.0.0.1:16910`, standard library only (Rust), zero dependencies.

## Saída real da demonstração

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

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1691 serve   # http://127.0.0.1:16910
./bin/ara1691 --version
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1691","porta":16910}`
- `GET /api/demo` → demo input + result
- `POST /api/analyze` → JSON input (see `exemplo/exemplo.json`) → result JSON

## Testes

`make check` runs the test suite (including EN/PT/ES dictionary parity and README links), regenerates the chart and diffs it byte-for-byte, and runs demo + analyze on the example. Offline and deterministic.

## Privacidade

Binds only to `127.0.0.1:16910`. No external network, CDN, accounts or telemetry; your JSON never leaves your machine.

## Limites honestos

Ferramenta local educacional/organizacional com dados fictícios determinísticos (data de referência 2026-12-18). Não substitui orientação profissional, laboratorial, acadêmica ou oficial; confira entradas e conclusões de forma independente. Sem rede externa, contas ou telemetria.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
