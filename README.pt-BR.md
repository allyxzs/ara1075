<p align="center"><img src="assets/demo.gif" alt="ARA 1075 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1075 logo" width="120"></p>

# ARA 1075 — Monitor de Pontes

**Vibração, carga e idade da inspeção por ponte — com alertas, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1075/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1075 acompanha indicadores de pontes a partir de leituras que você fornece: classifica cada ponte como normal / atenção / alerta / crítico pela vibração (mm/s), carga (%) e dias desde a última inspeção, e ordena os alertas por gravidade.

- Vão esquemático com sensores coloridos por estado
- Cartões de indicadores e lista de pontes por gravidade
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1075](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, standard library only, no external crates)

```bash
./bin/ara1075 demo
./bin/ara1075 analyze exemplo/pontes.json
./bin/ara1075 grafico assets/grafico.svg
./bin/ara1075 serve   # http://127.0.0.1:10750
make check
```

## Demo determinística

```text
ARA 1075 — Bridge Monitor (demo, 2026-12-17)
- Ponte Aurora       span   420 m  vibration  7.8 mm/s  load   96%  inspection  820d  critical
- Ponte do Porto     span   310 m  vibration  5.6 mm/s  load   91%  inspection  150d  alert
- Ponte do Farol     span   260 m  vibration  4.9 mm/s  load   88%  inspection  410d  alert
- Ponte Serra Azul   span   180 m  vibration  2.9 mm/s  load   74%  inspection  200d  attention
- Ponte Jardim       span    95 m  vibration  1.4 mm/s  load   52%  inspection   90d  normal
5 bridges · mean vibration 4.52 mm/s · max load 96% · 4 alerts · worst Ponte Aurora
```

## Exemplo de entrada

See [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1075","porta":10750}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/analyze` | analisar `{"bridges":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local dos indicadores que você fornece. **Não** substitui inspeção estrutural por engenheiros qualificados nem programas oficiais de monitoramento de pontes, e seus limiares são ilustrativos. Se suspeitar de risco real, contate o órgão responsável e siga as orientações oficiais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
