# Valefrio: instruções para agentes de código

Leia este arquivo inteiro antes de mexer em qualquer coisa. Ele resume o projeto, as regras de código e o estado atual, para que qualquer agente continue de onde o trabalho parou.

> **Agentes (Antigravity, Gemini, Claude, Codex etc.):** as regras obrigatórias estão em `.agents/rules/valefrio.md`. Resumo: o projeto é **Rust + Bevy 0.20.1**, não TypeScript. Não troque a stack nem a versão da Bevy, não coloque regra de jogo fora de `crates/valefrio_sim`, não apague arte em `assets/`, não implemente o que está "em aberto" sem decisão do usuário e não faça commit nem push sem pedido.

## 1. O jogo
**Valefrio** (nome de trabalho) é um dungeon crawler punitivo de fantasia sombria, com combate cadenciado e masmorras geradas aleatoriamente, para a Steam. Reaproveita o mundo do protótipo antigo em TypeScript (Montenegro, a praga, o refúgio da Última Luz) e a base técnica do Vat4.

- **Documento de design:** https://claude.ai/artifact/LCvM8DzEVfjq3g6NiD6SRm. Pilares, referência, decisões tomadas e em aberto.
- **Lore:** `docs/LORE.md`, copiado do protótipo antigo.

### Pilares (filtram toda decisão)
1. **Combate cadenciado:** cada golpe é uma decisão. Nada de spam de habilidade.
2. **Punitivo, mas justo:** a morte dói, e o jogador sente que podia ter visto e reagido. Punição tira recursos, nunca tempo.
3. **Progressão:** vertical simples por nível de equipamento. Modificadores temporários mudam comportamento, não números.
4. **Assimetria:** cada ofício joga de um jeito diferente, com trocas claras entre alcance, mobilidade, área, dano e vigor.

### Já decidido
- MVP offline, com a arquitetura preparada para co-op (seção 3).
- Sobrevivência focada no combate e em doenças. **Sem durabilidade nem quebra de equipamento.**
- Morrer **não** tira nível.

### Ainda em aberto (não implemente sem o usuário decidir)
Equipamento ao morrer, recurso do combate (fôlego ou recarga), doenças, visão e escuridão, armadilhas, aviso prévio dos ataques, mapa, estrutura da partida e direção de arte. Estão no documento de design.

## 2. Stack e estrutura
- **Rust 1.100 e Bevy 0.20.1** (`default-features = false`, com as features declaradas em cada crate). Linker `rust-lld`.
- **Workspace:**
  - `crates/valefrio_sim`: a simulação. **Não depende da Bevy.** Recebe `PlayerCommand`, avança um tick fixo (`TICK_SECONDS`, 60 por segundo) e devolve `SimulationEvent`. É a única fonte da verdade do jogo.
  - `crates/valefrio_client` (binário `valefrio`): a Bevy. Principais arquivos:
    - `simulation_bridge.rs`: guarda a `Simulation`, roda um tick por `FixedUpdate` e publica cada evento como a mensagem `SimulationOutput`;
    - `player_input.rs`: teclado e gamepad viram `PlayerCommand` no conjunto `SimulationSet::GatherCommands`;
    - `arena.rs`: sala de teste, personagem e tocha; aplica os eventos ao que aparece na tela;
    - `follow_camera.rs`: câmera de cima que segue o personagem, com neblina.
- **Assets:** `assets/`. **Arte-fonte:** `Models/` (FBX e `.blend`), quando existir.

## 3. Arquitetura: simulação, comandos e eventos
O jogo nasce offline, mas separado como no Vat4, para o co-op ser uma troca de transporte, não uma reescrita.

- O cliente **nunca** altera o estado do jogo. Ele envia comandos ("quero andar", "quero atacar") e reage a eventos ("acertou", "morreu").
- Toda regra de jogo mora em `valefrio_sim`: movimento, vida, golpes, IA, geração da masmorra.
- Tela, animação, som, hit-stop e câmera moram no cliente e reagem a eventos.
- Offline, os dois rodam na mesma máquina, com latência zero. Rede só quando o co-op for decidido.

## 4. Regras de código (obrigatórias)
- **Clean Code**, com identificadores em **inglês** autoexplicativos e **nenhum comentário** no código.
- Chaves no estilo K&R (o `cargo fmt` cuida disso) e um plugin Bevy por responsabilidade.
- **Zero avisos** no `cargo build` e no `cargo clippy`, e todos os testes passando antes de entregar.
- **Toda regra nova ganha um teste** em `crates/valefrio_sim/tests/`.
- **Mecânica nova = comando + evento + teste.** Nada de regra escrita direto no cliente.
- Todo texto visível ao jogador fica em **português do Brasil**, com vocabulário medieval e alquímico sombrio.
- Respeite o `.releaseignore`: nada de `.claude/`, `docs/`, `tools/`, `Models/` nem `AGENTS.md` pode ir para um build de jogador.

## 5. Como compilar, testar e ver o jogo
```powershell
cargo build --workspace
cargo test --workspace
cargo clippy --workspace
cargo dev
```
- `cargo dev` abre o cliente com linkagem dinâmica. Rodar `target/debug/valefrio.exe` direto falha por falta de DLL.
- **Controles do protótipo:** WASD ou setas, ou o analógico esquerdo do gamepad. Ataque: J, clique esquerdo ou o botão Oeste do gamepad (X no Xbox, quadrado no PlayStation). O golpe dura 110 ticks e não pode ser cancelado.
- **Modo de captura:** com `VALEFRIO_CAPTURE_DIR` apontando para uma pasta, o cliente tira `start.png`, anda sozinho por 2 segundos (tirando `moved.png` no meio), para, tira `stopped.png`, ataca, tira `attack.png` e fecha. **Sempre olhe os prints** antes de dizer que algo funciona.
- **Herói (arte):** as fontes ficam em `assets/characters` (corpo e animações do Mixamo), `assets/equippments/StarterArmor` e `assets/weapons`. Todas usam o mesmo esqueleto Mixamo, de 28 ossos. `tools/build_hero.py` junta tudo em `assets/models/hero.glb`:
  - corrige vértices sem peso, aplica sombreamento chapado e materiais foscos;
  - prende a espada no osso da mão direita, alinhada pelas duas mãos da pose parada;
  - exporta as animações `idle` e `run`.

  Rode da raiz:
  `"/c/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python tools/build_hero.py -- assets/models/hero.glb screenshots/hero`
  O segundo argumento é opcional e renderiza prévias de frente, de lado e de cima. **Olhe as prévias** antes de usar o GLB no jogo. Ao baixar uma animação nova no Mixamo, use o personagem `CHARACTER_BASE` (já está na conta), marque **In Place** se for de locomoção, coloque o FBX em `assets/characters/animations` e acrescente-o em `CLIPS`.
- O Blender fica em `C:\Program Files\Blender Foundation\Blender 5.2\blender.exe`. Rode sempre com `-b --factory-startup --python <arquivo>`.
- Feche o cliente antes de recompilar: o Windows trava o executável enquanto ele roda.

## 6. Pegadinhas do Bevy 0.20
- `SceneRoot` não existe mais: use `WorldAssetRoot`, `Handle<WorldAsset>` e `WorldInstanceReady`, de `bevy::world_serialization`.
- Outros nomes mudaram: `shadow_maps_enabled`, `GlobalAmbientLight`, `Message`, `MessageReader`, `MessageWriter` e `add_message`.
- A ordem dos sistemas de Startup não é garantida. Crie entidades dependentes em `Added<T>`.
- Mais detalhes na skill `bevy-020-notes`.

## 7. Como trabalhar com o usuário
- O usuário fala **português**. Responda em português e use inglês só no código.
- **Entregue por partes e espere o OK** antes da próxima parte grande. Mostre prints do resultado.
- **Só faça commit ou push quando ele pedir.** As mensagens de commit são em inglês.
- Discorde com argumento quando fizer sentido. Ele prefere opinião sincera a concordância automática.
- Não amplie o escopo inicial: as decisões em aberto se fecham aos poucos, uma por vez.

## 8. Próximo passo: protótipo de combate
Uma sala, o personagem, um tipo de inimigo com ataque avisado e uma tocha como única luz. Sem vila, sem loot, sem menus. Ele responde se o motor aguenta e se o combate é divertido.

**Estado atual:** a simulação move o personagem; o cliente mostra uma sala com pilares, o personagem e a tocha com sombra, e a câmera segue. Ainda não existem inimigos, combate, colisão nem pathfinding.
