# Relatório Final — Auditoria Técnica Completa de Classes e Magias (Aion Classic 5.0)

> [!IMPORTANT]
> **Escopo e Honestidade de Validação:** Todas as correções de engine Java, XSD, XML (`skill_templates.xml`, `skill_tree.xml`, `motion_times.xml`, `skill_boosters.xml`, `static_data.xml`), 15 inventários técnicos individuais e 7 novas suítes JUnit foram compiladas, executadas e validadas em **Java 25** nos três servidores (`GameForge`, `Remake` e `Battle Royale`), com sincronização verificada por **SHA-256** em `Emulador - Produto Final/`.
> - **Status atual:** `APROVADA ESTÁTICO/UNITÁRIO` (XSD + JAXB + JUnit + revisão adversarial Elephant Goldfish + paridade SHA-256).
> - **Validação em combate ao vivo (cliente conectado ao servidor):** `PENDENTE DE VALIDAÇÃO AO VIVO` (não executada nesta sessão automatizada).

---

## 1. Resumo Executivo e Métricas Consolidadas

A auditoria cobriu **100% das 14 classes jogáveis** do Aion Classic 5.0 (13 oficiais + classe custom `BARD` portada do Live 5.8) e todas as skills compartilhadas (`ALL_SHARED`), utilizando como fonte de referência os dados decodificados do cliente oficial Classic 5.0 (perfil `BASE`, confirmado via engenharia reversa do `Game.dll` com REA/Ghidra) e a implementação funcional 4.8 / pipeline `bard_skills_58.py` para o `BARD`.

| Classe | Class ID | Inventário Técnico | Total | Passivas | Ativas | Chains / Charges | Java Próprio | Corrigidas | Já Conformes | Novos Handlers / Extensões Java |
| :--- | :---: | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **GLADIATOR** (incl. base `WARRIOR`) | `1` | `Auditoria_Skills_Classic_5_0/GLADIATOR.md` | `379` | `72` | `307` | `127` | `79` | `147` | `232` | `20` |
| **TEMPLAR** (incl. base `WARRIOR`) | `2` | `Auditoria_Skills_Classic_5_0/TEMPLAR.md` | `337` | `48` | `289` | `85` | `63` | `133` | `204` | `43` |
| **ASSASSIN** (incl. base `SCOUT`) | `4` | `Auditoria_Skills_Classic_5_0/ASSASSIN.md` | `386` | `60` | `326` | `127` | `165` | `174` | `212` | `7` |
| **RANGER** (incl. base `SCOUT`) | `5` | `Auditoria_Skills_Classic_5_0/RANGER.md` | `344` | `37` | `307` | `50` | `111` | `138` | `206` | `47` |
| **SORCERER** (incl. base `MAGE`) | `7` | `Auditoria_Skills_Classic_5_0/SORCERER.md` | `307` | `32` | `275` | `44` | `64` | `134` | `173` | `41` |
| **SPIRIT_MASTER** (incl. base `MAGE`) | `8` | `Auditoria_Skills_Classic_5_0/SPIRIT_MASTER.md` | `343` | `32` | `311` | `49` | `165` | `113` | `230` | `31` |
| **CLERIC** (incl. base `PRIEST`) | `10` | `Auditoria_Skills_Classic_5_0/CLERIC.md` | `326` | `34` | `292` | `46` | `96` | `96` | `230` | `13` |
| **CHANTER** (incl. base `PRIEST`) | `11` | `Auditoria_Skills_Classic_5_0/CHANTER.md` | `350` | `31` | `319` | `51` | `106` | `120` | `230` | `52` |
| **REVENANT** (incl. base `MONK`) | `13` | `Auditoria_Skills_Classic_5_0/REVENANT.md` | `248` | `14` | `234` | `70` | `46` | `179` | `69` | `123` |
| **BRAWLER** (incl. base `STRIKER`) | `16` | `Auditoria_Skills_Classic_5_0/BRAWLER.md` | `374` | `54` | `320` | `120` | `75` | `293` | `81` | `158` |
| **LUMINESS** (incl. base `ORCHESTRATOR`) | `19` | `Auditoria_Skills_Classic_5_0/LUMINESS.md` | `270` | `62` | `208` | `25` | `66` | `206` | `64` | `130` |
| **PHOENIX** (incl. base `ENGINEER`) | `22` | `Auditoria_Skills_Classic_5_0/PHOENIX.md` | `144` | `31` | `113` | `51` | `58` | `76` | `68` | `11` |
| **SOUL_REAPER** (incl. base `REAPER`) | `25` | `Auditoria_Skills_Classic_5_0/SOUL_REAPER.md` | `141` | `43` | `98` | `13` | `85` | `91` | `50` | `33` |
| **ALL_SHARED** (`ALL` < 10000) | `26` | `Auditoria_Skills_Classic_5_0/ALL_SHARED.md` | `120` | `69` | `51` | `0` | `6` | `36` | `84` | `0` |
| **BARD** (custom Live 5.8, base `ARTIST`) | `20` | `Auditoria_Skills_Classic_5_0/BARD.md` | `422` | `25` | `397` | `198` | `124` | `367` | `55` | `0` |
| **TOTAL (entradas inventariadas)** | — | **15 arquivos `.md` (31 campos/skill)** | **4.491** | **644** | **3.847** | **1.056** | **1.309** | **2.303** | **2.188** | **709** |

> *Nota:* A soma de entradas inventariadas (`4.491`) inclui habilidades base herdadas por duas especializações da mesma linhagem (ex.: base `WARRIOR` em `GLADIATOR` e `TEMPLAR`; base `SCOUT` em `ASSASSIN` e `RANGER`; base `MAGE` em `SORCERER` e `SPIRIT_MASTER`; base `PRIEST` em `CLERIC` e `CHANTER`) para garantir autossuficiência completa de cada inventário por classe.

---

## 2. Evidências de Engenharia Reversa (REA / Ghidra)

1. **Perfil oficial do cliente Classic 5.0:** Confirmado via análise binária que o cliente europeu Classic 5.0 utiliza o conjunto `BASE` (`g_ServerType = 1`).
2. **Fórmula exata de `EnchantAddDmg` (`Game.dll` `0x18066eb10..0x18066eceb` e `0x180fe7268`):** Provado que o bônus adicional por nível de encantamento do equipamento segue `EnchantSynergyService.getEffectiveEnchantSum(player) * enchantAddDmg`, implementado de forma determinística em `AttackUtil.java` e `EnchantSynergyService.java`.

---

## 3. Principais Correções Implementadas (Engine Java, XSD e Dados Estáticos)

### 3.1 Core SkillEngine, Motions e Novos Sistemas Java
- **Novo Sistema `SkillBooster` (XML/XSD estático, sem tabelas hardcoded):**
  - Criados `data/static_data/skills/skill_boosters.xml` (todas as `153` regras oficiais `RB_*` do cliente Classic 5.0), `data/static_data/skills/skill_boosters.xsd`, `SkillBoosterTemplate.java`, `SkillBoosterData.java` (com índice em array `O(1)` sem autoboxing no hot path de combate) e `SkillBoosterService.java` (usando `CalculationType.DISPLAY` para evitar dessincronia por RNG).
  - Integrado em `AttackUtil`, `AbstractHealEffect`, `Skill`, `Player`, `Effect`, `ProvokerEffect`, `SkillLauncherEffect`, `FirstTargetRangeProperty`, `TargetRangeProperty`, `MaxCountProperty`, `Properties` e `ChainCondition`.
- **Novos Handlers de Efeito Java:**
  - `BlinkAtkEffect.java` (`LU_BackAttack_G1..G6`, teleporte de 15m sem hit físico espúrio, com guarda anti-multi-teleporte em AoE e sincronização em `PlayerMoveController`).
  - `MpAtkDrainInstantEffect.java` e `ProcMpAtkDrainInstantEffect.java` (`RB_SoulDevour_G1..G5`, `4439`, `9637`).
- **Correções Críticas de Engine Java:**
  - **`DispelEffect.java` & `EffectController.java`:** Corrigido bug global onde `count` tinha valor padrão `0`, impedindo `150+` skills `<dispel>` (incluindo `8674 ALL_StunLike_G1_Dispel`, `1463 WI_DimensionDoor_G1`, `22202 BA_SONGOFDIMENSIONDOOR_G1`, etc.) de remover qualquer efeito. Adicionada proteção `isDispellable` e `DispelCategoryType.NEVER` (preservando quebras de stun/shock), propagação de `count` restante entre múltiplos `<effecttype>`/`<slottype>`, checagem de limites em `EFFECTIDRANGE` e anotações JAXB.
  - **`CreatureController.java` & `Effect.java` & `ProvokerEffect.java`:** Notificação de `AttackStatus.BLOCK` e `AttackStatus.RESIST` (incluindo magias totalmente resistidas em `Effect.applyEffect()`) para que `HitType.BLOCKHIT`, `RESISTHIT`, `BLOCK_OR_RESIST` e `PARRY_OR_RESIST` disparem corretamente; corrigido alvo portador do buff e null-safety em `ProvokerEffect`.
  - **`StatSynergyFunction.java` & `StatSynergyEffect.java`:** Corrigido vazamento de stats, substituído `getMainHandPAttack()` aleatório por `CalculationType.DISPLAY` e adicionada guarda `ThreadLocal` contra recursão cíclica.
  - **`OneTimeBoostHealEffect.java`:** Implementado consumo de cargas finitas (`5`/`6` em `PR_HealLife_G1`/`G2`) com `AtomicInteger`, filtro apenas para efeitos reais de cura de HP e adiamento pós-`hitTime` para HoTs castados (`HealEffect`).
  - **`MpUseAction.java`:** Corrigida fórmula quebrada de divisão inteira `value / (100 / changeMpPercent)` (que causava imprecisão e divisão por zero) e proteção `long` contra overflow em `ratio`.
  - **`CreatureLifeStats.java` & `AbstractHealEffect.java`:** `AbnormalState.CURSE` agora bloqueia regeneração/cura de MP (espelhando `DISEASE` em HP, implementando `EL_EnervationCurse`) de forma thread-safe e livre de overflow.
  - **`DelayedSpellAttackInstantEffect.java` & `DelayedSkillEffect.java` & `SkillEngine.java`:** Corrigida divisão inteira `Knowledge / 100` -> `/ 100f`, guarda de alvo morto/despawnado, fallback de coordenadas vivas do alvo e null-safety em `applyEffectsDirectly`.
  - **`MpAtkDrainInstantEffect.java` & `MpAttackInstantEffect.java`:** Aplicado `delta` via `calculateBaseValue`, movido `setReserveds` para após `calculate(...)` (evitando dano fantasma de MP quando resistido/esquivado) e cálculo exato de MP drenado (`before - after`).
  - **`Player.java` & `ChainSkills.java` & `ChainCondition.java` & `Skill.java`:** Sincronização thread-safe em `ChainSkills`, correção de bypass de cooldown em multicast (`Self_Chain_Count` / `time == 0` / reset independente de `_1TH`), suporte a `counter_skill` multi-status + `counter_time`, `ultra_skill` / `ultra_damage_boost`, `pve_damage`, `target_valid_hppercent`, `glide_only` (`PlayerRestrictions`), e desacoplamento seguro de `firstTargetDieObserver` via `firstTargetDieObserverOwner`.
  - **`MotionTime.java` & `motion_times.xml` & `WeaponTypeWrapper.java`:** Adicionados `2blade`, `gauntlet`, `dimensionsword`, `runesword` e `+91` blocos / `+2.198` entradas em `motion_times.xml` (`0` motions ausentes para jogadores); corrigido fallback no loop `MotionTime.getTimesFor`; normalizado `GUN_1H -> GUN`.
  - **`SkillTreeData.java` & `SkillLearnTemplate.java` & `Effects.java` & `MoveLocationEffect.java`:** Eliminada duplicação `26x` de `PlayerClass.ALL`, null-safety + `.trim()` em `blendingSources`, `MOVELOCATION` em `ALWAYS_NO_RESIST`, correção de teleporte AoE por alvo.

### 3.2 Correções XML por Grupo de Classes e Sweep Transversal
- **Warrior (`GLADIATOR` / `TEMPLAR`):** `233` skills sincronizadas em `skill_templates.xml` (`pve_damage`, `enchant_add_dmg`, counters, danos/durações Classic 5.0); `8770 FI_COUNTERCHAIN_G1_PROC` sinal de `ATTACK_SPEED` corrigido (`+10% -> -10%`); `2558 KN_PURIFYWING_UP_G1` `<dispel>` preenchido.
- **Scout (`ASSASSIN` / `RANGER`):** `266` skills corrigidas (12 `Slayer`/`Werewolf Form` migradas de `<deform>` para `<polymorph type="PC">`; `2531`/`3005` removido `ATTACK_SPEED` espúrio e corrigido `3005 MAXHP 400 -> 2500`; `3792 RA_STEELARROW_G1` `PARRY +300 -> -300`; `<dispel>` preenchido em `2599/3780/3950/3956/4295/8833/8834`).
- **Mage (`SORCERER` / `SPIRIT_MASTER`):** `204` skills corrigidas (`WI_WindCutter`, `WI_IllusionDance`, `WI_Sleep_G1`, `WI_TurnedMirror`/`8771`, `WI_IcyShield`/`8590`, `EL_Enfeeblement` sinal invertido `+50 -> -50`, `EL_EnervationCurse` 20s + `HEAL_BOOST -700`, `EL_ElementTransfer`, `EL_ConnectBoost`, `3781` `<dispel>`, `3801` `MAGIC_SKILL_BOOST_RESIST +200 -> -200`, `1760..1787` `ATTACK_SPEED PERCENT -10`).
- **Priest (`CLERIC` / `CHANTER`):** Correção crítica em `skill_tree.xml` (removidas `1.576` linhas ilegais de Cleric no `CHANTER` e isolada base `PRIEST` com as `17` skills oficiais); `176` skills corrigidas (`PR_BlessedShield`, `PR_HealLife_G2`, `PR_MemoryBlur`/`8796`, `PR_Stigma_Suggestion`/`8849`, `PR_Meditation`, `PR_RapidRegeneration_AD_G1`/`9177`, `CH_ParryFocus`, `CH_ParryingStrike`, `CH_SteelStance`, `CH_SlowCrash`, `CH_SoaredRock`, `CH_Providence`, `CH_Control_G1`, `3094 CH_POWERVITALITY_G2` `<dispel>`, `8594`, `8797`, `8828`, `9126`).
- **Classic 3.0–5.0 (`REVENANT`, `BRAWLER`, `LUMINESS`, `PHOENIX`, `SOUL_REAPER`) & `ALL_SHARED`:** `865+` skills corrigidas (motions/armas restauradas, `TH_ElectricStrike`, `MO_Elec`, `TH_ElectricThrow`, `BM_Control_G1`, `ST_Pparry`, `ST_BANG_*`/`3814`/`3841`/`4505` `<dispel>`, `LU_BackAttack` `<blinkatk>` + `9025`, `9023`/`9024` cast speed, `3239..3244/3751/9009..9022` `MAGIC_SKILL_BOOST_RESIST` sinal negativo, `GU_VASSBLASTER`/`GU_SOULBREAKCANNON` 22 `<dispel>`, todas as skills/passivas/blending/procs de `Soul Reaper`, 12 `ALL_GlideATK_*`, `1968`/`4237`, `4273`, `8844` `SPEED/FLY_SPEED -60%`, e 25 procs de armadura Chain `8885..9210` sinal negativo).
- **Custom `BARD` (`22000..22742` + 29 compartilhadas):** Adicionado `<weapon weapon="HARP"/>` em `366` skills ativas/charge/toggle + `8217`; `22202 BA_SONGOFDIMENSIONDOOR_G1` `<dispel>` preenchido (`ROOT`/`SNARE`); `22220..22225` e `22338..22345` corrigido sinal invertido de `MAGIC_SKILL_BOOST_RESIST`; `22286..22291` adicionada `PARALYZE_RESISTANCE`; `22292..22297` adicionada `STAGGER_RESISTANCE`; `22269..22277` `pvp_damage="65"`; `22347..22358` modificadores Balaur (`GCHIEF_DRAGON`, `DRAKAN`, `LIZARDMAN`, `NAGA`); `22197` `resistchance="10"`.
  - *Pendência transparente registrada em `BARD.md`:* `BA_SONGOFWIND_G1..G7` (`22041..22047`) e `BA_SONGOFWARMTH_G1..G6` (`22157..22162`) possuíam sub-buffs de grupo (`BA_N_SONGOFWIND_ADDEFFECT` / `BA_N_SONGOFWARMTH_ADDEFFECT`) na referência 4.8 que não existem nos PAKs do cliente 5.0 (não importados por `bard_skills_58.py`); nenhum ID fictício foi injetado no servidor para evitar dessincronia com o cliente.

---

## 4. Revisão Adversarial Elephant Goldfish

Três revisores adversariais em contexto isolado (`egm-codebase-details`, `egm-design` e `egm-implementation-readiness`) auditaram o código Java, XSD/XML e os 15 inventários `.md` do `game-server-gameforge`. Todos os Blockers e Majors reais apontados foram corrigidos e revalidados antes da propagação:
- Determinismo de `PHYSICAL_ATTACK` (`CalculationType.DISPLAY`) em `SkillBoosterService` e `StatSynergyFunction` (+ guarda anti-recursão).
- Fechamento de brechas de bypass de cooldown e concorrência em `Player.isSkillDisabled`, `ChainCondition`, `ChainSkills` e `Skill.endCast`.
- Proteção `isDispellable`/`DispelCategoryType.NEVER`, limites de `EFFECTIDRANGE`, propagação de `count` restante e anotações JAXB em `DispelEffect`/`EffectController`.
- Entrega de `AttackStatus.BLOCK`/`RESIST` em `CreatureController`/`Effect` e correção do portador do buff/null-safety em `ProvokerEffect`.
- Correção de `setReserveds` pré-resistência em `MpAtkDrainInstantEffect`/`MpAttackInstantEffect`, divisão inteira `Knowledge / 100f` em `DelayedSpellAttackInstantEffect`, fallback do loop `MotionTime.getTimesFor`, `OneTimeBoostHealEffect` com HoTs castados e `AtomicInteger`, guarda AoE + `PlayerMoveController` em `BlinkAtkEffect`, coordenadas vivas em `DelayedSkillEffect`, e polimento dos inventários `.md` (`ultra_damage_boost` e textos de `BARD.md`).

---

## 5. Propagação Controlada (GameForge -> Remake -> Battle Royale), Builds Java 25 e Paridade SHA-256

A ordem obrigatória (`GameForge` -> `Remake` -> `Battle Royale`) foi seguida estritamente com comparação 3-way (`HEAD GameForge` vs destino) antes de qualquer escrita:

| Fase | Servidor | Estratégia de Propagação | Testes JUnit (Java 25) | Artefato JAR Empacotado e Sincronizado (`Emulador - Produto Final/`) | Paridade SHA-256 (`JAR` + 8 `static_data`) |
| :---: | :--- | :--- | :--- | :--- | :---: |
| **1** | `game-server-gameforge` | Implementação de referência (`51` modificados + `15` novos) | **240 executados, 0 falhas, 0 erros** (4 skipped pré-existentes) | `Emulador - Produto Final/GameServer-GameForge/libs/game-server-LostAcademyGroup.jar` | **9/9 OK** |
| **2** | `game-server-remake` | Comparação 3-way provou `51/51` arquivos base idênticos (`0` conflitos Remake) + `15` novos | **236 executados, 0 falhas, 0 erros** (4 skipped pré-existentes) | `Emulador - Produto Final/GameServer-Remake/libs/game-server-remake-LostAcademyGroup.jar` | **9/9 OK** |
| **3** | `game-server-battleroyale` | Comparação 3-way: `41` base idênticos + `15` novos copiados; `10` arquivos customizados do BR mesclados cirurgicamente (`QuestEngine` mantido ausente em `Skill.java`, `br.combat.DamageCalculator` mantido em `StatFunctions.java`, `static_data.xml/.xsd` e `DataManager`/`StaticData` reduzidos preservados, e `skill_tree.xml` compacto `minLevel=1` preservado apenas removendo as 253 linhas ilegais de Cleric no Chanter / 292 no Priest e repondo a passiva base `6`) | **219 executados, 0 falhas, 0 erros** (`-Dtest=!NpcAttackReplayTest`, 3 skipped pré-existentes, `BrAuditRegressionTest` OK) | `Emulador - Produto Final/GameServer-BattleRoyale/libs/game-server-battleroyale-LostAcademyGroup.jar` | **9/9 OK** |

### Novas Suítes JUnit Adicionadas aos 3 Servidores
- `test/com/aionemu/gameserver/skillengine/CoreSkillEngineAuditTest.java`
- `test/com/aionemu/gameserver/skillengine/WarriorSkillsAuditTest.java`
- `test/com/aionemu/gameserver/skillengine/ScoutSkillsAuditTest.java`
- `test/com/aionemu/gameserver/skillengine/MageSkillsAuditTest.java`
- `test/com/aionemu/gameserver/skillengine/PriestSkillsAuditTest.java`
- `test/com/aionemu/gameserver/skillengine/ClassicNewClassesSkillsAuditTest.java`
- `test/com/aionemu/gameserver/skillengine/BardSkillsAuditTest.java`

---

## 6. Próximos Passos Recomendados (Validação ao Vivo)

1. Subir `GameServer-GameForge` em ambiente de teste com cliente Classic 5.0 conectado e validar em combate PvE/PvP as mecânicas recém-implementadas: `SkillBooster` (`Soul Reaper`), `BlinkAtkEffect` (`Luminess`), `OneTimeBoostHealEffect` cargas finitas (`Cleric`), `CURSE` bloqueio de MP (`Spiritmaster`), `DispelEffect` (`8674` Remove Shock follow-ups / `1463` / `22202`), `ProvokerEffect` (`BLOCK`/`RESIST`) e skills Charge/Harp do `Bard`.
2. Caso desejado no futuro, importar os sub-IDs `BA_N_SONGOFWARMTH_ADDEFFECT` e `BA_N_SONGOFWIND_ADDEFFECT` para os PAKs do cliente 5.0 via `bard_skills_58.py` e então conectá-los como `penalty_skill_id` no servidor.
