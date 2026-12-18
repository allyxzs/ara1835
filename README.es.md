# ARA 1835 · Viaje Sénior Planificado

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1835 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1835 logo" width="96" align="left">

**Planificador de ritmo cómodo: intervalos de descanso, horarios de medicación, escaleras y asientos parada a parada.**

<br clear="left">

![ARA 1835 interface](assets/print.png)

## Qué hace

- **Ritmo cómodo** — intervalos de descanso, asientos y sombra revisados parada a parada.
- **Línea de medicación** — las dosis que caen durante tramos se señalan.
- **Destacado sillones** — sillones tranquilos para cada parada; toca uno para inspeccionarlo.
- **Trilingual interface** — English (default), Portuguese and Spanish, complete in all three, selector + saved preference. / Interface completa em EN/PT/ES. / Interfaz completa en EN/PT/ES.

![Nota por parada, generada por el propio agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1835 demo
ARA 1835 Senior Travel Planner — demo (fictional data) (2026-12-18)
Score: 80/100 · Finish 15:46 · Total 376 min
Summary: 13:00, 19:00 · 5
Stops:
  09:35→10:15 Hotel breakfast and lobby (score 100) 0 stairs · seating · shade
  10:30→11:30 Garden museum (score 91) 6 stairs · seating · shade
  11:50→12:15 Old town viewpoint (score 37) 34 stairs · no seating · no shade
  12:27→13:37 Lunch at the quiet café (score 100) 0 stairs · seating · shade
  13:47→14:32 River promenade (score 89) 2 stairs · seating · no shade
  14:46→15:46 Hotel lounge rest (score 100) 0 stairs · seating · shade
Alert: many_stairs — Old town viewpoint
Alert: no_seating — Old town viewpoint
Recommendations: skip_stairs, book_assistance
```

## Cómo ejecutarlo

```console
./bin/ara1835 demo                      # deterministic offline demo
./bin/ara1835 comfort exemplo/plano.json   # plan your own JSON
./bin/ara1835 grafico assets/grafico.svg
./bin/ara1835 serve                     # http://127.0.0.1:18350
```

Luego abre la dirección `http://127.0.0.1:18350` impresa. La interfaz es completa en inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada en `localStorage`.

## API local

`GET /api/health` → JSON de salud · `GET /api/demo` → entrada demo + plan · `POST /api/plan` → plan para tu JSON (mismo formato que `exemplo/plano.json`).

## Pruebas

`make check` ejecuta la suite completa (reglas del núcleo, diccionarios trilingües con el mismo conjunto de claves, READMEs enlazados), verifica `assets/grafico.svg` byte a byte contra el comando `grafico` y ejecuta la demo más el archivo de ejemplo.

## Privacidad

Todo funciona en tu máquina, solo en `127.0.0.1`: sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar). Tus datos nunca salen de la máquina.

## Límites honestos

Límites honestos: este planificador solo agenda los horarios de medicación y límites que introduces; no es consejo médico y no reemplaza a tu médico, farmacéutico ni servicios de asistencia en viaje. Confirma la accesibilidad en cada lugar.

## Licencia

MIT — ver [LICENSE](LICENSE).
