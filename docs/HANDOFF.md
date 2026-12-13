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

## Pendências
- **Próximo passo de jogo:** um inimigo com ataque avisado e dano, tanto do herói quanto no herói. É o "protótipo de combate" da seção 8 do `AGENTS.md`. Hoje o golpe não acerta nada. Ele depende de duas decisões em aberto: o aviso prévio dos ataques (o protótipo pede um ataque avisado) e a punição na morte, que o documento de design manda fechar antes do protótipo.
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
- **Baú, sacola e piso de madeira de teste:** são criados dentro de `Simulation::default()`. Quando houver geração de masmorra, essa preparação sai da simulação.
- **Licenças:**
  - A fonte `assets/fonts/FiraSans-Regular.ttf` (licença OFL) precisa entrar em `THIRD_PARTY_LICENSES.txt` e nos créditos antes de qualquer lançamento.
  - As animações do Mixamo nunca podem ir soltas no jogo distribuído.
  - A Steam pede a declaração de conteúdo feito com IA.
- **Print inicial do modo de captura:** logo depois de carregar, o herói aparece pequeno e estranho por um instante. Nos prints seguintes ele está normal. Parece ser só o carregamento, mas não foi investigado.
- **Sons:** o golpe da espada grande foi gerado por script e é provisório; um som gravado pode substituir `assets/audio/weapons/great_sword_swing.ogg` sem mexer no código. Só a espada grande tem som de golpe. Os passos conhecem pedra e madeira.
- **Som de impacto da espada:** foi pedido, mas fica para o protótipo de combate, porque ainda não existe acerto. O plano está na skill `valefrio-audio` (seção "Weapon impacts").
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
  - **olhe os prints** antes de dizer que algo funciona.
- **Windows:** feche o jogo antes de recompilar, porque o Windows trava o executável enquanto ele roda (`taskkill /IM valefrio.exe /F`).
- **Sons da Kenney (CC0):** os pacotes RPG Audio e Impact Sounds, baixados do kenney.nl, ficam em `tools/.cache/kenney/` (fora do git e do jogo). Só os arquivos usados são copiados para `assets/audio/`, com nome descritivo, e cada um aparece no `CREDITS.md` com o nome original. O site recusa download automático: o pacote tem que ser baixado à mão.
- **`gh`:** não está instalado. Os pushes usam o git direto, com a credencial já salva na máquina.

## Como o Leonardo gosta de trabalhar
- Commit e push **só quando ele pede**. Quando ele pede, ele mesmo costuma dizer "comita e pusha".
- Quando ele pede para revisar o trabalho do Matheus, use o checklist "Reviewing an agent's work" da skill `add-mechanic`, corrija o que for problema real e registre a lição na skill certa.
- Abrir o jogo para ele ver: rode `cargo dev` na raiz do repositório, em segundo plano.
- Resultados curtos e diretos, sempre dizendo o que foi verificado e o que não foi.
