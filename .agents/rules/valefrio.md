---
trigger: always_on
description: Regras obrigatórias do projeto Valefrio (Rust + Bevy). Valem para qualquer tarefa neste repositório.
---

# Valefrio: regras obrigatórias para o Antigravity

Este projeto **não é mais** o protótipo em TypeScript/Three.js. Ele foi refeito do zero em **Rust 1.100 com Bevy 0.20.1**. Antes de qualquer tarefa, leia o `AGENTS.md` da raiz inteiro: ele é a fonte da verdade sobre o jogo, a arquitetura e o estado atual.

## Nunca faça
1. **Não troque a stack.** Nada de TypeScript, JavaScript, Three.js, Vite, npm, Godot, Unity ou outra engine. Nada de `package.json`, `index.html` ou `src/` na raiz.
2. **Não mude a versão da Bevy** nem as features no `Cargo.toml` sem pedido explícito do usuário. A Bevy 0.20 renomeou várias APIs: `Message`/`MessageReader`, `WorldAssetRoot`, `WorldInstanceReady`, `GlobalAmbientLight`, `TransformSystems::Propagate`, `shadow_maps_enabled`. **Não "corrija" para nomes de versões antigas** que você conhece de exemplos da internet. Se o compilador reclamar, leia o erro e a documentação da 0.20.
3. **Não coloque regra de jogo no cliente.** Movimento, combate, dano, inimigos, itens e sorteios ficam em `crates/valefrio_sim`, que **não pode depender da Bevy**. O cliente só envia `PlayerCommand` e reage a `SimulationEvent`. Essa separação é o que permite o co-op depois.
4. **Não implemente o que está "em aberto"** no `AGENTS.md`, como equipamento ao morrer, fôlego ou recarga, doenças, visão, armadilhas, mapa e estrutura da partida, sem o usuário decidir antes. Também não implemente durabilidade de item nem perda de nível ao morrer, que já foram **rejeitadas**.
5. **Não apague, renomeie nem mova** arquivos de arte em `assets/` (FBX, `.blend`, `.glb`). Eles são do artista (Matheus). Não edite `assets/models/hero.glb` nem `assets/models/items/*.glb` à mão: eles são gerados por `tools/build_hero.py` e `tools/build_items.py`.
6. **Não reescreva nem "refatore" arquivos inteiros** que não fazem parte da tarefa. Mudanças pequenas e focadas.
7. **Não faça commit, push, force-push, rebase ou reset** sem o usuário pedir. Nunca reescreva o histórico da `main`.
8. **Não adicione dependências** (crates) sem perguntar.
9. **Não apague nem enfraqueça testes** para fazer o build passar.

## Sempre faça
- Antes de dizer que terminou, rode na raiz e deixe tudo limpo:
  - `cargo fmt --all`
  - `cargo clippy --workspace --features valefrio_client/dev` (zero warnings)
  - `cargo test --workspace`
- Toda mecânica nova da simulação ganha teste em `crates/valefrio_sim/tests/`.
- Todo clipe novo ou alterado de um personagem com esqueleto Mixamo passa pela checagem de cotovelos (`tools/measure_arm_spread.py`, ou `check_arm_spread` dentro do build) com `0 fail` antes de ir para o jogo.
- Antes de testar no jogo, **pergunte toda vez** se o teste é manual (o Leonardo ou o Matheus jogam com `cargo dev` e dão o retorno) ou automático (o agente roda o modo de captura, `VALEFRIO_CAPTURE_DIR`, e **olha os prints**). Compilar não prova que funciona: sem nenhum dos dois testes, diga que não foi conferido no jogo.
- Siga o estilo do código existente: nomes descritivos em inglês no código, constantes no topo do arquivo, um plugin por arquivo e **nenhum comentário** no código. Em caso de divergência, o `AGENTS.md` prevalece.
- Escreva com o usuário em português do Brasil.
- Se a tarefa conflitar com estas regras ou com o `AGENTS.md`, **pare e pergunte** em vez de improvisar.
- Se algo importante mudar (decisão de design, comando novo, armadilha da Bevy), atualize o `AGENTS.md`.
- Ao terminar uma feature, crie ou atualize a skill em `.agents/skills/` que cobre aquela área (veja a skill `add-mechanic`), para o próximo agente não precisar redescobrir o que foi aprendido. Leia a skill da área antes de começar uma tarefa nela.
