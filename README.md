# ARA 183 — Ferramentas Essenciais

![Demonstração do ARA 183](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 183 Ferramentas Essenciais">

**A bancada de quem está começando: ferramenta certa, EPI certo e nenhum furo no lugar errado.**

O ARA 183 recomenda a ferramenta certa para cada tarefa doméstica — pendurar quadro, furar parede, montar móvel, cortar madeira ou trocar torneira — considerando o material e a sua experiência. Devolve acessório, alternativas, EPI, tempo estimado, passo a passo seguro e os erros clássicos de iniciante. Local e privado, em Rust sem crates externas, com interface escura premium de bancada/pegboard e acento laranja neon.

## O que ele faz

- **Ferramenta + acessório certos** — furadeira de impacto com vídea 6 mm, parafusadeira em torque baixo, tico-tico 10 TPI e por aí vai.
- **Dica por material** — alvenaria, concreto, madeira, drywall, metal e plástico mudam broca e técnica.
- **EPI por tarefa** — óculos, máscara, protetor auricular e luvas onde fazem sentido.
- **Erros comuns** — o que costuma dar errado na primeira vez, antes de dar errado com você.
- **Gráfico determinístico** — tempo de referência de cada tarefa, gerado pelo próprio código.

## Demonstração (saída real, determinística e offline)

```console
$ ./bin/ara183 demo
ARA 183 · Ferramentas Essenciais — Pendurar quadro
ferramenta: Furadeira de impacto (ou parafusadeira com função impacto)
acessório: broca de vídea 6 mm + bucha S6 + parafuso 4,5×40
tempo estimado: 28 min · dificuldade: média
EPI: óculos de proteção, máscara contra poeira
dica do material: Alvenaria/tijolo: broca de vídea com impacto; bucha comum S funciona bem.
alternativas:
  - gancho adesivo (quadros leves até 2 kg, sem furo)
  - prego de aço (madeira/drywall leve)
passo a passo seguro:
  1. Marque o ponto com lápis e confira nível: meça a partir do teto ou do rodapé nos dois lados.
  2. Antes de furar, passe um detector de fios/canos ou evite a vertical de tomadas e registros.
  3. Cole fita crepe sobre a marca: a broca não escorrega e a pintura lasca menos.
  4. Fure perpendicular à parede, sem forçar: deixe a broca trabalhar e retire para limpar o pó.
  5. Encaixe a bucha rente à parede (marteladas leves), parafuse deixando 8 mm para fora e pendure.
erros comuns de iniciante:
  ! Furar sem verificar fio/cano atrás da parede.
  ! Broca maior que a bucha: o conjunto fica frouxo e o quadro cai.
  ! Apertar o parafuso até o fim e não sobrar onde pendurar.
```

![Interface do ARA 183](assets/print.png)

![Gráfico do ARA 183](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo) — o lançador compila na primeira chamada. Zero dependências — só a biblioteca padrão.

```console
./bin/ara183 demo                          # demonstração determinística
./bin/ara183 recomendar exemplo/tarefa.json   # comando principal no exemplo
./bin/ara183 grafico assets/grafico.svg    # regenera o gráfico (byte a byte)
./bin/ara183 serve                         # interface em http://127.0.0.1:1830
make check                                 # testes + gráfico + demo + exemplo
```

## Formato de entrada (JSON)

```json
{"tarefa": "pendurar_quadro", "material": "alvenaria", "experiencia": "iniciante"}
```

Campos: `tarefa` (`pendurar_quadro`, `furar_parede`, `montar_movel`, `cortar_madeira`, `trocar_torneira`), `material` (`alvenaria`, `concreto`, `madeira`, `drywall`, `metal`, `plastico`) e `experiencia` (`iniciante`, `intermediario`, `avancado`). Veja `exemplo/tarefa.json`.

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara183","porta":1830}` |
| `GET /api/demo` | resultado da demo em JSON |
| `POST /api/recomendar` | mesmo JSON de entrada do comando `recomendar` |

## Testes

```console
make test    # cargo test (núcleo, gráfico e servidor)
make check   # testes + diff do gráfico + demo + exemplo
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:1830`, sem rede
externa, sem CDN, sem telemetria e sem dependências. Nada sai da sua
máquina; os dados de exemplo são fictícios e fixos.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
