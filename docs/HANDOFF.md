# Passagem de contexto (dezembro de 2026)

Este arquivo resume o que aconteceu nas conversas que criaram o Valefrio em Rust, para o próximo agente começar sem perder o fio. **Leia antes o `AGENTS.md` e as skills em `.agents/skills/`.** Aqui fica só o que não está lá: o porquê das escolhas, como as pessoas trabalham e o que ficou pendente.

## Quem é quem
- **Leonardo** (dono do repositório `LeoSatCode/valefrio`): conduz o projeto e trabalha com o Claude Code. Fala português do Brasil, gosta de respostas diretas e pede as coisas no estilo "faz rapidão".
- **Matheus**: criador do jogo e artista 3D. Modela os personagens e equipamentos no Blender e programa com o **Antigravity** (Google). Fez o protótipo antigo em TypeScript e, agora, o inventário em Rust.
- Os dois enviam para a mesma `main`. **Antes de trabalhar, rode `git fetch` e traga os commits do outro** (`git merge --ff-only origin/main`).

## Como o projeto chegou aqui
1. **Protótipo antigo:** em TypeScript com Three.js, feito pelo Matheus com o Antigravity, em `C:\Users\leona\Documents\Valefrio-Projeto-Completo`. Dele aproveitamos só o mundo: a lore, Montenegro, a praga e os inimigos. O código foi abandonado.
2. **Referência principal:** *Spark in the Dark* (Steam). Masmorra aleatória, ritmo lento, punitivo e combate muito cadenciado. Pegamos o conceito, não os defeitos apontados nas avaliações negativas.
3. **Por que Rust com Bevy:** reaproveitar o motor e a experiência do **Vat4** (`C:\Users\leona\Documents\Vat4`), outro jogo do Leonardo, que já tem pipeline de personagem, armadilhas conhecidas da Bevy 0.20 e uma parte online. O Vat4 é a referência de organização: veja o `AGENTS.md` e as skills de lá quando algo for novo aqui.
4. **Simulação separada da Bevy:** o MVP é offline, mas o co-op está nos planos. Por isso toda regra de jogo fica em `valefrio_sim`, e o cliente só envia comandos e mostra eventos. Para virar co-op, basta trocar o transporte.
5. **Documento de design:** foi escrito num doc do claude.ai, na conta antiga do Leonardo. O link do `AGENTS.md` **pode não abrir em outra conta**. A cópia oficial é `docs/Documento de Design - Novo Dungeon Crawler.docx`, já com o retorno do Matheus.

## Retorno do Matheus que virou regra
- Sem durabilidade nem quebra de equipamento.
- Morrer não tira nível.
- Sobrevivência pelo combate e por doenças.
- Assimetria são estilos de jogo diferentes: à distância e com mobilidade; em área, com menos dano e sem mobilidade; corpo a corpo, com mais vigor.
- O que fica ao morrer (perder tudo ou nada; morte permanente) **ainda não foi decidido**.
- O escopo cresce aos poucos e bem estruturado, sem inchar.
- Animação do herói: **prefira um clipe pronto do Mixamo, corrigido por script, a uma animação montada só por poses.** Em dezembro de 2026 a estocada e o corte pesado montados por poses e IK foram recusados no jogo por não serem fluidos; a estocada passou a usar o "Thrust Slash" do Mixamo, com o braço do escudo e a entrada do braço da espada corrigidos.

## Linha do tempo do repositório
| Commit | O que entrou |
|---|---|
| `0611ffc` | Repositório em Rust com Bevy 0.20, simulação com testes, sala de teste, tocha, câmera e herói do Matheus com armadura, espada e animações do Mixamo |
| `e80dec3` | Regras para o Antigravity (`.agents/rules/valefrio.md`, `GEMINI.md`) |
| `b2d2449` | Herói volta ao idle ao parar (evento `PlayerStopped`) |
| `4bdc8df` | Ataque com a espada grande: 110 ticks, sem cancelamento, ainda sem dano |
| `456973e` | Matheus: equipamento, alforje, itens no chão, baú e sacola, interface arrastável |
| `e618fdf` | Skills movidas para `.agents/skills/`, para todos os agentes enxergarem |
| `b56f9a2` | Revisão do trabalho do Matheus: `Interact` decidido pela simulação, clique no HUD não golpeia mais, textura da espada versionada |
| `56b251c`, `8d1a7e5` | Matheus: arrastar e soltar entre posições, ordenação e visão por categoria no inventário |
| `e2895b5` | Este arquivo de passagem de contexto |
| `2017fc7` | Comentários removidos do código e regras dos agentes alinhadas ao `AGENTS.md` |
| `04bc35c` | Ataque recusado sem arma (`AttackRejected`) e virada suave do herói no cliente |
| `8afc64b` | Andar por padrão e correr com `Shift` (`Gait`), mais poses sem arma (`unarmed_idle`, `unarmed_walk`, `unarmed_run`) |
| `9cfb1c3` | Baú com o modelo do Matheus: tranca que cai, tampa animada, sons do Kenney (`CREDITS.md`) e `tools/build_containers.py` |
| `c89fd32`, `1575577` | Este arquivo atualizado; menu de pausa com volumes salvos e sons do herói, do alforje e do chão |
| `c33765a` a `316d2e0` | A criatura (`Lurker`): rig, animações, colisão, mapa de três salas, transparência das paredes, travessia roteirizada, ronda em volta do baú e a corrida do Mixamo |
| `4f26cc0` a `8ed2abd` | Passos gravados (Freesound), fôlego da corrida, som ambiente, mixagem e texturas de pixel art do cenário |
| `48dce5f` a `bf63bf1` | O Desertor Faminto e o combate, parte 1: vida do herói, golpe da espada curta, kit inicial de espada e escudo, desertor cansado |
| `4bb263b` | Combate, parte 2: escudo erguido, aparar e guarda quebrada |
| `5cbfb73`, `63bf000` | Passos da ronda somem depois de 12 s; cotovelos do desertor fora do corpo, com a checagem nos builds |
| `d892b37`, `b89456a` | Combate, parte 3: o desertor desesperado larga as armas, dá o bote, agarra e morde; o herói o empurra |
| `266e247`, `2213937` | Botão de recomeçar, voz do herói, tranco e morte do herói, dor e morte do desertor |
| `9641f80` | Mira no mouse e no analógico direito, com as pernas misturadas pela direção do passo |
| (sem commit) | Escudo do desertor (guarda reativa por dado, `Dice`), som da lâmina no escudo, janela `RECOMEÇAR` do F5 com o ponto de retorno, e o ataque pesado: estocada com avanço (`Lunge`, `PlayerLunged`) e corte de cima para baixo, 35% do fôlego, 30% de chance de quebrar a guarda do desertor (`GuardBroken`) |
| (sem commit) | Agarrão sem corpos atravessados (`DESERTER_GRAB_HOLD_DISTANCE`, empurrão de 1,6 m, poses do `grabbed`); som da lâmina na carne (`WeaponHitBody`) e ordem vento → impacto → gemido; sons de vestir; espada grande de duas mãos e no baú para teste; correção do passo de vestir da captura |
| (sem commit) | Estocada da espada curta nivelada na altura do `idle` sem torção de punho/cotovelo e com escudo projetado para fora (`hero_heavy_attacks.py`); golpe pesado da espada grande migrado para `Great Sword Heavy Slash.fbx` (`adapt_mixamo_slash`, `strike_tick` 68); feedback de bloqueio do desertor (empurrão leve de 0,25 m / 0,40 m na simulação, clipe `block_impact` em `deserter.glb` e voz suave `deserter_hurt_*`); som do bote (`deserter_lunge_0.ogg`) refeito como variação curta do grito `DEMON_SCREAM`; correção de `Pickable::IGNORE` no `DeathText` que impedia hover no botão "Recomeçar do Início" |

## Pendências
- **Próximo passo de jogo:** o protótipo de combate da seção 8 do `AGENTS.md` já tem o desertor com três partes de combate. O escudo do desertor e a quebra da guarda dele (pelo ataque pesado) já entraram; falta esquiva e pathfinding. A punição na morte continua em aberto: hoje o herói só volta na entrada do salão.
- **Decisões em aberto:** nada disso deve ser implementado antes de o Leonardo e o Matheus decidirem.
  - fôlego ou recarga como recurso do combate;
  - o que acontece com o equipamento ao morrer;
  - doenças;
  - visão e escuridão;
  - armadilhas;
  - aviso prévio dos ataques;
  - mapa e geração da masmorra;
  - estrutura da partida;
  - direção de arte.
- **Refúgio da Última Luz (decidido em dezembro de 2026):** o Leonardo decidiu que a vila é jogável, o refúgio entre as expedições onde o herói conversa com os NPCs da lore. Começa como um mock montado com as peças da direção de arte (forja, tenda do Boticário, mesa do Escriba, enfermaria, fogueira e paliçada, modeladas por script a partir das folhas do GPT; skill `valefrio-props-from-reference`) e vai sendo polida. A referência da disposição e o chão ficam em `Models/refuge/reference/`. O menu do `Esc` ganhou o submenu de viagem (Ponto de Retorno, Início da Jornada, Última Luz). Ainda faltam os NPCs, a conversa, a saída da vila para a masmorra, as tendas de dormir e a muralha de Montenegro.
- **Baú, sacola e piso de madeira de teste:** são criados dentro de `Simulation::default()`. Quando houver geração de masmorra, essa preparação sai da simulação.
- **Licenças:**
  - A fonte `assets/fonts/FiraSans-Regular.ttf` (licença OFL) precisa entrar em `THIRD_PARTY_LICENSES.txt` e nos créditos antes de qualquer lançamento.
  - As animações do Mixamo nunca podem ir soltas no jogo distribuído.
  - A Steam pede a declaração de conteúdo feito com IA.
- **Print inicial do modo de captura:** logo depois de carregar, o herói aparece pequeno e estranho por um instante. Nos prints seguintes ele está normal. Parece ser só o carregamento, mas não foi investigado.
- **Sons:** o vento do golpe ainda é sintetizado (`great_sword_swing.ogg`, mais agudo na espada curta e no desertor) e pode ser trocado por um gravado sem mexer no código. O acerto na carne foi refeito cinco vezes até ser aprovado: só camadas molhadas de carne, sem tábua, cutelo, osso ou soco (histórico na skill `valefrio-audio`). Tirar uma peça de equipamento não faz som. Os passos conhecem pedra e madeira.
- **Ataque pesado (dezembro de 2026):**
  - a estocada da espada curta (`sword_heavy_attack`) e o golpe pesado da espada grande (`heavy_attack`, agora sobre `Great Sword Heavy Slash.fbx`) foram aprovados no jogo;
  - a guarda quebrada do desertor usa o `impact` esticado, provisório;
  - o golpe pesado recusado por exaustão (`AttackError::Exhausted`) não tem retorno visual nem sonoro;
  - o roteiro de captura não passa pelo ataque pesado;
  - `assets/characters/animations/sword_and_shield/thrust.fbx` ficou sem uso e pode ser apagado.
- **Captura:** a correção do passo de vestir (`EquipChestContents`) ainda não foi conferida numa captura inteira.
- **Menu de pausa e áudio:**
  - o `Esc` abre o menu e trava a entrada do jogador, mas o jogo **não pausa**: a simulação continua. Pausar de verdade mexe na simulação e no co-op, então ficou para o Leonardo e o Matheus decidirem;
  - o gamepad ainda não abre nem navega o menu;
  - os volumes ficam em `%APPDATA%\Valefrio\audio.cfg`. Detalhes na skill `valefrio-audio`.
- **`Simulation::player_mut()` é público:** só os testes usam. Se o cliente passar a usá-lo, isso quebra a regra de que só a simulação muda o estado do jogo.

## Ferramentas e contas
- **Blender 5.2:** `C:\Program Files\Blender Foundation\Blender 5.2\blender.exe`, sempre com `-b --factory-startup --python <script>`. Os scripts são `tools/build_hero.py` (herói), `tools/build_items.py` (itens no chão), `tools/build_containers.py` (baú), `tools/build_sounds.py` (gera os sons sintetizados; roda em Python puro com o ffmpeg, não no Blender) e `tools/measure_hero_timing.py` (mede os quadros em que os pés tocam o chão e a lâmina corta, para os sons do herói). Os comandos completos estão no `AGENTS.md`.
- **Mixamo:**
  - usa a conta Adobe do Leonardo, no Chrome dele;
  - o personagem `CHARACTER_BASE` já está carregado lá;
  - animações de locomoção vão com **In Place** marcado;
  - o Chrome salva os FBX direto em `assets/characters/animations/`;
  - depois, acrescente o arquivo em `CLIPS` no `tools/build_hero.py` e remonte o GLB.
- **Modo de captura:**
  - rode o cliente com `VALEFRIO_CAPTURE_DIR` apontando para uma pasta;
  - ele tira `start.png`, `moved.png` (já sobre o piso de madeira), `stopped.png` e `attack.png`, anda até o baú e o abre (`chest_shake.png`, `chest_lock_fall.png`, `chest_open.png`), fecha o baú, abre o menu de pausa (`pause_menu.png`) e a tela de áudio (`audio_settings.png`), e fecha sozinho;
  - ele não grava o `audio.cfg` de quem está testando;
  - **olhe os prints** antes de dizer que algo funciona;
  - antes de testar no jogo, pergunte sempre se o teste é manual (o Leonardo ou o Matheus jogam) ou pela captura.
- **Windows:** feche o jogo antes de recompilar, porque o Windows trava o executável enquanto ele roda (`taskkill /IM valefrio.exe /F`).
- **Sons da Kenney (CC0):** os pacotes RPG Audio e Impact Sounds, baixados do kenney.nl, ficam em `tools/.cache/kenney/` (fora do git e do jogo). Só os arquivos usados são copiados para `assets/audio/`, com nome descritivo, e cada um aparece no `CREDITS.md` com o nome original. O site recusa download automático: o pacote tem que ser baixado à mão.
- **`gh`:** não está instalado. Os pushes usam o git direto, com a credencial já salva na máquina.

## Como o Leonardo gosta de trabalhar
- Commit e push **só quando ele pede**. Quando ele pede, ele mesmo costuma dizer "comita e pusha".
- Quando ele pede para revisar o trabalho do Matheus, use o checklist "Reviewing an agent's work" da skill `add-mechanic`, corrija o que for problema real e registre a lição na skill certa.
- Abrir o jogo para ele ver: rode `cargo dev` na raiz do repositório, em segundo plano.
- Resultados curtos e diretos, sempre dizendo o que foi verificado e o que não foi.
