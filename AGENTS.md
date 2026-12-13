# Valefrio: instruções para agentes de código

Leia este arquivo inteiro antes de mexer em qualquer coisa. Ele resume o projeto, as regras de código e o estado atual, para que qualquer agente continue de onde o trabalho parou.

> **Agentes (Antigravity, Gemini, Claude, Codex etc.):** as regras obrigatórias estão em `.agents/rules/valefrio.md`. Resumo: o projeto é **Rust + Bevy 0.20.1**, não TypeScript. Não troque a stack nem a versão da Bevy, não coloque regra de jogo fora de `crates/valefrio_sim`, não apague arte em `assets/`, não implemente o que está "em aberto" sem decisão do usuário e não faça commit nem push sem pedido.

## 1. O jogo
**Valefrio** (nome de trabalho) é um dungeon crawler punitivo de fantasia sombria, com combate cadenciado e masmorras geradas aleatoriamente, para a Steam. Reaproveita o mundo do protótipo antigo em TypeScript (Montenegro, a praga, o refúgio da Última Luz) e a base técnica do Vat4.

- **Documento de design:** `docs/Documento de Design - Novo Dungeon Crawler.docx` (cópia oficial). O original fica em https://claude.ai/artifact/LCvM8DzEVfjq3g6NiD6SRm, que pode não abrir fora da conta antiga.
- **Passagem de contexto:** `docs/HANDOFF.md` explica o porquê das escolhas, quem é quem, o que está pendente e como trabalhar com o Leonardo e o Matheus. Leia ao começar numa conta ou sessão nova.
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
    - `player_input.rs`: teclado e gamepad viram `PlayerCommand` no conjunto `SimulationSet::GatherCommands` (movimento, ataque e interação `F`/gamepad Sul);
    - `arena.rs`: personagem e tocha, e aplica os eventos do herói ao que aparece na tela;
    - `dungeon_art.rs`: desenha o mapa da simulação com texturas de pixel art: chão por célula com variações sorteadas por bloco de 2 m, paredes de 2,5 m com rodapé e topo (atlas), pilastras, o piso de madeira (`surface_patches()`) e as fendas; amostragem "nearest" com mipmaps gerados na CPU;
    - `hero.rs`: modelo do herói (`hero.glb`), troca de poses pela postura da arma equipada (`HeroStance`: espada e escudo usa `sword_idle`, `sword_walk`, `sword_run` e `sword_attack`; espada grande usa `idle`, `walk`, `run` e `attack`; sem arma, os clipes `unarmed_*`) e visibilidade de cada peça pelo item equipado (`item_for_mesh_name`);
    - `ground_items.rs`: modelos 3D estáticos dos itens no chão (`assets/models/items/*.glb`) e aviso contextual `[F]` no HUD;
    - `containers.rs`: baú com o modelo do Matheus (`assets/models/containers/chest.glb`), animação e som da tranca caindo e da tampa abrindo e fechando (sons em `assets/audio/containers/`, do RPG Audio de Kenney, CC0, creditado em `CREDITS.md`); sacola de saque ainda placeholder, mas com som de abrir e fechar (`loot_bag_open`/`loot_bag_close`);
    - `equipment_icons.rs`: ícones pixel-art 24×24 dos espaços, itens e contêineres;
    - `inventory_ui.rs`: janelas de Equipamento, Alforje e Baú/Sacola, transferência com `Shift + clique` e reposicionamento com `Shift + arrastar`;
    - `follow_camera.rs`: câmera de cima que segue o personagem, com neblina;
    - `occlusion_fade.rs`: toda parede ou pilastra com `CameraOccluder` que fica entre a câmera e o herói (raio da câmera até os pés, o tronco e a cabeça) some suavemente até 18% de opacidade e volta quando ele sai de trás;
    - `hero_sounds.rs`: passos e golpe da arma presos a quadros das animações do herói (eventos de animação); os passos mudam com o chão e ficam descalços quando não há nada no espaço dos pés; há uma tabela de som por arma (`weapon_swing_sound`: a `GreatSword` e a `ShortSword`, que usa o mesmo som mais agudo) e o quadro do golpe por clipe (`WEAPON_SWING_FRAMES`);
    - `audio_mixer.rs`: volume geral e volume por categoria (`SoundCategory`: Música, Som Ambiente e Efeitos Sonoros) no recurso `AudioMixer`; cada som toca com volume-base × geral × categoria. Os níveis ficam salvos em `%APPDATA%\Valefrio\audio.cfg` (texto `master = 0.85`, um por linha), gravados ao sair da tela de áudio e ao fechar o jogo, e carregados ao abrir. Linha inválida é ignorada e vale 100%. O modo de captura nunca grava esse arquivo. Todo som nasce por `AudioMixer::mixed_sound`, com a categoria e o volume-base, e acompanha o slider mesmo enquanto toca. Todos os sons do jogo passam por ele;
    - `pause_menu.rs`: menu do `Esc` (`PAUSA` → `Configurações de Áudio`, com o slider de Volume Geral, um separador e os três de categoria, todos do `bevy::ui_widgets::Slider`). Enquanto ele está aberto, o jogador não anda, não ataca, não interage e os atalhos do inventário ficam travados. O jogo **não** pausa: a simulação continua rodando;
    - `creatures.rs`: cria o modelo de cada `Creature` da simulação (no início e a cada `CreatureAppeared`), segue as posições de `CreatureMoved` com suavização, toca `lurk_idle` parado, `crawl` nos movimentos lentos e `dash` nas corridas a partir de 1,5 m/s, sempre na taxa que casa a passada do clipe com a velocidade da simulação, e remove o modelo em `CreatureVanished`; o `Lurker` usa `the_thing.glb` e o `Deserter` usa `deserter.glb`, com o clipe escolhido pela ação de `CreatureActionChanged` (`walk` na guarda, com os braços na guarda do `idle`, `attack`, o golpe cansado feito por script, na preparação e na recuperação, `idle` lento quando arfa, `impact` ao apanhar e `death` ao morrer, com o corpo mantido no chão); criatura escondida (`hidden`) não ganha modelo;
    - `ambience.rs`: o som ambiente (categoria Som Ambiente): o ar do salão e o crepitar da tocha em loop, e, a cada 8 a 25 s, uma gota ou pedrinhas caindo num ponto aleatório a 4–10 m do herói, posicional;
    - `creature_sounds.rs`: o susto (`lurker_reveal`) na primeira vez em que uma criatura visível aparece, e as pisadas da criatura, sempre posicionais (`SpatialListener` que acompanha o herói sem girar, com a orelha direita à direita da tela, e volume que cai com a distância). Visível, elas ficam presas aos quadros em que mão e pé tocam o chão no `crawl` (palma e garra) e no `dash` (palma e unhas derrapando); escondida, tocam pela distância andada, em pares rápidos;
    - `combat_feedback.rs`: barra de vida acima da de fôlego (a parte perdida esvazia devagar), flash vermelho ao apanhar, tela preta com "Tombaste" entre `PlayerDied` e `PlayerRespawned` e o som do golpe do desertor na posição dele;
    - `stamina_bar.rs`: barra fina de fôlego no rodapé, acima do aviso `[F]`, alimentada por `StaminaChanged`; aparece quando o fôlego não está cheio, some devagar quando enche e fica vermelha na exaustão;
    - `ui_theme.rs`: paleta, fonte e `ui_text_font` compartilhados pelas janelas.
- **Skills do projeto** (em `.agents/skills/`, versionadas e compartilhadas por todos os agentes; leia a que cobre a tarefa antes de começar):
  - `bevy-020-notes`: nomes de API que mudaram na Bevy 0.20, armadilhas e convenções de código;
  - `add-mechanic`: o caminho de toda mecânica (comando → simulação → evento → teste → cliente);
  - `git-and-release`: commits, a remota compartilhada, o que fica fora do git e do jogo distribuído;
  - `valefrio-inventory-items`: equipamento, alforje, itens no chão, baús/sacolas, exportação no Blender e UI arrastável.
  - `valefrio-audio`: volume geral e por categoria (`AudioMixer`), como tocar um som novo, menu do `Esc` com os sliders e o `audio.cfg` salvo entre as sessões.
  - `valefrio-combat`: vida, golpes e dano dos dois lados, o desertor cansado (guarda, preparação, recuperação, fôlego), morte e volta do herói, e o retorno visual e sonoro no cliente.
  - `valefrio-enemy-from-references`: inimigo humanoide modelado pelo usuário: textura projetada das imagens de frente e de costas, rig e clipes do Mixamo, build com as armas nas mãos e o inimigo no jogo.
  - `valefrio-creatures`: criaturas do começo ao fim: rig por script no Blender, animações procedurais, contato das mãos e pés com o chão, exportação com a IK assada, `Creature` e colisor do corpo na simulação, modelo e animação no cliente.
  - `valefrio-environment-art`: texturas do cenário (chão, paredes, rodapé, topo, pilastras, fendas), o estilo dos prompts, o script que as prepara e como o `dungeon_art.rs` as aplica.
  - `valefrio-dungeon-collision`: mapa de salas e corredores (`DungeonLayout`), paredes geradas na grade de 1 m, início do jogador, colisão (`Obstacle`), transparência das paredes que escondem o herói (`CameraOccluder`) e o roteiro do modo de captura.

  **Ao terminar uma feature**, antes do commit, crie uma skill nova se ela abriu uma área própria (arquivos, pipeline, armadilhas) ou atualize a skill existente que a cobre. Detalhes em `add-mechanic`, seção "keep the skills current".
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
- **Controles do protótipo:** WASD ou setas, ou o analógico esquerdo do gamepad, andam por padrão (`Gait::Walk`, 1,6 m/s). `Shift`, ou o analógico empurrado até o fim, corre (`Gait::Run`, 3,2 m/s), mas só depois que a criatura cruza à frente do jogador (gatilho `UnlockRunning`, na mesma área da travessia) e enquanto houver fôlego (`Stamina`, em `stamina.rs`: 4 s de corrida, volta 1 s depois de parar de correr, enche em 5 s, e se zerar só deixa correr de novo em 40%). Antes disso, ou sem fôlego, o pedido de corrida vira andar. Ataque: J, clique esquerdo ou o botão Oeste do gamepad (X no Xbox, quadrado no PlayStation). O golpe não pode ser cancelado e dura conforme a arma (`WeaponSwing`): 92 ticks com a espada curta e 110 com a espada grande. Equipamento/Alforje: `E`, `I`/`B` ou `Tab` (clique direito equipa quando Equipamento está aberto ou transfere entre Alforje e Baú/Sacola quando fechado; `Shift + clique direito` larga no chão; `Shift + clique esquerdo` transfere entre Alforje e Baú/Sacola; arrastar e soltar com o botão esquerdo move entre espaços ou painéis, e soltar fora das janelas larga no chão; `Shift + arrastar` na barra de título move os quadros pela tela). Pegar item do chão ou abrir Baú/Sacola: `F` ou botão Sul do gamepad (A/Cruz). `Esc` fecha primeiro as janelas e o baú abertos; sem nenhuma aberta, abre o menu de pausa, volta da tela de áudio para ele e o fecha.
- **Modo de captura:** com `VALEFRIO_CAPTURE_DIR` apontando para uma pasta, o cliente segue o roteiro `SCRIPT` de `capture.rs`: tira `start.png` na sala inicial, com o herói sem nada, anda (`moved.png`), para (`stopped.png`), atravessa o mapa até o salão (`corridor_2.png`; para no corredor, onde o gatilho dispara, e fotografa a criatura saindo da fenda, `crossing_burst.png`, e cruzando, `crossing_run.png`; depois `room_b.png`, `corridor.png`, `hall.png`, com o baú à frente), para colado na parede sul do salão para mostrar a transparência (`wall_fade.png`), abre o baú (`chest_shake.png`, `chest_lock_fall.png`, `chest_open.png`), veste o kit inteiro (`equipped.png`), fecha o baú, dá uns passos para o sul e se mostra de frente, com a espada e o escudo (`equipped_front.png`), ataca (`attack.png`), vai até o desertor e o fotografa andando em guarda (`deserter_guard.png`) e preparando o golpe (`deserter_windup.png`), apanha (`wounded.png`) até cair (`fallen.png`), volta na entrada do salão (`respawned.png`), acerta o desertor (`deserter_flinch.png`) até ele morrer (`deserter_dead.png`), abre o menu de pausa (`pause_menu.png`), põe o Volume Geral em 85%, a Música em 70% e os Efeitos Sonoros em 40%, abre a tela de áudio (`audio_settings.png`) e fecha. Um passo que não termina em 1800 quadros encerra a captura com erro (`STEP_TIMEOUT_FRAMES`). **Sempre olhe os prints** antes de dizer que algo funciona.
- **Herói (arte):** as fontes ficam em `assets/characters` (corpo e animações do Mixamo), `assets/equippments/StarterArmor` e `assets/weapons`. Todas usam o mesmo esqueleto Mixamo, de 28 ossos. `tools/build_hero.py` junta tudo em `assets/models/hero.glb`:
  - corrige vértices sem peso, aplica sombreamento chapado e materiais foscos;
  - prende a espada grande no osso da mão direita, alinhada pelas duas mãos da pose parada;
  - prende a espada curta e o escudo do desertor (`Models/deserter/deserter.blend`, pelo `tools/held_weapons.py`, o mesmo código do `build_deserter.py`) nas mãos, ampliados por 1/0,46 para ficarem do tamanho certo no jogo;
  - exporta as animações da espada grande (`idle`, `walk`, `run`, `attack`), sem arma (`unarmed_*`) e de espada e escudo (`sword_*`, os clipes do Mixamo que estão em `Models/deserter/mixamo/`, com o deslocamento do quadril convertido para a escala do herói).

  Rode da raiz:
  `"/c/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python tools/build_hero.py -- assets/models/hero.glb screenshots/hero`
  O segundo argumento é opcional e renderiza prévias de frente, de lado e de cima. **Olhe as prévias** antes de usar o GLB no jogo. Ao baixar uma animação nova no Mixamo, use o personagem `CHARACTER_BASE` (já está na conta), marque **In Place** se for de locomoção, coloque o FBX em `assets/characters/animations` e acrescente-o em `CLIPS`.
- **Texturas:** ficam ao lado do FBX que as usa, com o mesmo nome (ex.: `assets/weapons/GreatSword.png`). Assim os scripts do Blender funcionam em qualquer máquina, sem depender de pastas pessoais.
- **Itens no chão (arte):** `tools/build_items.py` exporta `.glb` estáticos (sem esqueleto, deitados no chão, com flat shading e materiais foscos) em `assets/models/items/` a partir de `assets/weapons/GreatSword.fbx`, `assets/equippments/StarterArmor/*.fbx` e da espada curta e do escudo do `Models/deserter/deserter.blend` (`short_sword.glb` e `cracked_shield.glb`).

  Rode da raiz:
  `"C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_items.py -- assets/models/items screenshots/items`
- **Baú (arte):** a fonte fica em `assets/containers/chest/` (`chest.fbx` e `textures/`), e o `.blend` em `Models/chest/`. `tools/build_containers.py` gera `assets/models/containers/chest.glb` com as peças `chest_body`, `chest_lid` (pivô na dobradiça) e `chest_lock` (pivô no centro), que o cliente anima pelo nome.

  Rode da raiz no PowerShell, sempre com caminho absoluto para as prévias (o `$PWD` resolve isso em qualquer máquina):
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_containers.py -- assets/models/containers "$PWD\screenshots\containers"`
- **Criatura (arte):** a fonte é `Models/the_thing/the_thing.blend` (modelo do Leonardo, 2,3 m de pé), com as texturas em `Models/the_thing/textures/`. Três passos, rodados da raiz:
  1. `tools/build_creature_rig.py` aplica o Mirror, encosta a malha no chão, cria o esqueleto `thing_rig` (41 ossos: coluna, braços, 4 garras de 2 ossos por mão, pernas, e controles `ik_hand`/`ik_foot` com polos de cotovelo e joelho, que também dão a rotação da mão e do pé) e liga a malha com pesos automáticos. **Recria** `the_thing_rigged.blend` do zero, então não rode de novo se os pesos tiverem sido corrigidos à mão.
     `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup Models/the_thing/the_thing.blend --python tools/build_creature_rig.py -- Models/the_thing/the_thing_rigged.blend`
  2. `tools/build_creature_animations.py` grava as animações (`lurk_idle`, 96 quadros a 24 fps, e `crawl`, 40 quadros no lugar, com passada de 0,6 m no modelo, ou seja, 0,84 m por ciclo na escala 1,4 do jogo, cerca de 0,5 m/s; e `crawl_left`/`crawl_right`, o mesmo ciclo andando de lado, de frente para o alvo, com passada de 0,4 m no modelo, cerca de 0,34 m/s no jogo; todos em loop) no próprio `the_thing_rigged.blend`, sem tocar no rig. O segundo argumento, opcional, renderiza os quadros para conferir.
     `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b Models/the_thing/the_thing_rigged.blend --python tools/build_creature_animations.py -- Models/the_thing/the_thing_rigged.blend "$PWD\screenshots\creature\frames"`
     O clipe `dash` (a corrida de quatro, 16 quadros a 24 fps, em loop) vem do "Running Crawl" do Mixamo (`Models/the_thing/mixamo/running_crawl.fbx`, baixado com o `CHARACTER_BASE` e **In Place**), transferido para o `thing_rig` por `tools/retarget_creature_animation.py`: rotação osso a osso na coluna, no pescoço, na cabeça e nos ombros; mãos e pés posicionados em relação ao ombro e ao quadril, na escala do comprimento do membro, com a altura do original mais um ajuste para a garra e o pé longos; a IK dobra os braços compridos. Ele recria só a ação pedida e imprime a velocidade natural do clipe (2,676 m/s no modelo, uns 3,75 m/s no jogo). Rode depois do passo 2, que não apaga ações de outros nomes:
     `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b Models/the_thing/the_thing_rigged.blend --python tools/retarget_creature_animation.py -- Models/the_thing/mixamo/running_crawl.fbx dash Models/the_thing/the_thing_rigged.blend`
     Depois de mexer numa animação, confira o contato com o chão: `tools/measure_creature_contact.py` imprime o ponto mais baixo das mãos, dos pés e do corpo em cada clipe (mãos e pés devem ficar entre 0 e +0,01 m).
     `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b Models/the_thing/the_thing_rigged.blend --python tools/measure_creature_contact.py`
  3. `tools/export_creature.py` exporta `assets/models/creatures/the_thing.glb` só com os ossos que deformam, com a IK assada nas animações, sombreamento chapado e materiais foscos.
     `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b Models/the_thing/the_thing_rigged.blend --python tools/export_creature.py -- assets/models/creatures/the_thing.glb`
- **Desertor Faminto (arte):** a fonte é `Models/deserter/deserter.blend` (modelo do Leonardo, cópia do arquivo dele), com as texturas em `Models/deserter/textures/` e o rig e os clipes do Mixamo em `Models/deserter/mixamo/`. `tools/prepare_mixamo_upload.py` exporta o FBX que vai para o auto-rigger do Mixamo, e `tools/build_deserter.py` monta `assets/models/creatures/deserter.glb` (malha chapada, espada na mão direita, escudo na esquerda, clipes `idle`, `walk`, `run`, `block`, `impact` e `death` do Mixamo; no `walk`, os braços ficam na guarda do `idle`, e o `attack` é o golpe cansado gerado por `tools/deserter_animation.py`, com o corte em 1 s). Detalhes na skill `valefrio-enemy-from-references`. Rode da raiz e **olhe as prévias**:
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_deserter.py -- assets/models/creatures/deserter.glb "$PWD\screenshots\deserter"`
- **Cenário (texturas):** as imagens geradas no ChatGPT ficam em `assets/environment/source/` (fora do build), e `tools/build_environment_textures.py` gera as texturas do jogo em `assets/environment/` (128 px por metro, atlas das paredes e das pilastras, fenda sem o fundo verde). Sem `source/wall/wall_base_1.png`, o rodapé é improvisado a partir da parede; para trocar, coloque o arquivo e rode de novo:
  `python tools/build_environment_textures.py assets/environment`
- **Sons gravados (Freesound):** as gravações originais, todas CC0, ficam em `tools/sound_sources/freesound/`, e `tools/cut_sounds.py` recorta cada pisada, limpa o chiado, muda o tom, monta as camadas da criatura e grava os `.ogg` em `assets/audio/` (`footsteps/boot_stone_*`, `footsteps/barefoot_*` `creatures/lurker_*`, `ambience/*` e `hero/panting_0`; os loops do ambiente se fecham com uma transição cruzada, as pedrinhas saem com o mesmo volume médio, e os passos na pedra ganham uma reverberação curta de sala de pedra, porque passo seco soa como chão de casa). Precisa do ffmpeg, no PATH ou passado como segundo argumento. Os tempos de cada recorte ficam no próprio script:
  `python tools/cut_sounds.py assets/audio`
  O volume de cada som no jogo segue a tabela de mixagem da skill `valefrio-audio`; `tools/measure_sound_levels.py` mede a intensidade de cada arquivo:
  `python tools/measure_sound_levels.py assets/audio`
  Os quadros em que a criatura toca o chão vêm de `tools/measure_creature_timing.py` (`crawl`: uma pata a cada 10 quadros; `dash`: mãos no 2, pés no 9 e no 14):
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b Models/the_thing/the_thing_rigged.blend --python tools/measure_creature_timing.py`
- **Sons gerados:** `tools/build_sounds.py` sintetiza o golpe da espada grande (ruído filtrado com envelope) e o converte para `.ogg` pelo Blender. Rode da raiz:
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/build_sounds.py -- assets/audio/weapons`
- **Quadros dos sons do herói:** `tools/measure_hero_timing.py` imprime, quadro a quadro (24 por segundo), a altura dos pés nas animações de andar e correr e a velocidade da mão direita no ataque. Rode de novo sempre que uma animação mudar e atualize os quadros em `hero_sounds.rs`:
  `& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b --factory-startup --python tools/measure_hero_timing.py -- assets/models/hero.glb`
- O Blender fica em `C:\Program Files\Blender Foundation\Blender 5.2\blender.exe`. Rode sempre com `-b --factory-startup --python <arquivo>`.
- Feche o cliente antes de recompilar: o Windows trava o executável enquanto ele roda.

## 6. Pegadinhas do Bevy 0.20
- `SceneRoot` não existe mais: use `WorldAssetRoot`, `Handle<WorldAsset>` e `WorldInstanceReady`, de `bevy::world_serialization`.
- Outros nomes mudaram: `shadow_maps_enabled`, `GlobalAmbientLight`, `Message`, `MessageReader`, `MessageWriter` e `add_message`.
- A ordem dos sistemas de Startup não é garantida. Crie entidades dependentes em `Added<T>`.
- Mais detalhes na skill `.agents/skills/bevy-020-notes`.

## 7. Como trabalhar com o usuário
- O usuário fala **português**. Responda em português e use inglês só no código.
- **Entregue por partes e espere o OK** antes da próxima parte grande. Mostre prints do resultado.
- **Só faça commit ou push quando ele pedir.** As mensagens de commit são em inglês.
- Discorde com argumento quando fizer sentido. Ele prefere opinião sincera a concordância automática.
- Não amplie o escopo inicial: as decisões em aberto se fecham aos poucos, uma por vez.

## 8. Próximo passo: protótipo de combate
Uma sala, o personagem, um tipo de inimigo com ataque avisado e uma tocha como única luz. Sem vila, sem loot, sem menus. Ele responde se o motor aguenta e se o combate é divertido.

**Estado atual:** a simulação e o cliente já contam com movimento, golpe cadenciado com a espada curta ou a espada grande (sem cancelamento, recusado com `AttackRejected` quando não há arma equipada), virada suave do herói no cliente, andar por padrão e correr no `Shift` com poses com e sem arma (`idle`, `walk`, `run`, `unarmed_idle`, `unarmed_walk`, `unarmed_run`), poses de espada e escudo (`sword_*`), equipamento visual nas peças da `StarterArmor`, na `ShortSword`, no `CrackedShield` e na `GreatSword`, espaço de `Mão Secundária` (`EquipmentSlot::OffHand`) para o escudo, Alforje (`Inventory` de espaços fixos com alternância entre `Misto` e `Categorias` por `ItemCategory` e ordenação), drag-and-drop por espaço específico, itens 3D reais largados/recolhidos no chão, sistema genérico de contêineres/stash (`Baú` com tranca: na primeira abertura a tranca cai em `CONTAINER_UNLOCK_TICKS` e a tampa abre em `CHEST_LID_OPEN_TICKS`, com o jogador parado e a janela abrindo só no fim; `Sacola de Saque` ainda placeholder, clique direito contextual e transferência via `Shift + clique esquerdo`), ícones de cabeçalho e legenda de atalhos em linha única com tecla `SHIFT`, além de quadros de UI móveis com `Shift + arrastar`. **Abertura do protótipo:** o jogador começa na sala do fundo sem nada equipado e com o alforje vazio (`Loadout::default()`), então não consegue atacar. O kit inicial inteiro (`Loadout::starter_kit()`: as 5 peças da `StarterArmor`, a `ShortSword`, "Espada Curta Gasta", e o `CrackedShield`, "Escudo Rachado", o mesmo do desertor; a `GreatSword` continua no jogo, mas fora do baú) fica no baú trancado do salão, em x 7 e z 1, virado para o corredor por onde ele chega. A `Creature` (`CreatureKind::Lurker`) existe na simulação e no cliente, mas nenhuma é criada no início: ela aparece em eventos roteirizados. **Gatilhos** (`Trigger`, em `trigger.rs`): disparam uma vez (`TriggerFired`) quando a condição (`TriggerCondition`) se cumpre, ou seja, quando o jogador entra numa área do chão (`PlayerEnters`) ou quando a tampa de um contêiner começa a abrir (`ContainerOpening`), e executam uma `TriggerAction`. A primeira é `CreatureDash`: a criatura nasce no começo de uma rota (`CreatureAppeared`), corre por ela (`CreatureMoved`, a `LURKER_DASH_SPEED` de 3,6 m/s, mais rápida que a corrida do jogador) e some no fim (`CreatureVanished`). **Fendas** (`WallCrack`, `Simulation::wall_cracks`): rachaduras escuras nas paredes de onde ela sai e para onde foge, desenhadas pelo `arena.rs`. **Travessia:** ainda no corredor 2, uns passos antes da sala do meio (gatilho em x 21…23 e z 7…8,5, escolhido pelo usuário para o jogador só ver de relance pela boca do corredor), o Lurker sai da fenda da parede leste da sala (x 25, z 1), cruza da direita para a esquerda à frente do jogador, entra no corredor rumo ao salão e some na fenda da parede leste do salão (x 10, z −2,5), antes de o jogador chegar. Testes em `tests/scripted_events.rs`. **Ronda:** quando a tampa do baú do salão começa a subir, um Lurker escondido (`Creature::hidden`, sem modelo e sem colisão) sai da mesma fenda do salão onde o da travessia sumiu e anda devagar (`LURKER_PROWL_SPEED`, 1,4 m/s) em volta do jogador, a mais de 3 m, pelo sul, pelo oeste e pelo norte, e se afasta na escuridão, mais de meia volta em uns 20 s. O jogador só ouve os passos. Testes em `tests/prowl.rs`. Colisão: o jogador é um círculo (`PLAYER_RADIUS` 0,3 m) empurrado para fora de cada `Obstacle` (`Collider::Circle` ou `Collider::Box` com giro `yaw`) depois de andar, o que o faz deslizar pelas superfícies. Bloqueiam as 6 pilastras da sala (`obstacles()`), o baú (`ContainerKind::collider`, caixa de 1,1 × 0,72 m girada pelo `Container::yaw`) e a criatura (`Creature::obstacle`, círculo de 0,65 m deslocado 0,55 m para a frente dela); a sacola de saque e os itens no chão não bloqueiam. Mapa de teste (`DungeonLayout::test_level`, montado à mão; a geração aleatória continua em aberto): o salão principal (x −10…10 e z −10…7, onde ficam o baú e a sacola) e duas salas apertadas de 7 m (x 18…25 e z −3…4; x 18…25 e z 12…18), ligadas por corredores de 2 m (x 10…18 e z 0…2; x 21…23 e z 4…12; as bordas de toda área ficam em metros inteiros, na grade das paredes). O jogador começa na sala do fundo (`DungeonLayout::player_start`, em x 22 e z 15,5) e atravessa a sala do meio até o salão. O chão é a união dessas áreas (`FloorArea`), e as paredes são geradas sozinhas: cada célula de 1 m vizinha do chão vira um `Obstacle` de caixa (`layout().walls()`). As salas pequenas têm 2 e 1 pilastra. Os testes que precisam do jogador no salão, equipado com `Loadout::starter()`, usam `tests/common::in_main_hall()`. A abertura é testada em `tests/intro.rs`. **Combate (parte 1):** o herói tem 100 de vida (`PLAYER_MAX_HEALTH`); cada arma tem o seu golpe (`WeaponSwing`, em `combat.rs`): a espada curta dura 92 ticks, acerta no tick 40, num arco à frente de 1,8 m, e tira 25; a espada grande dura 110, acerta no tick 42, alcança 2,2 m e tira 35. O escudo ainda não bloqueia. O **Desertor Faminto** (`Deserter`, x −5, z −6 no salão, 100 de vida, morre com 4 golpes da espada curta ou 3 da grande) é um `Fighter` (`combat.rs`): a menos de 6 m anda em guarda até o herói a 0,9 m/s (mais devagar que o andar dele), a 1,5 m prepara um golpe por 1 s (`WindUp`, mira até os últimos 20 ticks), acerta até 1,9 m à frente e tira 25 (4 golpes matam), recupera por 1,33 s (`Recover`) e, depois de 2 golpes, arfa por 2,5 s (`Winded`); apanhar cancela o que ele faz (`Flinch`). O herói morto fica parado 3 s e volta na entrada do salão com vida e fôlego cheios; o desertor vivo volta para o lugar dele com vida cheia, e o morto continua morto. Testes em `tests/combat.rs` e `tests/deserter.rs`. Ainda não existem esquiva, bloqueio, escudo do desertor nem pathfinding.
