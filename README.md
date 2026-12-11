# Valefrio

Dungeon crawler punitivo de fantasia sombria, com combate cadenciado e masmorras geradas aleatoriamente. Feito em Rust com Bevy 0.20.

Antes de qualquer coisa, leia o [AGENTS.md](AGENTS.md): ele traz os pilares do jogo, a arquitetura e as regras do projeto.

## Rodando

```powershell
cargo test --workspace
cargo dev
```

Controles do protótipo:
- **Andar:** WASD, setas ou o analógico esquerdo do gamepad. Correr: `Shift` ou o analógico até o fim.
- **Atacar:** `J`, clique esquerdo ou o botão Oeste do gamepad.
- **Pegar item ou abrir baú:** `F` ou o botão Sul do gamepad.
- **Equipamento e Alforje:** `E`, `I`/`B` ou `Tab`. Os atalhos de mouse estão no [AGENTS.md](AGENTS.md).
