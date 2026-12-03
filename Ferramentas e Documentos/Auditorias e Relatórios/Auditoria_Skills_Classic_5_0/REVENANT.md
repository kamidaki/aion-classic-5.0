# Inventário Técnico de Skills — REVENANT (incl. base MONK / THUNDERER) (Aion Classic 5.0)

## A. Identificação da Classe

- **Nome:** REVENANT (incl. base MONK / THUNDERER)
- **Class ID:** `13`
- **Classes de referência no cliente oficial:** `MONK, THUNDERER`
- **Quantidade total de magias (diretas + subskills/procs/penalties):** `248` (`233` diretas + `15` relacionadas)
- **Quantidade de magias passivas:** `14`
- **Quantidade de magias ativas (Active/Toggle/Maintain/Charge/Provoked):** `234`
- **Quantidade de chains:** `70`
- **Quantidade de magias com comportamento Java próprio:** `46`
- **Quantidade de magias corrigidas:** `179`
- **Quantidade de magias que já estavam corretas:** `69`
- **Quantidade de magias que necessitaram de novos comportamentos Java:** `123`

> **Referências relativas:** Fonte oficial extraída em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data/skills/client_skills.xml` (confirmado via engenharia reversa do binário oficial como perfil `BASE` / `g_ServerType=1`); servidor de referência em `Código Fonte - Emulador/game-server-gameforge/`.

- Java/XML: `counter_skill="PARRY RESIST"` + `counter_time=6000`; `2blade` motions; `TH_ElectricStrike`, `MO_Elec`, `TH_ElectricThrow`, `TH_PowerOff`; `DispelEffect.java` + `2565`/`3143` `<dispel>` preenchidos.

---

## B. Inventário Individual das Magias

### [4] Basic Garment (`P_EQUIP_EnhancedCloth_G1`)

1. **Skill ID:** `4`
2. **Nome original:** `P_EQUIP_EnhancedCloth_G1`
3. **Nome apresentado no cliente:** Basic Garment
4. **Descrição original:** Allows you to wear clothing. A skill to be proud of.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Amr_Mastery(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4"`); `skill_tree.xml` (`skillId="4"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [5] Basic Leather Armour Proficiency (`P_EQUIP_EnhancedLeather_G1`)

1. **Skill ID:** `5`
2. **Nome original:** `P_EQUIP_EnhancedLeather_G1`
3. **Nome apresentado no cliente:** Basic Leather Armour Proficiency
4. **Descrição original:** Allows you to wear leather armour.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=5`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Amr_Mastery(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="5"`); `skill_tree.xml` (`skillId="5"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [6] Basic Chain Armour Proficiency (`P_EQUIP_EnhancedChain_G1`)

1. **Skill ID:** `6`
2. **Nome original:** `P_EQUIP_EnhancedChain_G1`
3. **Nome apresentado no cliente:** Basic Chain Armour Proficiency
4. **Descrição original:** Allows you to wear chain armour.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 80 (MONK, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=6`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Amr_Mastery(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="6"`); `skill_tree.xml` (`skillId="6"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [67] Basic Clothing Proficiency (`P_EQUIP_EnhancedRobe_G1`)

1. **Skill ID:** `67`
2. **Nome original:** `P_EQUIP_EnhancedRobe_G1`
3. **Nome apresentado no cliente:** Basic Clothing Proficiency
4. **Descrição original:** Allows you to wear cloth armour.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=67`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Amr_Mastery(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="67"`); `skill_tree.xml` (`skillId="67"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [113] Boost Accuracy I (`P_StatBoostHitAccuracy_G1`)

1. **Skill ID:** `113`
2. **Nome original:** `P_StatBoostHitAccuracy_G1`
3. **Nome apresentado no cliente:** Boost Accuracy I
4. **Descrição original:** Boosts your accuracy.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=74`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(hitAccuracy:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="113"`); `skill_tree.xml` (`skillId="113"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [121] Boost HP I (`P_StatBoostPhysicalDefense_G1`)

1. **Skill ID:** `121`
2. **Nome original:** `P_StatBoostPhysicalDefense_G1`
3. **Nome apresentado no cliente:** Boost HP I
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.RateValue]%% and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=25`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:); e2 StatBoost(HPRegen:4)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="121"`); `skill_tree.xml` (`skillId="121"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1968] Remove Shock I (`ALL_ShockReflect_G1`)

1. **Skill ID:** `1968`
2. **Nome original:** `ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock I
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: stunlike
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=688`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 81 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Evade(0:stunlike, 255:); e2 StatUp(arstunlike:2000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=ALL_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** hit_fx=FC_ALL_ShockReflect.shockreflect.fire; status_fx=FC_ALL_ShockReflect.shockreflect.sts
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1968"`); `skill_tree.xml` (`skillId="1968"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/EvadeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Evade, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 81 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; e2 StatUp arStunLike: 1000 -> 2000 per Classic 5.0 client
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; e2 StatUp arStunLike: 1000 -> 2000 per Classic 5.0 client
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2390] Bolt I (`MO_LightningCut_G1`)

1. **Skill ID:** `2390`
2. **Nome original:** `MO_LightningCut_G1`
3. **Nome apresentado no cliente:** Bolt I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 2 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 3 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 4 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 5 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 6 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 7 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 8 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 9 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=38 delta=1
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2390"`); `skill_tree.xml` (`skillId="2390"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 31 -> 38; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 31 -> 38; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2391] Bolt II (`MO_LightningCut_G2`)

1. **Skill ID:** `2391`
2. **Nome original:** `MO_LightningCut_G2`
3. **Nome apresentado no cliente:** Bolt II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=64 delta=1
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2391"`); `skill_tree.xml` (`skillId="2391"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 53 -> 64; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 53 -> 64; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2392] Bolt III (`MO_LightningCut_G3`)

1. **Skill ID:** `2392`
2. **Nome original:** `MO_LightningCut_G3`
3. **Nome apresentado no cliente:** Bolt III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=101 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2392"`); `skill_tree.xml` (`skillId="2392"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2393] Bolt IV (`MO_LightningCut_G4`)

1. **Skill ID:** `2393`
2. **Nome original:** `MO_LightningCut_G4`
3. **Nome apresentado no cliente:** Bolt IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=167 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2393"`); `skill_tree.xml` (`skillId="2393"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2394] Bolt V (`MO_LightningCut_G5`)

1. **Skill ID:** `2394`
2. **Nome original:** `MO_LightningCut_G5`
3. **Nome apresentado no cliente:** Bolt V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=246 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2394"`); `skill_tree.xml` (`skillId="2394"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2395] Lightning I (`MO_LightningBlow_G1`)

1. **Skill ID:** `2395`
2. **Nome original:** `MO_LightningBlow_G1`
3. **Nome apresentado no cliente:** Lightning I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Bolt → Lightning After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 10 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 3 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 4 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 5 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 6 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 7 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 8 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 9 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=26`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=52 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningBlow.Blow.Fire; hit_fx=FC_MO_LightningBlow.Blow.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2395"`); `skill_tree.xml` (`skillId="2395"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=5000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 44 -> 52; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 44 -> 52; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2396] Lightning II (`MO_LightningBlow_G2`)

1. **Skill ID:** `2396`
2. **Nome original:** `MO_LightningBlow_G2`
3. **Nome apresentado no cliente:** Lightning II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Bolt → Lightning After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=26`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=88 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningBlow.Blow.Fire; hit_fx=FC_MO_LightningBlow.Blow.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2396"`); `skill_tree.xml` (`skillId="2396"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=5000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 74 -> 88; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 74 -> 88; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2397] Lightning III (`MO_LightningBlow_G3`)

1. **Skill ID:** `2397`
2. **Nome original:** `MO_LightningBlow_G3`
3. **Nome apresentado no cliente:** Lightning III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Bolt → Lightning After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=26`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=174 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningBlow.Blow.Fire; hit_fx=FC_MO_LightningBlow.Blow.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2397"`); `skill_tree.xml` (`skillId="2397"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=5000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2398] Lightning IV (`MO_LightningBlow_G4`)

1. **Skill ID:** `2398`
2. **Nome original:** `MO_LightningBlow_G4`
3. **Nome apresentado no cliente:** Lightning IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Bolt → Lightning After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=26`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=222 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningBlow.Blow.Fire; hit_fx=FC_MO_LightningBlow.Blow.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2398"`); `skill_tree.xml` (`skillId="2398"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=5000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2399] Lightning V (`MO_LightningBlow_G5`)

1. **Skill ID:** `2399`
2. **Nome original:** `MO_LightningBlow_G5`
3. **Nome apresentado no cliente:** Lightning V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Bolt → Lightning After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=26`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=321 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningBlow.Blow.Fire; hit_fx=FC_MO_LightningBlow.Blow.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2399"`); `skill_tree.xml` (`skillId="2399"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=5000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2400] Strike I (`MO_LightningStrike_G1`)

1. **Skill ID:** `2400`
2. **Nome original:** `MO_LightningStrike_G1`
3. **Nome apresentado no cliente:** Strike I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] and [%e2.StatDown.StatName2] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. During this time, your [%e0.SO_LightningStrike_G1_Sys.e1.StatUp.StatName] increases by [%e0.SO_LightningStrike_G1_Sys.e1.StatUp.Value]. Deals additional damage when the target is an NPC. Chain Skill Level 3 Lightning – Strike
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 10 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 11 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 12 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 5 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 6 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 7 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 8 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 9 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=27`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=118 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(dodge:50, MagicalResist:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=SO_LightningStrike_G1_Sys
23. **Efeitos visuais:** fire_fx=FC_MO_LightningStrike.Strike.Fire; hit_fx=FC_MO_LightningStrike.Strike.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2400"`); `skill_tree.xml` (`skillId="2400"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 98 -> 118; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 98 -> 118; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2401] Strike II (`MO_LightningStrike_G2`)

1. **Skill ID:** `2401`
2. **Nome original:** `MO_LightningStrike_G2`
3. **Nome apresentado no cliente:** Strike II
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] and [%e2.StatDown.StatName2] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. During this time, your [%e0.SO_LightningStrike_G2_Sys.e1.StatUp.StatName] increases by [%e0.SO_LightningStrike_G2_Sys.e1.StatUp.Value]. Deals additional damage when the target is an NPC. Chain Skill Level 3 Lightning – Strike
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=27`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=231 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(dodge:80, MagicalResist:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=SO_LightningStrike_G2_Sys
23. **Efeitos visuais:** fire_fx=FC_MO_LightningStrike.Strike.Fire; hit_fx=FC_MO_LightningStrike.Strike.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2401"`); `skill_tree.xml` (`skillId="2401"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 192 -> 231; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 192 -> 231; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2402] Strike III (`MO_LightningStrike_G3`)

1. **Skill ID:** `2402`
2. **Nome original:** `MO_LightningStrike_G3`
3. **Nome apresentado no cliente:** Strike III
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] and [%e2.StatDown.StatName2] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. During this time, your [%e0.SO_LightningStrike_G3_Sys.e1.StatUp.StatName] increases by [%e0.SO_LightningStrike_G3_Sys.e1.StatUp.Value]. Deals additional damage when the target is an NPC. Chain Skill Level 3 Lightning – Strike
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=27`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=327 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(dodge:150, MagicalResist:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=SO_LightningStrike_G3_Sys
23. **Efeitos visuais:** fire_fx=FC_MO_LightningStrike.Strike.Fire; hit_fx=FC_MO_LightningStrike.Strike.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2402"`); `skill_tree.xml` (`skillId="2402"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2403] Strike IV (`MO_LightningStrike_G4`)

1. **Skill ID:** `2403`
2. **Nome original:** `MO_LightningStrike_G4`
3. **Nome apresentado no cliente:** Strike IV
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] and [%e2.StatDown.StatName2] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. During this time, your [%e0.SO_LightningStrike_G4_Sys.e1.StatUp.StatName] increases by [%e0.SO_LightningStrike_G4_Sys.e1.StatUp.Value]. Deals additional damage when the target is an NPC. Chain Skill Level 3 Lightning – Strike
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=27`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=376 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(dodge:250, MagicalResist:250)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=SO_LightningStrike_G4_Sys
23. **Efeitos visuais:** fire_fx=FC_MO_LightningStrike.Strike.Fire; hit_fx=FC_MO_LightningStrike.Strike.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2403"`); `skill_tree.xml` (`skillId="2403"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2404] Strike V (`MO_LightningStrike_G5`)

1. **Skill ID:** `2404`
2. **Nome original:** `MO_LightningStrike_G5`
3. **Nome apresentado no cliente:** Strike V
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] and [%e2.StatDown.StatName2] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. During this time, your [%e0.SO_LightningStrike_G5_Sys.e1.StatUp.StatName] increases by [%e0.SO_LightningStrike_G5_Sys.e1.StatUp.Value]. Deals additional damage when the target is an NPC. Chain Skill Level 3 Lightning – Strike
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=27`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=512 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(dodge:300, MagicalResist:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=SO_LightningStrike_G5_Sys
23. **Efeitos visuais:** fire_fx=FC_MO_LightningStrike.Strike.Fire; hit_fx=FC_MO_LightningStrike.Strike.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2404"`); `skill_tree.xml` (`skillId="2404"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2405] Arc Flash I (`MO_LightningSlash_G1`)

1. **Skill ID:** `2405`
2. **Nome original:** `MO_LightningSlash_G1`
3. **Nome apresentado no cliente:** Arc Flash I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 10 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 11 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 12 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 14 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 15 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=177 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2405"`); `skill_tree.xml` (`skillId="2405"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 147 -> 177; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 147 -> 177; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2406] Arc Flash II (`MO_LightningSlash_G2`)

1. **Skill ID:** `2406`
2. **Nome original:** `MO_LightningSlash_G2`
3. **Nome apresentado no cliente:** Arc Flash II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=327 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2406"`); `skill_tree.xml` (`skillId="2406"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 273 -> 327; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 273 -> 327; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2407] Arc Flash III (`MO_LightningSlash_G3`)

1. **Skill ID:** `2407`
2. **Nome original:** `MO_LightningSlash_G3`
3. **Nome apresentado no cliente:** Arc Flash III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=525 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2407"`); `skill_tree.xml` (`skillId="2407"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2408] Arc Flash IV (`MO_LightningSlash_G4`)

1. **Skill ID:** `2408`
2. **Nome original:** `MO_LightningSlash_G4`
3. **Nome apresentado no cliente:** Arc Flash IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=628 delta=4
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2408"`); `skill_tree.xml` (`skillId="2408"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2409] Arc Flash V (`MO_LightningSlash_G5`)

1. **Skill ID:** `2409`
2. **Nome original:** `MO_LightningSlash_G5`
3. **Nome apresentado no cliente:** Arc Flash V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=870 delta=4
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2409"`); `skill_tree.xml` (`skillId="2409"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2410] Primed Strike I (`TH_ShockBlow_G1`)

1. **Skill ID:** `2410`
2. **Nome original:** `TH_ShockBlow_G1`
3. **Nome apresentado no cliente:** Primed Strike I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1 Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=30`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=897 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ShockBlow.G1.fire; hit_fx=FC_TH_ShockBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2410"`); `skill_tree.xml` (`skillId="2410"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2411] Primed Strike II (`TH_ShockBlow_G2`)

1. **Skill ID:** `2411`
2. **Nome original:** `TH_ShockBlow_G2`
3. **Nome apresentado no cliente:** Primed Strike II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1 Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=30`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1201 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ShockBlow.G1.fire; hit_fx=FC_TH_ShockBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2411"`); `skill_tree.xml` (`skillId="2411"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2412] Rev Up I (`TH_RecoverBlow_G1`)

1. **Skill ID:** `2412`
2. **Nome original:** `TH_RecoverBlow_G1`
3. **Nome apresentado no cliente:** Rev Up I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 2 Primed Strike – Rev Up Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainB_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=31`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1191 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainB_1th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverBlow.G1.fire; hit_fx=FC_TH_RecoverBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2412"`); `skill_tree.xml` (`skillId="2412"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2413] Rev Up II (`TH_RecoverBlow_G2`)

1. **Skill ID:** `2413`
2. **Nome original:** `TH_RecoverBlow_G2`
3. **Nome apresentado no cliente:** Rev Up II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 2 Primed Strike – Rev Up Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainB_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=31`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1429 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainB_1th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverBlow.G1.fire; hit_fx=FC_TH_RecoverBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2413"`); `skill_tree.xml` (`skillId="2413"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2414] Plasma Cut I (`TH_ElectricCut_G1`)

1. **Skill ID:** `2414`
2. **Nome original:** `TH_ElectricCut_G1`
3. **Nome apresentado no cliente:** Plasma Cut I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=118 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2414"`); `skill_tree.xml` (`skillId="2414"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 98 -> 118; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 98 -> 118; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2415] Plasma Cut II (`TH_ElectricCut_G2`)

1. **Skill ID:** `2415`
2. **Nome original:** `TH_ElectricCut_G2`
3. **Nome apresentado no cliente:** Plasma Cut II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=231 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2415"`); `skill_tree.xml` (`skillId="2415"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 192 -> 231; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 192 -> 231; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2416] Plasma Cut III (`TH_ElectricCut_G3`)

1. **Skill ID:** `2416`
2. **Nome original:** `TH_ElectricCut_G3`
3. **Nome apresentado no cliente:** Plasma Cut III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=327 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2416"`); `skill_tree.xml` (`skillId="2416"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2417] Plasma Cut IV (`TH_ElectricCut_G4`)

1. **Skill ID:** `2417`
2. **Nome original:** `TH_ElectricCut_G4`
3. **Nome apresentado no cliente:** Plasma Cut IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=376 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2417"`); `skill_tree.xml` (`skillId="2417"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2418] Plasma Cut V (`TH_ElectricCut_G5`)

1. **Skill ID:** `2418`
2. **Nome original:** `TH_ElectricCut_G5`
3. **Nome apresentado no cliente:** Plasma Cut V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=512 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2418"`); `skill_tree.xml` (`skillId="2418"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2419] Impulse I (`TH_ElectricBlow_G1`)

1. **Skill ID:** `2419`
2. **Nome original:** `TH_ElectricBlow_G1`
3. **Nome apresentado no cliente:** Impulse I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=118 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2419"`); `skill_tree.xml` (`skillId="2419"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 98 -> 118; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 98 -> 118; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2420] Impulse II (`TH_ElectricBlow_G2`)

1. **Skill ID:** `2420`
2. **Nome original:** `TH_ElectricBlow_G2`
3. **Nome apresentado no cliente:** Impulse II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=231 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2420"`); `skill_tree.xml` (`skillId="2420"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 192 -> 231; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; value: 192 -> 231; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2421] Impulse III (`TH_ElectricBlow_G3`)

1. **Skill ID:** `2421`
2. **Nome original:** `TH_ElectricBlow_G3`
3. **Nome apresentado no cliente:** Impulse III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=327 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2421"`); `skill_tree.xml` (`skillId="2421"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2422] Impulse IV (`TH_ElectricBlow_G4`)

1. **Skill ID:** `2422`
2. **Nome original:** `TH_ElectricBlow_G4`
3. **Nome apresentado no cliente:** Impulse IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=376 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2422"`); `skill_tree.xml` (`skillId="2422"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2423] Impulse V (`TH_ElectricBlow_G5`)

1. **Skill ID:** `2423`
2. **Nome original:** `TH_ElectricBlow_G5`
3. **Nome apresentado no cliente:** Impulse V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=512 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2423"`); `skill_tree.xml` (`skillId="2423"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2424] Volt I (`TH_ElectricStrike_G1`)

1. **Skill ID:** `2424`
2. **Nome original:** `TH_ElectricStrike_G1`
3. **Nome apresentado no cliente:** Volt I
4. **Descrição original:** Deals wind damage to 4 targets in front of you. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 3 Impulse – Volt
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=34`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=621 delta=5 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_3th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_2th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricStrike.G01.Fire; hit_fx=FC_TH_ElectricStrike.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2424"`); `skill_tree.xml` (`skillId="2424"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=10000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=621, delta=5, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=621, delta=5, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2425] Volt II (`TH_ElectricStrike_G2`)

1. **Skill ID:** `2425`
2. **Nome original:** `TH_ElectricStrike_G2`
3. **Nome apresentado no cliente:** Volt II
4. **Descrição original:** Deals wind damage to 4 targets in front of you. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 3 Impulse – Volt
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=34`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1188 delta=5 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_3th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_2th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricStrike.G01.Fire; hit_fx=FC_TH_ElectricStrike.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2425"`); `skill_tree.xml` (`skillId="2425"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=10000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=1188, delta=5, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=1188, delta=5, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2426] Volt III (`TH_ElectricStrike_G3`)

1. **Skill ID:** `2426`
2. **Nome original:** `TH_ElectricStrike_G3`
3. **Nome apresentado no cliente:** Volt III
4. **Descrição original:** Deals wind damage to 4 targets in front of you. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 3 Impulse – Volt
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=34`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1836 delta=10 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_3th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_2th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricStrike.G01.Fire; hit_fx=FC_TH_ElectricStrike.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2426"`); `skill_tree.xml` (`skillId="2426"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=10000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=1836, delta=10, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=1836, delta=10, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2427] Volt IV (`TH_ElectricStrike_G4`)

1. **Skill ID:** `2427`
2. **Nome original:** `TH_ElectricStrike_G4`
3. **Nome apresentado no cliente:** Volt IV
4. **Descrição original:** Deals wind damage to 4 targets in front of you. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 3 Impulse – Volt
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=34`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2754 delta=10 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_3th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_2th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricStrike.G01.Fire; hit_fx=FC_TH_ElectricStrike.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2427"`); `skill_tree.xml` (`skillId="2427"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=10000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=2754, delta=10, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; e1: changed spellatkdraininstant -> spellatkinstant (val=2754, delta=10, accmod2=1000); Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2428] Thunderstrike I (`TH_LightningStorm_G1`)

1. **Skill ID:** `2428`
2. **Nome original:** `TH_LightningStorm_G1`
3. **Nome apresentado no cliente:** Thunderstrike I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 enemies in front of you. Multicast 3 times. Charges 10 Ion Flux. Chain Skill Level 1. Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=18`)
13. **Motion time:** motion=SlashATK2 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=558 delta=4
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainD_1th (time=3000ms, prob=100%, alter=True, self=3); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_LightningStorm.G1.fire; hit_fx=FC_TH_LightningStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=SlashATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_SlashAtk_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2428"`); `skill_tree.xml` (`skillId="2428"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2429] Thunderstrike II (`TH_LightningStorm_G2`)

1. **Skill ID:** `2429`
2. **Nome original:** `TH_LightningStorm_G2`
3. **Nome apresentado no cliente:** Thunderstrike II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 enemies in front of you. Multicast 3 times. Charges 10 Ion Flux. Chain Skill Level 1. Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=18`)
13. **Motion time:** motion=SlashATK2 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=748 delta=4
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainD_1th (time=3000ms, prob=100%, alter=True, self=3); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_LightningStorm.G1.fire; hit_fx=FC_TH_LightningStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=SlashATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_SlashAtk_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2429"`); `skill_tree.xml` (`skillId="2429"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2430] Thunderstrike III (`TH_LightningStorm_G3`)

1. **Skill ID:** `2430`
2. **Nome original:** `TH_LightningStorm_G3`
3. **Nome apresentado no cliente:** Thunderstrike III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 enemies in front of you. Multicast 3 times. Charges 10 Ion Flux. Chain Skill Level 1. Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=18`)
13. **Motion time:** motion=SlashATK2 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1001 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainD_1th (time=3000ms, prob=100%, alter=True, self=3); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_LightningStorm.G1.fire; hit_fx=FC_TH_LightningStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=SlashATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_SlashAtk_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2430"`); `skill_tree.xml` (`skillId="2430"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2431] Thundertide I (`TH_LightningShock_G1`)

1. **Skill ID:** `2431`
2. **Nome original:** `TH_LightningShock_G1`
3. **Nome apresentado no cliente:** Thundertide I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 targets in front of you and knocks them back for 4 seconds. Consumes 10 Ion Flux. Chain Skill Level 2 Thunderstrike – Thundertide Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainD_1th (count=3)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `80000 ms` (`delay_id=19`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=669 delta=4
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainD_2th (time=3000ms, prob=100%, alter=True, self=1); pre=TH_ChainD_1th (precount=3)
23. **Efeitos visuais:** fire_fx=FC_TH_LightningShock.G1.fire; hit_fx=FC_TH_LightningShock.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2431"`); `skill_tree.xml` (`skillId="2431"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=80000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2432] Thundertide II (`TH_LightningShock_G2`)

1. **Skill ID:** `2432`
2. **Nome original:** `TH_LightningShock_G2`
3. **Nome apresentado no cliente:** Thundertide II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 targets in front of you and knocks them back for 4 seconds. Consumes 10 Ion Flux. Chain Skill Level 2 Thunderstrike – Thundertide Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainD_1th (count=3)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `80000 ms` (`delay_id=19`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=897 delta=4
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainD_2th (time=3000ms, prob=100%, alter=True, self=1); pre=TH_ChainD_1th (precount=3)
23. **Efeitos visuais:** fire_fx=FC_TH_LightningShock.G1.fire; hit_fx=FC_TH_LightningShock.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2432"`); `skill_tree.xml` (`skillId="2432"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=80000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2433] Thundertide III (`TH_LightningShock_G3`)

1. **Skill ID:** `2433`
2. **Nome original:** `TH_LightningShock_G3`
3. **Nome apresentado no cliente:** Thundertide III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 targets in front of you and knocks them back for 4 seconds. Consumes 10 Ion Flux. Chain Skill Level 2 Thunderstrike – Thundertide Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainD_1th (count=3)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `80000 ms` (`delay_id=19`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1201 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainD_2th (time=3000ms, prob=100%, alter=True, self=1); pre=TH_ChainD_1th (precount=3)
23. **Efeitos visuais:** fire_fx=FC_TH_LightningShock.G1.fire; hit_fx=FC_TH_LightningShock.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2433"`); `skill_tree.xml` (`skillId="2433"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=80000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2434] Stormbreak I (`TH_ThunderBlow_G1`)

1. **Skill ID:** `2434`
2. **Nome original:** `TH_ThunderBlow_G1`
3. **Nome apresentado no cliente:** Stormbreak I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to enemies within 20m and max. 4 enemies within 5m. Consumes 10 Ion Flux. Chain Skill Level 2 Remove Shock – Stormbreak
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=5m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=728`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=962 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_Chain_2th_1 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderBlow.G1.fire; hit_fx=FC_TH_ThunderBlow.G1.hit; ammo_fx=FC_TH_ThunderBlow.G1.ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2434"`); `skill_tree.xml` (`skillId="2434"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2435] Shock Therapy I (`TH_LightningRecover_G1`)

1. **Skill ID:** `2435`
2. **Nome original:** `TH_LightningRecover_G1`
3. **Nome apresentado no cliente:** Shock Therapy I
4. **Descrição original:** Charges your Ion Flux by 30 after successfully parrying. Chain Skill Level 2 Remove Shock – Recharge Flashbolt
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SPHeal_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=729`)
13. **Motion time:** motion=THBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Dispel(0:119682, 255:)
18. **Efeitos secundários:** e1 SPHeal_Instant(r1=0, r2=30, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=WFK_ChainG_2th_2 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1)
23. **Efeitos visuais:** fire_fx=FC_TH_LightningRecover.G1.fire; hit_fx=FC_TH_LightningRecover.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2435"`); `skill_tree.xml` (`skillId="2435"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SPHeal_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** penalty_skill_id: removed unofficial 8762 per Classic 5.0 client
30. **Correções realizadas:** penalty_skill_id: removed unofficial 8762 per Classic 5.0 client
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2436] Ion Storm I (`MO_Elec_G1`)

1. **Skill ID:** `2436`
2. **Nome original:** `MO_Elec_G1`
3. **Nome apresentado no cliente:** Ion Storm I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 11 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 12 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 14 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 15 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=35`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=363 delta=6
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_Elec.G1.fire; hit_fx=FC_MO_Elec.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2436"`); `skill_tree.xml` (`skillId="2436"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 202 -> 363; delta: 5 -> 6; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 202 -> 363; delta: 5 -> 6; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2437] Ion Storm II (`MO_Elec_G2`)

1. **Skill ID:** `2437`
2. **Nome original:** `MO_Elec_G2`
3. **Nome apresentado no cliente:** Ion Storm II
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=35`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=435 delta=6
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_Elec.G1.fire; hit_fx=FC_MO_Elec.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2437"`); `skill_tree.xml` (`skillId="2437"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 242 -> 435; delta: 5 -> 6; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 242 -> 435; delta: 5 -> 6; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2438] Ion Storm III (`MO_Elec_G3`)

1. **Skill ID:** `2438`
2. **Nome original:** `MO_Elec_G3`
3. **Nome apresentado no cliente:** Ion Storm III
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=35`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=783 delta=7
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_Elec.G1.fire; hit_fx=FC_MO_Elec.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2438"`); `skill_tree.xml` (`skillId="2438"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 435 -> 783; delta: 6 -> 7; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 435 -> 783; delta: 6 -> 7; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2439] Ion Storm IV (`MO_Elec_G4`)

1. **Skill ID:** `2439`
2. **Nome original:** `MO_Elec_G4`
3. **Nome apresentado no cliente:** Ion Storm IV
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=35`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=939 delta=7
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_Elec.G1.fire; hit_fx=FC_MO_Elec.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2439"`); `skill_tree.xml` (`skillId="2439"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 522 -> 939; delta: 6 -> 7; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 522 -> 939; delta: 6 -> 7; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2440] Ion Storm V (`MO_Elec_G5`)

1. **Skill ID:** `2440`
2. **Nome original:** `MO_Elec_G5`
3. **Nome apresentado no cliente:** Ion Storm V
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=35`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1128 delta=8
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_Elec.G1.fire; hit_fx=FC_MO_Elec.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2440"`); `skill_tree.xml` (`skillId="2440"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 627 -> 1128; delta: 7 -> 8; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; effects: added missing e2 StatDown PHYSICAL_DEFENSE -500 (10s); value: 627 -> 1128; delta: 7 -> 8; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2441] Law of Resistance I (`TH_ElectricBind_G1`)

1. **Skill ID:** `2441`
2. **Nome original:** `TH_ElectricBind_G1`
3. **Nome apresentado no cliente:** Law of Resistance I
4. **Descrição original:** Deals wind damage to a target within 9m and up to 3 enemies within 7m of them and binds them in Aether’s Hold for 5 seconds. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=3, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=20`)
13. **Motion time:** motion=OpenElectric (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1223 delta=8 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricBind.Bind.Cast; fire_fx=FC_TH_Electric.Bind.fire; hit_fx=FC_TH_ElectricBind.Bind.hit; status_fx=FC_TH_ElectricBind.Bind.sts
24. **Animações e efeitos sonoros:** motion=OpenElectric; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecCut1_Stab_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2441"`); `skill_tree.xml` (`skillId="2441"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 815 -> 1223; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 815 -> 1223; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2442] Law of Resistance II (`TH_ElectricBind_G2`)

1. **Skill ID:** `2442`
2. **Nome original:** `TH_ElectricBind_G2`
3. **Nome apresentado no cliente:** Law of Resistance II
4. **Descrição original:** Deals wind damage to a target within 9m and up to 4 enemies within 7m of them and binds them in Aether’s Hold for 5 seconds. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=20`)
13. **Motion time:** motion=OpenElectric (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1560 delta=11 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricBind.Bind.Cast; fire_fx=FC_TH_Electric.Bind.fire; hit_fx=FC_TH_ElectricBind.Bind.hit; status_fx=FC_TH_ElectricBind.Bind.sts
24. **Animações e efeitos sonoros:** motion=OpenElectric; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecCut1_Stab_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2442"`); `skill_tree.xml` (`skillId="2442"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 1040 -> 1560; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 1040 -> 1560; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2443] Law of Resistance III (`TH_ElectricBind_G3`)

1. **Skill ID:** `2443`
2. **Nome original:** `TH_ElectricBind_G3`
3. **Nome apresentado no cliente:** Law of Resistance III
4. **Descrição original:** Deals wind damage to a target within 9m and up to 5 enemies within 7m of them and binds them in Aether’s Hold for 5 seconds. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=20`)
13. **Motion time:** motion=OpenElectric (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2030 delta=17 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricBind.Bind.Cast; fire_fx=FC_TH_Electric.Bind.fire; hit_fx=FC_TH_ElectricBind.Bind.hit; status_fx=FC_TH_ElectricBind.Bind.sts
24. **Animações e efeitos sonoros:** motion=OpenElectric; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecCut1_Stab_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2443"`); `skill_tree.xml` (`skillId="2443"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 1353 -> 2030; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 1353 -> 2030; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2444] Overcharge I (`TH_ElectricDrop_G1`)

1. **Skill ID:** `2444`
2. **Nome original:** `TH_ElectricDrop_G1`
3. **Nome apresentado no cliente:** Overcharge I
4. **Descrição original:** Inflicts wind damage to an enemy with Aether’s Hold within 9m and up to 8 enemies within 7m of them, and causes them to fall to the ground. Targets not affected by Aether’s Hold are hit with magical damage. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; TargetStatus: OpenAerial, OpenAerialTH
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=22`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=815 delta=8 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=True, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_TH_ElectricDrop.Drop.Fire; hit_fx=FC_TH_ElectricDrop.Drop.Hit
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2444"`); `skill_tree.xml` (`skillId="2444"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 10 -> 20
30. **Correções realizadas:** value: 10 -> 20
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2445] Overcharge II (`TH_ElectricDrop_G2`)

1. **Skill ID:** `2445`
2. **Nome original:** `TH_ElectricDrop_G2`
3. **Nome apresentado no cliente:** Overcharge II
4. **Descrição original:** Inflicts wind damage to an enemy with Aether’s Hold within 9m and up to 8 enemies within 7m of them, and causes them to fall to the ground. Targets not affected by Aether’s Hold are hit with magical damage. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; TargetStatus: OpenAerial, OpenAerialTH
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=22`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1040 delta=11 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=True, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_TH_ElectricDrop.Drop.Fire; hit_fx=FC_TH_ElectricDrop.Drop.Hit
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2445"`); `skill_tree.xml` (`skillId="2445"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 10 -> 20
30. **Correções realizadas:** value: 10 -> 20
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2446] Overcharge III (`TH_ElectricDrop_G3`)

1. **Skill ID:** `2446`
2. **Nome original:** `TH_ElectricDrop_G3`
3. **Nome apresentado no cliente:** Overcharge III
4. **Descrição original:** Inflicts wind damage to an enemy with Aether’s Hold within 9m and up to 8 enemies within 7m of them, and causes them to fall to the ground. Targets not affected by Aether’s Hold are hit with magical damage. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; TargetStatus: OpenAerial, OpenAerialTH
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=22`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1353 delta=17 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=True, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_TH_ElectricDrop.Drop.Fire; hit_fx=FC_TH_ElectricDrop.Drop.Hit
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2446"`); `skill_tree.xml` (`skillId="2446"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 10 -> 20
30. **Correções realizadas:** value: 10 -> 20
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2447] Blast Radius I (`TH_LightningThrust_G1`)

1. **Skill ID:** `2447`
2. **Nome original:** `TH_LightningThrust_G1`
3. **Nome apresentado no cliente:** Blast Radius I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=36`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1057 delta=5
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningThrust.G01.Fire; hit_fx=FC_TH_LightningThrust.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2447"`); `skill_tree.xml` (`skillId="2447"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 705 -> 1057; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 705 -> 1057; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2448] Blast Radius II (`TH_LightningThrust_G2`)

1. **Skill ID:** `2448`
2. **Nome original:** `TH_LightningThrust_G2`
3. **Nome apresentado no cliente:** Blast Radius II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=36`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1173 delta=7
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningThrust.G01.Fire; hit_fx=FC_TH_LightningThrust.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2448"`); `skill_tree.xml` (`skillId="2448"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 782 -> 1173; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 782 -> 1173; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2449] Blast Radius III (`TH_LightningThrust_G3`)

1. **Skill ID:** `2449`
2. **Nome original:** `TH_LightningThrust_G3`
3. **Nome apresentado no cliente:** Blast Radius III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=36`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1492 delta=10
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningThrust.G01.Fire; hit_fx=FC_TH_LightningThrust.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2449"`); `skill_tree.xml` (`skillId="2449"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 995 -> 1492; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 995 -> 1492; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2450] Lightning Strike I (`TH_ElectricThrow_G1`)

1. **Skill ID:** `2450`
2. **Nome original:** `TH_ElectricThrow_G1`
3. **Nome apresentado no cliente:** Lightning Strike I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, blinding and silencing them for [%e2.Blind.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Blind, e3=Silence.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=37`)
13. **Motion time:** motion=GroundSlash (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=621 delta=10
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Blind(:90); e3 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms; e3: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100; e3: noresist=False, elem=earth, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricThrow.G1.fire; hit_fx=FC_TH_ElectricThrow.G1.hit
24. **Animações e efeitos sonoros:** motion=GroundSlash; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2450"`); `skill_tree.xml` (`skillId="2450"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Blind, e3=Silence conforme cliente 5.0 (cast=0ms, cd=40000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: added missing e3 Silence (8s, basiclvl=80, accmod2=2000); duration2: 10000 -> 8000
30. **Correções realizadas:** effects: added missing e3 Silence (8s, basiclvl=80, accmod2=2000); duration2: 10000 -> 8000
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2451] Lightning Strike II (`TH_ElectricThrow_G2`)

1. **Skill ID:** `2451`
2. **Nome original:** `TH_ElectricThrow_G2`
3. **Nome apresentado no cliente:** Lightning Strike II
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, blinding and silencing them for [%e2.Blind.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Blind, e3=Silence.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=37`)
13. **Motion time:** motion=GroundSlash (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=655 delta=10
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Blind(:90); e3 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms; e3: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100; e3: noresist=False, elem=earth, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricThrow.G1.fire; hit_fx=FC_TH_ElectricThrow.G1.hit
24. **Animações e efeitos sonoros:** motion=GroundSlash; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2451"`); `skill_tree.xml` (`skillId="2451"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Blind, e3=Silence conforme cliente 5.0 (cast=0ms, cd=40000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: added missing e3 Silence (8s, basiclvl=80, accmod2=2000); duration2: 10000 -> 8000
30. **Correções realizadas:** effects: added missing e3 Silence (8s, basiclvl=80, accmod2=2000); duration2: 10000 -> 8000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2452] Primal Cadence I (`TH_ElectricShock_G1`)

1. **Skill ID:** `2452`
2. **Nome original:** `TH_ElectricShock_G1`
3. **Nome apresentado no cliente:** Primal Cadence I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `500 ms`
12. **Cooldown:** `20000 ms` (`delay_id=38`)
13. **Motion time:** motion=ElecCharge (instant=False, speed=100); min=0.8s / max=0.8s / anim=2.0s (100 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1929 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricShock.G1.cast; fire_fx=FC_TH_ElectricShock.G1.fire; hit_fx=FC_TH_ElectricShock.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCharge; voice=N/A; sounds=vattack3, walk
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2452"`); `skill_tree.xml` (`skillId="2452"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=500ms, cd=20000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 41 -> 1929; delta: 2 -> 6; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 41 -> 1929; delta: 2 -> 6; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2453] Primal Cadence II (`TH_ElectricShock_G2`)

1. **Skill ID:** `2453`
2. **Nome original:** `TH_ElectricShock_G2`
3. **Nome apresentado no cliente:** Primal Cadence II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `500 ms`
12. **Cooldown:** `20000 ms` (`delay_id=38`)
13. **Motion time:** motion=ElecCharge (instant=False, speed=100); min=0.8s / max=0.8s / anim=2.0s (100 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2019 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricShock.G1.cast; fire_fx=FC_TH_ElectricShock.G1.fire; hit_fx=FC_TH_ElectricShock.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCharge; voice=N/A; sounds=vattack3, walk
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2453"`); `skill_tree.xml` (`skillId="2453"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=500ms, cd=20000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 60 -> 2019; delta: 3 -> 6; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 60 -> 2019; delta: 3 -> 6; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2454] Primal Cadence III (`TH_ElectricShock_G3`)

1. **Skill ID:** `2454`
2. **Nome original:** `TH_ElectricShock_G3`
3. **Nome apresentado no cliente:** Primal Cadence III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `500 ms`
12. **Cooldown:** `20000 ms` (`delay_id=38`)
13. **Motion time:** motion=ElecCharge (instant=False, speed=100); min=0.8s / max=0.8s / anim=2.0s (100 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2122 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricShock.G1.cast; fire_fx=FC_TH_ElectricShock.G1.fire; hit_fx=FC_TH_ElectricShock.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCharge; voice=N/A; sounds=vattack3, walk
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2454"`); `skill_tree.xml` (`skillId="2454"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=500ms, cd=20000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 99 -> 2122; delta: 4 -> 6; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 99 -> 2122; delta: 4 -> 6; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2455] Lightning Blast I (`TH_ElecFire_G1`)

1. **Skill ID:** `2455`
2. **Nome original:** `TH_ElecFire_G1`
3. **Nome apresentado no cliente:** Lightning Blast I
4. **Descrição original:** Deals wind damage to a target within 20m and up to 4 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=7m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=39`)
13. **Motion time:** motion=PointShock (instant=True, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4034 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecFire.G01.Fire; hit_fx=FC_TH_ElecFire.G01.Hit; pre_fx=FC_TH_ElecFire.G01.Pre
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2455"`); `skill_tree.xml` (`skillId="2455"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 2689 -> 4034; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 2689 -> 4034; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2456] Lightning Blast II (`TH_ElecFire_G2`)

1. **Skill ID:** `2456`
2. **Nome original:** `TH_ElecFire_G2`
3. **Nome apresentado no cliente:** Lightning Blast II
4. **Descrição original:** Deals wind damage to a target within 20m and up to 4 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=7m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=39`)
13. **Motion time:** motion=PointShock (instant=True, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4442 delta=25 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecFire.G01.Fire; hit_fx=FC_TH_ElecFire.G01.Hit; pre_fx=FC_TH_ElecFire.G01.Pre
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2456"`); `skill_tree.xml` (`skillId="2456"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 2961 -> 4442; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 2961 -> 4442; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2457] Electric Shock I (`TH_ElecStorm_G1`)

1. **Skill ID:** `2457`
2. **Nome original:** `TH_ElecStorm_G1`
3. **Nome apresentado no cliente:** Electric Shock I
4. **Descrição original:** Deals wind damage to a target within 20m and up to 8 enemies within 7m of them, and reduces their movement speed. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=40`)
13. **Motion time:** motion=PointShock (instant=True, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=9300 delta=30 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=False, elem=Water, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecStorm.G01.Fire; hit_fx=FC_TH_ElecStorm.G01.Hit; ammo_fx=FC_MO_Electric.TH_Storm.ammo
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2457"`); `skill_tree.xml` (`skillId="2457"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 30 -> 10; value: 6200 -> 9300; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 30 -> 10; value: 6200 -> 9300; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2458] Thunder’s Lament I (`TH_CryingThunder_G1`)

1. **Skill ID:** `2458`
2. **Nome original:** `TH_CryingThunder_G1`
3. **Nome apresentado no cliente:** Thunder’s Lament I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=41`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=756 delta=2
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_CryingThunder.G1.fire; hit_fx=FC_TH_CryingThunder.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2458"`); `skill_tree.xml` (`skillId="2458"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 504 -> 756; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 504 -> 756; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2459] Thunder’s Lament II (`TH_CryingThunder_G2`)

1. **Skill ID:** `2459`
2. **Nome original:** `TH_CryingThunder_G2`
3. **Nome apresentado no cliente:** Thunder’s Lament II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=41`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1276 delta=3
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_CryingThunder.G1.fire; hit_fx=FC_TH_CryingThunder.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2459"`); `skill_tree.xml` (`skillId="2459"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 851 -> 1276; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 851 -> 1276; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2460] Thunder’s Lament III (`TH_CryingThunder_G3`)

1. **Skill ID:** `2460`
2. **Nome original:** `TH_CryingThunder_G3`
3. **Nome apresentado no cliente:** Thunder’s Lament III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=41`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1661 delta=4
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_CryingThunder.G1.fire; hit_fx=FC_TH_CryingThunder.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2460"`); `skill_tree.xml` (`skillId="2460"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 1107 -> 1661; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 1107 -> 1661; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2461] Thunder’s Lament IV (`TH_CryingThunder_G4`)

1. **Skill ID:** `2461`
2. **Nome original:** `TH_CryingThunder_G4`
3. **Nome apresentado no cliente:** Thunder’s Lament IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=41`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2325 delta=5
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_CryingThunder.G1.fire; hit_fx=FC_TH_CryingThunder.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2461"`); `skill_tree.xml` (`skillId="2461"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 1550 -> 2325; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; value: 1550 -> 2325; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2462] Split Thunder I (`TH_BrokenThunder_G1`)

1. **Skill ID:** `2462`
2. **Nome original:** `TH_BrokenThunder_G1`
3. **Nome apresentado no cliente:** Split Thunder I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to enemies within 9m and max. 4 enemies within 5m. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=5m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=42`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1191 delta=20
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_BrokenThunder.G1.fire; hit_fx=FC_TH_BrokenThunder.G1.hit; pre_fx=FC_TH_BrokenThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2462"`); `skill_tree.xml` (`skillId="2462"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2463] Split Thunder II (`TH_BrokenThunder_G2`)

1. **Skill ID:** `2463`
2. **Nome original:** `TH_BrokenThunder_G2`
3. **Nome apresentado no cliente:** Split Thunder II
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to enemies within 9m and max. 4 enemies within 5m. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=5m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=42`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1429 delta=20
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_BrokenThunder.G1.fire; hit_fx=FC_TH_BrokenThunder.G1.hit; pre_fx=FC_TH_BrokenThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2463"`); `skill_tree.xml` (`skillId="2463"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2464] Thunder Ray I (`TH_Thunderbolt_G1`)

1. **Skill ID:** `2464`
2. **Nome original:** `TH_Thunderbolt_G1`
3. **Nome apresentado no cliente:** Thunder Ray I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and reduces their attack speed for 4 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Slow.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=44`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=349 delta=4
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Thunderbolt.G1.fire; hit_fx=FC_TH_Thunderbolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2464"`); `skill_tree.xml` (`skillId="2464"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Slow conforme cliente 5.0 (cast=0ms, cd=18000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2465] Thunder Ray II (`TH_Thunderbolt_G2`)

1. **Skill ID:** `2465`
2. **Nome original:** `TH_Thunderbolt_G2`
3. **Nome apresentado no cliente:** Thunder Ray II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and reduces their attack speed for 4 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Slow.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=44`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=467 delta=7
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Thunderbolt.G1.fire; hit_fx=FC_TH_Thunderbolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2465"`); `skill_tree.xml` (`skillId="2465"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Slow conforme cliente 5.0 (cast=0ms, cd=18000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2466] Thunder Ray III (`TH_Thunderbolt_G3`)

1. **Skill ID:** `2466`
2. **Nome original:** `TH_Thunderbolt_G3`
3. **Nome apresentado no cliente:** Thunder Ray III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and reduces their attack speed for 4 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Slow.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=44`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=626 delta=8
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Thunderbolt.G1.fire; hit_fx=FC_TH_Thunderbolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2466"`); `skill_tree.xml` (`skillId="2466"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Slow conforme cliente 5.0 (cast=0ms, cd=18000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2467] Plasma Discharge I (`TH_LightningBolt_G1`)

1. **Skill ID:** `2467`
2. **Nome original:** `TH_LightningBolt_G1`
3. **Nome apresentado no cliente:** Plasma Discharge I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=45`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=143 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningBolt.G1.fire; hit_fx=FC_TH_LightningBolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2467"`); `skill_tree.xml` (`skillId="2467"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2468] Plasma Discharge II (`TH_LightningBolt_G2`)

1. **Skill ID:** `2468`
2. **Nome original:** `TH_LightningBolt_G2`
3. **Nome apresentado no cliente:** Plasma Discharge II
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=45`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=170 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningBolt.G1.fire; hit_fx=FC_TH_LightningBolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2468"`); `skill_tree.xml` (`skillId="2468"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2469] Plasma Discharge III (`TH_LightningBolt_G3`)

1. **Skill ID:** `2469`
2. **Nome original:** `TH_LightningBolt_G3`
3. **Nome apresentado no cliente:** Plasma Discharge III
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=45`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=200 delta=3
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningBolt.G1.fire; hit_fx=FC_TH_LightningBolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2469"`); `skill_tree.xml` (`skillId="2469"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2470] Plasma Discharge IV (`TH_LightningBolt_G4`)

1. **Skill ID:** `2470`
2. **Nome original:** `TH_LightningBolt_G4`
3. **Nome apresentado no cliente:** Plasma Discharge IV
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=45`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=213 delta=3
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningBolt.G1.fire; hit_fx=FC_TH_LightningBolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2470"`); `skill_tree.xml` (`skillId="2470"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2471] Plasma Discharge V (`TH_LightningBolt_G5`)

1. **Skill ID:** `2471`
2. **Nome original:** `TH_LightningBolt_G5`
3. **Nome apresentado no cliente:** Plasma Discharge V
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=45`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=263 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningBolt.G1.fire; hit_fx=FC_TH_LightningBolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2471"`); `skill_tree.xml` (`skillId="2471"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2472] Loaded Slash I (`TH_RecoverSlash_G1`)

1. **Skill ID:** `2472`
2. **Nome original:** `TH_RecoverSlash_G1`
3. **Nome apresentado no cliente:** Loaded Slash I
4. **Descrição original:** Inflicts [%e1.SkillATKDrain_Instant.MinDamage]–[%e1.SkillATKDrain_Instant.MaxDamage] physical damage on the target and absorbs [%e1.SkillATKDrain_Instant.HPHeal]%% of the damage as HP. Deals additional damage when the target is an NPC. Charges 30 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=730`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATKDrain_Instant: base=569 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=100, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=EX_SP_Recover_30
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverSlash.G1.fire; hit_fx=FC_TH_RecoverSlash.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2472"`); `skill_tree.xml` (`skillId="2472"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2473] Heavenly Judgement I (`TH_Judgement_G1`)

1. **Skill ID:** `2473`
2. **Nome original:** `TH_Judgement_G1`
3. **Nome apresentado no cliente:** Heavenly Judgement I
4. **Descrição original:** Deals wind damage to a target within 20m and up to 6 enemies within 5m of them and knocks them back. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=46`)
13. **Motion time:** motion=PointShock (instant=False, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3666 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Judgement.Jude.Fire; hit_fx=FC_TH_Judgement.Jude.Hit
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2473"`); `skill_tree.xml` (`skillId="2473"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 2444 -> 3666; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 2444 -> 3666; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2474] Heavenly Judgement II (`TH_Judgement_G2`)

1. **Skill ID:** `2474`
2. **Nome original:** `TH_Judgement_G2`
3. **Nome apresentado no cliente:** Heavenly Judgement II
4. **Descrição original:** Deals wind damage to a target within 20m and up to 6 enemies within 5m of them and knocks them back. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=46`)
13. **Motion time:** motion=PointShock (instant=False, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4038 delta=25 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Judgement.Jude.Fire; hit_fx=FC_TH_Judgement.Jude.Hit
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2474"`); `skill_tree.xml` (`skillId="2474"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; weapon: None -> CHAINBLADE; value: None -> 20; value: 2692 -> 4038; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; weapon: None -> CHAINBLADE; value: None -> 20; value: 2692 -> 4038; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2475] Amped Armour I (`TH_ElectricBody_G1`)

1. **Skill ID:** `2475`
2. **Nome original:** `TH_ElectricBody_G1`
3. **Nome apresentado no cliente:** Amped Armour I
4. **Descrição original:** [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=23`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arSnare:500, arRoot:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBody.G01.Fire; hit_fx=FC_TH_ElectricBody.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2475"`); `skill_tree.xml` (`skillId="2475"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2476] Charge Ion Flux I (`TH_LightningCharge_G1`)

1. **Skill ID:** `2476`
2. **Nome original:** `TH_LightningCharge_G1`
3. **Nome apresentado no cliente:** Charge Ion Flux I
4. **Descrição original:** Charges 60 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=731`)
13. **Motion time:** motion=THBurst (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SPHeal_Instant(r1=0, r2=60, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningCharge.G1.fire; hit_fx=FC_TH_LightningCharge.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2476"`); `skill_tree.xml` (`skillId="2476"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2477] Superconductor I (`TH_ElectricPower_G1`)

1. **Skill ID:** `2477`
2. **Nome original:** `TH_ElectricPower_G1`
3. **Nome apresentado no cliente:** Superconductor I
4. **Descrição original:** Removes all movement-impairing debuffs.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300000 ms` (`delay_id=73`)
13. **Motion time:** motion=THAreafire (instant=True, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Dispel(0:20007, 255:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricPower.G1.fire; hit_fx=FC_TH_ElectricPower.G1.hit
24. **Animações e efeitos sonoros:** motion=THAreafire; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2477"`); `skill_tree.xml` (`skillId="2477"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Dispel conforme cliente 5.0 (cast=0ms, cd=300000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2478] Capacitor I (`MO_ElectricParry_G1`)

1. **Skill ID:** `2478`
2. **Nome original:** `MO_ElectricParry_G1`
3. **Nome apresentado no cliente:** Capacitor I
4. **Descrição original:** Parries physical damage with the weapon for [%e1.AlwaysParry.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysParry.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=732`)
13. **Motion time:** motion=Thparry (instant=True, speed=100); min=0.0s / max=0.0s / anim=0.86666673s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 AlwaysParry(1:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_ElectricParry.G1.fire; hit_fx=FC_MO_ElectricParry.G1.hit
24. **Animações e efeitos sonoros:** motion=Thparry; voice=N/A; sounds=Sounds/motion/2blade_Thparry_Parry_01_01.ogg, Sounds/motion/2blade_Thparry_Parry_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2478"`); `skill_tree.xml` (`skillId="2478"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysParryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysParry conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 10000 -> 20000
30. **Correções realizadas:** duration2: 10000 -> 20000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2479] Reserve Mode I (`TH_PowerOff_G1`)

1. **Skill ID:** `2479`
2. **Nome original:** `TH_PowerOff_G1`
3. **Nome apresentado no cliente:** Reserve Mode I
4. **Descrição original:** Consume only 50%% of the required Ion Flux for 20 seconds. Increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=733`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(Stagger_Arp:200, Silence_Arp:300)
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=50, r17=)
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_PowerOff.g1.fire; hit_fx=FC_TH_PowerOff.g1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2479"`); `skill_tree.xml` (`skillId="2479"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: added missing e2 StatUp STAGGER_PEN +200 / SILENCE_PEN +300 (20s)
30. **Correções realizadas:** effects: added missing e2 StatUp STAGGER_PEN +200 / SILENCE_PEN +300 (20s)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2480] Ion Flux Concentration I (`TH_Overload_G1`)

1. **Skill ID:** `2480`
2. **Nome original:** `TH_Overload_G1`
3. **Nome apresentado no cliente:** Ion Flux Concentration I
4. **Descrição original:** Consume no Ion Flux for 24 seconds. Increases [%e2.StatUp.StatName] by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] and [%e2.StatUp.Value2]%% and [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=734`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(phyattack:30, speed:)
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=100, r17=)
19. **Duração dos efeitos:** e1: 24000ms; e2: 24000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2480"`); `skill_tree.xml` (`skillId="2480"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 12000 -> 24000
30. **Correções realizadas:** duration2: 12000 -> 24000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2481] Magnetic Discharge I (`TH_SwiftResist_G1`)

1. **Skill ID:** `2481`
2. **Nome original:** `TH_SwiftResist_G1`
3. **Nome apresentado no cliente:** Magnetic Discharge I
4. **Descrição original:** You can resist up to two magic attacks for 10 seconds. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=735`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 AlwaysResist(1:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_SwiftResist.G01.Fire; hit_fx=FC_TH_SwiftResist.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2481"`); `skill_tree.xml` (`skillId="2481"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2482] Tonic Flash I (`TH_SwiftRecover_G1`)

1. **Skill ID:** `2482`
2. **Nome original:** `TH_SwiftRecover_G1`
3. **Nome apresentado no cliente:** Tonic Flash I
4. **Descrição original:** Consumes 30 Ion Flux and recovers 30%% of your HP. Consumes 30 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`none`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=736`)
13. **Motion time:** motion=THBurst (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 30
15. **Valores de dano ou cura:** e1 Heal_Instant: base=30 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_SwiftRecover.G1.fire; hit_fx=FC_TH_SwiftRecover.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2482"`); `skill_tree.xml` (`skillId="2482"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 30)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2483] Flash Shield I (`TH_ThunderReflect_G1`)

1. **Skill ID:** `2483`
2. **Nome original:** `TH_ThunderReflect_G1`
3. **Nome apresentado no cliente:** Flash Shield I
4. **Descrição original:** Each time an enemy within [%e1.Reflector.MaxRange]m attacks you, you reflect [%e1.Reflector.FixedDamage] damage back at the enemy for [%e1.Reflector.RemainTime]. The enemy’s movement speed is reduced for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime]. You also take less damage from other players. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=64`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:100); e3 StatUp(PVPDefendRatio:180)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=TH_ThunderReflect_Proc)
19. **Duração dos efeitos:** e1: 12000ms; e2: 12000ms; e3: 12000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100; e3: noresist=True, elem=air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderReflect.Ref.Fire; hit_fx=FC_TH_ThunderReflect.Ref.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2483"`); `skill_tree.xml` (`skillId="2483"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2484] Thunderblast I (`TH_ThunderShock_G1`)

1. **Skill ID:** `2484`
2. **Nome original:** `TH_ThunderShock_G1`
3. **Nome apresentado no cliente:** Thunderblast I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=194 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2484"`); `skill_tree.xml` (`skillId="2484"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2485] Thunderblast II (`TH_ThunderShock_G2`)

1. **Skill ID:** `2485`
2. **Nome original:** `TH_ThunderShock_G2`
3. **Nome apresentado no cliente:** Thunderblast II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=340 delta=15
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2485"`); `skill_tree.xml` (`skillId="2485"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2486] Thunderblast III (`TH_ThunderShock_G3`)

1. **Skill ID:** `2486`
2. **Nome original:** `TH_ThunderShock_G3`
3. **Nome apresentado no cliente:** Thunderblast III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=726 delta=10
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2486"`); `skill_tree.xml` (`skillId="2486"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2487] Thunderblast IV (`TH_ThunderShock_G4`)

1. **Skill ID:** `2487`
2. **Nome original:** `TH_ThunderShock_G4`
3. **Nome apresentado no cliente:** Thunderblast IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=890 delta=16
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2487"`); `skill_tree.xml` (`skillId="2487"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2488] Thunderblast V (`TH_ThunderShock_G5`)

1. **Skill ID:** `2488`
2. **Nome original:** `TH_ThunderShock_G5`
3. **Nome apresentado no cliente:** Thunderblast V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1112 delta=18
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2488"`); `skill_tree.xml` (`skillId="2488"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2489] Ionic Insight I (`TH_ElecKnowledge_G1`)

1. **Skill ID:** `2489`
2. **Nome original:** `TH_ElecKnowledge_G1`
3. **Nome apresentado no cliente:** Ionic Insight I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value]%%, [%e2.StatUp.StatName] and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=737`)
13. **Motion time:** motion=THBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:50); e2 StatUp(MagicalHitAccuracy:200, hitAccuracy:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms; e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecKnowledge.G01.Fire; hit_fx=FC_TH_ElecKnowledge.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2489"`); `skill_tree.xml` (`skillId="2489"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=1800000ms, DP 4000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2490] Electric Charge I (`TH_ElectricCharge_G1`)

1. **Skill ID:** `2490`
2. **Nome original:** `TH_ElectricCharge_G1`
3. **Nome apresentado no cliente:** Electric Charge I
4. **Descrição original:** Charges 60 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=261`)
13. **Motion time:** motion=THBurst (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SPHeal_Instant(r1=0, r2=60, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCharge.G1.fire; hit_fx=FC_TH_ElectricCharge.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2490"`); `skill_tree.xml` (`skillId="2490"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2491] Electric Boost I (`TH_ElectricBoost_G1`)

1. **Skill ID:** `2491`
2. **Nome original:** `TH_ElectricBoost_G1`
3. **Nome apresentado no cliente:** Electric Boost I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value] and PvE Attack by 20%% for [%e1.StatUp.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=262`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:20, PVEAttackRatio:200); e2 StatUp(MagicalHitAccuracy:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBoost.G1.fire; hit_fx=FC_TH_ElectricBoost.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2491"`); `skill_tree.xml` (`skillId="2491"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=15000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2492] Counter I (`MO_LightningAttack_G1`)

1. **Skill ID:** `2492`
2. **Nome original:** `MO_LightningAttack_G1`
3. **Nome apresentado no cliente:** Counter I
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 10 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 11 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 12 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 14 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 7 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 8 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 9 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=155 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2492"`); `skill_tree.xml` (`skillId="2492"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 129 -> 155; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 129 -> 155; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2493] Counter II (`MO_LightningAttack_G2`)

1. **Skill ID:** `2493`
2. **Nome original:** `MO_LightningAttack_G2`
3. **Nome apresentado no cliente:** Counter II
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=262 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2493"`); `skill_tree.xml` (`skillId="2493"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 218 -> 262; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 218 -> 262; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2494] Counter III (`MO_LightningAttack_G3`)

1. **Skill ID:** `2494`
2. **Nome original:** `MO_LightningAttack_G3`
3. **Nome apresentado no cliente:** Counter III
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=446 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2494"`); `skill_tree.xml` (`skillId="2494"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2495] Counter IV (`MO_LightningAttack_G4`)

1. **Skill ID:** `2495`
2. **Nome original:** `MO_LightningAttack_G4`
3. **Nome apresentado no cliente:** Counter IV
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=760 delta=8
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2495"`); `skill_tree.xml` (`skillId="2495"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2496] Counter V (`MO_LightningAttack_G5`)

1. **Skill ID:** `2496`
2. **Nome original:** `MO_LightningAttack_G5`
3. **Nome apresentado no cliente:** Counter V
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1301 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2496"`); `skill_tree.xml` (`skillId="2496"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2497] Charged Burst I (`TH_LightningExplode_G1`)

1. **Skill ID:** `2497`
2. **Nome original:** `TH_LightningExplode_G1`
3. **Nome apresentado no cliente:** Charged Burst I
4. **Descrição original:** After successfully parrying or resisting magic, you deal [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knock them back. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=51`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=205 delta=2
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningExplode.G1.fire; hit_fx=FC_TH_LightningExplode.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2497"`); `skill_tree.xml` (`skillId="2497"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 171 -> 205; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 171 -> 205; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2498] Charged Burst II (`TH_LightningExplode_G2`)

1. **Skill ID:** `2498`
2. **Nome original:** `TH_LightningExplode_G2`
3. **Nome apresentado no cliente:** Charged Burst II
4. **Descrição original:** After successfully parrying or resisting magic, you deal [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knock them back. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=51`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=306 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningExplode.G1.fire; hit_fx=FC_TH_LightningExplode.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2498"`); `skill_tree.xml` (`skillId="2498"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 255 -> 306; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 255 -> 306; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2499] Charged Burst III (`TH_LightningExplode_G3`)

1. **Skill ID:** `2499`
2. **Nome original:** `TH_LightningExplode_G3`
3. **Nome apresentado no cliente:** Charged Burst III
4. **Descrição original:** After successfully parrying or resisting magic, you deal [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knock them back. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=51`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=462 delta=8
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningExplode.G1.fire; hit_fx=FC_TH_LightningExplode.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2499"`); `skill_tree.xml` (`skillId="2499"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2500] Charged Burst IV (`TH_LightningExplode_G4`)

1. **Skill ID:** `2500`
2. **Nome original:** `TH_LightningExplode_G4`
3. **Nome apresentado no cliente:** Charged Burst IV
4. **Descrição original:** After successfully parrying or resisting magic, you deal [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knock them back. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=51`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=691 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningExplode.G1.fire; hit_fx=FC_TH_LightningExplode.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2500"`); `skill_tree.xml` (`skillId="2500"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2501] Charged Burst V (`TH_LightningExplode_G5`)

1. **Skill ID:** `2501`
2. **Nome original:** `TH_LightningExplode_G5`
3. **Nome apresentado no cliente:** Charged Burst V
4. **Descrição original:** After successfully parrying or resisting magic, you deal [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knock them back. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=51`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1037 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningExplode.G1.fire; hit_fx=FC_TH_LightningExplode.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2501"`); `skill_tree.xml` (`skillId="2501"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2502] Electric Resonance I (`TH_LightningHit_G1`)

1. **Skill ID:** `2502`
2. **Nome original:** `TH_LightningHit_G1`
3. **Nome apresentado no cliente:** Electric Resonance I
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 24 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 26 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 27 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 28 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=493 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2502"`); `skill_tree.xml` (`skillId="2502"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 411 -> 493; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 411 -> 493; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2503] Electric Resonance II (`TH_LightningHit_G2`)

1. **Skill ID:** `2503`
2. **Nome original:** `TH_LightningHit_G2`
3. **Nome apresentado no cliente:** Electric Resonance II
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 29 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 30 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 31 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 32 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 33 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 34 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 35 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 36 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 37 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=739 delta=8
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2503"`); `skill_tree.xml` (`skillId="2503"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 616 -> 739; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; value: 616 -> 739; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2504] Electric Resonance III (`TH_LightningHit_G3`)

1. **Skill ID:** `2504`
2. **Nome original:** `TH_LightningHit_G3`
3. **Nome apresentado no cliente:** Electric Resonance III
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 38 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1331 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2504"`); `skill_tree.xml` (`skillId="2504"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2505] Electric Resonance IV (`TH_LightningHit_G4`)

1. **Skill ID:** `2505`
2. **Nome original:** `TH_LightningHit_G4`
3. **Nome apresentado no cliente:** Electric Resonance IV
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1997 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2505"`); `skill_tree.xml` (`skillId="2505"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2506] Electromagnetic Charge I (`TH_LightningDash_G1`)

1. **Skill ID:** `2506`
2. **Nome original:** `TH_LightningDash_G1`
3. **Nome apresentado no cliente:** Electromagnetic Charge I
4. **Descrição original:** You charge at a target within 35m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to them. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 17 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 18 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 19 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 20 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 21 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 22 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 23 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=35m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=56`)
13. **Motion time:** motion=FrontDash (instant=False, speed=100); min=0.23333333s / max=0.23333333s / anim=0.6666667s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=148 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningDash.G1.fire; hit_fx=FC_TH_LightningDash.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontDash; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/dash_rocket1.ogg, vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2506"`); `skill_tree.xml` (`skillId="2506"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2507] Electromagnetic Charge II (`TH_LightningDash_G2`)

1. **Skill ID:** `2507`
2. **Nome original:** `TH_LightningDash_G2`
3. **Nome apresentado no cliente:** Electromagnetic Charge II
4. **Descrição original:** You charge at a target within 35m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to them. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 39 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 41 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 42 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 43 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 44 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 46 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 47 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=35m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=56`)
13. **Motion time:** motion=FrontDash (instant=False, speed=100); min=0.23333333s / max=0.23333333s / anim=0.6666667s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=193 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningDash.G1.fire; hit_fx=FC_TH_LightningDash.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontDash; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/dash_rocket1.ogg, vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2507"`); `skill_tree.xml` (`skillId="2507"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2508] Electromagnetic Charge III (`TH_LightningDash_G3`)

1. **Skill ID:** `2508`
2. **Nome original:** `TH_LightningDash_G3`
3. **Nome apresentado no cliente:** Electromagnetic Charge III
4. **Descrição original:** You charge at a target within 35m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to them. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=35m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=56`)
13. **Motion time:** motion=FrontDash (instant=False, speed=100); min=0.23333333s / max=0.23333333s / anim=0.6666667s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=223 delta=3
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningDash.G1.fire; hit_fx=FC_TH_LightningDash.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontDash; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/dash_rocket1.ogg, vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2508"`); `skill_tree.xml` (`skillId="2508"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2509] Surge Sprint I (`TH_MoveShadow_G1`)

1. **Skill ID:** `2509`
2. **Nome original:** `TH_MoveShadow_G1`
3. **Nome apresentado no cliente:** Surge Sprint I
4. **Descrição original:** Teleports you behind a target within 20m. Consumes 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ShadowMove.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=738`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ShadowMove(r1=0, r2=15, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainF_1th (time=10000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_TH_Shadow.Move.fire; hit_fx=FC_TH_Shadow.Move.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2509"`); `skill_tree.xml` (`skillId="2509"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShadowMoveEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShadowMove conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2510] Power Circuit I (`TH_ReturnShadow_G1`)

1. **Skill ID:** `2510`
2. **Nome original:** `TH_ReturnShadow_G1`
3. **Nome apresentado no cliente:** Power Circuit I
4. **Descrição original:** Teleports you to the location where you used the Surge Sprint skill.  You can teleport a maximum of 50m. Consumes 10 Ion Flux. Chain Skill Level 2 Surge Sprint – Power Circuit Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ShadowMove.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainF_1th (count=1)
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=100m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=209`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ShadowMove(r1=0, r2=15, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainF_2th (time=10000ms, prob=100%, alter=True, self=1); pre=TH_ChainF_1th (precount=1)
23. **Efeitos visuais:** fire_fx=FC_TH_Shadow.Return.fire; hit_fx=FC_TH_Shadow.Return.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2510"`); `skill_tree.xml` (`skillId="2510"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShadowMoveEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShadowMove conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2511] Rolling Thunder I (`TH_ThunderBurst_G1`)

1. **Skill ID:** `2511`
2. **Nome original:** `TH_ThunderBurst_G1`
3. **Nome apresentado no cliente:** Rolling Thunder I
4. **Descrição original:** You charge at an enemy within 15m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to up to 8 enemies within 7m. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=59`)
13. **Motion time:** motion=JumpingCut (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.5333334s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=340 delta=15
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderBurst.G1.fire; hit_fx=FC_TH_ThunderBurst.G1.hit; pre_fx=FC_TH_ThunderBurst.G1.pre
24. **Animações e efeitos sonoros:** motion=JumpingCut; voice=N/A; sounds=vattack2, vattack1, Sounds/motion/swing04.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2511"`); `skill_tree.xml` (`skillId="2511"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 30 -> 10; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 30 -> 10; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2512] Rolling Thunder II (`TH_ThunderBurst_G2`)

1. **Skill ID:** `2512`
2. **Nome original:** `TH_ThunderBurst_G2`
3. **Nome apresentado no cliente:** Rolling Thunder II
4. **Descrição original:** You charge at an enemy within 15m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to up to 8 enemies within 7m. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=59`)
13. **Motion time:** motion=JumpingCut (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.5333334s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=559 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderBurst.G1.fire; hit_fx=FC_TH_ThunderBurst.G1.hit; pre_fx=FC_TH_ThunderBurst.G1.pre
24. **Animações e efeitos sonoros:** motion=JumpingCut; voice=N/A; sounds=vattack2, vattack1, Sounds/motion/swing04.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2512"`); `skill_tree.xml` (`skillId="2512"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 30 -> 10; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 30 -> 10; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2513] Rolling Thunder III (`TH_ThunderBurst_G3`)

1. **Skill ID:** `2513`
2. **Nome original:** `TH_ThunderBurst_G3`
3. **Nome apresentado no cliente:** Rolling Thunder III
4. **Descrição original:** You charge at an enemy within 15m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to up to 8 enemies within 7m. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=59`)
13. **Motion time:** motion=JumpingCut (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.5333334s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=685 delta=16
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderBurst.G1.fire; hit_fx=FC_TH_ThunderBurst.G1.hit; pre_fx=FC_TH_ThunderBurst.G1.pre
24. **Animações e efeitos sonoros:** motion=JumpingCut; voice=N/A; sounds=vattack2, vattack1, Sounds/motion/swing04.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2513"`); `skill_tree.xml` (`skillId="2513"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; value: 30 -> 10; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; value: 30 -> 10; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2514] Fate’s Executioner I (`TH_ThunderExplode_G1`)

1. **Skill ID:** `2514`
2. **Nome original:** `TH_ThunderExplode_G1`
3. **Nome apresentado no cliente:** Fate’s Executioner I
4. **Descrição original:** Deals heavy wind damage to a target within 9m and up to 12 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 30 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=12, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=825`)
13. **Motion time:** motion=PointShock2 (instant=False, speed=100); min=1.4s / max=1.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 30
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=5916 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderExplode.G1.fire; hit_fx=FC_TH_ThunderExplode.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int
24. **Animações e efeitos sonoros:** motion=PointShock2; voice=N/A; sounds=vattack4, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2514"`); `skill_tree.xml` (`skillId="2514"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 30)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 3944 -> 5916; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 3944 -> 5916; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2515] Fate’s Executioner II (`TH_ThunderExplode_G2`)

1. **Skill ID:** `2515`
2. **Nome original:** `TH_ThunderExplode_G2`
3. **Nome apresentado no cliente:** Fate’s Executioner II
4. **Descrição original:** Deals heavy wind damage to a target within 9m and up to 12 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 30 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=12, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=825`)
13. **Motion time:** motion=PointShock2 (instant=False, speed=100); min=1.4s / max=1.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 30
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=6527 delta=25 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderExplode.G1.fire; hit_fx=FC_TH_ThunderExplode.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int
24. **Animações e efeitos sonoros:** motion=PointShock2; voice=N/A; sounds=vattack4, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2515"`); `skill_tree.xml` (`skillId="2515"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 30)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 4351 -> 6527; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 4351 -> 6527; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2516] Fate’s Executioner III (`TH_ThunderExplode_G3`)

1. **Skill ID:** `2516`
2. **Nome original:** `TH_ThunderExplode_G3`
3. **Nome apresentado no cliente:** Fate’s Executioner III
4. **Descrição original:** Deals heavy wind damage to a target within 9m and up to 12 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 30 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=12, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=825`)
13. **Motion time:** motion=PointShock2 (instant=False, speed=100); min=1.4s / max=1.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 30
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=7140 delta=30 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderExplode.G1.fire; hit_fx=FC_TH_ThunderExplode.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int
24. **Animações e efeitos sonoros:** motion=PointShock2; voice=N/A; sounds=vattack4, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2516"`); `skill_tree.xml` (`skillId="2516"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 30)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; value: 4760 -> 7140; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; value: 4760 -> 7140; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2517] Winged Strength I (`TH_SeraphicPower_G1`)

1. **Skill ID:** `2517`
2. **Nome original:** `TH_SeraphicPower_G1`
3. **Nome apresentado no cliente:** Winged Strength I
4. **Descrição original:** While flying, [%e1.StatBoost.StatName] increases by [%e1.StatBoost.RateValue]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=2517`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyAttack:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2517"`); `skill_tree.xml` (`skillId="2517"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2518] Boost Parry I (`TH_P_StatBoostParry_G1`)

1. **Skill ID:** `2518`
2. **Nome original:** `TH_P_StatBoostParry_G1`
3. **Nome apresentado no cliente:** Boost Parry I
4. **Descrição original:** Increases your parry rate.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=65`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(parry:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2518"`); `skill_tree.xml` (`skillId="2518"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2519] Boost Physical Attack I (`TH_P_StatBoostPhysicalOffense_G1`)

1. **Skill ID:** `2519`
2. **Nome original:** `TH_P_StatBoostPhysicalOffense_G1`
3. **Nome apresentado no cliente:** Boost Physical Attack I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 16 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=124`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyAttack:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2519"`); `skill_tree.xml` (`skillId="2519"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2520] Advanced Chainblades (`P_EQUIP_2H_blade_G1`)

1. **Skill ID:** `2520`
2. **Nome original:** `P_EQUIP_2H_blade_G1`
3. **Nome apresentado no cliente:** Advanced Chainblades
4. **Descrição original:** Allows you to use chainblades. As a result of the curse, attack speed is reduced.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery, e2=Slow.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=2520`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-7)
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=20, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2520"`); `skill_tree.xml` (`skillId="2520"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery, e2=Slow conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2541] Electric Armour I (`EN_TH_ElectricBody_G1`)

1. **Skill ID:** `2541`
2. **Nome original:** `EN_TH_ElectricBody_G1`
3. **Nome apresentado no cliente:** Electric Armour I
4. **Descrição original:** [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=23`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arSnare:1000, arRoot:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBody.G01.Fire; hit_fx=FC_TH_ElectricBody.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2541"`); `skill_tree.xml` (`skillId="2541"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2542] Electric Descent I (`EN_TH_ElectricBind_G1`)

1. **Skill ID:** `2542`
2. **Nome original:** `EN_TH_ElectricBind_G1`
3. **Nome apresentado no cliente:** Electric Descent I
4. **Descrição original:** Deals wind damage to a target within 9m and up to 8 enemies within 7m of them and silences them for 3 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial, e3=Silence.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=22`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2330 delta=26 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Silence(:)
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=True, elem=Air, accMod=1000, critMod=100; e3: noresist=False, elem=Fire, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_ENTH_ElectricBind.G01.Fire; hit_fx=FC_ENTH_ElectricBind.G01.Hit
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2542"`); `skill_tree.xml` (`skillId="2542"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial, e3=Silence conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: OpenElectric -> THcloseaerial; value: None -> 10; duration2: 5000 -> 3000
30. **Correções realizadas:** name: OpenElectric -> THcloseaerial; value: None -> 10; duration2: 5000 -> 3000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2543] Flight: Master Revenant’s Blessing (`TH_ThundersGift_G1`)

1. **Skill ID:** `2543`
2. **Nome original:** `TH_ThundersGift_G1`
3. **Nome apresentado no cliente:** Flight: Master Revenant’s Blessing
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue], [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue] and [%e3.StatBoost.StatName] by [%e3.StatBoost.RateValue]%% while flying.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost, e3=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 25 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=2543`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(STR:10); e2 StatBoost(AGI:10); e3 StatBoost(FlySpeed:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2543"`); `skill_tree.xml` (`skillId="2543"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost, e3=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Um deles está sendo convocado por perto pelos ajudantes na mesma região. Habilidades não podem ser usadas em determinadas regiões. -> Flight: Master Revenant’s Blessing
30. **Correções realizadas:** name_pt: Um deles está sendo convocado por perto pelos ajudantes na mesma região. Habilidades não podem ser usadas em determinadas regiões. -> Flight: Master Revenant’s Blessing
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2556] Electroferno II (`TH_Glory_ElecFire_G2`)

1. **Skill ID:** `2556`
2. **Nome original:** `TH_Glory_ElecFire_G2`
3. **Nome apresentado no cliente:** Electroferno II
4. **Descrição original:** Deals wind damage to a target within 20m and up to 4 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 49 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 50 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 51 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 52 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 53 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 54 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 55 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=7m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=39`)
13. **Motion time:** motion=PointShock (instant=True, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4442 delta=25 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecFire.Skin.fire; hit_fx=FC_TH_ElecFire.Skin.hit; pre_fx=FC_TH_ElecFire.Skin.pre
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2556"`); `skill_tree.xml` (`skillId="2556"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; instant_skill: None -> true; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; instant_skill: None -> true; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2565] Sonic Boom I (`TH_ElectricPower_UP_G1`)

1. **Skill ID:** `2565`
2. **Nome original:** `TH_ElectricPower_UP_G1`
3. **Nome apresentado no cliente:** Sonic Boom I
4. **Descrição original:** Removes all movement-impairing debuffs.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=73`)
13. **Motion time:** motion=THAreafire (instant=True, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Dispel(0:20007, 255:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricPower.G1.fire; hit_fx=FC_TH_ElectricPower.G1.hit
24. **Animações e efeitos sonoros:** motion=THAreafire; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2565"`); `skill_tree.xml` (`skillId="2565"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Dispel conforme cliente 5.0 (cast=0ms, cd=120000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; e1 dispel: populated missing effectids=['20007', '20003'] count=255 from official 5.0 client
30. **Correções realizadas:** instant_skill: None -> true; e1 dispel: populated missing effectids=['20007', '20003'] count=255 from official 5.0 client
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2574] Chain of Hatred I (`TH_ElectricBind_UP_G1`)

1. **Skill ID:** `2574`
2. **Nome original:** `TH_ElectricBind_UP_G1`
3. **Nome apresentado no cliente:** Chain of Hatred I
4. **Descrição original:** Deals wind damage to a target within 9m and binds them in Aether’s Hold for 5 sec. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=20`)
13. **Motion time:** motion=OpenElectric (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1223 delta=8 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricBind.Bind.Cast; fire_fx=FC_TH_Electric.Bind.fire; hit_fx=FC_TH_ElectricBind.Bind.hit; status_fx=FC_TH_ElectricBind.Bind.sts
24. **Animações e efeitos sonoros:** motion=OpenElectric; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecCut1_Stab_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2574"`); `skill_tree.xml` (`skillId="2574"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2650] Bolt VI (`MO_LightningCut_G6`)

1. **Skill ID:** `2650`
2. **Nome original:** `MO_LightningCut_G6`
3. **Nome apresentado no cliente:** Bolt VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=287 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2650"`); `skill_tree.xml` (`skillId="2650"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2651] Arc Flash VI (`MO_LightningSlash_G6`)

1. **Skill ID:** `2651`
2. **Nome original:** `MO_LightningSlash_G6`
3. **Nome apresentado no cliente:** Arc Flash VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=959 delta=4
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2651"`); `skill_tree.xml` (`skillId="2651"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2652] Plasma Cut VI (`TH_ElectricCut_G6`)

1. **Skill ID:** `2652`
2. **Nome original:** `TH_ElectricCut_G6`
3. **Nome apresentado no cliente:** Plasma Cut VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=597 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2652"`); `skill_tree.xml` (`skillId="2652"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2653] Volt V (`TH_ElectricStrike_G5`)

1. **Skill ID:** `2653`
2. **Nome original:** `TH_ElectricStrike_G5`
3. **Nome apresentado no cliente:** Volt V
4. **Descrição original:** Deals wind damage to 4 targets in front of you. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 3 Impulse – Volt
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=34`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3377 delta=10 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_3th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_2th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricStrike.G01.Fire; hit_fx=FC_TH_ElectricStrike.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2653"`); `skill_tree.xml` (`skillId="2653"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=10000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2654] Counter VI (`MO_LightningAttack_G6`)

1. **Skill ID:** `2654`
2. **Nome original:** `MO_LightningAttack_G6`
3. **Nome apresentado no cliente:** Counter VI
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1421 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2654"`); `skill_tree.xml` (`skillId="2654"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2655] Electric Resonance V (`TH_LightningHit_G5`)

1. **Skill ID:** `2655`
2. **Nome original:** `TH_LightningHit_G5`
3. **Nome apresentado no cliente:** Electric Resonance V
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2121 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2655"`); `skill_tree.xml` (`skillId="2655"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2656] Flash Shield II (`TH_ThunderReflect_G2`)

1. **Skill ID:** `2656`
2. **Nome original:** `TH_ThunderReflect_G2`
3. **Nome apresentado no cliente:** Flash Shield II
4. **Descrição original:** Each time an enemy within [%e1.Reflector.MaxRange]m attacks you, you reflect [%e1.Reflector.FixedDamage] damage back at the enemy for [%e1.Reflector.RemainTime]. The enemy’s movement speed is reduced for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime]. You also take less damage from other players. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=64`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:100); e3 StatUp(PVPDefendRatio:200)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=TH_ThunderReflect_Proc)
19. **Duração dos efeitos:** e1: 12000ms; e2: 12000ms; e3: 12000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100; e3: noresist=True, elem=air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderReflect.Ref.Fire; hit_fx=FC_TH_ThunderReflect.Ref.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2656"`); `skill_tree.xml` (`skillId="2656"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; hittype: None -> EVERYHIT
30. **Correções realizadas:** instant_skill: None -> true; hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2657] Thunder Ray IV (`TH_Thunderbolt_G4`)

1. **Skill ID:** `2657`
2. **Nome original:** `TH_Thunderbolt_G4`
3. **Nome apresentado no cliente:** Thunder Ray IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and reduces their attack speed for 4 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Slow.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=44`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=695 delta=8
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Thunderbolt.G1.fire; hit_fx=FC_TH_Thunderbolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2657"`); `skill_tree.xml` (`skillId="2657"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Slow conforme cliente 5.0 (cast=0ms, cd=18000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2658] Unwavering Devotion (`WA_Steadiness_pvp`)

1. **Skill ID:** `2658`
2. **Nome original:** `WA_Steadiness_pvp`
3. **Nome apresentado no cliente:** Unwavering Devotion
4. **Descrição original:** You wear armour which protects you from debilitating effects in battle.  Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=156`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 8 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arStunLike:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 90000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_defenseup.defenseup.cast; fire_fx=FC_KN_Steadness.G1.fire
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2658"`); `skill_tree.xml` (`skillId="2658"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 8 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Os aumentos nas habilidades de criação e criação de móveis são aumentados em 50 %%, enquanto esse efeito dura. -> Unwavering Devotion; instant_skill: None -> true
30. **Correções realizadas:** name_pt: Os aumentos nas habilidades de criação e criação de móveis são aumentados em 50 %%, enquanto esse efeito dura. -> Unwavering Devotion; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2659] Capture (`KN_StunningSnacher_pvp`)

1. **Skill ID:** `2659`
2. **Nome original:** `KN_StunningSnacher_pvp`
3. **Nome apresentado no cliente:** Capture
4. **Descrição original:** Draws a distant enemy closer.  Grabs an enemy within [%First_Target_Valid_Distance]m of you, pulling them to you, increasing their enmity towards you, and decreasing their movement speed for [%e2.Snare.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=219`)
13. **Motion time:** motion=SnatchATK2 (instant=False, speed=100); min=0.9666666s / max=0.9666666s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 8 (+0/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=0 delta=0
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=3000, critMod=100; e2: noresist=False, elem=Earth, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=skill_FgtStSnacher.FgtStSnacher.fire; hit_fx=skill_FgtStSnacher.FgtStSnacher.hit_fix; status_fx=sts_snare.snare.hit
24. **Animações e efeitos sonoros:** motion=SnatchATK2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2659"`); `skill_tree.xml` (`skillId="2659"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 8 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Os aumentos nas habilidades de criação e criação de móveis são aumentados em 50 %%, enquanto esse efeito dura. -> Capture; name: None -> SnatchATK2
30. **Correções realizadas:** name_pt: Os aumentos nas habilidades de criação e criação de móveis são aumentados em 50 %%, enquanto esse efeito dura. -> Capture; name: None -> SnatchATK2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2660] Mau Form (`RA_WildRoar_pvp`)

1. **Skill ID:** `2660`
2. **Nome original:** `RA_WildRoar_pvp`
3. **Nome apresentado no cliente:** Mau Form
4. **Descrição original:** You instantly transform into a powerful Mau Warrior.  The transformation lasts [%e1.ShapeChange.RemainTime]. During the transformation, [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value]%% and [%e4.StatUp.StatName] by [%e4.StatUp.Value]%%.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=ShapeChange, e2=StatUp, e3=StatUp, e4=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=PC_LIGHT, auto=False, stigma=False), Lv 60 (THUNDERER, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=2)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=311`)
13. **Motion time:** motion=PHBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 5 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(PhyAttack:27, hitaccuracy:50); e3 StatUp(AttackDelay:26); e4 StatUp(Speed:39)
18. **Efeitos secundários:** e1 ShapeChange(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 40000ms; e2: 40000ms; e3: 40000ms; e4: 40000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_F_RA_Powerbow.Powerbow.fire
24. **Animações e efeitos sonoros:** motion=PHBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2660"`); `skill_tree.xml` (`skillId="2660"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/PolymorphEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShapeChange, e2=StatUp, e3=StatUp, e4=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Os aumentos nas habilidades de criação e criação de móveis são aumentados em 50 %%, enquanto esse efeito dura. -> Mau Form
30. **Correções realizadas:** name_pt: Os aumentos nas habilidades de criação e criação de móveis são aumentados em 50 %%, enquanto esse efeito dura. -> Mau Form
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2661] Mau Form (`RA_SabageRoar_pvp`)

1. **Skill ID:** `2661`
2. **Nome original:** `RA_SabageRoar_pvp`
3. **Nome apresentado no cliente:** Mau Form
4. **Descrição original:** You instantly transform into a powerful Mau Warrior.  The transformation lasts [%e1.ShapeChange.RemainTime]. During the transformation, [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value]%% and [%e4.StatUp.StatName] by [%e4.StatUp.Value]%%.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=ShapeChange, e2=StatUp, e3=StatUp, e4=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=PC_DARK, auto=False, stigma=False), Lv 60 (THUNDERER, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=2)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=305`)
13. **Motion time:** motion=PHBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 5 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(PhyAttack:27, hitaccuracy:50); e3 StatUp(AttackDelay:26); e4 StatUp(Speed:39)
18. **Efeitos secundários:** e1 ShapeChange(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 40000ms; e2: 40000ms; e3: 40000ms; e4: 40000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_F_RA_Powerbow.Powerbow.fire
24. **Animações e efeitos sonoros:** motion=PHBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2661"`); `skill_tree.xml` (`skillId="2661"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/PolymorphEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShapeChange, e2=StatUp, e3=StatUp, e4=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2662] Shadow Walk (`AS_Stigma_ShadowWalk_pvp`)

1. **Skill ID:** `2662`
2. **Nome original:** `AS_Stigma_ShadowWalk_pvp`
3. **Nome apresentado no cliente:** Shadow Walk
4. **Descrição original:** You are in stealth mode and hidden from the eyes of your enemies.  You are in advanced stealth mode for [%e1.Hide.RemainTime]. Your movement speed decreases by [%e1.Hide.Speed]%% while the skill is in effect. Not available in battle.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Hide.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Fora de combate
9. **Restrições:** CancelRate=20; DispelCat=Extra (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=346`)
13. **Motion time:** motion=asdpatk (instant=True, speed=100); min=0.7s / max=0.7s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 8 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Hide(:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_SC_hide.G2.fire
24. **Animações e efeitos sonoros:** motion=asdpatk; voice=N/A; sounds=vattack3, Sounds/motion/swing03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2662"`); `skill_tree.xml` (`skillId="2662"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HideEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Hide conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 8 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_AS_Stigma_ShadowWalk_pvp -> Shadow Walk; name_pt: STR_AS_Stigma_ShadowWalk_pvp -> Shadow Walk; instant_skill: None -> true; startconditions: added <combatcheck/>
30. **Correções realizadas:** name_en: STR_AS_Stigma_ShadowWalk_pvp -> Shadow Walk; name_pt: STR_AS_Stigma_ShadowWalk_pvp -> Shadow Walk; instant_skill: None -> true; startconditions: added <combatcheck/>
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2663] Sleeping Storm (`WI_SleepingStorm_pvp`)

1. **Skill ID:** `2663`
2. **Nome original:** `WI_SleepingStorm_pvp`
3. **Nome apresentado no cliente:** Sleeping Storm
4. **Descrição original:** Sends a large number of enemies to sleep.  Forces a target within a [%First_Target_Valid_Distance]m radius and up to 8 enemies within a 12m radius of the target to fall asleep for [%e1.Sleep.RemainTime] and increases their [%e2.StatUp.StatName].
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=12m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `90000 ms` (`delay_id=833`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 19 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Sleep(:); e2 StatUp(ElementalDefendAll:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=3000, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SleepingStorm.G1.cast; fire_fx=FC_WI_SleepingStorm.G1.fire; hit_fx=FC_WI_SleepingStorm.G1.hit; status_fx=sts_sleep.sleep.status; pre_fx=FC_WI_SleepingStorm.G1.pre
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2663"`); `skill_tree.xml` (`skillId="2663"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep, e2=StatUp conforme cliente 5.0 (cast=1000ms, cd=90000ms, MP 19 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2664] Curse of Fire (`EL_FireFear_pvp`)

1. **Skill ID:** `2664`
2. **Nome original:** `EL_FireFear_pvp`
3. **Nome apresentado no cliente:** Curse of Fire
4. **Descrição original:** Transforms the target into a defenceless Fire Spirit.  Forces a target up to [%First_Target_Valid_Distance] m away to turn into a Cinder Spirit for [%e1.Deform.RandomTime]–[%e1.Deform.RemainTime], strikes it with Fear and reduces its Movement Speed. If the target is a player, the duration is reduced.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Deform, e2=Fear, e3=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300000 ms` (`delay_id=661`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 12 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=80%
17. **Buffs e debuffs aplicados:** e2 Fear(:100); e3 Snare(:30)
18. **Efeitos secundários:** e1 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 8000ms (rand -2000ms); e2: 8000ms; e3: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=3000, critMod=100; e2: noresist=False, elem=Fire, accMod=3000, critMod=100; e3: noresist=True, elem=Fire, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_debuff.cast_debuff.cast; fire_fx=FC_fire_debuff.fire_debuff.fire; hit_fx=FC_el_disenchantment.G1.hit; status_fx=sts_fear.fear.status
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2664"`); `skill_tree.xml` (`skillId="2664"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/FearEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Deform, e2=Fear, e3=Snare conforme cliente 5.0 (cast=0ms, cd=300000ms, MP 12 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_EL_FireFear_pvp -> Curse of Fire; name_pt: STR_EL_FireFear_pvp -> Curse of Fire; pvp_duration: None -> 80; randomtime: None -> 2000
30. **Correções realizadas:** name_en: STR_EL_FireFear_pvp -> Curse of Fire; name_pt: STR_EL_FireFear_pvp -> Curse of Fire; pvp_duration: None -> 80; randomtime: None -> 2000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2665] Purge (`PR_CureCondition_pvp`)

1. **Skill ID:** `2665`
2. **Nome original:** `PR_CureCondition_pvp`
3. **Nome apresentado no cliente:** Purge
4. **Descrição original:** Cleanses you and your allies of special status effects and makes you able to fight again.  Removes abnormal physical conditions of a target within [%First_Target_Valid_Distance]m of you.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=DispelDebuffPhysical.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=TargetorMe, Dist=23m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=289`)
13. **Motion time:** motion=buff (instant=True, speed=50); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 5 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelDebuffPhysical(r1=0, r2=100, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_conjnormal.conj.cast; fire_fx=FC_fire_conjnormal.conj.fire_2; hit_fx=skill_cure.cure.hit_physical
24. **Animações e efeitos sonoros:** motion=buff; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2665"`); `skill_tree.xml` (`skillId="2665"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffPhysicalEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuffPhysical conforme cliente 5.0 (cast=0ms, cd=500ms, MP 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2666] Soul Strike (`CH_BrutalStrike_pvp`)

1. **Skill ID:** `2666`
2. **Nome original:** `CH_BrutalStrike_pvp`
3. **Nome apresentado no cliente:** Soul Strike
4. **Descrição original:** Deal heavy damage to a target and stun them from great distance.  Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m as well as stunning them for [%e2.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=537`)
13. **Motion time:** motion=Normalfire (instant=False, speed=80); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 7 (+0/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=464 delta=11
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=3000, critMod=100; e2: noresist=False, elem=Fire, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_CH_Strike.brutal.fire; hit_fx=FC_CH_Strike.brutal.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_CH_Strike.brutal.ammo
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2666"`); `skill_tree.xml` (`skillId="2666"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=12000ms, MP 7 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2668] Teleport (`WI_DimensionDoor_pvp`)

1. **Skill ID:** `2668`
2. **Nome original:** `WI_DimensionDoor_pvp`
3. **Nome apresentado no cliente:** Teleport
4. **Descrição original:** You zip forwards in the blink of an eye.  You move [%e1.RandomMoveLoc.Distance]m forward instantly, and all effects that cause immobilisation and movement speed reduction are removed. Also increases your movement speed for 7 sec.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=755`)
13. **Motion time:** motion=Nenhum (instant=True, speed=50); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 4 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=20, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=WI_DimensionDoor_pvp_sys
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2668"`); `skill_tree.xml` (`skillId="2668"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 4 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; speed: None -> 50
30. **Correções realizadas:** instant_skill: None -> true; speed: None -> 50
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2679] Raging Storm (`ALL_GlideATK_TH`)

1. **Skill ID:** `2679`
2. **Nome original:** `ALL_GlideATK_TH`
3. **Nome apresentado no cliente:** Raging Storm
4. **Descrição original:** Charges at a target within [%First_Target_Valid_Distance]m, inflicts [%e2.SkillATK_Instant.MinDamage]–[%e2.SkillATK_Instant.MaxDamage] physical damage to the target and enemies within 3m and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=MoveLocation, e2=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`none`)
7. **Nível e requisitos:** Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Requer planando (gliding)
9. **Restrições:** TargetFly=ground; CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=756`)
13. **Motion time:** motion=AirDash (instant=False, speed=100); min=0.1s / max=0.1s / anim=0.3333333s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e2 SkillATK_Instant: base=325 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 MoveLocation(r1=0, r2=35, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_AirDash.A.Fire; hit_fx=FC_AirDash.A.Hit
24. **Animações e efeitos sonoros:** motion=AirDash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2679"`); `skill_tree.xml` (`skillId="2679"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveLocationEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveLocation, e2=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_ALL_GlideATK_TH -> Raging Storm; name_pt: STR_ALL_GlideATK_TH -> Raging Storm; glide_only: None -> true; name: None -> AirDash; Java Core: restrição glide_only em PlayerRestrictions + correção MoveLocationEffect AoE
30. **Correções realizadas:** name_en: STR_ALL_GlideATK_TH -> Raging Storm; name_pt: STR_ALL_GlideATK_TH -> Raging Storm; glide_only: None -> true; name: None -> AirDash; Java Core: restrição glide_only em PlayerRestrictions + correção MoveLocationEffect AoE
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2703] Power Circuit I (`TH_ReturnShadow_new_G1`)

1. **Skill ID:** `2703`
2. **Nome original:** `TH_ReturnShadow_new_G1`
3. **Nome apresentado no cliente:** Power Circuit I
4. **Descrição original:** Teleports you to the location where you used the Surge Sprint skill.  You can teleport a maximum of 50m. Consumes 10 Ion Flux. Chain Skill Level 2 Surge Sprint – Power Circuit
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ShadowMove.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainF_1th (count=1)
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=100m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=209`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ShadowMove(r1=0, r2=15, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainF_2th (time=10000ms, prob=100%, alter=True, self=1); pre=TH_ChainF_1th (precount=1)
23. **Efeitos visuais:** fire_fx=FC_TH_Shadow.Return.fire; hit_fx=FC_TH_Shadow.Return.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2703"`); `skill_tree.xml` (`skillId="2703"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShadowMoveEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShadowMove conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_TH_ReturnShadow_new_G1 -> Power Circuit I; name_pt: STR_TH_ReturnShadow_new_G1 -> Power Circuit I; instant_skill: None -> true
30. **Correções realizadas:** name_en: STR_TH_ReturnShadow_new_G1 -> Power Circuit I; name_pt: STR_TH_ReturnShadow_new_G1 -> Power Circuit I; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2705] Area Explosion (`ALL_areaATK`)

1. **Skill ID:** `2705`
2. **Nome original:** `ALL_areaATK`
3. **Nome apresentado no cliente:** Area Explosion
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to enemies within 10m. Multicast 3 times.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=757`)
13. **Motion time:** motion=Pointfire4 (instant=True, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 3 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2000 delta=0 elem=fire
16. **Multiplicadores e atributos envolvidos:** PvP=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=fire, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** cat=ALL_SEL_ChainA_1th (time=3000ms, prob=100%, alter=False, self=3)
23. **Efeitos visuais:** fire_fx=FC_DP_L_fighter.G1.fire; hit_fx=FC_DP_L_fighter.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2705"`); `skill_tree.xml` (`skillId="2705"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 3 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 120; chain_skill_prob: 100 -> removed; instant_skill: None -> true
30. **Correções realizadas:** pvp_damage: None -> 120; chain_skill_prob: 100 -> removed; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3129] Loaded Slash II (`TH_RecoverSlash_G2`)

1. **Skill ID:** `3129`
2. **Nome original:** `TH_RecoverSlash_G2`
3. **Nome apresentado no cliente:** Loaded Slash II
4. **Descrição original:** Inflicts [%e1.SkillATKDrain_Instant.MinDamage]–[%e1.SkillATKDrain_Instant.MaxDamage] physical damage on the target and absorbs [%e1.SkillATKDrain_Instant.HPHeal]%% of the damage as HP. Deals additional damage when the target is an NPC. Charges 30 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=730`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATKDrain_Instant: base=735 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=100, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=EX_SP_Recover_30
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverSlash.G1.fire; hit_fx=FC_TH_RecoverSlash.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3129"`); `skill_tree.xml` (`skillId="3129"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3130] Split Thunder III (`TH_BrokenThunder_G3`)

1. **Skill ID:** `3130`
2. **Nome original:** `TH_BrokenThunder_G3`
3. **Nome apresentado no cliente:** Split Thunder III
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to enemies within 9m and max. 4 enemies within 5m. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=5m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=42`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1572 delta=20
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_BrokenThunder.G1.fire; hit_fx=FC_TH_BrokenThunder.G1.hit; pre_fx=FC_TH_BrokenThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3130"`); `skill_tree.xml` (`skillId="3130"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3131] Rev Up III (`TH_RecoverBlow_G3`)

1. **Skill ID:** `3131`
2. **Nome original:** `TH_RecoverBlow_G3`
3. **Nome apresentado no cliente:** Rev Up III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 2 Primed Strike – Rev Up Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainB_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=31`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1572 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainB_1th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverBlow.G1.fire; hit_fx=FC_TH_RecoverBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3131"`); `skill_tree.xml` (`skillId="3131"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3132] Impulse VI (`TH_ElectricBlow_G6`)

1. **Skill ID:** `3132`
2. **Nome original:** `TH_ElectricBlow_G6`
3. **Nome apresentado no cliente:** Impulse VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=612 delta=3
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3132"`); `skill_tree.xml` (`skillId="3132"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3133] Thunderblast VI (`TH_ThunderShock_G6`)

1. **Skill ID:** `3133`
2. **Nome original:** `TH_ThunderShock_G6`
3. **Nome apresentado no cliente:** Thunderblast VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1332 delta=18
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3133"`); `skill_tree.xml` (`skillId="3133"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3134] Blast Radius IV (`TH_LightningThrust_G4`)

1. **Skill ID:** `3134`
2. **Nome original:** `TH_LightningThrust_G4`
3. **Nome apresentado no cliente:** Blast Radius IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=36`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1822 delta=10
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningThrust.G01.Fire; hit_fx=FC_TH_LightningThrust.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3134"`); `skill_tree.xml` (`skillId="3134"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3135] Ion Flux Concentration II (`TH_Overload_G2`)

1. **Skill ID:** `3135`
2. **Nome original:** `TH_Overload_G2`
3. **Nome apresentado no cliente:** Ion Flux Concentration II
4. **Descrição original:** Consume no Ion Flux for 30 seconds. Increases [%e2.StatUp.StatName] by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] and [%e2.StatUp.Value2]%% and [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=734`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(phyattack:40, speed:)
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=100, r17=)
19. **Duração dos efeitos:** e1: 30000ms; e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3135"`); `skill_tree.xml` (`skillId="3135"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 12000 -> 30000
30. **Correções realizadas:** duration2: 12000 -> 30000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3136] Electric Shock II (`TH_ElecStorm_G2`)

1. **Skill ID:** `3136`
2. **Nome original:** `TH_ElecStorm_G2`
3. **Nome apresentado no cliente:** Electric Shock II
4. **Descrição original:** Deals wind damage to a target within 20m and up to 8 enemies within 7m of them, and reduces their movement speed. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=40`)
13. **Motion time:** motion=PointShock (instant=True, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=11160 delta=30 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=False, elem=Water, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecStorm.G01.Fire; hit_fx=FC_TH_ElecStorm.G01.Hit; ammo_fx=FC_MO_Electric.TH_Storm.ammo
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3136"`); `skill_tree.xml` (`skillId="3136"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; instant_skill: None -> true; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; instant_skill: None -> true; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3137] Electric Armour II (`EN_TH_ElectricBody_G2`)

1. **Skill ID:** `3137`
2. **Nome original:** `EN_TH_ElectricBody_G2`
3. **Nome apresentado no cliente:** Electric Armour II
4. **Descrição original:** [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=23`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arSnare:1000, arRoot:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBody.G01.Fire; hit_fx=FC_TH_ElectricBody.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3137"`); `skill_tree.xml` (`skillId="3137"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3138] Thunder Ray V (`TH_Thunderbolt_G5`)

1. **Skill ID:** `3138`
2. **Nome original:** `TH_Thunderbolt_G5`
3. **Nome apresentado no cliente:** Thunder Ray V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and reduces their attack speed for 4 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Slow.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=44`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=764 delta=8
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Thunderbolt.G1.fire; hit_fx=FC_TH_Thunderbolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3138"`); `skill_tree.xml` (`skillId="3138"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Slow conforme cliente 5.0 (cast=0ms, cd=18000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3139] Thunder’s Lament V (`TH_CryingThunder_G5`)

1. **Skill ID:** `3139`
2. **Nome original:** `TH_CryingThunder_G5`
3. **Nome apresentado no cliente:** Thunder’s Lament V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=41`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2475 delta=5
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_CryingThunder.G1.fire; hit_fx=FC_TH_CryingThunder.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3139"`); `skill_tree.xml` (`skillId="3139"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3140] Electric Resonance VI (`TH_LightningHit_G6`)

1. **Skill ID:** `3140`
2. **Nome original:** `TH_LightningHit_G6`
3. **Nome apresentado no cliente:** Electric Resonance VI
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2215 delta=10
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3140"`); `skill_tree.xml` (`skillId="3140"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3141] Fate’s Executioner IV (`TH_ThunderExplode_G4`)

1. **Skill ID:** `3141`
2. **Nome original:** `TH_ThunderExplode_G4`
3. **Nome apresentado no cliente:** Fate’s Executioner IV
4. **Descrição original:** Deals heavy wind damage to a target within 9m and up to 12 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 30 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=12, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=825`)
13. **Motion time:** motion=PointShock2 (instant=False, speed=100); min=1.4s / max=1.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 30
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=7854 delta=30 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderExplode.G1.fire; hit_fx=FC_TH_ThunderExplode.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int
24. **Animações e efeitos sonoros:** motion=PointShock2; voice=N/A; sounds=vattack4, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3141"`); `skill_tree.xml` (`skillId="3141"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 30)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3142] Divine Strike I (`TH_StormBlow_G1`)

1. **Skill ID:** `3142`
2. **Nome original:** `TH_StormBlow_G1`
3. **Nome apresentado no cliente:** Divine Strike I
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to enemies within 20m and max. 4 enemies within 5m and knocks them back. Consumes 10 Ion Flux. Chain Skill Level 2 Remove Shock – Divine Strike
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=5m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=728`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1058 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_Chain_2th_1 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderBlow.G1.fire; hit_fx=FC_TH_ThunderBlow.G1.hit; ammo_fx=FC_TH_ThunderBlow.G1.ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3142"`); `skill_tree.xml` (`skillId="3142"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3143] Ion Flux Regeneration I (`TH_StormRecover_G1`)

1. **Skill ID:** `3143`
2. **Nome original:** `TH_StormRecover_G1`
3. **Nome apresentado no cliente:** Ion Flux Regeneration I
4. **Descrição original:** Charges 70 Ion Flux and regenerate [%e2.Heal_Instant.Heal]%% HP. Chain Skill Level 2 Remove Shock – Ion Flux Regeneration
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SPHeal_Instant, e2=Heal_Instant, e3=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=729`)
13. **Motion time:** motion=THBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e2 Heal_Instant: base=20 delta=0 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Dispel(0:119682, 255:)
18. **Efeitos secundários:** e1 SPHeal_Instant(r1=0, r2=70, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=WFK_ChainG_2th_2 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1)
23. **Efeitos visuais:** fire_fx=FC_TH_LightningRecover.G1.fire; hit_fx=FC_TH_LightningRecover.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3143"`); `skill_tree.xml` (`skillId="3143"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SPHeal_Instant, e2=Heal_Instant, e3=Dispel conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e3 dispel: populated missing effectids=['119682'] count=255 from official 5.0 client
30. **Correções realizadas:** e3 dispel: populated missing effectids=['119682'] count=255 from official 5.0 client
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3144] Massive Thunderstrike I (`TH_ThunderStorm_G1`)

1. **Skill ID:** `3144`
2. **Nome original:** `TH_ThunderStorm_G1`
3. **Nome apresentado no cliente:** Massive Thunderstrike I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 enemies in front of you. Reduces the cooldown of Capacitor, Sonic Boom, Superconductor, Magnetic Discharge and Tonic Flash by 33%%. Deals additional damage when the target is an NPC. Multicast 3 times. Chain Skill Level 1 Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=18`)
13. **Motion time:** motion=SlashATK2 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1101 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainE_1th (time=3000ms, prob=100%, alter=True, self=3); penalty=TH_LightningThunder_skillreset
23. **Efeitos visuais:** fire_fx=FC_TH_LightningStorm.G1.fire; hit_fx=FC_TH_LightningStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=SlashATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_SlashAtk_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3144"`); `skill_tree.xml` (`skillId="3144"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3145] Massive Thundertide I (`TH_LightningThunder_G1`)

1. **Skill ID:** `3145`
2. **Nome original:** `TH_LightningThunder_G1`
3. **Nome apresentado no cliente:** Massive Thundertide I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to 4 targets in front of you and knocks them back for 4 seconds. Deals additional damage when the target is an NPC. Charges 30 Ion Flux. Chain Skill Level 2 Massive Thunderstrike (3 Times) – Massive Thundertide Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainE_1th (count=3)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=10m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=19`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1321 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainE_2th (time=3000ms, prob=100%, alter=True, self=1); pre=TH_ChainE_1th (precount=3); penalty=EX_SP_Recover_30
23. **Efeitos visuais:** fire_fx=FC_TH_LightningShock.G1.fire; hit_fx=FC_TH_LightningShock.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3145"`); `skill_tree.xml` (`skillId="3145"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3163] Electric Armour I (`EN_TH_ElectricBody_pvp`)

1. **Skill ID:** `3163`
2. **Nome original:** `EN_TH_ElectricBody_pvp`
3. **Nome apresentado no cliente:** Electric Armour I
4. **Descrição original:** Provides powerful resistance to movement effects.  [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `150000 ms` (`delay_id=826`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arSnare:1000, arRoot:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBody.G01.Fire; hit_fx=FC_TH_ElectricBody.G01.Hit
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3163"`); `skill_tree.xml` (`skillId="3163"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=150000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3164] Eternal Corridor (`ST_reflect_pvp`)

1. **Skill ID:** `3164`
2. **Nome original:** `ST_reflect_pvp`
3. **Nome apresentado no cliente:** Eternal Corridor
4. **Descrição original:** Reflects the enemy’s attack.  When you are attacked, the effect of attack skills is reflected back on the enemy for [%e1.Reflector.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=827`)
13. **Motion time:** motion=BMref (instant=True, speed=100); min=0.8333s / max=0.8333s / anim=2s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=skill prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_ST_reflect.G1.fire; hit_fx=FC_ST_reflect.G1.hit; status_fx=FC_ST_reflect.G1.sts
24. **Animações e efeitos sonoros:** motion=BMref; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3164"`); `skill_tree.xml` (`skillId="3164"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> BMref; instant_skill: None -> true
30. **Correções realizadas:** name: None -> BMref; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3178] Shriek of Terror (`EL_TerrorSpirit_pvp`)

1. **Skill ID:** `3178`
2. **Nome original:** `EL_TerrorSpirit_pvp`
3. **Nome apresentado no cliente:** Shriek of Terror
4. **Descrição original:** Multiple enemies are transformed into defenceless ghosts.  Transforms enemies within a 15m radius of you into Fire Spirits for [%e1.Fear.RandomTime] to [%e1.Fear.RemainTime], and the target becomes afraid and its movement speed is reduced. If the target is a player, the duration is reduced.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Fear, e2=Deform, e3=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `90000 ms` (`delay_id=831`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 19 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=50%
17. **Buffs e debuffs aplicados:** e1 Fear(:100); e3 Snare(:40)
18. **Efeitos secundários:** e2 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 15000ms (rand -3000ms); e2: 15000ms (rand -3000ms); e3: 15000ms (rand -3000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=3000, critMod=100; e2: noresist=False, elem=Fire, accMod=3000, critMod=100; e3: noresist=True, elem=Earth, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_el_TerrorSpirit.G1.cast; fire_fx=FC_el_TerrorSpirit.G1.fire; hit_fx=FC_el_TerrorSpirit.G1.hit; status_fx=sts_fear.fear.status
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3178"`); `skill_tree.xml` (`skillId="3178"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/FearEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Fear, e2=Deform, e3=Snare conforme cliente 5.0 (cast=1500ms, cd=90000ms, MP 19 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_EL_TerrorSpirit_pvp_G1 -> Shriek of Terror; name_pt: STR_EL_TerrorSpirit_pvp_G1 -> Shriek of Terror; pvp_duration: None -> 50; randomtime: None -> 3000
30. **Correções realizadas:** name_en: STR_EL_TerrorSpirit_pvp_G1 -> Shriek of Terror; name_pt: STR_EL_TerrorSpirit_pvp_G1 -> Shriek of Terror; pvp_duration: None -> 50; randomtime: None -> 3000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3179] Mithril Shield (`MA_StoneSkin_pvp`)

1. **Skill ID:** `3179`
2. **Nome original:** `MA_StoneSkin_pvp`
3. **Nome apresentado no cliente:** Mithril Shield
4. **Descrição original:** You create a shield.  Every time you suffer a [%e1.Shield.Condition] there is a [%e1.Shield.ConditionProb]%% chance of the shield absorbing [%e1.Shield.ShieldValue] damage for [%e1.Shield.RemainTime]. Increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=832`)
13. **Motion time:** motion=heal (instant=True, speed=50); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 5 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:3000); e2 StatUp(PhysicalDefend:800, ElementalDefendAll:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms; e2: 60000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3179"`); `skill_tree.xml` (`skillId="3179"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3181] Uncontrollable (`CH_Control_pvp`)

1. **Skill ID:** `3181`
2. **Nome original:** `CH_Control_pvp`
3. **Nome apresentado no cliente:** Uncontrollable
4. **Descrição original:** Causes a large number of enemies to lose control.  Inflicts an Uncontrollable debuff on a target within [%First_Target_Valid_Distance]m and up to 3 enemies within 5m of them for [%e2.Deform.RemainTime]. This debuff cannot be purged. This effect has no impact on players.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=control, e2=Deform.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (MONK, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=5m, MaxCount=3, Relation=Enemy, Species=PC
11. **Cast time:** `2000 ms`
12. **Cooldown:** `180000 ms` (`delay_id=834`)
13. **Motion time:** motion=normalfireC (instant=False, speed=100); min=0.4666s / max=0.4666s / anim=2s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 control(r1=, r2=100, r17=); e2 Deform(r1=, r2=, r17=1)
19. **Duração dos efeitos:** e1: 4000ms; e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=3000, critMod=100; e2: noresist=False, elem=Fire, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Brainwashing.Brain.Cast; fire_fx=FC_Brainwashing.Brain.Fire; hit_fx=FC_Brainwashing.Brain.Hit; status_fx=FC_Brainwashing.Brain.sts; pre_fx=FC_Brainwashing.Brain.pre
24. **Animações e efeitos sonoros:** motion=normalfireC; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3181"`); `skill_tree.xml` (`skillId="3181"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ControlEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=control, e2=Deform conforme cliente 5.0 (cast=2000ms, cd=180000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_CH_Control_pvp_G1 -> Uncontrollable; name_pt: STR_CH_Control_pvp_G1 -> Uncontrollable; name: None -> normalfireC; e1: changed <deform> to <control> (4000ms, accmod2=3000)
30. **Correções realizadas:** name_en: STR_CH_Control_pvp_G1 -> Uncontrollable; name_pt: STR_CH_Control_pvp_G1 -> Uncontrollable; name: None -> normalfireC; e1: changed <deform> to <control> (4000ms, accmod2=3000)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3464] Ion Flux Concentration I (Forte) (`TH_Overload_forte_G1`)

1. **Skill ID:** `3464`
2. **Nome original:** `TH_Overload_forte_G1`
3. **Nome apresentado no cliente:** Ion Flux Concentration I (Forte)
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value]%% and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=955`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:35, attackdelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 24000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3464"`); `skill_tree.xml` (`skillId="3464"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3465] Ion Flux Concentration II (Forte) (`TH_Overload_forte_G2`)

1. **Skill ID:** `3465`
2. **Nome original:** `TH_Overload_forte_G2`
3. **Nome apresentado no cliente:** Ion Flux Concentration II (Forte)
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value]%% and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=955`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:45, attackdelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3465"`); `skill_tree.xml` (`skillId="3465"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3466] Ion Flux Concentration III (Forte) (`TH_Overload_forte_G3`)

1. **Skill ID:** `3466`
2. **Nome original:** `TH_Overload_forte_G3`
3. **Nome apresentado no cliente:** Ion Flux Concentration III (Forte)
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value]%% and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=955`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:50, attackdelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 35000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3466"`); `skill_tree.xml` (`skillId="3466"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3467] Electric Armour I (Forte) (`EN_TH_ElectricBody_forte_G1`)

1. **Skill ID:** `3467`
2. **Nome original:** `EN_TH_ElectricBody_forte_G1`
3. **Nome apresentado no cliente:** Electric Armour I (Forte)
4. **Descrição original:** [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=956`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arSnare:1000, arRoot:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBody.G01.Fire; hit_fx=FC_TH_ElectricBody.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3467"`); `skill_tree.xml` (`skillId="3467"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3468] Electric Armour II (Forte) (`EN_TH_ElectricBody_forte_G2`)

1. **Skill ID:** `3468`
2. **Nome original:** `EN_TH_ElectricBody_forte_G2`
3. **Nome apresentado no cliente:** Electric Armour II (Forte)
4. **Descrição original:** [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=956`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arSnare:1000, arRoot:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBody.G01.Fire; hit_fx=FC_TH_ElectricBody.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3468"`); `skill_tree.xml` (`skillId="3468"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3694] Lightning VI (`MO_LightningBlow_G6`)

1. **Skill ID:** `3694`
2. **Nome original:** `MO_LightningBlow_G6`
3. **Nome apresentado no cliente:** Lightning VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Bolt → Lightning After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 57 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 58 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 59 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=26`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=466 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningBlow.Blow.Fire; hit_fx=FC_MO_LightningBlow.Blow.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3694"`); `skill_tree.xml` (`skillId="3694"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=5000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3695] Impulse VII (`TH_ElectricBlow_G7`)

1. **Skill ID:** `3695`
2. **Nome original:** `TH_ElectricBlow_G7`
3. **Nome apresentado no cliente:** Impulse VII
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 2 Plasma Cut – Impulse After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainC_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `11000 ms` (`delay_id=33`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=734 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainC_1th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBlow.G01.Fire; hit_fx=FC_TH_ElectricBlow.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3695"`); `skill_tree.xml` (`skillId="3695"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=11000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3696] Bolt VII (`MO_LightningCut_G7`)

1. **Skill ID:** `3696`
2. **Nome original:** `MO_LightningCut_G7`
3. **Nome apresentado no cliente:** Bolt VII
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `6000 ms` (`delay_id=24`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=487 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningCut.Cut.Fire; hit_fx=FC_MO_LightningCut.Cut.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3696"`); `skill_tree.xml` (`skillId="3696"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=6000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3697] Electromagnetic Charge IV (`TH_LightningDash_G4`)

1. **Skill ID:** `3697`
2. **Nome original:** `TH_LightningDash_G4`
3. **Nome apresentado no cliente:** Electromagnetic Charge IV
4. **Descrição original:** You charge at a target within 35m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to them. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=35m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=56`)
13. **Motion time:** motion=FrontDash (instant=False, speed=100); min=0.23333333s / max=0.23333333s / anim=0.6666667s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=256 delta=5
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningDash.G1.fire; hit_fx=FC_TH_LightningDash.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontDash; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/dash_rocket1.ogg, vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3697"`); `skill_tree.xml` (`skillId="3697"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3698] Ion Flux Concentration III (`TH_Overload_G3`)

1. **Skill ID:** `3698`
2. **Nome original:** `TH_Overload_G3`
3. **Nome apresentado no cliente:** Ion Flux Concentration III
4. **Descrição original:** Consume no Ion Flux for 30 seconds. Increases [%e2.StatUp.StatName] by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] and [%e2.StatUp.Value2]%% and [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=734`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(phyattack:45, speed:)
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=100, r17=)
19. **Duração dos efeitos:** e1: 30000ms; e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3698"`); `skill_tree.xml` (`skillId="3698"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 12000 -> 30000
30. **Correções realizadas:** duration2: 12000 -> 30000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3699] Rolling Thunder IV (`TH_ThunderBurst_G4`)

1. **Skill ID:** `3699`
2. **Nome original:** `TH_ThunderBurst_G4`
3. **Nome apresentado no cliente:** Rolling Thunder IV
4. **Descrição original:** You charge at an enemy within 15m and deal [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage to up to 8 enemies within 7m. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=59`)
13. **Motion time:** motion=JumpingCut (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.5333334s (40 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 DashATK: base=855 delta=18
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderBurst.G1.fire; hit_fx=FC_TH_ThunderBurst.G1.hit; pre_fx=FC_TH_ThunderBurst.G1.pre
24. **Animações e efeitos sonoros:** motion=JumpingCut; voice=N/A; sounds=vattack2, vattack1, Sounds/motion/swing04.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3699"`); `skill_tree.xml` (`skillId="3699"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3700] Thunderblast VII (`TH_ThunderShock_G7`)

1. **Skill ID:** `3700`
2. **Nome original:** `TH_ThunderShock_G7`
3. **Nome apresentado no cliente:** Thunderblast VII
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=target, Dist=1m (awr=True), Range=onlyone, Opt1=0m, MaxCount=1, Relation=enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=47`)
13. **Motion time:** motion=SlashATK1 (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1598 delta=20
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderShock.G01.Fire; hit_fx=FC_TH_ThunderShock.G01.Hit; ammo_fx=FC_TH_ThunderShock.G01.Ammo
24. **Animações e efeitos sonoros:** motion=SlashATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3700"`); `skill_tree.xml` (`skillId="3700"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3701] Ionic Insight II (`TH_ElecKnowledge_G2`)

1. **Skill ID:** `3701`
2. **Nome original:** `TH_ElecKnowledge_G2`
3. **Nome apresentado no cliente:** Ionic Insight II
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value]%%, [%e2.StatUp.StatName] and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=737`)
13. **Motion time:** motion=THBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:60); e2 StatUp(MagicalHitAccuracy:200, hitAccuracy:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms; e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecKnowledge.G01.Fire; hit_fx=FC_TH_ElecKnowledge.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBurst; voice=N/A; sounds=vattack3, Sounds/motion/2blade_THBurst_01_01.ogg, Sounds/motion/2blade_THBurst_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3701"`); `skill_tree.xml` (`skillId="3701"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=1800000ms, DP 4000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3702] Plasma Cut VII (`TH_ElectricCut_G7`)

1. **Skill ID:** `3702`
2. **Nome original:** `TH_ElectricCut_G7`
3. **Nome apresentado no cliente:** Plasma Cut VII
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=32`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=686 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainC_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricCut.G01.Fire; hit_fx=FC_TH_ElectricCut.G01.Hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3702"`); `skill_tree.xml` (`skillId="3702"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3703] Plasma Discharge VI (`TH_LightningBolt_G6`)

1. **Skill ID:** `3703`
2. **Nome original:** `TH_LightningBolt_G6`
3. **Nome apresentado no cliente:** Plasma Discharge VI
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=45`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=326 delta=8
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningBolt.G1.fire; hit_fx=FC_TH_LightningBolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3703"`); `skill_tree.xml` (`skillId="3703"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3704] Counter VII (`MO_LightningAttack_G7`)

1. **Skill ID:** `3704`
2. **Nome original:** `MO_LightningAttack_G7`
3. **Nome apresentado no cliente:** Counter VII
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=49`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1563 delta=12
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_LightningAttack.G1.fire; hit_fx=FC_MO_LightningAttack.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3704"`); `skill_tree.xml` (`skillId="3704"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3705] Flash Shield III (`TH_ThunderReflect_G3`)

1. **Skill ID:** `3705`
2. **Nome original:** `TH_ThunderReflect_G3`
3. **Nome apresentado no cliente:** Flash Shield III
4. **Descrição original:** Each time an enemy within [%e1.Reflector.MaxRange]m attacks you, you reflect [%e1.Reflector.FixedDamage] damage back at the enemy for [%e1.Reflector.RemainTime]. The enemy’s movement speed is reduced for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime]. You also take less damage from other players. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=64`)
13. **Motion time:** motion=THBuff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:100); e3 StatUp(PVPDefendRatio:250)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=TH_ThunderReflect_Proc)
19. **Duração dos efeitos:** e1: 12000ms; e2: 12000ms; e3: 12000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100; e3: noresist=True, elem=air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderReflect.Ref.Fire; hit_fx=FC_TH_ThunderReflect.Ref.Hit
24. **Animações e efeitos sonoros:** motion=THBuff; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3705"`); `skill_tree.xml` (`skillId="3705"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; hittype: None -> EVERYHIT
30. **Correções realizadas:** instant_skill: None -> true; hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3706] Electric Resonance VII (`TH_LightningHit_G7`)

1. **Skill ID:** `3706`
2. **Nome original:** `TH_LightningHit_G7`
3. **Nome apresentado no cliente:** Electric Resonance VII
4. **Descrição original:** After successfully parrying or resisting magic, inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Counter: Parry,Resist (6000ms)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=53`)
13. **Motion time:** motion=XAreaATK (instant=False, speed=100); min=0.56s / max=1.3s / anim=2.0s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2303 delta=12
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningHit.G1.fire; hit_fx=FC_TH_LightningHit.G1.hit
24. **Animações e efeitos sonoros:** motion=XAreaATK; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg, Sounds/motion/2blade_rustle_chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3706"`); `skill_tree.xml` (`skillId="3706"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
30. **Correções realizadas:** pve_damage: None -> 200; counter_skill: PARRY -> PARRY RESIST; counter_time: None -> 6000; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: suporte multi-status counter_skill (Parry,Resist) em SkillTemplate/Skill; Java Core: suporte counter_time=6000ms em Skill
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3707] Lightning Strike III (`TH_ElectricThrow_G3`)

1. **Skill ID:** `3707`
2. **Nome original:** `TH_ElectricThrow_G3`
3. **Nome apresentado no cliente:** Lightning Strike III
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, blinding and silencing them for [%e2.Blind.RemainTime]. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Blind, e3=Silence.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=37`)
13. **Motion time:** motion=GroundSlash (instant=False, speed=100); min=0.3s / max=1.533s / anim=1.9666669s (36 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=687 delta=12
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Blind(:90); e3 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms; e3: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=500, critMod=100; e3: noresist=False, elem=earth, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricThrow.G1.fire; hit_fx=FC_TH_ElectricThrow.G1.hit
24. **Animações e efeitos sonoros:** motion=GroundSlash; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ElecCut1_Stab_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3707"`); `skill_tree.xml` (`skillId="3707"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Blind, e3=Silence conforme cliente 5.0 (cast=0ms, cd=40000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3708] Fate’s Executioner V (`TH_ThunderExplode_G5`)

1. **Skill ID:** `3708`
2. **Nome original:** `TH_ThunderExplode_G5`
3. **Nome apresentado no cliente:** Fate’s Executioner V
4. **Descrição original:** Deals heavy wind damage to a target within 9m and up to 12 enemies within 7m of them. Deals additional damage when the target is an NPC. Consumes 30 Ion Flux.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=12, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=825`)
13. **Motion time:** motion=PointShock2 (instant=False, speed=100); min=1.4s / max=1.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 30
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=8750 delta=34 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ThunderExplode.G1.fire; hit_fx=FC_TH_ThunderExplode.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int
24. **Animações e efeitos sonoros:** motion=PointShock2; voice=N/A; sounds=vattack4, Sounds/motion/2blade_Draw_01_01.ogg, Sounds/motion/2blade_Draw_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3708"`); `skill_tree.xml` (`skillId="3708"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 30)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3709] Electric Shock III (`TH_ElecStorm_G3`)

1. **Skill ID:** `3709`
2. **Nome original:** `TH_ElecStorm_G3`
3. **Nome apresentado no cliente:** Electric Shock III
4. **Descrição original:** Deals wind damage to a target within 20m and up to 8 enemies within 7m of them, and reduces their movement speed. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=40`)
13. **Motion time:** motion=PointShock (instant=True, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=13392 delta=35 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=False, elem=Water, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElecStorm.G01.Fire; hit_fx=FC_TH_ElecStorm.G01.Hit; ammo_fx=FC_MO_Electric.TH_Storm.ammo
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3709"`); `skill_tree.xml` (`skillId="3709"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=20000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; instant_skill: None -> true; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; instant_skill: None -> true; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3710] Primal Cadence IV (`TH_ElectricShock_G4`)

1. **Skill ID:** `3710`
2. **Nome original:** `TH_ElectricShock_G4`
3. **Nome apresentado no cliente:** Primal Cadence IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `500 ms`
12. **Cooldown:** `20000 ms` (`delay_id=38`)
13. **Motion time:** motion=ElecCharge (instant=False, speed=100); min=0.8s / max=0.8s / anim=2.0s (100 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2292 delta=6
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_ElectricShock.G1.cast; fire_fx=FC_TH_ElectricShock.G1.fire; hit_fx=FC_TH_ElectricShock.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCharge; voice=N/A; sounds=vattack3, walk
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3710"`); `skill_tree.xml` (`skillId="3710"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=500ms, cd=20000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3711] Thunder’s Lament VI (`TH_CryingThunder_G6`)

1. **Skill ID:** `3711`
2. **Nome original:** `TH_CryingThunder_G6`
3. **Nome apresentado no cliente:** Thunder’s Lament VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=41`)
13. **Motion time:** motion=FrontShock (instant=False, speed=100); min=0.77s / max=0.77s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2625 delta=5
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_CryingThunder.G1.fire; hit_fx=FC_TH_CryingThunder.G1.hit
24. **Animações e efeitos sonoros:** motion=FrontShock; voice=N/A; sounds=vattack4, Sounds/motion/Whoosh_01.ogg, Sounds/motion/2blade_Rustle_Chain_Light_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3711"`); `skill_tree.xml` (`skillId="3711"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3712] Arc Flash VII (`MO_LightningSlash_G7`)

1. **Skill ID:** `3712`
2. **Nome original:** `MO_LightningSlash_G7`
3. **Nome apresentado no cliente:** Arc Flash VII
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage] to [%e1.SkillATK_Instant.MaxDamage] physical damage to the target and knocks them back. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 3 Lightning – Arc Flash
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=29`)
13. **Motion time:** motion=ElecStag1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1054 delta=7
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_2 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_MO_LightningSlash.Slash.Fire; hit_fx=FC_MO_LightningSlash.Slash.Hit
24. **Animações e efeitos sonoros:** motion=ElecStag1; voice=N/A; sounds=Sounds/motion/swish_21.ogg, Sounds/motion/swish_20.ogg, Sounds/motion/2blade_ElecStag_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3712"`); `skill_tree.xml` (`skillId="3712"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3713] Thunder Ray VI (`TH_Thunderbolt_G6`)

1. **Skill ID:** `3713`
2. **Nome original:** `TH_Thunderbolt_G6`
3. **Nome apresentado no cliente:** Thunder Ray VI
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target and reduces their attack speed for 4 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Slow.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=44`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=840 delta=10
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Thunderbolt.G1.fire; hit_fx=FC_TH_Thunderbolt.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3713"`); `skill_tree.xml` (`skillId="3713"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Slow conforme cliente 5.0 (cast=0ms, cd=18000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3714] Loaded Slash III (`TH_RecoverSlash_G3`)

1. **Skill ID:** `3714`
2. **Nome original:** `TH_RecoverSlash_G3`
3. **Nome apresentado no cliente:** Loaded Slash III
4. **Descrição original:** Inflicts [%e1.SkillATKDrain_Instant.MinDamage]–[%e1.SkillATKDrain_Instant.MaxDamage] physical damage on the target and absorbs [%e1.SkillATKDrain_Instant.HPHeal]%% of the damage as HP. Deals additional damage when the target is an NPC. Charges 30 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=730`)
13. **Motion time:** motion=ElecCut2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATKDrain_Instant: base=955 delta=12
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=100, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=EX_SP_Recover_30
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverSlash.G1.fire; hit_fx=FC_TH_RecoverSlash.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3714"`); `skill_tree.xml` (`skillId="3714"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3715] Primed Strike III (`TH_ShockBlow_G3`)

1. **Skill ID:** `3715`
2. **Nome original:** `TH_ShockBlow_G3`
3. **Nome apresentado no cliente:** Primed Strike III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 10 Ion Flux. Chain Skill Level 1 Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=30`)
13. **Motion time:** motion=ElecATK1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1609 delta=8
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_1th (time=5000ms, prob=100%, alter=True, self=1); penalty=EX_SP_Recover_10
23. **Efeitos visuais:** fire_fx=FC_TH_ShockBlow.G1.fire; hit_fx=FC_TH_ShockBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_ElecATK1_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3715"`); `skill_tree.xml` (`skillId="3715"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3716] Rev Up IV (`TH_RecoverBlow_G4`)

1. **Skill ID:** `3716`
2. **Nome original:** `TH_RecoverBlow_G4`
3. **Nome apresentado no cliente:** Rev Up IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Charges 20 Ion Flux. Chain Skill Level 2 Primed Strike – Rev Up Stigma Skill After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainB_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=31`)
13. **Motion time:** motion=ElecATK2 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1729 delta=12
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainB_2th (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainB_1th (precount=1); penalty=EX_SP_Recover_20
23. **Efeitos visuais:** fire_fx=FC_TH_RecoverBlow.G1.fire; hit_fx=FC_TH_RecoverBlow.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecATK2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_ElecATK2_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3716"`); `skill_tree.xml` (`skillId="3716"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=15000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3717] Strike VI (`MO_LightningStrike_G6`)

1. **Skill ID:** `3717`
2. **Nome original:** `MO_LightningStrike_G6`
3. **Nome apresentado no cliente:** Strike VI
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target, and decreases their [%e2.StatDown.StatName] and [%e2.StatDown.StatName2] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. During this time, your [%e0.SO_LightningStrike_G5_Sys.e1.StatUp.StatName] increases by [%e0.SO_LightningStrike_G5_Sys.e1.StatUp.Value]. Deals additional damage when the target is an NPC. Chain Skill Level 3 Lightning – Strike
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE; Prechain: TH_ChainA_2th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=27`)
13. **Motion time:** motion=ElecATK3 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=696 delta=5
16. **Multiplicadores e atributos envolvidos:** PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(dodge:300, MagicalResist:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** cat=TH_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=TH_ChainA_2th (precount=1); penalty=SO_LightningStrike_G5_Sys
23. **Efeitos visuais:** fire_fx=FC_MO_LightningStrike.Strike.Fire; hit_fx=FC_MO_LightningStrike.Strike.Hit
24. **Animações e efeitos sonoros:** motion=ElecATK3; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecATK3_Swish_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3717"`); `skill_tree.xml` (`skillId="3717"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 200; chain_skill_prob: 100 -> removed; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3718] Blast Radius V (`TH_LightningThrust_G5`)

1. **Skill ID:** `3718`
2. **Nome original:** `TH_LightningThrust_G5`
3. **Nome apresentado no cliente:** Blast Radius V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `12000 ms` (`delay_id=36`)
13. **Motion time:** motion=UpperShock (instant=False, speed=100); min=0.8333s / max=0.8333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=2223 delta=12
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_LightningThrust.G01.Fire; hit_fx=FC_TH_LightningThrust.G01.Hit
24. **Animações e efeitos sonoros:** motion=UpperShock; voice=N/A; sounds=vattack3, Sounds/motion/2blade_ElecCut1_Swish_01.ogg, Sounds/motion/2blade_ElecCut1_Swish_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3718"`); `skill_tree.xml` (`skillId="3718"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=12000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3719] Ion Storm VI (`MO_Elec_G6`)

1. **Skill ID:** `3719`
2. **Nome original:** `MO_Elec_G6`
3. **Nome apresentado no cliente:** Ion Storm VI
4. **Descrição original:** Inflicts [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to the target, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Deals additional damage when the target is an NPC. Consumes 10 Ion Flux.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `8000 ms` (`delay_id=35`)
13. **Motion time:** motion=ElecCut1 (instant=False, speed=100); min=0.63333344s / max=0.63333344s / anim=1.3666668s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=1353 delta=10
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e2 StatDown(physicaldefend:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_MO_Elec.G1.fire; hit_fx=FC_MO_Elec.G1.hit
24. **Animações e efeitos sonoros:** motion=ElecCut1; voice=N/A; sounds=vattack1, Sounds/motion/2blade_Rustle_Chain_01_01.ogg, Sounds/motion/2blade_Rustle_Chain_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3719"`); `skill_tree.xml` (`skillId="3719"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=8000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 200; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3720] Heavenly Judgement III (`TH_Judgement_G3`)

1. **Skill ID:** `3720`
2. **Nome original:** `TH_Judgement_G3`
3. **Nome apresentado no cliente:** Heavenly Judgement III
4. **Descrição original:** Deals wind damage to a target within 20m and up to 6 enemies within 5m of them and knocks them back. Deals additional damage when the target is an NPC. Consumes 20 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=46`)
13. **Motion time:** motion=PointShock (instant=False, speed=100); min=0.9333s / max=0.9333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 20
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4442 delta=28 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=150%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Judgement.Jude.Fire; hit_fx=FC_TH_Judgement.Jude.Hit
24. **Animações e efeitos sonoros:** motion=PointShock; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3720"`); `skill_tree.xml` (`skillId="3720"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, SP 20)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 150; Java Core: suporte a pve_damage=150% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3786] Overcharge Explosion I (`TH_ElectricBurst_G1`)

1. **Skill ID:** `3786`
2. **Nome original:** `TH_ElectricBurst_G1`
3. **Nome apresentado no cliente:** Overcharge Explosion I
4. **Descrição original:** Deals wind damage to a target within 9m and up to 4 enemies within 5m of them. Resets the cooldown of the skills Ion Storm, Blast Radius, Thunder’s Lament and Electric Descent (Palace Fall). Charges 60 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=5m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=911`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=5920 delta=35 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** penalty=TH_ElectricBurst_sys
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_TH_LightningShock.G1.fire; hit_fx=FC_TH_LightningShock.G1.hit
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3786"`); `skill_tree.xml` (`skillId="3786"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3813] Evade Current I (`TH_ElectricDodge_G1`)

1. **Skill ID:** `3813`
2. **Nome original:** `TH_ElectricDodge_G1`
3. **Nome apresentado no cliente:** Evade Current I
4. **Descrição original:** You can evade [%e1.AlwaysDodge.Count] physical attacks for [%e1.AlwaysDodge.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysDodge.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 63 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 64 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 67 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 68 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 69 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 70 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 71 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 72 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 73 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 74 (THUNDERER, race=ALL, auto=False, stigma=False), Lv 75 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=935`)
13. **Motion time:** motion=Thparry (instant=True, speed=100); min=0.0s / max=0.0s / anim=0.86666673s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 AlwaysDodge(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 3000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_offenseup.offenseup.cast_acc; fire_fx=skill_SC_buff.buff.parry_fire
24. **Animações e efeitos sonoros:** motion=Thparry; voice=N/A; sounds=Sounds/motion/2blade_Thparry_Parry_01_01.ogg, Sounds/motion/2blade_Thparry_Parry_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3813"`); `skill_tree.xml` (`skillId="3813"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3816] Chaos Wave (`TH_ACchaoswave_G1`)

1. **Skill ID:** `3816`
2. **Nome original:** `TH_ACchaoswave_G1`
3. **Nome apresentado no cliente:** Chaos Wave
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to enemies within 30m of you and causes them to become [%e1.SkillATK_Instant.AddEffect].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=30m, MaxCount=48, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `600000 ms` (`delay_id=938`)
13. **Motion time:** motion=DownATKC (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.4s (16 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=673 delta=12
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Skill_Arc.chaoswave.fire; hit_fx=FC_Skill_Arc.chaoswave.hit
24. **Animações e efeitos sonoros:** motion=DownATKC; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3816"`); `skill_tree.xml` (`skillId="3816"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=600000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> DownATKC
30. **Correções realizadas:** name: None -> DownATKC
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3826] Magnetic Discharge I (`TH_SwiftResist_new_G1`)

1. **Skill ID:** `3826`
2. **Nome original:** `TH_SwiftResist_new_G1`
3. **Nome apresentado no cliente:** Magnetic Discharge I
4. **Descrição original:** You can resist two magic attacks for 10 seconds.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 13 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=735`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 AlwaysResist(1:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_SwiftResist.G01.Fire; hit_fx=FC_TH_SwiftResist.G01.Hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3826"`); `skill_tree.xml` (`skillId="3826"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3840] Extreme Electric Descent (`EN_TH_ElectricBind_AD_G1`)

1. **Skill ID:** `3840`
2. **Nome original:** `EN_TH_ElectricBind_AD_G1`
3. **Nome apresentado no cliente:** Extreme Electric Descent
4. **Descrição original:** Deals wind damage to a target within 9m and up to 8 enemies within 7m of them and silences them for 7 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial, e3=Silence.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=22`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2330 delta=26 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Silence(:)
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** e3: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=True, elem=Air, accMod=1000, critMod=100; e3: noresist=False, elem=Fire, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_ENTH_ElectricBind.G01.fire_N; hit_fx=FC_ENTH_ElectricBind.G01.hit_N
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3840"`); `skill_tree.xml` (`skillId="3840"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial, e3=Silence conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3984] Overcharge Explosion (`TH_ElectricBoost_AD_G1`)

1. **Skill ID:** `3984`
2. **Nome original:** `TH_ElectricBoost_AD_G1`
3. **Nome apresentado no cliente:** Overcharge Explosion
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value]%%, [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value], [%e1.StatUp.StatName2] is increased by [%e1.StatUp.Value2_type2]%%, [%e2.StatUp.StatName2] is increased by [%e2.StatUp.Value2]%%. Passive Skill Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=262`)
13. **Motion time:** motion=THBurst2 (instant=False, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyAttack:20, PVEAttackRatio:200); e2 StatUp(MagicalHitAccuracy:200, attackDelay:7)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_ElectricBoost.G1.fire; hit_fx=FC_TH_ElectricBoost.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3984"`); `skill_tree.xml` (`skillId="3984"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4233] Ion Flux Overload (`TH_Overload_AD_G1`)

1. **Skill ID:** `4233`
2. **Nome original:** `TH_Overload_AD_G1`
3. **Nome apresentado no cliente:** Ion Flux Overload
4. **Descrição original:** For 30 seconds the Ion Flux required for skills will not be reduced, and [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] by [%e2.StatUp.Value2]%%, [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%, and [%e3.StatUp.StatName] by [%e3.StatUp.Value] and [%e3.StatUp.StatName2] by [%e3.StatUp.Value2]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=734`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(phyattack:70, speed:); e3 StatUp(Stagger_Arp:300, Silence_Arp:300)
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=100, r17=)
19. **Duração dos efeitos:** e1: 30000ms; e2: 30000ms; e3: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire_N; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4233"`); `skill_tree.xml` (`skillId="4233"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_TH_Overload_AD_G1 -> Ion Flux Overload; name_pt: STR_TH_Overload_AD_G1 -> Ion Flux Overload; instant_skill: None -> true
30. **Correções realizadas:** name_en: STR_TH_Overload_AD_G1 -> Ion Flux Overload; name_pt: STR_TH_Overload_AD_G1 -> Ion Flux Overload; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4234] Ion Flux Overload (Forte) (`TH_Overload_forte_AD_G1`)

1. **Skill ID:** `4234`
2. **Nome original:** `TH_Overload_forte_AD_G1`
3. **Nome apresentado no cliente:** Ion Flux Overload (Forte)
4. **Descrição original:** For [%e1.StatUp.RemainTime], [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value]%%, [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value] and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=955`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:80, attackdelay:); e2 StatUp(Stagger_Arp:300, Silence_Arp:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 35000ms; e2: 35000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire_N; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4234"`); `skill_tree.xml` (`skillId="4234"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4237] Remove Shock – Tornado (`SkillSkin_ALL_ShockReflect_G1`)

1. **Skill ID:** `4237`
2. **Nome original:** `SkillSkin_ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock – Tornado
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: stunlike
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=688`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 81 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Evade(0:stunlike, 255:); e2 StatUp(arstunlike:2000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=ALL_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** hit_fx=FC_ALL_ShockReflect.shockreflect.fire; status_fx=FC_BM_Hemicycle.Tornado.Fire
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4237"`); `skill_tree.xml` (`skillId="4237"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/EvadeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Evade, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 81 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 20; instant_skill: None -> true; e2 StatUp arStunLike: 1000 -> 2000 per Classic 5.0 client
30. **Correções realizadas:** cancel_rate: None -> 20; instant_skill: None -> true; e2 StatUp arStunLike: 1000 -> 2000 per Classic 5.0 client
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4238] Proficient Chainblade Training (`P_EQUIP_2H_blade_AD_G1`)

1. **Skill ID:** `4238`
2. **Nome original:** `P_EQUIP_2H_blade_AD_G1`
3. **Nome apresentado no cliente:** Proficient Chainblade Training
4. **Descrição original:** You wield the chainblades, but the Experiment’s Curse slows your attack speed.\nYou can use certain skills while moving.  Applicable skills: Split Thunder, Massive Thundertide, Massive Thunderstrike, Overcharge Explosion, Thunderblast, Lightning Strike, Thunder’s Lament, Fate’s Executioner, Chain of Hatred, Loaded Slash, Divine Strike, Blast Radius
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Wpn_Mastery, e2=Slow.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4238`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-7)
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=20, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4238"`); `skill_tree.xml` (`skillId="4238"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery, e2=Slow conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Inflamar aeth -> Proficient Chainblade Training
30. **Correções realizadas:** name_pt: Inflamar aeth -> Proficient Chainblade Training
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4263] Evade Current II (`TH_ElectricDodge_G2`)

1. **Skill ID:** `4263`
2. **Nome original:** `TH_ElectricDodge_G2`
3. **Nome apresentado no cliente:** Evade Current II
4. **Descrição original:** You can evade [%e1.AlwaysDodge.Count] physical attacks for [%e1.AlwaysDodge.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysDodge.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 65 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=935`)
13. **Motion time:** motion=Thparry (instant=True, speed=100); min=0.0s / max=0.0s / anim=0.86666673s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 AlwaysDodge(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 3000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_offenseup.offenseup.cast_acc; fire_fx=skill_SC_buff.buff.parry_fire
24. **Animações e efeitos sonoros:** motion=Thparry; voice=N/A; sounds=Sounds/motion/2blade_Thparry_Parry_01_01.ogg, Sounds/motion/2blade_Thparry_Parry_01_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4263"`); `skill_tree.xml` (`skillId="4263"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4504] Extreme Electric Descent (`EN_TH_ElectricBind_AD_G1_EVT`)

1. **Skill ID:** `4504`
2. **Nome original:** `EN_TH_ElectricBind_AD_G1_EVT`
3. **Nome apresentado no cliente:** Extreme Electric Descent
4. **Descrição original:** Deals wind damage to a target within 9m and up to 8 enemies within 7m of them and silences them for 7 seconds. Consumes 10 Ion Flux. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial, e3=Silence.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=Area, Opt1=7m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=22`)
13. **Motion time:** motion=THcloseaerial (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=2.3666668s (32 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** SP 10
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2330 delta=26 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Silence(:)
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** e3: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=1000, critMod=100; e2: noresist=True, elem=Air, accMod=1000, critMod=100; e3: noresist=False, elem=Fire, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_TH_Electric.Drop.cast; fire_fx=FC_ENTH_ElectricBind.G01.fire_N; hit_fx=FC_ENTH_ElectricBind.G01.hit_N
24. **Animações e efeitos sonoros:** motion=THcloseaerial; voice=N/A; sounds=vattack2, Sounds/motion/whoosh_01.ogg, Sounds/motion/2blade_ThCloseAerial_Swish_01_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4504"`); `skill_tree.xml` (`skillId="4504"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial, e3=Silence conforme cliente 5.0 (cast=0ms, cd=30000ms, SP 10)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4517] Ion Flux Overload (`TH_Overload_AD_G1_EVT`)

1. **Skill ID:** `4517`
2. **Nome original:** `TH_Overload_AD_G1_EVT`
3. **Nome apresentado no cliente:** Ion Flux Overload
4. **Descrição original:** For 30 seconds the Ion Flux required for skills will not be reduced, and [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] by [%e2.StatUp.Value2]%%, [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%, and [%e3.StatUp.StatName] by [%e3.StatUp.Value] and [%e3.StatUp.StatName2] by [%e3.StatUp.Value2]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: CHAINBLADE
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=734`)
13. **Motion time:** motion=THBurst2 (instant=True, speed=100); min=0.8333333s / max=0.8333333s / anim=1.6666667s (48 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(phyattack:70, speed:); e3 StatUp(Stagger_Arp:300, Silence_Arp:300)
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=100, r17=)
19. **Duração dos efeitos:** e1: 30000ms; e2: 30000ms; e3: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_TH_Overload.G1.fire_N; hit_fx=FC_TH_Overload.G1.hit
24. **Animações e efeitos sonoros:** motion=THBurst2; voice=N/A; sounds=vattack2, Sounds/motion/2blade_Draw_02_01.ogg, Sounds/motion/2blade_Draw_02_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4517"`); `skill_tree.xml` (`skillId="4517"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_TH_Overload_AD_G1 -> Ion Flux Overload; name_pt: STR_TH_Overload_AD_G1 -> Ion Flux Overload; instant_skill: None -> true
30. **Correções realizadas:** name_en: STR_TH_Overload_AD_G1 -> Ion Flux Overload; name_pt: STR_TH_Overload_AD_G1 -> Ion Flux Overload; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4519] Proficient Chainblade Training (`P_EQUIP_2H_blade_AD_G1_EVT`)

1. **Skill ID:** `4519`
2. **Nome original:** `P_EQUIP_2H_blade_AD_G1_EVT`
3. **Nome apresentado no cliente:** Proficient Chainblade Training
4. **Descrição original:** You wield the chainblades, but the Experiment’s Curse slows your attack speed.\nYou can use certain skills while moving.  Applicable skills: Split Thunder, Massive Thundertide, Massive Thunderstrike, Overcharge Explosion, Thunderblast, Lightning Strike, Thunder’s Lament, Fate’s Executioner, Chain of Hatred, Loaded Slash, Divine Strike, Blast Radius
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Wpn_Mastery, e2=Slow.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 66 (THUNDERER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4519`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Slow(:-7)
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=20, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4519"`); `skill_tree.xml` (`skillId="4519"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery, e2=Slow conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Inflamar aeth -> Proficient Chainblade Training
30. **Correções realizadas:** name_pt: Inflamar aeth -> Proficient Chainblade Training
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8221] Aether's Hold (`OpenAerialTH`)

1. **Skill ID:** `8221`
2. **Nome original:** `OpenAerialTH`
3. **Nome apresentado no cliente:** Aether's Hold
4. **Descrição original:** Test
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=OpenAerial.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2441 (effect1_reserved14)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** CancelRate=5; DispelCat=Stun (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3000 ms`
12. **Cooldown:** `0 ms` (`delay_id=8221`)
13. **Motion time:** motion=PhBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 OpenAerial(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_TH_ElectricBind.Bind.sts
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8221"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/OpenAerialEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=OpenAerial conforme cliente 5.0 (cast=3000ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8441] Capture (`Pulled`)

1. **Skill ID:** `8441`
2. **Nome original:** `Pulled`
3. **Nome apresentado no cliente:** Capture
4. **Descrição original:** Can't use skills and items and can't move or attack.
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=Pulled.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2659 (effect1_reserved14)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** CancelRate=5
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3000 ms`
12. **Cooldown:** `0 ms` (`delay_id=8441`)
13. **Motion time:** motion=PhBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Pulled(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=Skill_FgtStSnacher.FgtStSnacher.Sts_Snacher
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8441"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/PulledEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Pulled conforme cliente 5.0 (cast=3000ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8674] Signet Silence Effect (`ALL_StunLike_G1_Dispel`)

1. **Skill ID:** `8674`
2. **Nome original:** `ALL_StunLike_G1_Dispel`
3. **Nome apresentado no cliente:** Signet Silence Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2434 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8674`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Dispel(0:119682, 255:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8674"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Dispel conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8760] Charge Ion Flux (`EX_SP_Recover_10`)

1. **Skill ID:** `8760`
2. **Nome original:** `EX_SP_Recover_10`
3. **Nome apresentado no cliente:** Charge Ion Flux
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=SpHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2390 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8760`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SpHeal_Instant(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8760"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8761] Charge Ion Flux (`EX_SP_Recover_20`)

1. **Skill ID:** `8761`
2. **Nome original:** `EX_SP_Recover_20`
3. **Nome apresentado no cliente:** Charge Ion Flux
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=SpHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2412 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8761`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SpHeal_Instant(r1=0, r2=20, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8761"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8762] Charge Ion Flux (`EX_SP_Recover_30`)

1. **Skill ID:** `8762`
2. **Nome original:** `EX_SP_Recover_30`
3. **Nome apresentado no cliente:** Charge Ion Flux
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=SpHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2472 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8762`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SpHeal_Instant(r1=0, r2=30, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8762"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8763] Strike I (Effect) (`SO_LightningStrike_G1_Sys`)

1. **Skill ID:** `8763`
2. **Nome original:** `SO_LightningStrike_G1_Sys`
3. **Nome apresentado no cliente:** Strike I (Effect)
4. **Descrição original:** Strike I (Effect)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2400 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8763`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(parry:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 12000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8763"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8764] Strike II (Effect) (`SO_LightningStrike_G2_Sys`)

1. **Skill ID:** `8764`
2. **Nome original:** `SO_LightningStrike_G2_Sys`
3. **Nome apresentado no cliente:** Strike II (Effect)
4. **Descrição original:** Strike II (Effect)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2401 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8764`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(parry:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 12000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8764"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8765] Strike III (Effect) (`SO_LightningStrike_G3_Sys`)

1. **Skill ID:** `8765`
2. **Nome original:** `SO_LightningStrike_G3_Sys`
3. **Nome apresentado no cliente:** Strike III (Effect)
4. **Descrição original:** Strike III (Effect)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2402 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8765`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(parry:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 12000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8765"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8766] Strike IV (Effect) (`SO_LightningStrike_G4_Sys`)

1. **Skill ID:** `8766`
2. **Nome original:** `SO_LightningStrike_G4_Sys`
3. **Nome apresentado no cliente:** Strike IV (Effect)
4. **Descrição original:** Strike IV (Effect)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2403 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8766`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(parry:250)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 12000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8766"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8767] Strike V (Effect) (`SO_LightningStrike_G5_Sys`)

1. **Skill ID:** `8767`
2. **Nome original:** `SO_LightningStrike_G5_Sys`
3. **Nome apresentado no cliente:** Strike V (Effect)
4. **Descrição original:** Strike V (Effect)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2404 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8767`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(parry:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 12000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8767"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8768] Flash Shield (`TH_ThunderReflect_Proc`)

1. **Skill ID:** `8768`
2. **Nome original:** `TH_ThunderReflect_Proc`
3. **Nome apresentado no cliente:** Flash Shield
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Snare.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2483 (effect2_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8768`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Snare(:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 2000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=Skill_FgtStSnacher.FgtStSnacher.Sts_Snacher
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8768"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Snare conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: O campo de tremores está dificultando a execução. Sua velocidade de movimento é reduzida. -> Flash Shield
30. **Correções realizadas:** name_pt: O campo de tremores está dificultando a execução. Sua velocidade de movimento é reduzida. -> Flash Shield
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8846] Massive Thunderstrike Effect (`TH_LightningThunder_skillreset`)

1. **Skill ID:** `8846`
2. **Nome original:** `TH_LightningThunder_skillreset`
3. **Nome apresentado no cliente:** Massive Thunderstrike Effect
4. **Descrição original:** Massive Thunderstrike Effect
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SkillCooltimeReset.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3144 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8846`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SkillCooltimeReset(r1=Delay_ID, r2=73, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=0, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8846"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillCooltimeReset conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** delay_ids: None -> 73 732 735 736
30. **Correções realizadas:** delay_ids: None -> 73 732 735 736
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8860] Teleport Effect (`WI_DimensionDoor_pvp_sys`)

1. **Skill ID:** `8860`
2. **Nome original:** `WI_DimensionDoor_pvp_sys`
3. **Nome apresentado no cliente:** Teleport Effect
4. **Descrição original:** Teleport Effect
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2668 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8860`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(Allspeed:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 7000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_ST_spinK_high.G1.interval
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8860"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Seu ataque físico e mágico aumentou significativamente à medida que sua confiança na sua vitória cresceu. -> Teleport Effect
30. **Correções realizadas:** name_pt: Seu ataque físico e mágico aumentou significativamente à medida que sua confiança na sua vitória cresceu. -> Teleport Effect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9123] Reset Effect (`TH_ElectricBurst_sys`)

1. **Skill ID:** `9123`
2. **Nome original:** `TH_ElectricBurst_sys`
3. **Nome apresentado no cliente:** Reset Effect
4. **Descrição original:** Reset Effect
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SpHeal_Instant, e2=SkillCooltimeReset.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3786 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9123`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SpHeal_Instant(r1=0, r2=60, r17=); e2 SkillCooltimeReset(r1=Delay_ID, r2=35, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=0, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9123"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SPHealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpHeal_Instant, e2=SkillCooltimeReset conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)
