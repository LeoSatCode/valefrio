# VALEFRIO — AS CINZAS DE MONTENEGRO
> **Documento Vivo de Worldbuilding, História & Conceitos Estabelecidos**  
> *Este arquivo centraliza a narrativa, o cânone do mundo, a progressão das regiões, os ofícios jogáveis e os conceitos de design que sustentam o universo de Valefrio.*

---

## 1. Premissa e Atmosfera

**Valefrio** é um reino sombrio assolado por uma praga alquímica que irrompeu sob a cidade murada de **Montenegro**.  
Há três invernos, vapores purulentos e experimentos subterrâneos romperam o selo das galerias antigas, transformando a guarnição em saqueadores desesperados, os túneis em criadouros de enxames e o antigo clero em arautos da doença.

Além das muralhas externas, os últimos sobreviventes ergueram o acampamento da **Última Luz** ao redor de uma fogueira — sem provisões para resistir a outro cerco. A única saída é forçar os portões, atravessar os estágios da contaminação e destruir a origem da praga antes que Montenegro vire cinzas.

**Tom e Referências:** Dark fantasy medieval/gótico, sobrevivência em expedições (*roguelite* de ação), escassez de provisões, alquimia corrompida, fogo líquido e desespero humano.

---

## 2. O Refúgio da Última Luz (A Vila)

A **Última Luz** é o ponto de retorno entre expedições. Cada incursão em masmorra consome **1 dia** e **15 Provisões** do acampamento.

### Estruturas e Personagens de Apoio
- **Forja (Ferreiro):** Refina equipamentos equipados (até **+2 forjas por item**, para manter o valor de novos saques), desmonta peças sobressalentes exclusivamente em **Sucata** e repara relíquias danificadas como a **Máscara da Praga**.
- **Boticário:** Prepara consumíveis e rações usando **Provisões** e **Ouro** — Poções de Vida, Antídotos (curam Veneno e Doença), Tônico de Imunidade, Tônico Ignífugo e Ração de Fúria — além de tratar Doença contraída em expedições.
- **Escriba:** Identifica equipamentos saqueados nas masmorras e traça **rotas de exploração** (*Rota de Sucata*, *Rota de Ouro*, *Rota de Provisões*) que ampliam o rendimento específico da próxima incursão.

### Sobrevivência e Escassez
- **Provisões:** Estoque abaixo de `1` impõe o estado **Faminto** (`-15% Vida Máxima`, `-20% Vigor Máximo`, regeneração mais lenta). Estoque de `20+` concede **Bem-Alimentado** (`+10% Vida Máxima`).
- **Ouro exclusivo de masmorras:** O desmonte de peças gera apenas Sucata, forçando a entrada nas ruínas para financiar identificação, forja e suprimentos.

---

## 3. Os Quatro Ofícios (Sobreviventes da Fogueira)

| Ofício | Arquétipo | Equipamento Signature | Motivação & História |
| :--- | :--- | :--- | :--- |
| **Quebra-Cerco** | Linha de frente / Tanque | Mangual (1 mão) + Escudo de torre | Ex-escudeiro da guarda do portão. Sobreviveu à primeira leva da praga e jurou abrir caminho à força pela muralha que não pôde defender. |
| **Médico da Peste** | Alquimista de controle de área | Frasco Ácido + Tomo médico | Alquimista banido da Ordem Cinzenta. Busca nos esgotos e na catedral os registros da fórmula original antes que a infecção mute de vez. |
| **Rastejador** | Assassino corpo a corpo | Adaga curva + Lâmina de aparo | Batedor dos telhados e galerias. Conhece cada fresta das barricadas de Montenegro e cobra em sucata e sangue cada passo no escuro. |
| **Sentinela da Pira** | Atirador & Piromante | Besta/Arcabuz + Tocha de piche | Atirador da vigília noturna. Carrega uma pira portátil para cauterizar ninhos e conter os experimentos incendiários sob a catedral. |

---

## 4. Geografia e Progressão da Praga (As 4 Regiões)

A campanha desce em espiral do exterior humano até o núcleo alquímico sob a cidade:

### Região 1 — Portões do Cerco (`estrada-quarentena`)
- **Tema:** Aproximação e invasão externa de Montenegro sob o luar; paliçadas de madeira, estacas de barricada e muralhas de pedra.
- **Inimigos:** *Desertor Faminto* (humanos armados) e o elite *Sargento Saqueador*.
- **Perigo Ambiental:** *Estacas de Barricada* (dano e Lentidão).
- **Status Característico:** Inimigos comuns e o chefe não aplicam veneno nem doença; **apenas elites** têm chance de causar **Sangramento** (acumula até `3x`, estancado por Atadura).
- **Fases:**
  1. *Posto da Barreira*
  2. *Muralhas de Montenegro*
  3. *Pátio do Capitão Vane* — **Chefe:** **Capitão Vane**, *Comandante do Cerco*.

### Região 2 — Esgotos de Montenegro (`esgotos-valefrio`) — *Estágio I da Praga*
- **Tema:** Galerias alagadas sob os escombros do portão, tomadas por enxames e águas contaminadas.
- **Inimigos:** *Rato da Peste*, cuspideiras tóxicas, *Ninhos de Ratos* (geram enxames até serem destruídos) e o elite *Rato-Alfa Carniceiro*.
- **Perigo Ambiental:** *Bueiro Tóxico*.
- **Status Característico:** **Veneno** (dano contínuo por segundo; curado com `[R]` Antídoto).
- **Fases:**
  1. *Galerias Alagadas*
  2. *Toca da Praga*
  3. *Cela do Paciente Zero* — **Chefe:** **Paciente Zero**, *O Portador Isolado*.

### Região 3 — Catedral da Pedra Cinzenta (`igreja-cinzenta`) — *Estágio II da Praga*
- **Tema:** A antiga catedral dentro das muralhas, tomada por névoa fúngica e um clero corrompido.
- **Inimigos:** *Acólito Purulento*, *Tumbas Profanadas* (liberam bolhas purulentas até serem destruídas, sem respawn de enxame) e o elite *Inquisidor da Ossada*.
- **Perigo Ambiental:** *Fissura Purulenta*.
- **Status Característico:** **Doença da Peste** (`-15% Vida Máxima`, persiste ao retornar à vila até ser tratada no Boticário ou com Antídoto).
- **Fases:**
  1. *Salão Profanado*
  2. *Sepulcro Subterrâneo*
  3. *Altar do Bispo Flagelado* — **Chefe:** **Bispo Flagelado**, *Guardião do Sepulcro*.

### Região 4 — Fornalhas da Febre (`ruinas-montenegro`) — *Estágio III da Praga*
- **Tema:** Câmaras subterrâneas seladas abaixo do altar da Catedral, tomadas por fornalhas, alambiques e fogo líquido — a verdadeira origem da praga.
- **Inimigos:** *Operador de Chama*, *Capataz da Fornalha*, cães inflamáveis, amálgamas e o elite *Boticário Calcinado*.
- **Perigo Ambiental:** *Escombros em Chamas*.
- **Status Característico:** **Queimadura** (acumula até `5x`, dano contínuo de fogo mitigado pelo *Tônico Ignífugo*).
- **Fases:**
  1. *Portão dos Ensaios*
  2. *Ala dos Boticários*
  3. *Câmara da Febre Líquida* — **Chefe Final:** **Grão-Boticário Malakor**, *Cientista da Febre Líquida*.

---

### Elites Raros (*Rare Spawns*)
Na **Etapa 2** de cada região, a câmara final ampla tem **65% de chance** de abrigar um **Elite Raro** — criaturas únicas ou aberrações que guardam armamentos pesados (`85%` de chance de dropar equipamento, com alta prioridade para **Armas**):

| Região | Elite Raro | Assinatura de Combate |
| :--- | :--- | :--- |
| **Portões do Cerco** | **General do Machado** | *Ciclone de Machado* — golpe giratório em área que pressiona combate corpo a corpo. |
| **Esgotos de Montenegro** | **Rei-Rato Aberração** | Rastro de veneno e rajadas tóxicas que saturam o chão da galeria. |
| **Catedral da Pedra Cinzenta** | **Morcego Purulento** | *Chuva Purulenta* — bombardeio aéreo de gotas infecciosas ao redor do alvo. |
| **Fornalhas da Febre** | **Cão de Três Cabeças** | *Lança-Chamas* — rajada contínua de fogo em cone à distância e mordida brutal de perto. |

---

## 5. Conceito de Endgame: Cidade da Peste (*City of Plague*)

Ao derrotar o **Grão-Boticário Malakor**, os sobreviventes recuperam uma **Máscara da Praga danificada** nas cinzas da câmara. Após repará-la na Forja da Última Luz, torna-se possível ativar incursões na **Cidade da Peste**:
- O ar da região fica letalmente contaminado, impondo um **limite de tempo** para concluir a masmorra.
- Em troca do risco extremo, os saques de Provisões, Ouro, Sucata e equipamentos são ampliados.

---

## 6. Regras de Consistência para Futuras Expansões

1. **Idioma e Tom:** Todo texto visível em jogo deve estar em **Português (pt-BR)** com vocabulário medieval/alquímico sombrio (evitar siglas modernas ou termos de ficção científica).
2. **Identidade Regional de Ameaças:** Cada região expressa seu tema também pelo status que inflige (**Sangramento** apenas em elites humanos na R1; **Veneno** nos esgotos na R2; **Doença** na catedral na R3; **Queimadura** nas fornalhas na R4).
3. **Valorização do Loot e da Vila:** Forja limitada (`+2` por peça), desmonte focado em Sucata, Ouro vindo das masmorras e Provisões sob pressão constante mantêm o ciclo entre exploração e preparação significativo.
