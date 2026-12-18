# ARA 1835 · Viagem Sênior Planejada

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1835 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1835 logo" width="96" align="left">

**Planejador de ritmo confortável: intervalos de descanso, horários de remédio, escadas e assentos parada a parada.**

<br clear="left">

![ARA 1835 interface](assets/print.png)

## O que faz

- **Ritmo confortável** — intervalos de descanso, assentos e sombra conferidos parada a parada.
- **Linha de remédios** — doses que caem durante trechos são sinalizadas.
- **Destaque poltronas** — poltronas tranquilas para cada parada; toque numa para inspecionar.
- **Trilingual interface** — English (default), Portuguese and Spanish, complete in all three, selector + saved preference. / Interface completa em EN/PT/ES. / Interfaz completa en EN/PT/ES.

![Nota por parada, gerada pelo próprio agente](assets/grafico.svg)

## Exemplo real (demo determinística)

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

## Como rodar

```console
./bin/ara1835 demo                      # deterministic offline demo
./bin/ara1835 comfort exemplo/plano.json   # plan your own JSON
./bin/ara1835 grafico assets/grafico.svg
./bin/ara1835 serve                     # http://127.0.0.1:18350
```

Depois abra o endereço `http://127.0.0.1:18350` impresso. A interface é completa em inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva em `localStorage`.

## API local

`GET /api/health` → JSON de saúde · `GET /api/demo` → entrada demo + plano · `POST /api/plan` → plano para o seu JSON (mesmo formato de `exemplo/plano.json`).

## Testes

`make check` roda a suíte completa (regras do núcleo, dicionários trilíngues com o mesmo conjunto de chaves, READMEs linkados), confere `assets/grafico.svg` byte a byte contra o comando `grafico` e roda a demo mais o arquivo de exemplo.

## Privacidade

Tudo roda na sua máquina, só em `127.0.0.1`: sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão). Seus dados nunca saem da máquina.

## Limites honestos

Limites honestos: este planejador só agenda os horários de remédio e limites que você informa; não é conselho médico e não substitui seu médico, farmacêutico ou serviços de assistência em viagem. Confirme a acessibilidade em cada local.

## Licença

MIT — veja [LICENSE](LICENSE).
