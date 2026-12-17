<p align="center"><img src="assets/demo.gif" alt="ARA 1075 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1075 logo" width="120"></p>

# ARA 1075 — Monitor de Puentes

**Vibración, carga y edad de la inspección por puente — con alertas, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1075/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1075 sigue indicadores de puentes desde lecturas que aportas: clasifica cada puente como normal / atención / alerta / crítico por vibración (mm/s), carga (%) y días desde la última inspección, y ordena las alertas por gravedad.

- Vano esquemático con sensores coloreados por estado
- Tarjetas de indicadores y lista de puentes por gravedad
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1075](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, standard library only, no external crates)

```bash
./bin/ara1075 demo
./bin/ara1075 analyze exemplo/pontes.json
./bin/ara1075 grafico assets/grafico.svg
./bin/ara1075 serve   # http://127.0.0.1:10750
make check
```

## Demo determinista

```text
ARA 1075 — Bridge Monitor (demo, 2026-12-17)
- Ponte Aurora       span   420 m  vibration  7.8 mm/s  load   96%  inspection  820d  critical
- Ponte do Porto     span   310 m  vibration  5.6 mm/s  load   91%  inspection  150d  alert
- Ponte do Farol     span   260 m  vibration  4.9 mm/s  load   88%  inspection  410d  alert
- Ponte Serra Azul   span   180 m  vibration  2.9 mm/s  load   74%  inspection  200d  attention
- Ponte Jardim       span    95 m  vibration  1.4 mm/s  load   52%  inspection   90d  normal
5 bridges · mean vibration 4.52 mm/s · max load 96% · 4 alerts · worst Ponte Aurora
```

## Ejemplo de entrada

See [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1075","porta":10750}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/analyze` | analizar `{"bridges":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de los indicadores que aportas. **No** sustituye la inspección estructural por ingenieros calificados ni los programas oficiales de monitoreo de puentes, y sus umbrales son ilustrativos. Si sospechas un riesgo real, contacta al organismo responsable y sigue las indicaciones oficiales.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
