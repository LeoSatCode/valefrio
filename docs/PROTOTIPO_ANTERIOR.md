# VALEFRIO — MECÂNICAS E CONCEITOS DO PROTÓTIPO ANTERIOR

> **Arquivo de Referência Histórica (Protótipo em TypeScript)**
>
> *Este documento reúne as mecânicas, números de balanceamento, atalhos, IDs técnicos e regras de design que estavam misturados em `docs/LORE.md`, herdados do protótipo antigo em TypeScript/Three.js.*
>
> **Atenção:** nada aqui é regra ativa do jogo atual em Rust + Bevy. As decisões oficiais ficam em `docs/Documento de Design - Novo Dungeon Crawler.docx` e no `AGENTS.md`. Use este arquivo apenas como consulta histórica.

## 1. Gênero e Ciclo de Expedição

* **Formato original:** *roguelite* de ação com foco em sobrevivência em expedições e escassez de provisões.
* **Custo de incursão:** cada entrada em masmorra consumia **1 dia** e **15 Provisões** do acampamento da Última Luz.

## 2. Sistemas da Vila, Economia e Sobrevivência

### Sobrevivência e Escassez

* **Provisões:**
  * Estoque abaixo de `1`: impunha o estado **Faminto** (`-15% Vida Máxima`, `-20% Vigor Máximo`, regeneração mais lenta).
  * Estoque de `20+`: concedia **Bem-Alimentado** (`+10% Vida Máxima`).
* **Ouro e Sucata:** o desmonte de peças gerava apenas **Sucata**, deixando o **Ouro** exclusivo das masmorras para forçar incursões e financiar identificação, forja e suprimentos.

### Funções Mecânicas dos NPCs

* **Boticário Aldous:**
  * Preparava **Poções de Vida**, **Antídotos** (atalho `[X]`, curam Veneno e Doença), **Tônico de Imunidade**, **Tônico Ignífugo** (`-50%` dano de fogo e máx. `2` acúmulos de Queimadura) e **Elixir de Fúria** (`+12%` Dano).
  * Tratava **Doença** contraída em expedições.
* **Ferreiro Borin:**
  * Refinava equipamentos equipados até o limite de **+2 forjas por item**.
  * Desmontava peças sobressalentes exclusivamente em **Sucata**.
  * Reparava relíquias danificadas (como a **Máscara da Praga** para o endgame).
* **Escriba Corvus:**
  * Identificava equipamentos saqueados.
  * Traçava **rotas de exploração** (*Rota de Sucata*, *Rota de Ouro*, *Rota de Provisões*).
  * Decifrava pistas para o **Diário de Sobrevivente** (*Registros de Última Luz*).
* **Irmã Maelis:**
  * Vendia **Ataduras Estéreis** (estancam *Sangramento*) e **Cataplasmas Regenerativos** (cura gradual fora de combate).
  * Fornecia **Rações de Campanha** (reduziam o consumo de Provisões ou mitigavam penalidades do estado *Faminto*).
  * Realizava **Cauterização Preventiva** (sacrificava `10%` da Vida Máxima inicial em troca de resistência aumentada contra *Sangramento* e *Infecção* na incursão seguinte).

## 3. Arquétipos de Combate dos Quatro Ofícios

| Ofício | Arquétipo | Equipamento Signature |
| ----- | ----- | ----- |
| **Quebra-Cerco** | Linha de frente / Tanque | Mangual (1 mão) + Escudo de torre |
| **Médico da Peste** | Alquimista de controle de área | Frasco Ácido + Tomo médico |
| **Rastejador** | Assassino corpo a corpo | Adaga curva + Lâmina de aparo |
| **Sentinela da Pira** | Atirador & Piromante | Besta/Arcabuz + Tocha de piche |

## 4. Estrutura das Regiões, IDs, Status e Objetivos

No protótipo anterior, cada região possuía 3 fases, objetivos comuns (*Expurgar* e *Saquear Baús*) somados a um objetivo exclusivo, um perigo ambiental e um efeito de status característico:

### Região 1 — Portões do Cerco (ID: `estrada-quarentena`)

* **Perigo Ambiental:** *Estacas de Barricada* (dano e Lentidão).
* **Status Característico:** inimigos comuns e o chefe não aplicavam veneno nem doença; **apenas elites** tinham chance de causar **Sangramento** (acumula até `3x`, estancado por Atadura).
* **Objetivo Exclusivo:** *Destruir Barricadas dos Desertores*.
* **Estrutura de Fases:** 1. *Posto da Barreira* → 2. *Muralhas de Montenegro* → 3. *Pátio do Capitão Vane* (Chefe).

### Região 2 — Esgotos de Montenegro (ID: `esgotos-valefrio`)

* **Mecânica de Inimigo:** *Ninhos de Ratos* geravam enxames continuamente até serem destruídos.
* **Perigo Ambiental:** *Bueiro Tóxico*.
* **Status Característico:** **Veneno** (dano contínuo por segundo; curado com `[X]` Antídoto).
* **Objetivo Exclusivo:** *Destruir Ninhos de Ratos*.
* **Estrutura de Fases:** 1. *Galerias Alagadas* → 2. *Toca da Praga* → 3. *Cela do Paciente Zero* (Chefe).

### Região 3 — Catedral da Pedra Cinzenta (ID: `igreja-cinzenta`)

* **Perigo Ambiental:** *Fissura Purulenta*.
* **Status Característico:** **Doença da Peste** (`-15% Vida Máxima`, persistia ao retornar à vila até ser tratada no Boticário ou com Antídoto).
* **Objetivo Exclusivo:** *Purificar Altares da Praga*.
* **Estrutura de Fases:** 1. *Salão Profanado* → 2. *Sepulcro Subterrâneo* → 3. *Altar do Bispo Flagelado* (Chefe).

### Região 4 — Fornalhas da Febre (ID: `ruinas-montenegro`)

* **Perigo Ambiental:** *Escombros em Chamas*.
* **Status Característico:** **Queimadura** (acumula até `5x`, dano contínuo de fogo mitigado pelo *Tônico Ignífugo*).
* **Objetivo Exclusivo:** *Sabotar Tanques de Febre Líquida*.
* **Estrutura de Fases:** 1. *Portão dos Ensaios* → 2. *Ala dos Boticários* → 3. *Câmara da Febre Líquida* (Chefe Final).

### Elites Raros (*Rare Spawns*)

Na **Etapa 2** de cada região, a câmara final ampla tinha **65% de chance** de abrigar um **Elite Raro** com **`85%` de chance de dropar equipamento** (alta prioridade para **Armas**):

| Região | Elite Raro | Assinatura de Combate |
| ----- | ----- | ----- |
| **Portões do Cerco** | **General do Machado** | *Ciclone de Machado* — golpe giratório em área que pressiona combate corpo a corpo. |
| **Esgotos de Montenegro** | **Rei-Rato Aberração** | Rastro de veneno e rajadas tóxicas que saturam o chão da galeria. |
| **Catedral da Pedra Cinzenta** | **Morcego Purulento** | *Chuva Purulenta* — bombardeio aéreo de gotas infecciosas ao redor do alvo. |
| **Fornalhas da Febre** | **Cão de Três Cabeças** | *Lança-Chamas* — rajada contínua de fogo em cone à distância e mordida brutal de perto. |

## 5. Endgame: Cidade da Peste (*City of Plague*)

* **Desbloqueio:** após derrotar o **Grão-Boticário Malakor**, o jogador recuperava a **Máscara da Praga danificada** e a reparava na Forja da Última Luz para habilitar o modo.
* **Regra de Risco/Recompensa:** o ar contaminado impunha um **limite de tempo** para concluir a masmorra; em troca, os saques de Provisões, Ouro, Sucata e equipamentos eram ampliados.

## 6. Regras de Consistência do Protótipo Anterior

1. **Identidade Regional de Ameaças:** cada região expressava seu tema pelo status infligido (**Sangramento** apenas em elites humanos na R1; **Veneno** nos esgotos na R2; **Doença** na catedral na R3; **Queimadura** nas fornalhas na R4).
2. **Valorização do Loot e da Vila:** forja limitada (`+2` por peça), desmonte focado em Sucata, Ouro vindo exclusivamente das masmorras e Provisões sob pressão constante mantinham o ciclo entre exploração e preparação.
