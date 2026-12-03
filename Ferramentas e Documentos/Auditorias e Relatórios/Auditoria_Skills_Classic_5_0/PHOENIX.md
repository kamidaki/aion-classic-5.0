# Inventário Técnico de Skills — PHOENIX (incl. base ENGINEER / GUNNER) (Aion Classic 5.0)

## A. Identificação da Classe

- **Nome:** PHOENIX (incl. base ENGINEER / GUNNER)
- **Class ID:** `22`
- **Classes de referência no cliente oficial:** `GUNNER`
- **Quantidade total de magias (diretas + subskills/procs/penalties):** `144` (`124` diretas + `20` relacionadas)
- **Quantidade de magias passivas:** `31`
- **Quantidade de magias ativas (Active/Toggle/Maintain/Charge/Provoked):** `113`
- **Quantidade de chains:** `51`
- **Quantidade de magias com comportamento Java próprio:** `58`
- **Quantidade de magias corrigidas:** `76`
- **Quantidade de magias que já estavam corretas:** `68`
- **Quantidade de magias que necessitaram de novos comportamentos Java:** `11`

> **Referências relativas:** Fonte oficial extraída em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data/skills/client_skills.xml` (confirmado via engenharia reversa do binário oficial como perfil `BASE` / `g_ServerType=1`); servidor de referência em `Código Fonte - Emulador/game-server-gameforge/`.

- Java/XML: `WeaponTypeWrapper` `GUN_1H <-> GUN`; `MpAttackInstantEffect` delta fix; 17 `pvp_damage` + 16 motions + 11 `enchant_add_dmg`; Sweep: `DispelEffect.java` + `<dispel>` preenchido em 22 skills `GU_VASSBLASTER_1_*` e `GU_SOULBREAKCANNON_*`.

---

## B. Inventário Individual das Magias

### [4] Basic Garment (`P_EQUIP_EnhancedCloth_G1`)

1. **Skill ID:** `4`
2. **Nome original:** `P_EQUIP_EnhancedCloth_G1`
3. **Nome apresentado no cliente:** Basic Garment
4. **Descrição original:** Allows you to wear clothing. A skill to be proud of.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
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

### [12] Advanced Leather Armour Proficiency I (`P_EQUIP_Leather_G1`)

1. **Skill ID:** `12`
2. **Nome original:** `P_EQUIP_Leather_G1`
3. **Nome apresentado no cliente:** Advanced Leather Armour Proficiency I
4. **Descrição original:** Grants Advanced Leather Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 10 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=12`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="12"`); `skill_tree.xml` (`skillId="12"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [19] Advanced Dual-Wielding I (`P_EQUIP_Dual_G1`)

1. **Skill ID:** `19`
2. **Nome original:** `P_EQUIP_Dual_G1`
3. **Nome apresentado no cliente:** Advanced Dual-Wielding I
4. **Descrição original:** Allows you to use dual weapons skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Dual.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Dual(r1=0, r2=40, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="19"`); `skill_tree.xml` (`skillId="19"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponDualEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Dual conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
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
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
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

### [112] Evasion Rate Increase I (`P_StatBoostDodge_G1`)

1. **Skill ID:** `112`
2. **Nome original:** `P_StatBoostDodge_G1`
3. **Nome apresentado no cliente:** Evasion Rate Increase I
4. **Descrição original:** Increases the evasion rate.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 6 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=79`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(dodge:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="112"`); `skill_tree.xml` (`skillId="112"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [133] Evasion Rate Increase II (`P_StatBoostDodge_G2`)

1. **Skill ID:** `133`
2. **Nome original:** `P_StatBoostDodge_G2`
3. **Nome apresentado no cliente:** Evasion Rate Increase II
4. **Descrição original:** Increases the evasion rate.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 31 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=79`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(dodge:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="133"`); `skill_tree.xml` (`skillId="133"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [134] Evasion Rate Increase III (`P_StatBoostDodge_G3`)

1. **Skill ID:** `134`
2. **Nome original:** `P_StatBoostDodge_G3`
3. **Nome apresentado no cliente:** Evasion Rate Increase III
4. **Descrição original:** Increases the evasion rate.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 41 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=79`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(dodge:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="134"`); `skill_tree.xml` (`skillId="134"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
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
7. **Nível e requisitos:** Lv 40 (GUNNER, race=ALL, auto=False, stigma=False)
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

### [3997] Flame Revolver (`P_EQUIP_EnhancedGun_G1`)

1. **Skill ID:** `3997`
2. **Nome original:** `P_EQUIP_EnhancedGun_G1`
3. **Nome apresentado no cliente:** Flame Revolver
4. **Descrição original:** Allows the use of a Flame Revolver.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3997`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=20, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3997"`); `skill_tree.xml` (`skillId="3997"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3998] Advanced Flame Revolver I (`P_EQUIP_Gun_G1`)

1. **Skill ID:** `3998`
2. **Nome original:** `P_EQUIP_Gun_G1`
3. **Nome apresentado no cliente:** Advanced Flame Revolver I
4. **Descrição original:** Enables the skilled use of a Flame Revolver.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 10 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3998`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=24, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3998"`); `skill_tree.xml` (`skillId="3998"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3999] Advanced Flame Revolver II (`P_EQUIP_Gun_G2`)

1. **Skill ID:** `3999`
2. **Nome original:** `P_EQUIP_Gun_G2`
3. **Nome apresentado no cliente:** Advanced Flame Revolver II
4. **Descrição original:** Enables the skilled use of a Flame Revolver.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 25 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3999`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=30, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3999"`); `skill_tree.xml` (`skillId="3999"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4000] Advanced Flame Revolver III (`P_EQUIP_Gun_G3`)

1. **Skill ID:** `4000`
2. **Nome original:** `P_EQUIP_Gun_G3`
3. **Nome apresentado no cliente:** Advanced Flame Revolver III
4. **Descrição original:** Enables the skilled use of a Flame Revolver.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 40 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4000`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=34, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4000"`); `skill_tree.xml` (`skillId="4000"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4001] Advanced Flame Revolver IV (`P_EQUIP_Gun_G4`)

1. **Skill ID:** `4001`
2. **Nome original:** `P_EQUIP_Gun_G4`
3. **Nome apresentado no cliente:** Advanced Flame Revolver IV
4. **Descrição original:** Enables the skilled use of a Flame Revolver.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 50 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4001`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=38, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4001"`); `skill_tree.xml` (`skillId="4001"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4002] Winged Defence (`GU_SeraphicGun_G1`)

1. **Skill ID:** `4002`
2. **Nome original:** `GU_SeraphicGun_G1`
3. **Nome apresentado no cliente:** Winged Defence
4. **Descrição original:** Increases your physical defence while flying.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4002`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(physicalDefend:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4002"`); `skill_tree.xml` (`skillId="4002"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4003] Flight: Phoenix Blessing (`GU_GunnersGift_G1`)

1. **Skill ID:** `4003`
2. **Nome original:** `GU_GunnersGift_G1`
3. **Nome apresentado no cliente:** Flight: Phoenix Blessing
4. **Descrição original:** Increases accuracy, knowledge and flight speed while you are flying.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost, e3=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4003`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(AGI:10); e2 StatBoost(KNO:10); e3 StatBoost(FlySpeed:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4003"`); `skill_tree.xml` (`skillId="4003"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost, e3=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4004] Magic Eye of Clarity I (`Gu_MagicalSearchEye_G1`)

1. **Skill ID:** `4004`
2. **Nome original:** `Gu_MagicalSearchEye_G1`
3. **Nome apresentado no cliente:** Magic Eye of Clarity I
4. **Descrição original:** For [%e1.Search.RemainTime], you can see a target in its advanced hide mode.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Search.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 28 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=1800`)
13. **Motion time:** motion=buff2 (instant=True, speed=100); min=1.3000001s / max=1.3000001s / anim=1.8000001s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 152 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Search(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_MagicalSearchEye.G1.fire; hit_fx=fc_Gu_MagicalSearchEye.G1.hit
24. **Animações e efeitos sonoros:** motion=buff2; voice=N/A; sounds=Sounds/motion/swish_4.ogg, Sounds/motion/class_gun_put_in_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4004"`); `skill_tree.xml` (`skillId="4004"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SearchEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Search conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 152 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4005] Heavy Projectile I (`Gu_HeavyFireChain_G1`)

1. **Skill ID:** `4005`
2. **Nome original:** `Gu_HeavyFireChain_G1`
3. **Nome apresentado no cliente:** Heavy Projectile I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and causes an additional [%e1.SpellATK_Instant.AddDamage] damage if the target is a player. Chain Skill Level 3 Chain Fire – Heavy Projectile  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False), Lv 25 (GUNNER, race=ALL, auto=False, stigma=False), Lv 26 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainA_2th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1801`)
13. **Motion time:** motion=rapidshot4 (instant=False, speed=100); min=0.2997s / max=0.7992s / anim=1.6666667s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 218 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1038 delta=56 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=30%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainA_2th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Heavy.fire; hit_fx=FC_EN_FireChain.Heavy.hit; ammo_fx=FC_EN_FireChain.Heavy.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot4; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4005"`); `skill_tree.xml` (`skillId="4005"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 218 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; chain_skill_prob: 100 -> removed; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; chain_skill_prob: 100 -> removed; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4006] Debilitating Volley I (`Gu_CurbingFireChain_G1`)

1. **Skill ID:** `4006`
2. **Nome original:** `Gu_CurbingFireChain_G1`
3. **Nome apresentado no cliente:** Debilitating Volley I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m. Multicast 2 times Chain Skill Level 2 Headshot – Debilitating Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (GUNNER, race=ALL, auto=False, stigma=False), Lv 14 (GUNNER, race=ALL, auto=False, stigma=False), Lv 15 (GUNNER, race=ALL, auto=False, stigma=False), Lv 16 (GUNNER, race=ALL, auto=False, stigma=False), Lv 17 (GUNNER, race=ALL, auto=False, stigma=False), Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainB_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1803`)
13. **Motion time:** motion=Checkshot (instant=False, speed=100); min=0.528s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 16 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=159 delta=24 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_2th_1 (time=10000ms, prob=100%, alter=True, self=2); pre=E_ChainB_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_Gu_CurbingFireChain.G1.fire; hit_fx=FC_Gu_CurbingFireChain.G1.hit; ammo_fx=FC_Gu_CurbingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Checkshot; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4006"`); `skill_tree.xml` (`skillId="4006"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 16 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4007] Debilitating Volley II (`Gu_CurbingFireChain_G2`)

1. **Skill ID:** `4007`
2. **Nome original:** `Gu_CurbingFireChain_G2`
3. **Nome apresentado no cliente:** Debilitating Volley II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m. Multicast 2 times Chain Skill Level 2 Headshot – Debilitating Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 28 (GUNNER, race=ALL, auto=False, stigma=False), Lv 29 (GUNNER, race=ALL, auto=False, stigma=False), Lv 30 (GUNNER, race=ALL, auto=False, stigma=False), Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainB_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1803`)
13. **Motion time:** motion=Checkshot (instant=False, speed=100); min=0.528s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 21 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=190 delta=28 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_2th_1 (time=10000ms, prob=100%, alter=True, self=2); pre=E_ChainB_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_Gu_CurbingFireChain.G1.fire; hit_fx=FC_Gu_CurbingFireChain.G1.hit; ammo_fx=FC_Gu_CurbingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Checkshot; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4007"`); `skill_tree.xml` (`skillId="4007"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 21 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4008] Debilitating Volley III (`Gu_CurbingFireChain_G3`)

1. **Skill ID:** `4008`
2. **Nome original:** `Gu_CurbingFireChain_G3`
3. **Nome apresentado no cliente:** Debilitating Volley III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m. Multicast 2 times Chain Skill Level 2 Headshot – Debilitating Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainB_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1803`)
13. **Motion time:** motion=Checkshot (instant=False, speed=100); min=0.528s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 28 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=222 delta=31 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_2th_1 (time=10000ms, prob=100%, alter=True, self=2); pre=E_ChainB_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_Gu_CurbingFireChain.G1.fire; hit_fx=FC_Gu_CurbingFireChain.G1.hit; ammo_fx=FC_Gu_CurbingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Checkshot; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4008"`); `skill_tree.xml` (`skillId="4008"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 28 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4009] Debilitating Volley IV (`Gu_CurbingFireChain_G4`)

1. **Skill ID:** `4009`
2. **Nome original:** `Gu_CurbingFireChain_G4`
3. **Nome apresentado no cliente:** Debilitating Volley IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m. Multicast 2 times Chain Skill Level 2 Headshot – Debilitating Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainB_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1803`)
13. **Motion time:** motion=Checkshot (instant=False, speed=100); min=0.528s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 37 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=250 delta=38 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_2th_1 (time=10000ms, prob=100%, alter=True, self=2); pre=E_ChainB_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_Gu_CurbingFireChain.G1.fire; hit_fx=FC_Gu_CurbingFireChain.G1.hit; ammo_fx=FC_Gu_CurbingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Checkshot; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4009"`); `skill_tree.xml` (`skillId="4009"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 37 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4017] Controlled Evasion I (`GU_CheckingToAvoid_G1`)

1. **Skill ID:** `4017`
2. **Nome original:** `GU_CheckingToAvoid_G1`
3. **Nome apresentado no cliente:** Controlled Evasion I
4. **Descrição original:** For [%e1.AlwaysDodge.RemainTime] you can evade [%e1.AlwaysDodge.Count] physical attacks or resist [%e2.AlwaysResist.Count] magic attacks.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysDodge, e2=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1804`)
13. **Motion time:** motion=PhBurst (instant=True, speed=50); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 55 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 AlwaysDodge(1:); e2 AlwaysResist(1:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 8000ms; e2: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_GU_CheckingToAvoid.G1.fire; hit_fx=fc_GU_CheckingToAvoid.G1.hit
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4017"`); `skill_tree.xml` (`skillId="4017"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge, e2=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 55 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; weapon: None -> GUN
30. **Correções realizadas:** instant_skill: None -> true; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4018] Disrupter Shot I (`Gu_CrackSnipe_G1`)

1. **Skill ID:** `4018`
2. **Nome original:** `Gu_CrackSnipe_G1`
3. **Nome apresentado no cliente:** Disrupter Shot I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic fire damage to a target at a distance of up to [%First_Target_Valid_Distance]m away. Reduces target's [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime] and reduces attack speed. If applied to a target immune to attack-speed reduction, this deals additional damage of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Slow, e4=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1806`)
13. **Motion time:** motion=FocusShot2 (instant=False, speed=100); min=1.155s / max=1.155s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 50 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=129 delta=17 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendFire:90); e3 Slow(:-35)
18. **Efeitos secundários:** e4 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 10000ms; e3: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100; e4: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_CrackSnipe.G1.fire; hit_fx=FC_Gu_CrackSnipe.G1.hit; ammo_fx=FC_Gu_CrackSnipe.G1.ammo_r2
24. **Animações e efeitos sonoros:** motion=FocusShot2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4018"`); `skill_tree.xml` (`skillId="4018"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Slow, e4=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 50 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4030] Sweet Dreams I (`Gu_BindingCannon_1_G1`)

1. **Skill ID:** `4030`
2. **Nome original:** `Gu_BindingCannon_1_G1`
3. **Nome apresentado no cliente:** Sweet Dreams I
4. **Descrição original:** Forces a target within [%First_Target_Valid_Distance]m to fall asleep for [%e1.Sleep.RemainTime] sec. and increases its [%e2.StatUp.StatName]. If the target is a player, the duration is reduced.
5. **Descrição técnica do comportamento:** `Physical/Debuff` (`Active`), efeitos: e1=Sleep, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Physical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=1807`)
13. **Motion time:** motion=FocusShot2 (instant=False, speed=100); min=1.155s / max=1.155s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 50 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=50%
17. **Buffs e debuffs aplicados:** e1 Sleep(:); e2 StatUp(ElementalDefendAll:600)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 12000ms; e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_BindingCannon.G1.cast_3; fire_fx=FC_Gu_BindingCannon.G1.fire; hit_fx=FC_Gu_BindingCannon.G1.hit; status_fx=FC_Gu_BindingCannon.G1.sts; ammo_fx=FC_Gu_BindingCannon.G1.ammo
24. **Animações e efeitos sonoros:** motion=FocusShot2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4030"`); `skill_tree.xml` (`skillId="4030"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 50 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15
30. **Correções realizadas:** cancel_rate: None -> 15
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4031] Pistol Shot I (`En_DoubleFireChain_G1`)

1. **Skill ID:** `4031`
2. **Nome original:** `En_DoubleFireChain_G1`
3. **Nome apresentado no cliente:** Pistol Shot I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and slows the target with a certain probability. Chain Skill Level 1 After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 2 (GUNNER, race=ALL, auto=False, stigma=False), Lv 3 (GUNNER, race=ALL, auto=False, stigma=False), Lv 4 (GUNNER, race=ALL, auto=False, stigma=False), Lv 5 (GUNNER, race=ALL, auto=False, stigma=False), Lv 6 (GUNNER, race=ALL, auto=False, stigma=False), Lv 7 (GUNNER, race=ALL, auto=False, stigma=False), Lv 8 (GUNNER, race=ALL, auto=False, stigma=False), Lv 9 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1861`)
13. **Motion time:** motion=rapidshot1 (instant=False, speed=100); min=0.33s / max=0.9s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 8 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=185 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvP=30%
17. **Buffs e debuffs aplicados:** e2 Snare(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms (rand -3000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.Double.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4031"`); `skill_tree.xml` (`skillId="4031"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 8 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; weapon: None -> GUN; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; weapon: None -> GUN; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4032] Pistol Shot II (`En_DoubleFireChain_G2`)

1. **Skill ID:** `4032`
2. **Nome original:** `En_DoubleFireChain_G2`
3. **Nome apresentado no cliente:** Pistol Shot II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and slows the target with a certain probability. Chain Skill Level 1 After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (GUNNER, race=ALL, auto=False, stigma=False), Lv 17 (GUNNER, race=ALL, auto=False, stigma=False), Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1861`)
13. **Motion time:** motion=rapidshot1 (instant=False, speed=100); min=0.33s / max=0.9s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 24 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=218 delta=14 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvP=30%
17. **Buffs e debuffs aplicados:** e2 Snare(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms (rand -3000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.Double.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4032"`); `skill_tree.xml` (`skillId="4032"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 24 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; weapon: None -> GUN; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; weapon: None -> GUN; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4033] Pistol Shot III (`Gu_DoubleFireChain_G3`)

1. **Skill ID:** `4033`
2. **Nome original:** `Gu_DoubleFireChain_G3`
3. **Nome apresentado no cliente:** Pistol Shot III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and slows the target with a certain probability. Chain Skill Level 1 After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1861`)
13. **Motion time:** motion=rapidshot1 (instant=False, speed=100); min=0.33s / max=0.9s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 38 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=254 delta=17 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvP=30%
17. **Buffs e debuffs aplicados:** e2 Snare(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms (rand -3000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.Double.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4033"`); `skill_tree.xml` (`skillId="4033"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 38 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4034] Pistol Shot IV (`Gu_DoubleFireChain_G4`)

1. **Skill ID:** `4034`
2. **Nome original:** `Gu_DoubleFireChain_G4`
3. **Nome apresentado no cliente:** Pistol Shot IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and slows the target with a certain probability. Chain Skill Level 1 After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1861`)
13. **Motion time:** motion=rapidshot1 (instant=False, speed=100); min=0.33s / max=0.9s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 81 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=290 delta=17 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvP=30%
17. **Buffs e debuffs aplicados:** e2 Snare(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms (rand -3000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.Double.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4034"`); `skill_tree.xml` (`skillId="4034"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 81 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4035] Pistol Shot V (`Gu_DoubleFireChain_G5`)

1. **Skill ID:** `4035`
2. **Nome original:** `Gu_DoubleFireChain_G5`
3. **Nome apresentado no cliente:** Pistol Shot V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and slows the target with a certain probability. Chain Skill Level 1 After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 69 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1861`)
13. **Motion time:** motion=rapidshot1 (instant=False, speed=100); min=0.33s / max=0.9s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 93 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=321 delta=21 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvP=30%
17. **Buffs e debuffs aplicados:** e2 Snare(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms (rand -3000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.Double.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4035"`); `skill_tree.xml` (`skillId="4035"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 93 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4044] Fissure Cannonball I (`Gu_ArmorBreak_G1`)

1. **Skill ID:** `4044`
2. **Nome original:** `Gu_ArmorBreak_G1`
3. **Nome apresentado no cliente:** Fissure Cannonball I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m. For [%e2.StatDown.RemainTime] the target’s [%e2.StatDown.StatName] effect is reduced by [%e2.StatDown.Value], and their HP regeneration is reduced by [%e3.DeboostHealAmount.DeBoostPenalty]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=DeBoostHealAmount.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1808`)
13. **Motion time:** motion=PointFire1 (instant=False, speed=100); min=0.627s / max=0.627s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 252 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=935 delta=4 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:400); e3 DeBoostHealAmount(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 18000ms; e3: 18000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_ArmorBreak.G1.fire; hit_fx=fc_Gu_ArmorBreak.G1.hit; ammo_fx=fc_Gu_ArmorBreak.G1.ammo
24. **Animações e efeitos sonoros:** motion=PointFire1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4044"`); `skill_tree.xml` (`skillId="4044"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeboostHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=DeBoostHealAmount conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 252 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4047] Lifeline Penetration I (`Gu_VeinSnipe_G1`)

1. **Skill ID:** `4047`
2. **Nome original:** `Gu_VeinSnipe_G1`
3. **Nome apresentado no cliente:** Lifeline Penetration I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target up to [%First_Target_Valid_Distance]m away and binds them for [%e2.bind.RandomTime]–[%e2.bind.RemainTime]. If the skill is used on a target that is immune to binding, it deals additional damage of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Bind, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1809`)
13. **Motion time:** motion=FocusShot1 (instant=False, speed=100); min=1.155s / max=1.155s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 318 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2089 delta=6 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=45%
17. **Buffs e debuffs aplicados:** e2 Bind(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=air, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_VeinSnipe.G1.fire; hit_fx=fc_Gu_VeinSnipe.G1.hit; ammo_fx=fc_Gu_VeinSnipe.G1.ammo; interval_hit_fx=FC_STS.sts.Bleed_int
24. **Animações e efeitos sonoros:** motion=FocusShot1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_load.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4047"`); `skill_tree.xml` (`skillId="4047"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Bind, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 318 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: 65 -> 45
30. **Correções realizadas:** pvp_damage: 65 -> 45
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4049] Target Weakpoint I (`Gu_AimingStrike_G1`)

1. **Skill ID:** `4049`
2. **Nome original:** `Gu_AimingStrike_G1`
3. **Nome apresentado no cliente:** Target Weakpoint I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target in shock.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; TargetStatus: stunlike
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=1810`)
13. **Motion time:** motion=StrikeShot2 (instant=False, speed=60); min=1.2321s / max=1.2322s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 114 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=510 delta=15 elem=air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_AimingStrike.G1.fire; hit_fx=fc_Gu_AimingStrike.G1.hit; ammo_fx=fc_Gu_AimingStrike.G1.ammo
24. **Animações e efeitos sonoros:** motion=StrikeShot2; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4049"`); `skill_tree.xml` (`skillId="4049"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=500ms, MP 114 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4053] Magic Force I (`Gu_MagicalStrength_G1`)

1. **Skill ID:** `4053`
2. **Nome original:** `Gu_MagicalStrength_G1`
3. **Nome apresentado no cliente:** Magic Force I
4. **Descrição original:** Use your DP to increase [%e1.StatUp.StatName] by and [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%% for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=1813`)
13. **Motion time:** motion=buff1 (instant=False, speed=100); min=1.089s / max=1.089s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:146, AttackDelay:15)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 120000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_MagicalStrength.G1.fire
24. **Animações e efeitos sonoros:** motion=buff1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_put_in_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4053"`); `skill_tree.xml` (`skillId="4053"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4054] Magical Bombardment I (`Gu_CondensedBlaster_1_G1`)

1. **Skill ID:** `4054`
2. **Nome original:** `Gu_CondensedBlaster_1_G1`
3. **Nome apresentado no cliente:** Magical Bombardment I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target at up to [%First_Target_Valid_Distance]m distance and to ten additional enemies within a 10m radius around the target.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False), Lv 42 (GUNNER, race=ALL, auto=False, stigma=False), Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=10, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1815`)
13. **Motion time:** motion=StrikeShot2 (instant=False, speed=100); min=1.2321s / max=1.2322s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 292 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=763 delta=36 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_CondensedBlaster.G1.cast_3; fire_fx=FC_Gu_CondensedBlaster.G1.fire; hit_fx=FC_Gu_CondensedBlaster.G1.hit; ammo_fx=FC_Gu_CondensedBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=StrikeShot2; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4054"`); `skill_tree.xml` (`skillId="4054"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 292 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15
30. **Correções realizadas:** cancel_rate: None -> 15
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4055] Magical Bombardment II (`Gu_CondensedBlaster_1_G2`)

1. **Skill ID:** `4055`
2. **Nome original:** `Gu_CondensedBlaster_1_G2`
3. **Nome apresentado no cliente:** Magical Bombardment II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target at up to [%First_Target_Valid_Distance]m distance and to ten additional enemies within a 10m radius around the target.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False), Lv 57 (GUNNER, race=ALL, auto=False, stigma=False), Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=10, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1815`)
13. **Motion time:** motion=StrikeShot2 (instant=False, speed=100); min=1.2321s / max=1.2322s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 317 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=837 delta=39 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_CondensedBlaster.G1.cast_3; fire_fx=FC_Gu_CondensedBlaster.G1.fire; hit_fx=FC_Gu_CondensedBlaster.G1.hit; ammo_fx=FC_Gu_CondensedBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=StrikeShot2; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4055"`); `skill_tree.xml` (`skillId="4055"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 317 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15
30. **Correções realizadas:** cancel_rate: None -> 15
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4060] Enhance Magic Projectile I (`Gu_EmpowerAmmo_G1`)

1. **Skill ID:** `4060`
2. **Nome original:** `Gu_EmpowerAmmo_G1`
3. **Nome apresentado no cliente:** Enhance Magic Projectile I
4. **Descrição original:** For [%e1.Provoker.RemainTime], when you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to additionally inflict [%e1.Provoker.OtherSkill.e1.ProcATK_Instant.Damage] damage to the target, increase [%e3.OneTimeBoostSkillAttack.AttackType] by [%e3.OneTimeBoostSkillAttack.BonusRate]%%, and boost your attack against other players. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Provoker, e2=StatUp, e3=OneTimeBoostSkillAttack.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1818`)
13. **Motion time:** motion=buff1 (instant=False, speed=100); min=1.089s / max=1.089s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 142 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(PvPAttackRatio:100)
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=Gu_EmpowerAmmo_G1_Proc); e3 OneTimeBoostSkillAttack(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** e1: 8000ms; e2: 8000ms; e3: 8000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=1000; e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_EmpowerAmmo.G1.fire; hit_fx=fc_Gu_EmpowerAmmo.G1.hit
24. **Animações e efeitos sonoros:** motion=buff1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_put_in_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4060"`); `skill_tree.xml` (`skillId="4060"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/OneTimeBoostSkillAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=StatUp, e3=OneTimeBoostSkillAttack conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 142 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4062] Insert Magic Projectile I (`Gu_FireChainReload_G1`)

1. **Skill ID:** `4062`
2. **Nome original:** `Gu_FireChainReload_G1`
3. **Nome apresentado no cliente:** Insert Magic Projectile I
4. **Descrição original:** The cooldowns of all your skills have been reset.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SkillCooltimeReset.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `600000 ms` (`delay_id=2200`)
13. **Motion time:** motion=Reload (instant=False, speed=100); min=0.726s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 43 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SkillCooltimeReset(r1=Delay_ID_Range, r2=1, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=0, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_FireChainReload.G1.fire; hit_fx=fc_Gu_FireChainReload.G1.hit
24. **Animações e efeitos sonoros:** motion=Reload; voice=N/A; sounds=Sounds/motion/class_gun_reload_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4062"`); `skill_tree.xml` (`skillId="4062"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillCooltimeReset conforme cliente 5.0 (cast=0ms, cd=600000ms, MP 43 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4063] Load Magic Projectile I (`Gu_FireChainRefresh_G1`)

1. **Skill ID:** `4063`
2. **Nome original:** `Gu_FireChainRefresh_G1`
3. **Nome apresentado no cliente:** Load Magic Projectile I
4. **Descrição original:** Causes up to [%e1.OneTimeBoostSkillCritical.BoostCount] Crit Strikes for [%e1.OneTimeBoostSkillCritical.RemainTime].\nStigma skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=OneTimeBoostSkillCritical.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1820`)
13. **Motion time:** motion=Reload (instant=True, speed=100); min=0.726s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 87 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 OneTimeBoostSkillCritical(1:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_FireChainRefresh.G1.fire; hit_fx=fc_Gu_FireChainRefresh.G1.hit
24. **Animações e efeitos sonoros:** motion=Reload; voice=N/A; sounds=Sounds/motion/class_gun_reload_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4063"`); `skill_tree.xml` (`skillId="4063"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/OneTimeBoostSkillCriticalEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=OneTimeBoostSkillCritical conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 87 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4064] Headshot I (`Gu_ForeHeadSnipe_G1`)

1. **Skill ID:** `4064`
2. **Nome original:** `Gu_ForeHeadSnipe_G1`
3. **Nome apresentado no cliente:** Headshot I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m and puts them into a stunned state for [%e2.Stun.RemainTime]. If used on a target immune to stunning, the caster gains 1 pip of Overcharge Energy. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (GUNNER, race=ALL, auto=False, stigma=False), Lv 14 (GUNNER, race=ALL, auto=False, stigma=False), Lv 15 (GUNNER, race=ALL, auto=False, stigma=False), Lv 16 (GUNNER, race=ALL, auto=False, stigma=False), Lv 17 (GUNNER, race=ALL, auto=False, stigma=False), Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1802`)
13. **Motion time:** motion=Focusshot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 25 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=230 delta=13 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=50; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_1th_1 (time=10000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_GU_ForeHeadSnipe.G1.fire; hit_fx=FC_GU_ForeHeadSnipe.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_GU_ForeHeadSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=Focusshot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4064"`); `skill_tree.xml` (`skillId="4064"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 25 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4065] Headshot II (`Gu_ForeHeadSnipe_G2`)

1. **Skill ID:** `4065`
2. **Nome original:** `Gu_ForeHeadSnipe_G2`
3. **Nome apresentado no cliente:** Headshot II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m and puts them into a stunned state for [%e2.Stun.RemainTime]. If used on a target immune to stunning, the caster gains 1 pip of Overcharge Energy. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (GUNNER, race=ALL, auto=False, stigma=False), Lv 29 (GUNNER, race=ALL, auto=False, stigma=False), Lv 30 (GUNNER, race=ALL, auto=False, stigma=False), Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1802`)
13. **Motion time:** motion=Focusshot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 29 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=272 delta=16 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=50; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_1th_1 (time=10000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_GU_ForeHeadSnipe.G1.fire; hit_fx=FC_GU_ForeHeadSnipe.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_GU_ForeHeadSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=Focusshot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4065"`); `skill_tree.xml` (`skillId="4065"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 29 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4066] Headshot III (`Gu_ForeHeadSnipe_G3`)

1. **Skill ID:** `4066`
2. **Nome original:** `Gu_ForeHeadSnipe_G3`
3. **Nome apresentado no cliente:** Headshot III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m and puts them into a stunned state for [%e2.Stun.RemainTime]. If used on a target immune to stunning, the caster gains 1 pip of Overcharge Energy. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1802`)
13. **Motion time:** motion=Focusshot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 34 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=315 delta=18 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=50; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_1th_1 (time=10000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_GU_ForeHeadSnipe.G1.fire; hit_fx=FC_GU_ForeHeadSnipe.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_GU_ForeHeadSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=Focusshot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4066"`); `skill_tree.xml` (`skillId="4066"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 34 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4067] Headshot IV (`Gu_ForeHeadSnipe_G4`)

1. **Skill ID:** `4067`
2. **Nome original:** `Gu_ForeHeadSnipe_G4`
3. **Nome apresentado no cliente:** Headshot IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m and puts them into a stunned state for [%e2.Stun.RemainTime]. If used on a target immune to stunning, the caster gains 1 pip of Overcharge Energy. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1802`)
13. **Motion time:** motion=Focusshot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 41 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=356 delta=21 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=50; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_1th_1 (time=10000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_GU_ForeHeadSnipe.G1.fire; hit_fx=FC_GU_ForeHeadSnipe.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_GU_ForeHeadSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=Focusshot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4067"`); `skill_tree.xml` (`skillId="4067"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 41 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4075] Between the Eyes I (`Gu_SunningShot_G1`)

1. **Skill ID:** `4075`
2. **Nome original:** `Gu_SunningShot_G1`
3. **Nome apresentado no cliente:** Between the Eyes I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and stuns them for [%e2.Stun.RemainTime]. If used on a target immune to stunning, the caster gains 1 pip of Overcharge Energy. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1821`)
13. **Motion time:** motion=FocusShot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 100 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=594 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_GU_SunningShot.G1.fire; hit_fx=FC_GU_SunningShot.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_GU_SunningShot.G1.ammo
24. **Animações e efeitos sonoros:** motion=FocusShot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4075"`); `skill_tree.xml` (`skillId="4075"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 100 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4076] Flame Bombardment I (`Gu_VassBlaster_1_G1`)

1. **Skill ID:** `4076`
2. **Nome original:** `Gu_VassBlaster_1_G1`
3. **Nome apresentado no cliente:** Flame Bombardment I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within 10m of that target, and has a chance to remove the target’s protection effect. Chain Skill Level 2 Repeated Bombardment – Flame Bombardment After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False), Lv 25 (GUNNER, race=ALL, auto=False, stigma=False), Lv 26 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainH_1th_1 (count=1)
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1822`)
13. **Motion time:** motion=rapidshot5 (instant=False, speed=100); min=0.3333s / max=0.3333s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 173 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=358 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Dispel(0:154, 2:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_2 (time=0ms, prob=100%, alter=True, self=1); pre=E_ChainH_1th_1 (precount=1)
23. **Efeitos visuais:** cast_fx=FC_Gu_VassBlaster.G1.cast_3; fire_fx=FC_Gu_VassBlaster.G1.fire; hit_fx=FC_Gu_VassBlaster.G1.hit; ammo_fx=FC_Gu_VassBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot5; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4076"`); `skill_tree.xml` (`skillId="4076"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 173 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4077] Flame Bombardment II (`Gu_VassBlaster_1_G2`)

1. **Skill ID:** `4077`
2. **Nome original:** `Gu_VassBlaster_1_G2`
3. **Nome apresentado no cliente:** Flame Bombardment II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within 10m of that target, and has a chance to remove the target’s protection effect. Chain Skill Level 2 Repeated Bombardment – Flame Bombardment After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False), Lv 40 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainH_1th_1 (count=1)
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1822`)
13. **Motion time:** motion=rapidshot5 (instant=False, speed=100); min=0.3333s / max=0.3333s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 258 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=426 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Dispel(0:154, 2:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_2 (time=0ms, prob=100%, alter=True, self=1); pre=E_ChainH_1th_1 (precount=1)
23. **Efeitos visuais:** cast_fx=FC_Gu_VassBlaster.G1.cast_3; fire_fx=FC_Gu_VassBlaster.G1.fire; hit_fx=FC_Gu_VassBlaster.G1.hit; ammo_fx=FC_Gu_VassBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot5; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4077"`); `skill_tree.xml` (`skillId="4077"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 258 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4078] Flame Bombardment III (`Gu_VassBlaster_1_G3`)

1. **Skill ID:** `4078`
2. **Nome original:** `Gu_VassBlaster_1_G3`
3. **Nome apresentado no cliente:** Flame Bombardment III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within 10m of that target, and has a chance to remove the target’s protection effect. Chain Skill Level 2 Repeated Bombardment – Flame Bombardment After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False), Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainH_1th_1 (count=1)
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1822`)
13. **Motion time:** motion=rapidshot5 (instant=False, speed=100); min=0.3333s / max=0.3333s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 268 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=493 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Dispel(0:154, 2:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_2 (time=0ms, prob=100%, alter=True, self=1); pre=E_ChainH_1th_1 (precount=1)
23. **Efeitos visuais:** cast_fx=FC_Gu_VassBlaster.G1.cast_3; fire_fx=FC_Gu_VassBlaster.G1.fire; hit_fx=FC_Gu_VassBlaster.G1.hit; ammo_fx=FC_Gu_VassBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot5; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4078"`); `skill_tree.xml` (`skillId="4078"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 268 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4079] Flame Bombardment IV (`Gu_VassBlaster_1_G4`)

1. **Skill ID:** `4079`
2. **Nome original:** `Gu_VassBlaster_1_G4`
3. **Nome apresentado no cliente:** Flame Bombardment IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within 10m of that target, and has a chance to remove the target’s protection effect. Chain Skill Level 2 Repeated Bombardment – Flame Bombardment After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 69 (GUNNER, race=ALL, auto=False, stigma=False), Lv 70 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainH_1th_1 (count=1)
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1822`)
13. **Motion time:** motion=rapidshot5 (instant=False, speed=100); min=0.3333s / max=0.3333s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 282 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=561 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Dispel(0:154, 2:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_2 (time=0ms, prob=100%, alter=True, self=1); pre=E_ChainH_1th_1 (precount=1)
23. **Efeitos visuais:** cast_fx=FC_Gu_VassBlaster.G1.cast_3; fire_fx=FC_Gu_VassBlaster.G1.fire; hit_fx=FC_Gu_VassBlaster.G1.hit; ammo_fx=FC_Gu_VassBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot5; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4079"`); `skill_tree.xml` (`skillId="4079"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 282 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> rapidshot5; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4084] Binding Cannonball I (`Gu_AntiGravityCannon_G1`)

1. **Skill ID:** `4084`
2. **Nome original:** `Gu_AntiGravityCannon_G1`
3. **Nome apresentado no cliente:** Binding Cannonball I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical earth damage to a target on the ground within [%First_Target_Valid_Distance]m, and causes it to become [%e1.SpellATK_Instant.AddEffect]. If used against a target immune to [%e1.SpellATK_Instant.AddEffect], you gain 1 charge of Overcharge Energy. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=1827`)
13. **Motion time:** motion=FocusShot1 (instant=False, speed=100); min=1.155s / max=1.155s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 262 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=402 delta=0 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_AntiGravityCannon.G1.fire; hit_fx=FC_Gu_AntiGravityCannon.G1.hit; pre_fx=FC_Gu_AntiGravityCannon.G1.pre
24. **Animações e efeitos sonoros:** motion=FocusShot1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_load.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4084"`); `skill_tree.xml` (`skillId="4084"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 262 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15
30. **Correções realizadas:** cancel_rate: None -> 15
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4088] Rapid Fire Posture I (`Gu_RapidStance_G1`)

1. **Skill ID:** `4088`
2. **Nome original:** `Gu_RapidStance_G1`
3. **Nome apresentado no cliente:** Rapid Fire Posture I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName] by [%e1.StatBoost.RateValue]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Statboost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4088`)
13. **Motion time:** motion=buff1 (instant=False, speed=100); min=1.089s / max=1.089s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statboost(attackDelay:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_RapidStance.G1.fire
24. **Animações e efeitos sonoros:** motion=buff1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_put_in_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4088"`); `skill_tree.xml` (`skillId="4088"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statboost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4089] Hunter’s Eye I (`Gu_MindReading_G1`)

1. **Skill ID:** `4089`
2. **Nome original:** `Gu_MindReading_G1`
3. **Nome apresentado no cliente:** Hunter’s Eye I
4. **Descrição original:** For [%e1.StatUp.RemainTime], your [%e1.StatUp.StatName3] is increased by [%e1.StatUp.Value3], and you receive damage reduction from attacks by players.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 50 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1830`)
13. **Motion time:** motion=PhBuff (instant=True, speed=100); min=0.56666666s / max=0.56666666s / anim=1.6666667s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 196 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 13000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_MindReading.G1.fire; hit_fx=fc_Gu_MindReading.G1.hit
24. **Animações e efeitos sonoros:** motion=PhBuff; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4089"`); `skill_tree.xml` (`skillId="4089"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 196 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4090] Weakpoint Shot I (`Gu_WeakspotSnipe_G1`)

1. **Skill ID:** `4090`
2. **Nome original:** `Gu_WeakspotSnipe_G1`
3. **Nome apresentado no cliente:** Weakpoint Shot I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] magic fire damage to an opponent at a distance of up to [%First_Target_Valid_Distance]m and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage dealt as HP. Chain Skill Level 3 Debilitating Volley – Weakpoint Shot
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False), Lv 42 (GUNNER, race=ALL, auto=False, stigma=False), Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainB_2th_1 (count=2)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1831`)
13. **Motion time:** motion=StrikeShot2 (instant=False, speed=100); min=1.2321s / max=1.2322s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 94 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=432 delta=31 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainB_2th_1 (precount=2)
23. **Efeitos visuais:** fire_fx=FC_Gu_WeakspotSnipe.G1.fire; hit_fx=FC_Gu_WeakspotSnipe.G1.hit; ammo_fx=FC_Gu_WeakspotSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=StrikeShot2; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4090"`); `skill_tree.xml` (`skillId="4090"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 94 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4091] Weakpoint Shot II (`Gu_WeakspotSnipe_G2`)

1. **Skill ID:** `4091`
2. **Nome original:** `Gu_WeakspotSnipe_G2`
3. **Nome apresentado no cliente:** Weakpoint Shot II
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] magic fire damage to an opponent at a distance of up to [%First_Target_Valid_Distance]m and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage dealt as HP. Chain Skill Level 3 Debilitating Volley – Weakpoint Shot
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False), Lv 57 (GUNNER, race=ALL, auto=False, stigma=False), Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainB_2th_1 (count=2)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1831`)
13. **Motion time:** motion=StrikeShot2 (instant=False, speed=100); min=1.2321s / max=1.2322s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 102 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=476 delta=36 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainB_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainB_2th_1 (precount=2)
23. **Efeitos visuais:** fire_fx=FC_Gu_WeakspotSnipe.G1.fire; hit_fx=FC_Gu_WeakspotSnipe.G1.hit; ammo_fx=FC_Gu_WeakspotSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=StrikeShot2; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4091"`); `skill_tree.xml` (`skillId="4091"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 102 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4097] Repeated Volley I (`En_EnFireChain_G1`)

1. **Skill ID:** `4097`
2. **Nome original:** `En_EnFireChain_G1`
3. **Nome apresentado no cliente:** Repeated Volley I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Chain Skill Level 2 Pistol Shot – Repeated Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 10 (GUNNER, race=ALL, auto=False, stigma=False), Lv 11 (GUNNER, race=ALL, auto=False, stigma=False), Lv 12 (GUNNER, race=ALL, auto=False, stigma=False), Lv 13 (GUNNER, race=ALL, auto=False, stigma=False), Lv 6 (GUNNER, race=ALL, auto=False, stigma=False), Lv 7 (GUNNER, race=ALL, auto=False, stigma=False), Lv 8 (GUNNER, race=ALL, auto=False, stigma=False), Lv 9 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainA_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1833`)
13. **Motion time:** motion=rapidshot2 (instant=False, speed=100); min=0.627s / max=0.825s / anim=1.6666667s (16 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 14 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=156 delta=9 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=30%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_2th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainA_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.EN.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4097"`); `skill_tree.xml` (`skillId="4097"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 14 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; weapon: None -> GUN
30. **Correções realizadas:** pvp_damage: None -> 30; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4098] Repeated Volley II (`Gu_EnFireChain_G2`)

1. **Skill ID:** `4098`
2. **Nome original:** `Gu_EnFireChain_G2`
3. **Nome apresentado no cliente:** Repeated Volley II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Chain Skill Level 2 Pistol Shot – Repeated Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False), Lv 25 (GUNNER, race=ALL, auto=False, stigma=False), Lv 26 (GUNNER, race=ALL, auto=False, stigma=False), Lv 27 (GUNNER, race=ALL, auto=False, stigma=False), Lv 28 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainA_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1833`)
13. **Motion time:** motion=rapidshot2 (instant=False, speed=100); min=0.627s / max=0.825s / anim=1.6666667s (16 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 50 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=269 delta=5 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=30%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_2th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainA_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.EN.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4098"`); `skill_tree.xml` (`skillId="4098"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 50 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30
30. **Correções realizadas:** pvp_damage: None -> 30
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4099] Repeated Volley III (`Gu_EnFireChain_G3`)

1. **Skill ID:** `4099`
2. **Nome original:** `Gu_EnFireChain_G3`
3. **Nome apresentado no cliente:** Repeated Volley III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Chain Skill Level 2 Pistol Shot – Repeated Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False), Lv 40 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False), Lv 42 (GUNNER, race=ALL, auto=False, stigma=False), Lv 43 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainA_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1833`)
13. **Motion time:** motion=rapidshot2 (instant=False, speed=100); min=0.627s / max=0.825s / anim=1.6666667s (16 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 108 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=339 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=30%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_2th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainA_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.EN.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4099"`); `skill_tree.xml` (`skillId="4099"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 108 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30
30. **Correções realizadas:** pvp_damage: None -> 30
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4100] Repeated Volley IV (`Gu_EnFireChain_G4`)

1. **Skill ID:** `4100`
2. **Nome original:** `Gu_EnFireChain_G4`
3. **Nome apresentado no cliente:** Repeated Volley IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Chain Skill Level 2 Pistol Shot – Repeated Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False), Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False), Lv 57 (GUNNER, race=ALL, auto=False, stigma=False), Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainA_1th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1833`)
13. **Motion time:** motion=rapidshot2 (instant=False, speed=100); min=0.627s / max=0.825s / anim=1.6666667s (16 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 126 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=410 delta=8 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=30%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_2th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainA_1th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Common.fire; hit_fx=FC_EN_FireChain.EN.hit; ammo_fx=FC_EN_FireChain.Common.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4100"`); `skill_tree.xml` (`skillId="4100"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 126 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30
30. **Correções realizadas:** pvp_damage: None -> 30
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4110] Encircling Bomb I (`En_AnkleSnipe_G1`)

1. **Skill ID:** `4110`
2. **Nome original:** `En_AnkleSnipe_G1`
3. **Nome apresentado no cliente:** Encircling Bomb I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical earth damage to a target within [%First_Target_Valid_Distance]m and paralyses it for [%e2.root.RemainTime]. When used against a target immune to immobilisation, it deals an additional hit of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 2 (GUNNER, race=ALL, auto=False, stigma=False), Lv 3 (GUNNER, race=ALL, auto=False, stigma=False), Lv 4 (GUNNER, race=ALL, auto=False, stigma=False), Lv 5 (GUNNER, race=ALL, auto=False, stigma=False), Lv 6 (GUNNER, race=ALL, auto=False, stigma=False), Lv 7 (GUNNER, race=ALL, auto=False, stigma=False), Lv 8 (GUNNER, race=ALL, auto=False, stigma=False), Lv 9 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1834`)
13. **Motion time:** motion=LowerShot (instant=False, speed=100); min=0.6662s / max=0.6662s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 27 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=103 delta=6 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=Earth, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_En_AnkleSnipe.G1.fire; hit_fx=FC_En_AnkleSnipe.G1.hit; status_fx=sts_root.root.status; ammo_fx=FC_En_AnkleSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=LowerShot; voice=N/A; sounds=Sounds/motion/swish_11.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4110"`); `skill_tree.xml` (`skillId="4110"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 27 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN
30. **Correções realizadas:** weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4111] Encircling Bomb II (`En_AnkleSnipe_G2`)

1. **Skill ID:** `4111`
2. **Nome original:** `En_AnkleSnipe_G2`
3. **Nome apresentado no cliente:** Encircling Bomb II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical earth damage to a target within [%First_Target_Valid_Distance]m and paralyses it for [%e2.root.RemainTime]. When used against a target immune to immobilisation, it deals an additional hit of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (GUNNER, race=ALL, auto=False, stigma=False), Lv 17 (GUNNER, race=ALL, auto=False, stigma=False), Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1834`)
13. **Motion time:** motion=LowerShot (instant=False, speed=100); min=0.6662s / max=0.6662s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 36 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=127 delta=7 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=Earth, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_En_AnkleSnipe.G1.fire; hit_fx=FC_En_AnkleSnipe.G1.hit; status_fx=sts_root.root.status; ammo_fx=FC_En_AnkleSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=LowerShot; voice=N/A; sounds=Sounds/motion/swish_11.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4111"`); `skill_tree.xml` (`skillId="4111"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 36 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN
30. **Correções realizadas:** weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4112] Encircling Bomb III (`En_AnkleSnipe_G3`)

1. **Skill ID:** `4112`
2. **Nome original:** `En_AnkleSnipe_G3`
3. **Nome apresentado no cliente:** Encircling Bomb III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical earth damage to a target within [%First_Target_Valid_Distance]m and paralyses it for [%e2.root.RemainTime]. When used against a target immune to immobilisation, it deals an additional hit of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1834`)
13. **Motion time:** motion=LowerShot (instant=False, speed=100); min=0.6662s / max=0.6662s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 47 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=150 delta=9 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=Earth, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_En_AnkleSnipe.G1.fire; hit_fx=FC_En_AnkleSnipe.G1.hit; status_fx=sts_root.root.status; ammo_fx=FC_En_AnkleSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=LowerShot; voice=N/A; sounds=Sounds/motion/swish_11.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4112"`); `skill_tree.xml` (`skillId="4112"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 47 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN
30. **Correções realizadas:** weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4113] Encircling Bomb IV (`En_AnkleSnipe_G4`)

1. **Skill ID:** `4113`
2. **Nome original:** `En_AnkleSnipe_G4`
3. **Nome apresentado no cliente:** Encircling Bomb IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical earth damage to a target within [%First_Target_Valid_Distance]m and paralyses it for [%e2.root.RemainTime]. When used against a target immune to immobilisation, it deals an additional hit of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1834`)
13. **Motion time:** motion=LowerShot (instant=False, speed=100); min=0.6662s / max=0.6662s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 58 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=174 delta=10 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=Earth, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_En_AnkleSnipe.G1.fire; hit_fx=FC_En_AnkleSnipe.G1.hit; status_fx=sts_root.root.status; ammo_fx=FC_En_AnkleSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=LowerShot; voice=N/A; sounds=Sounds/motion/swish_11.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4113"`); `skill_tree.xml` (`skillId="4113"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 58 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN
30. **Correções realizadas:** weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4114] Encircling Bomb V (`En_AnkleSnipe_G5`)

1. **Skill ID:** `4114`
2. **Nome original:** `En_AnkleSnipe_G5`
3. **Nome apresentado no cliente:** Encircling Bomb V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical earth damage to a target within [%First_Target_Valid_Distance]m and paralyses it for [%e2.root.RemainTime]. When used against a target immune to immobilisation, it deals an additional hit of [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage].
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1834`)
13. **Motion time:** motion=LowerShot (instant=False, speed=100); min=0.6662s / max=0.6662s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 66 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=198 delta=12 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=False, elem=Earth, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_En_AnkleSnipe.G1.fire; hit_fx=FC_En_AnkleSnipe.G1.hit; status_fx=sts_root.root.status; ammo_fx=FC_En_AnkleSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=LowerShot; voice=N/A; sounds=Sounds/motion/swish_11.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4114"`); `skill_tree.xml` (`skillId="4114"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 66 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN
30. **Correções realizadas:** weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4122] Emergency Escape I (`Gu_LightningMovement_G1`)

1. **Skill ID:** `4122`
2. **Nome original:** `Gu_LightningMovement_G1`
3. **Nome apresentado no cliente:** Emergency Escape I
4. **Descrição original:** You move [%e1.RandomMoveLoc.Distance]m forward instantly, and all immobilisation and movement speed reduction debuffs are removed. Additionally, [%e3.StatUp.StatName] is increased by [%e3.StatUp.Value]%% for [%e3.StatUp.RemainTime]. Remove Shock – Emergency Escape I
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 40 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1835`)
13. **Motion time:** motion=Escape (instant=True, speed=100); min=0.3s / max=0.3s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 119 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 StatUp(Speed:20)
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=21, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** e3: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainE_1th_1 (time=5000ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=skill_dimensiondoor.dimensiondoor.fire; hit_fx=skill_dimensiondoor.dimensiondoor.fire; status_fx=skill_RNGbuff.rngbuff.sts_seeedup
24. **Animações e efeitos sonoros:** motion=Escape; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4122"`); `skill_tree.xml` (`skillId="4122"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 119 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4123] Soul Shot I (`Gu_MentalicFireChain_G1`)

1. **Skill ID:** `4123`
2. **Nome original:** `Gu_MentalicFireChain_G1`
3. **Nome apresentado no cliente:** Soul Shot I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to the target (within [%First_Target_Valid_Distance]m), reduces their MP by [%e2.MPAttack_Instant.Damage], and then restores [%e0.GU_N_MentalicFireChain_G1_Proc.e1.MPHeal_Instant.Heal] MP. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 2 (GUNNER, race=ALL, auto=False, stigma=False), Lv 3 (GUNNER, race=ALL, auto=False, stigma=False), Lv 4 (GUNNER, race=ALL, auto=False, stigma=False), Lv 5 (GUNNER, race=ALL, auto=False, stigma=False), Lv 6 (GUNNER, race=ALL, auto=False, stigma=False), Lv 7 (GUNNER, race=ALL, auto=False, stigma=False), Lv 8 (GUNNER, race=ALL, auto=False, stigma=False), Lv 9 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1862`)
13. **Motion time:** motion=Chainshot1 (instant=False, speed=100); min=0.49s / max=0.9658s / anim=1.6666667s (20 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=364 delta=28 elem=Water; e2 MPAttack_Instant: base=192 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_1th_1 (time=5000ms, prob=100%, alter=True, self=1); penalty=GU_N_MentalicFireChain_G1_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicFireChain.G1.fire; hit_fx=FC_Gu_MentalicFireChain.G1.hit; ammo_fx=FC_Gu_MentalicFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot1; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4123"`); `skill_tree.xml` (`skillId="4123"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4124] Soul Shot II (`Gu_MentalicFireChain_G2`)

1. **Skill ID:** `4124`
2. **Nome original:** `Gu_MentalicFireChain_G2`
3. **Nome apresentado no cliente:** Soul Shot II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to the target (within [%First_Target_Valid_Distance]m), reduces their MP by [%e2.MPAttack_Instant.Damage], and then restores [%e0.GU_N_MentalicFireChain_G2_Proc.e1.MPHeal_Instant.Heal] MP. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 16 (GUNNER, race=ALL, auto=False, stigma=False), Lv 17 (GUNNER, race=ALL, auto=False, stigma=False), Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1862`)
13. **Motion time:** motion=Chainshot1 (instant=False, speed=100); min=0.49s / max=0.9658s / anim=1.6666667s (20 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 2 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=384 delta=28 elem=Water; e2 MPAttack_Instant: base=230 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_1th_1 (time=5000ms, prob=100%, alter=True, self=1); penalty=GU_N_MentalicFireChain_G2_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicFireChain.G1.fire; hit_fx=FC_Gu_MentalicFireChain.G1.hit; ammo_fx=FC_Gu_MentalicFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot1; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4124"`); `skill_tree.xml` (`skillId="4124"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 2 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4125] Soul Shot III (`Gu_MentalicFireChain_G3`)

1. **Skill ID:** `4125`
2. **Nome original:** `Gu_MentalicFireChain_G3`
3. **Nome apresentado no cliente:** Soul Shot III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to the target (within [%First_Target_Valid_Distance]m), reduces their MP by [%e2.MPAttack_Instant.Damage], and then restores [%e0.GU_N_MentalicFireChain_G3_Proc.e1.MPHeal_Instant.Heal] MP. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1862`)
13. **Motion time:** motion=Chainshot1 (instant=False, speed=100); min=0.49s / max=0.9658s / anim=1.6666667s (20 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 4 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=397 delta=29 elem=Water; e2 MPAttack_Instant: base=265 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_1th_1 (time=5000ms, prob=100%, alter=True, self=1); penalty=GU_N_MentalicFireChain_G3_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicFireChain.G1.fire; hit_fx=FC_Gu_MentalicFireChain.G1.hit; ammo_fx=FC_Gu_MentalicFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot1; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4125"`); `skill_tree.xml` (`skillId="4125"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 4 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4126] Soul Shot IV (`Gu_MentalicFireChain_G4`)

1. **Skill ID:** `4126`
2. **Nome original:** `Gu_MentalicFireChain_G4`
3. **Nome apresentado no cliente:** Soul Shot IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to the target (within [%First_Target_Valid_Distance]m), reduces their MP by [%e2.MPAttack_Instant.Damage], and then restores [%e0.GU_N_MentalicFireChain_G4_Proc.e1.MPHeal_Instant.Heal] MP. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1862`)
13. **Motion time:** motion=Chainshot1 (instant=False, speed=100); min=0.49s / max=0.9658s / anim=1.6666667s (20 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 8 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=409 delta=29 elem=Water; e2 MPAttack_Instant: base=302 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_1th_1 (time=5000ms, prob=100%, alter=True, self=1); penalty=GU_N_MentalicFireChain_G4_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicFireChain.G1.fire; hit_fx=FC_Gu_MentalicFireChain.G1.hit; ammo_fx=FC_Gu_MentalicFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot1; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4126"`); `skill_tree.xml` (`skillId="4126"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 8 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4127] Soul Shot V (`Gu_MentalicFireChain_G5`)

1. **Skill ID:** `4127`
2. **Nome original:** `Gu_MentalicFireChain_G5`
3. **Nome apresentado no cliente:** Soul Shot V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to the target (within [%First_Target_Valid_Distance]m), reduces their MP by [%e2.MPAttack_Instant.Damage], and then restores [%e0.GU_N_MentalicFireChain_G5_Proc.e1.MPHeal_Instant.Heal] MP. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 69 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=1862`)
13. **Motion time:** motion=Chainshot1 (instant=False, speed=100); min=0.49s / max=0.9658s / anim=1.6666667s (20 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 10 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=425 delta=31 elem=Water; e2 MPAttack_Instant: base=337 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_1th_1 (time=5000ms, prob=100%, alter=True, self=1); penalty=GU_N_MentalicFireChain_G5_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicFireChain.G1.fire; hit_fx=FC_Gu_MentalicFireChain.G1.hit; ammo_fx=FC_Gu_MentalicFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot1; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4127"`); `skill_tree.xml` (`skillId="4127"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4132] Rapid Soul Fire I (`Gu_MentalicRapidFire_G1`)

1. **Skill ID:** `4132`
2. **Nome original:** `Gu_MentalicRapidFire_G1`
3. **Nome apresentado no cliente:** Rapid Soul Fire I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their MP by [%e2.MPAttack_Instant.Damage]. Also restores [%e0.Gu_N_MentalicRapidFire_G1_Proc.e1.MPHeal_Instant.Heal] MP, and for [%e3.BoostSkillCastingTime.RemainTime] increases the casting time of all the target’s magic skills by 25%%. Multicast 2 times Chain Skill Level 3 Soul Volley – Rapid Soul Fire
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (GUNNER, race=ALL, auto=False, stigma=False), Lv 29 (GUNNER, race=ALL, auto=False, stigma=False), Lv 30 (GUNNER, race=ALL, auto=False, stigma=False), Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_2th_1 (count=2)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1837`)
13. **Motion time:** motion=Chainshot3 (instant=False, speed=100); min=0.4662s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 21 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=249 delta=17 elem=Water; e2 MPAttack_Instant: base=337 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_3th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_2th_1 (precount=2); penalty=GU_N_MentalicRapidFire_G1_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicRapidFire.G1.fire; hit_fx=FC_Gu_MentalicRapidFire.G1.hit; ammo_fx=FC_Gu_MentalicRapidFire.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot3; voice=N/A; sounds=vattack4, Sounds/motion/swish_1.ogg, jump
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4132"`); `skill_tree.xml` (`skillId="4132"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 21 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4133] Rapid Soul Fire II (`Gu_MentalicRapidFire_G2`)

1. **Skill ID:** `4133`
2. **Nome original:** `Gu_MentalicRapidFire_G2`
3. **Nome apresentado no cliente:** Rapid Soul Fire II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their MP by [%e2.MPAttack_Instant.Damage]. Also restores [%e0.Gu_N_MentalicRapidFire_G2_Proc.e1.MPHeal_Instant.Heal] MP, and for [%e3.BoostSkillCastingTime.RemainTime] increases the casting time of all the target’s magic skills by 25%%. Multicast 2 times Chain Skill Level 3 Soul Volley – Rapid Soul Fire
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_2th_1 (count=2)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1837`)
13. **Motion time:** motion=Chainshot3 (instant=False, speed=100); min=0.4662s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 24 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=352 delta=26 elem=Water; e2 MPAttack_Instant: base=375 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_3th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_2th_1 (precount=2); penalty=GU_N_MentalicRapidFire_G2_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicRapidFire.G1.fire; hit_fx=FC_Gu_MentalicRapidFire.G1.hit; ammo_fx=FC_Gu_MentalicRapidFire.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot3; voice=N/A; sounds=vattack4, Sounds/motion/swish_1.ogg, jump
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4133"`); `skill_tree.xml` (`skillId="4133"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 24 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4134] Rapid Soul Fire III (`Gu_MentalicRapidFire_G3`)

1. **Skill ID:** `4134`
2. **Nome original:** `Gu_MentalicRapidFire_G3`
3. **Nome apresentado no cliente:** Rapid Soul Fire III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m, drains [%e2.MPAttack_Instant.Damage] MP, restores [%e0.Gu_N_MentalicRapidFire_G3_Proc.e1.MPHeal_Instant.Heal] MP and reduces the casting time of all the target’s magical skills by 25%% for [%e3.BoostSkillCastingTime.RemainTime]. Multicast 2 times Chain Skill Level 3 Soul Volley – Rapid Soul Fire
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_2th_1 (count=2)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1837`)
13. **Motion time:** motion=Chainshot3 (instant=False, speed=100); min=0.4662s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 27 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=486 delta=36 elem=Water; e2 MPAttack_Instant: base=410 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_3th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_2th_1 (precount=2); penalty=GU_N_MentalicRapidFire_G3_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_MentalicRapidFire.G1.fire; hit_fx=FC_Gu_MentalicRapidFire.G1.hit; ammo_fx=FC_Gu_MentalicRapidFire.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot3; voice=N/A; sounds=vattack4, Sounds/motion/swish_1.ogg, jump
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4134"`); `skill_tree.xml` (`skillId="4134"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 27 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4138] Soul Volley I (`Gu_BreakingFireChain_G1`)

1. **Skill ID:** `4138`
2. **Nome original:** `Gu_BreakingFireChain_G1`
3. **Nome apresentado no cliente:** Soul Volley I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m, drains [%e2.MPAttack_Instant.Damage] MP, restores [%e0.Gu_N_BreakingFireChain_G1_Proc.e1.MPHeal_Instant.Heal] MP, and reduces the casting time of all the target’s magic skills by 25%% for [%e3.BoostSkillCastingTime.RemainTime]. Multicast 2 times Chain Skill Level 2 Soul Shot – Soul Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (GUNNER, race=ALL, auto=False, stigma=False), Lv 11 (GUNNER, race=ALL, auto=False, stigma=False), Lv 12 (GUNNER, race=ALL, auto=False, stigma=False), Lv 13 (GUNNER, race=ALL, auto=False, stigma=False), Lv 5 (GUNNER, race=ALL, auto=False, stigma=False), Lv 6 (GUNNER, race=ALL, auto=False, stigma=False), Lv 7 (GUNNER, race=ALL, auto=False, stigma=False), Lv 8 (GUNNER, race=ALL, auto=False, stigma=False), Lv 9 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_1th_1 (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1838`)
13. **Motion time:** motion=Chainshot2 (instant=False, speed=100); min=0.396s / max=0.759s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=274 delta=19 elem=Water; e2 MPAttack_Instant: base=217 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_2th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_1th_1 (precount=1); penalty=GU_N_BreakingFireChain_G1_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_BreakingFireChain.G1.fire; hit_fx=FC_Gu_BreakingFireChain.G1.hit; ammo_fx=FC_Gu_BreakingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4138"`); `skill_tree.xml` (`skillId="4138"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4139] Soul Volley II (`Gu_BreakingFireChain_G2`)

1. **Skill ID:** `4139`
2. **Nome original:** `Gu_BreakingFireChain_G2`
3. **Nome apresentado no cliente:** Soul Volley II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their MP by [%e2.MPAttack_Instant.Damage]. Also restores [%e0.Gu_N_BreakingFireChain_G2_Proc.e1.MPHeal_Instant.Heal] MP, and for [%e3.BoostSkillCastingTime.RemainTime] increases the casting time of all the target’s magic skills by 25%%. Multicast 2 times Chain Skill Level 2 Soul Shot – Soul Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False), Lv 25 (GUNNER, race=ALL, auto=False, stigma=False), Lv 26 (GUNNER, race=ALL, auto=False, stigma=False), Lv 27 (GUNNER, race=ALL, auto=False, stigma=False), Lv 28 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_1th_1 (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1838`)
13. **Motion time:** motion=Chainshot2 (instant=False, speed=100); min=0.396s / max=0.759s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 6 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=277 delta=21 elem=Water; e2 MPAttack_Instant: base=252 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_2th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_1th_1 (precount=1); penalty=GU_N_BreakingFireChain_G2_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_BreakingFireChain.G1.fire; hit_fx=FC_Gu_BreakingFireChain.G1.hit; ammo_fx=FC_Gu_BreakingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4139"`); `skill_tree.xml` (`skillId="4139"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 6 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4140] Soul Volley III (`Gu_BreakingFireChain_G3`)

1. **Skill ID:** `4140`
2. **Nome original:** `Gu_BreakingFireChain_G3`
3. **Nome apresentado no cliente:** Soul Volley III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m, reduces their MP by [%e2.MPAttack_Instant.Damage], restores MP by [%e0.Gu_N_BreakingFireChain_G3_Proc.e1.MPHeal_Instant.Heal], and increases the cast time of all the target’s magical skills by 25%% for [%e3.BoostSkillCastingTime.RemainTime]. Multicast 2 times Chain Skill Level 2 Soul Shot – Soul Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False), Lv 40 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False), Lv 42 (GUNNER, race=ALL, auto=False, stigma=False), Lv 43 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_1th_1 (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1838`)
13. **Motion time:** motion=Chainshot2 (instant=False, speed=100); min=0.396s / max=0.759s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 12 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=287 delta=21 elem=Water; e2 MPAttack_Instant: base=290 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_2th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_1th_1 (precount=1); penalty=GU_N_BreakingFireChain_G3_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_BreakingFireChain.G1.fire; hit_fx=FC_Gu_BreakingFireChain.G1.hit; ammo_fx=FC_Gu_BreakingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4140"`); `skill_tree.xml` (`skillId="4140"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 12 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4141] Soul Volley IV (`Gu_BreakingFireChain_G4`)

1. **Skill ID:** `4141`
2. **Nome original:** `Gu_BreakingFireChain_G4`
3. **Nome apresentado no cliente:** Soul Volley IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m, drains [%e2.MPAttack_Instant.Damage] MP, restores [%e0.Gu_N_BreakingFireChain_G4_Proc.e1.MPHeal_Instant.Heal] MP, and reduces the cast time of all the target’s magical skills by 25%% for [%e3.BoostSkillCastingTime.RemainTime]. Multicast 2 times Chain Skill Level 2 Soul Shot – Soul Volley After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False), Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False), Lv 57 (GUNNER, race=ALL, auto=False, stigma=False), Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainD_1th_1 (count=1)
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1838`)
13. **Motion time:** motion=Chainshot2 (instant=False, speed=100); min=0.396s / max=0.759s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 16 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=296 delta=22 elem=Water; e2 MPAttack_Instant: base=325 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 BoostSkillCastingTime(:-25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainD_2th_1 (time=5000ms, prob=100%, alter=True, self=2); pre=E_ChainD_1th_1 (precount=1); penalty=GU_N_BreakingFireChain_G4_Proc
23. **Efeitos visuais:** fire_fx=FC_Gu_BreakingFireChain.G1.fire; hit_fx=FC_Gu_BreakingFireChain.G1.hit; ammo_fx=FC_Gu_BreakingFireChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4141"`); `skill_tree.xml` (`skillId="4141"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 16 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4147] Soul Bombardment I (`Gu_MentalicBlaster_1_G1`)

1. **Skill ID:** `4147`
2. **Nome original:** `Gu_MentalicBlaster_1_G1`
3. **Nome apresentado no cliente:** Soul Bombardment I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic fire damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and to six other opponents within a 10m radius around the target, and reduces MP by [%e2.MPAttack_Instant.Damage]%%. Chain Skill Level 3 Flame Bombardment – Soul Bombardment
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False), Lv 42 (GUNNER, race=ALL, auto=False, stigma=False), Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainH_1th_2 (count=1)
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1840`)
13. **Motion time:** motion=Chainshot3 (instant=False, speed=100); min=0.4662s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 165 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=444 delta=13 elem=Fire; e2 MPAttack_Instant: base=25 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_3 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainH_1th_2 (precount=1)
23. **Efeitos visuais:** cast_fx=FC_Gu_MentalicBlaster.G1.cast_3; fire_fx=FC_Gu_MentalicBlaster.G1.fire; hit_fx=FC_Gu_MentalicBlaster.G1.hit; ammo_fx=FC_Gu_MentalicBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot3; voice=N/A; sounds=vattack4, Sounds/motion/swish_1.ogg, jump
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4147"`); `skill_tree.xml` (`skillId="4147"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 165 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15
30. **Correções realizadas:** cancel_rate: None -> 15
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4148] Soul Bombardment II (`Gu_MentalicBlaster_1_G2`)

1. **Skill ID:** `4148`
2. **Nome original:** `Gu_MentalicBlaster_1_G2`
3. **Nome apresentado no cliente:** Soul Bombardment II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic fire damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and to six other opponents within a 10m radius around the target, and reduces MP by [%e2.MPAttack_Instant.Damage]%%. Chain Skill Level 3 Flame Bombardment – Soul Bombardment
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=MPAttack_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False), Lv 57 (GUNNER, race=ALL, auto=False, stigma=False), Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainH_1th_2 (count=1)
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1840`)
13. **Motion time:** motion=Chainshot3 (instant=False, speed=100); min=0.4662s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 189 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=609 delta=18 elem=Fire; e2 MPAttack_Instant: base=25 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_3 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainH_1th_2 (precount=1)
23. **Efeitos visuais:** cast_fx=FC_Gu_MentalicBlaster.G1.cast_3; fire_fx=FC_Gu_MentalicBlaster.G1.fire; hit_fx=FC_Gu_MentalicBlaster.G1.hit; ammo_fx=FC_Gu_MentalicBlaster.G1.ammo
24. **Animações e efeitos sonoros:** motion=Chainshot3; voice=N/A; sounds=vattack4, Sounds/motion/swish_1.ogg, jump
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4148"`); `skill_tree.xml` (`skillId="4148"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=MPAttack_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 189 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15
30. **Correções realizadas:** cancel_rate: None -> 15
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4149] Projectile of Silence I (`Gu_SilenceShot_G1`)

1. **Skill ID:** `4149`
2. **Nome original:** `Gu_SilenceShot_G1`
3. **Nome apresentado no cliente:** Projectile of Silence I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical wind damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and silences it for [%e2.Silence.RandomTime]-[%e2.Silence.RemainTime]. If applied to a target that is immune to silence, it additionally deals [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage] damage.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Silence, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False), Lv 25 (GUNNER, race=ALL, auto=False, stigma=False), Lv 26 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=1844`)
13. **Motion time:** motion=PointFire1 (instant=False, speed=100); min=0.627s / max=0.627s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 70 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=307 delta=18 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_SilenceShot.G1.fire; hit_fx=fc_Gu_SilenceShot.G1.hit; ammo_fx=fc_Gu_SilenceShot.G1.ammo
24. **Animações e efeitos sonoros:** motion=PointFire1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4149"`); `skill_tree.xml` (`skillId="4149"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Silence, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=18000ms, MP 70 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4150] Projectile of Silence II (`Gu_SilenceShot_G2`)

1. **Skill ID:** `4150`
2. **Nome original:** `Gu_SilenceShot_G2`
3. **Nome apresentado no cliente:** Projectile of Silence II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical wind damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and silences it for [%e2.Silence.RandomTime]-[%e2.Silence.RemainTime]. If applied to a target that is immune to silence, it additionally deals [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage] damage.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Silence, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False), Lv 40 (GUNNER, race=ALL, auto=False, stigma=False), Lv 41 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=1844`)
13. **Motion time:** motion=PointFire1 (instant=False, speed=100); min=0.627s / max=0.627s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 82 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=314 delta=18 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_SilenceShot.G1.fire; hit_fx=fc_Gu_SilenceShot.G1.hit; ammo_fx=fc_Gu_SilenceShot.G1.ammo
24. **Animações e efeitos sonoros:** motion=PointFire1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4150"`); `skill_tree.xml` (`skillId="4150"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Silence, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=18000ms, MP 82 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4151] Projectile of Silence III (`Gu_SilenceShot_G3`)

1. **Skill ID:** `4151`
2. **Nome original:** `Gu_SilenceShot_G3`
3. **Nome apresentado no cliente:** Projectile of Silence III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical wind damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and silences it for [%e2.Silence.RandomTime]-[%e2.Silence.RemainTime]. If applied to a target that is immune to silence, it additionally deals [%e0.Gu_Judgment_Unbound_G1_Proc.e1.ProcATK_Instant.Damage] damage.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Silence, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False), Lv 52 (GUNNER, race=ALL, auto=False, stigma=False), Lv 53 (GUNNER, race=ALL, auto=False, stigma=False), Lv 54 (GUNNER, race=ALL, auto=False, stigma=False), Lv 55 (GUNNER, race=ALL, auto=False, stigma=False), Lv 56 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=1844`)
13. **Motion time:** motion=PointFire1 (instant=False, speed=100); min=0.627s / max=0.627s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 94 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=320 delta=18 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=Gu_Judgment_Unbound_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms)
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_SilenceShot.G1.fire; hit_fx=fc_Gu_SilenceShot.G1.hit; ammo_fx=fc_Gu_SilenceShot.G1.ammo
24. **Animações e efeitos sonoros:** motion=PointFire1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4151"`); `skill_tree.xml` (`skillId="4151"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Silence, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=18000ms, MP 94 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4157] Trueshot Magic Eye I (`Gu_BullsEye_G1`)

1. **Skill ID:** `4157`
2. **Nome original:** `Gu_BullsEye_G1`
3. **Nome apresentado no cliente:** Trueshot Magic Eye I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`Noshow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4157`)
13. **Motion time:** motion=buff1 (instant=False, speed=100); min=1.089s / max=1.089s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 126 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalHitAccuracy:240, MagicalSkillBoost:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_BullsEye.G1.fire
24. **Animações e efeitos sonoros:** motion=buff1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_put_in_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4157"`); `skill_tree.xml` (`skillId="4157"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, MP 126 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4158] Trueshot Magic Eye II (`Gu_BullsEye_G2`)

1. **Skill ID:** `4158`
2. **Nome original:** `Gu_BullsEye_G2`
3. **Nome apresentado no cliente:** Trueshot Magic Eye II
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`Noshow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4158`)
13. **Motion time:** motion=buff1 (instant=False, speed=100); min=1.089s / max=1.089s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 139 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalHitAccuracy:270, MagicalSkillBoost:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_BullsEye.G1.fire
24. **Animações e efeitos sonoros:** motion=buff1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_put_in_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4158"`); `skill_tree.xml` (`skillId="4158"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, MP 139 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4160] Spirit Cannon I (`Gu_SoulBreakCannon_1_G1`)

1. **Skill ID:** `4160`
2. **Nome original:** `Gu_SoulBreakCannon_1_G1`
3. **Nome apresentado no cliente:** Spirit Cannon I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to targets within [%First_Target_Valid_Distance]m and removes protective effects. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1847`)
13. **Motion time:** motion=FocusShot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 347 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2580 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvP=45%
17. **Buffs e debuffs aplicados:** e2 Dispel(0:154, 2:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_SoulBreakCannon.G1.cast_lv3; fire_fx=FC_Gu_SoulBreakCannon.G1.fire_lv3; hit_fx=FC_Gu_SoulBreakCannon.G1.hit_lv3; ammo_fx=FC_Gu_SoulBreakCannon.G1.ammo_lv3
24. **Animações e efeitos sonoros:** motion=FocusShot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4160"`); `skill_tree.xml` (`skillId="4160"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 347 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: 65 -> 45; cancel_rate: None -> 15; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
30. **Correções realizadas:** pvp_damage: 65 -> 45; cancel_rate: None -> 15; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4161] Spirit Cannon II (`Gu_SoulBreakCannon_1_G2`)

1. **Skill ID:** `4161`
2. **Nome original:** `Gu_SoulBreakCannon_1_G2`
3. **Nome apresentado no cliente:** Spirit Cannon II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to targets within [%First_Target_Valid_Distance]m and removes protective effects. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1847`)
13. **Motion time:** motion=FocusShot3 (instant=False, speed=100); min=0.858s / max=0.858s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 393 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2787 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvP=45%
17. **Buffs e debuffs aplicados:** e2 Dispel(0:154, 2:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_SoulBreakCannon.G1.cast_lv3; fire_fx=FC_Gu_SoulBreakCannon.G1.fire_lv3; hit_fx=FC_Gu_SoulBreakCannon.G1.hit_lv3; ammo_fx=FC_Gu_SoulBreakCannon.G1.ammo_lv3
24. **Animações e efeitos sonoros:** motion=FocusShot3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4161"`); `skill_tree.xml` (`skillId="4161"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 393 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: 65 -> 45; cancel_rate: None -> 15; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
30. **Correções realizadas:** pvp_damage: 65 -> 45; cancel_rate: None -> 15; e2 dispel: populated missing effectids=['154', '151'] count=2 from official 5.0 client
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4166] Restoration Volley I (`Gu_DrainAttack_G1`)

1. **Skill ID:** `4166`
2. **Nome original:** `Gu_DrainAttack_G1`
3. **Nome apresentado no cliente:** Restoration Volley I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] fire damage to the target within [%First_Target_Valid_Distance]m and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the target’s HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of their MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False), Lv 25 (GUNNER, race=ALL, auto=False, stigma=False), Lv 26 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1849`)
13. **Motion time:** motion=Strikeshot1 (instant=False, speed=70); min=1.19s / max=1.19s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 41 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=389 delta=22 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x3
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainF_1th_1 (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_Gu_DrainAttack.G1.fire; hit_fx=FC_Gu_DrainAttack.G1.hit; ammo_fx=FC_Gu_DrainAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=Strikeshot1; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4166"`); `skill_tree.xml` (`skillId="4166"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 41 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 3; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 3; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4167] Retreat Shot I (`Gu_BacksteppingSnipe_G1`)

1. **Skill ID:** `4167`
2. **Nome original:** `Gu_BacksteppingSnipe_G1`
3. **Nome apresentado no cliente:** Retreat Shot I
4. **Descrição original:** Deals [%e1.BackDashATK.MinDamage]–[%e1.BackDashATK.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m; additionally, they are knocked back 15m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=BackDashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 28 (GUNNER, race=ALL, auto=False, stigma=False), Lv 29 (GUNNER, race=ALL, auto=False, stigma=False), Lv 30 (GUNNER, race=ALL, auto=False, stigma=False), Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1850`)
13. **Motion time:** motion=BackDash_GunFire (instant=True, speed=100); min=0.1s / max=0.4s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 31 (+0/lv)
15. **Valores de dano ou cura:** e1 BackDashATK: base=148 delta=7
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_BacksteppingSnipe.G1.fire; hit_fx=fc_Gu_BacksteppingSnipe.G1.hit; ammo_fx=fc_Gu_BacksteppingSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=BackDash_GunFire; voice=N/A; sounds=Sounds/motion/class_cannon_Backdash_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4167"`); `skill_tree.xml` (`skillId="4167"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BackDashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BackDashATK conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 31 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4168] Retreat Shot II (`Gu_BacksteppingSnipe_G2`)

1. **Skill ID:** `4168`
2. **Nome original:** `Gu_BacksteppingSnipe_G2`
3. **Nome apresentado no cliente:** Retreat Shot II
4. **Descrição original:** Deals [%e1.BackDashATK.MinDamage]–[%e1.BackDashATK.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m; additionally, they are knocked back 15m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=BackDashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (GUNNER, race=ALL, auto=False, stigma=False), Lv 44 (GUNNER, race=ALL, auto=False, stigma=False), Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 46 (GUNNER, race=ALL, auto=False, stigma=False), Lv 47 (GUNNER, race=ALL, auto=False, stigma=False), Lv 48 (GUNNER, race=ALL, auto=False, stigma=False), Lv 49 (GUNNER, race=ALL, auto=False, stigma=False), Lv 50 (GUNNER, race=ALL, auto=False, stigma=False), Lv 51 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1850`)
13. **Motion time:** motion=BackDash_GunFire (instant=True, speed=100); min=0.1s / max=0.4s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 43 (+0/lv)
15. **Valores de dano ou cura:** e1 BackDashATK: base=171 delta=9
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_BacksteppingSnipe.G1.fire; hit_fx=fc_Gu_BacksteppingSnipe.G1.hit; ammo_fx=fc_Gu_BacksteppingSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=BackDash_GunFire; voice=N/A; sounds=Sounds/motion/class_cannon_Backdash_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4168"`); `skill_tree.xml` (`skillId="4168"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BackDashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BackDashATK conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 43 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4169] Retreat Shot III (`Gu_BacksteppingSnipe_G3`)

1. **Skill ID:** `4169`
2. **Nome original:** `Gu_BacksteppingSnipe_G3`
3. **Nome apresentado no cliente:** Retreat Shot III
4. **Descrição original:** Deals [%e1.BackDashATK.MinDamage]–[%e1.BackDashATK.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m; additionally, they are knocked back 15m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=BackDashATK.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (GUNNER, race=ALL, auto=False, stigma=False), Lv 59 (GUNNER, race=ALL, auto=False, stigma=False), Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1850`)
13. **Motion time:** motion=BackDash_GunFire (instant=True, speed=100); min=0.1s / max=0.4s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 52 (+0/lv)
15. **Valores de dano ou cura:** e1 BackDashATK: base=196 delta=10
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_BacksteppingSnipe.G1.fire; hit_fx=fc_Gu_BacksteppingSnipe.G1.hit; ammo_fx=fc_Gu_BacksteppingSnipe.G1.ammo
24. **Animações e efeitos sonoros:** motion=BackDash_GunFire; voice=N/A; sounds=Sounds/motion/class_cannon_Backdash_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4169"`); `skill_tree.xml` (`skillId="4169"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BackDashEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BackDashATK conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 52 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4177] Repeated Bombardment I (`GU_SupportFire_1_G1`)

1. **Skill ID:** `4177`
2. **Nome original:** `GU_SupportFire_1_G1`
3. **Nome apresentado no cliente:** Repeated Bombardment I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within a 10m radius of that target. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False), Lv 2 (GUNNER, race=ALL, auto=False, stigma=False), Lv 3 (GUNNER, race=ALL, auto=False, stigma=False), Lv 4 (GUNNER, race=ALL, auto=False, stigma=False), Lv 5 (GUNNER, race=ALL, auto=False, stigma=False), Lv 6 (GUNNER, race=ALL, auto=False, stigma=False), Lv 7 (GUNNER, race=ALL, auto=False, stigma=False), Lv 8 (GUNNER, race=ALL, auto=False, stigma=False), Lv 9 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1853`)
13. **Motion time:** motion=AreaShot1 (instant=False, speed=100); min=1s / max=1s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 154 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=679 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** cast_fx=fc_GU_SupportFire.G3.cast; fire_fx=fc_GU_SupportFire.G1.fire; hit_fx=fc_GU_SupportFire.G1.hit; ammo_fx=fc_GU_SupportFire.G3.ammo; pre_fx=fc_GU_SupportFire.G1.Pre
24. **Animações e efeitos sonoros:** motion=AreaShot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4177"`); `skill_tree.xml` (`skillId="4177"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 154 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> AreaShot1; weapon: None -> GUN
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> AreaShot1; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4178] Repeated Bombardment II (`GU_SupportFire_1_G2`)

1. **Skill ID:** `4178`
2. **Nome original:** `GU_SupportFire_1_G2`
3. **Nome apresentado no cliente:** Repeated Bombardment II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within a 10m radius of that target. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 16 (GUNNER, race=ALL, auto=False, stigma=False), Lv 17 (GUNNER, race=ALL, auto=False, stigma=False), Lv 18 (GUNNER, race=ALL, auto=False, stigma=False), Lv 19 (GUNNER, race=ALL, auto=False, stigma=False), Lv 20 (GUNNER, race=ALL, auto=False, stigma=False), Lv 21 (GUNNER, race=ALL, auto=False, stigma=False), Lv 22 (GUNNER, race=ALL, auto=False, stigma=False), Lv 23 (GUNNER, race=ALL, auto=False, stigma=False), Lv 24 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1853`)
13. **Motion time:** motion=AreaShot1 (instant=False, speed=100); min=1s / max=1s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 240 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=730 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** cast_fx=fc_GU_SupportFire.G3.cast; fire_fx=fc_GU_SupportFire.G1.fire; hit_fx=fc_GU_SupportFire.G1.hit; ammo_fx=fc_GU_SupportFire.G3.ammo; pre_fx=fc_GU_SupportFire.G1.Pre
24. **Animações e efeitos sonoros:** motion=AreaShot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4178"`); `skill_tree.xml` (`skillId="4178"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 240 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> AreaShot1; weapon: None -> GUN
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> AreaShot1; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4179] Repeated Bombardment III (`GU_SupportFire_1_G3`)

1. **Skill ID:** `4179`
2. **Nome original:** `GU_SupportFire_1_G3`
3. **Nome apresentado no cliente:** Repeated Bombardment III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target up to [%First_Target_Valid_Distance]m away and to up to six enemies within a 10m radius of that target. Chain Skill Level 1 After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 31 (GUNNER, race=ALL, auto=False, stigma=False), Lv 32 (GUNNER, race=ALL, auto=False, stigma=False), Lv 33 (GUNNER, race=ALL, auto=False, stigma=False), Lv 34 (GUNNER, race=ALL, auto=False, stigma=False), Lv 35 (GUNNER, race=ALL, auto=False, stigma=False), Lv 36 (GUNNER, race=ALL, auto=False, stigma=False), Lv 37 (GUNNER, race=ALL, auto=False, stigma=False), Lv 38 (GUNNER, race=ALL, auto=False, stigma=False), Lv 39 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1853`)
13. **Motion time:** motion=AreaShot1 (instant=False, speed=100); min=1s / max=1s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 380 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=781 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainH_1th_1 (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** cast_fx=fc_GU_SupportFire.G3.cast; fire_fx=fc_GU_SupportFire.G1.fire; hit_fx=fc_GU_SupportFire.G1.hit; ammo_fx=fc_GU_SupportFire.G3.ammo; pre_fx=fc_GU_SupportFire.G1.Pre
24. **Animações e efeitos sonoros:** motion=AreaShot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4179"`); `skill_tree.xml` (`skillId="4179"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 380 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> AreaShot1; weapon: None -> GUN
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> AreaShot1; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4180] Wild Magic Projectile I (`GU_BlindlyShot_G1`)

1. **Skill ID:** `4180`
2. **Nome original:** `GU_BlindlyShot_G1`
3. **Nome apresentado no cliente:** Wild Magic Projectile I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] fire damage to up to 6 enemies in front of you within [%First_Target_Valid_Distance]m and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=20m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1854`)
13. **Motion time:** motion=wideShot (instant=False, speed=100); min=1.0s / max=1.5s / anim=1.0333334s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 140 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=2773 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=45%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_GU_BlindlyShot.G1.fire; hit_fx=fc_GU_BlindlyShot.G1.hit
24. **Animações e efeitos sonoros:** motion=wideShot; voice=N/A; sounds=Sounds/motion/swish_3.ogg, Sounds/motion/class_gun_draw_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4180"`); `skill_tree.xml` (`skillId="4180"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 140 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: 65 -> 45; weapon: None -> GUN
30. **Correções realizadas:** pvp_damage: 65 -> 45; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4184] Flight Instinct I (`EV_SurvivalInstinct_G1`)

1. **Skill ID:** `4184`
2. **Nome original:** `EV_SurvivalInstinct_G1`
3. **Nome apresentado no cliente:** Flight Instinct I
4. **Descrição original:** You move [%e1.RandomMoveLoc.Distance]m forward instantly, and all immobilisation and movement speed reduction debuffs are removed. Additionally, for [%e3.StatUp.RemainTime], [%e3.StatUp.StatName] is increased by [%e3.StatUp.Value]%% and resistance to movement-impairing effects is increased by [%e3.StatUp.Value3]. Multicast 2 times After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1825`)
13. **Motion time:** motion=normalfire2 (instant=True, speed=100); min=0.4s / max=0.4s / anim=1.6666667s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 StatUp(speed:30, arRoot:1000)
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=10, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** e3: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainG_1th_1 (time=10000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_CS_SurvivalStruggle.G1.fire
24. **Animações e efeitos sonoros:** motion=normalfire2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4184"`); `skill_tree.xml` (`skillId="4184"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; weapon: None -> GUN
30. **Correções realizadas:** instant_skill: None -> true; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4186] Materialised Magic Form I (`EV_En_FormWall_G1`)

1. **Skill ID:** `4186`
2. **Nome original:** `EV_En_FormWall_G1`
3. **Nome apresentado no cliente:** Materialised Magic Form I
4. **Descrição original:** Restores your HP by [%e1.Heal_Instant.Heal]%% and increases your [%e2.StatUp.StatName] by [%e2.StatUp.Value]%%, [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], and [%e2.StatUp.StatName3] by [%e2.StatUp.Value3] for [%e2.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Heal_Instant, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=1857`)
13. **Motion time:** motion=buff4 (instant=True, speed=100); min=0.825s / max=0.825s / anim=1.6666667s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 101 (+0/lv)
15. **Valores de dano ou cura:** e1 Heal_Instant: base=25 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(MaxHP:25, arBind:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_EV_En_FormWall.G1.fire; status_fx=FC_EV_En_FormWall.G1.sts
24. **Animações e efeitos sonoros:** motion=buff4; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4186"`); `skill_tree.xml` (`skillId="4186"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 101 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; weapon: None -> GUN
30. **Correções realizadas:** instant_skill: None -> true; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4187] Summon Auto-Cannons I (`Gu_Light_CannonServant_G1`)

1. **Skill ID:** `4187`
2. **Nome original:** `Gu_Light_CannonServant_G1`
3. **Nome apresentado no cliente:** Summon Auto-Cannons I
4. **Descrição original:** Summons two fully automated cannons. These turrets are immobile and perform ranged attacks from their position that hit specific targets within 25m of the caster with [%e0.EternalServent_G1.e1.SpellATK_Instant.FixDamage] fire damage. The turrets disappear when their duration expires and consume HP with each attack. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=SummonServant.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1863`)
13. **Motion time:** motion=GuBuff1 (instant=True, speed=100); min=0.5666s / max=0.5666s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 200 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonServant(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_GU_CannonServant.G1.fire; hit_fx=FC_GU_CannonServant.G1.hit
24. **Animações e efeitos sonoros:** motion=GuBuff1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4187"`); `skill_tree.xml` (`skillId="4187"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonServantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonServant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 200 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_Gu_Light_CannonServant_G1 -> Summon Auto-Cannons I; name_pt: STR_Gu_Light_CannonServant_G1 -> Summon Auto-Cannons I; name: None -> GuBuff1; instant_skill: None -> true
30. **Correções realizadas:** name_en: STR_Gu_Light_CannonServant_G1 -> Summon Auto-Cannons I; name_pt: STR_Gu_Light_CannonServant_G1 -> Summon Auto-Cannons I; name: None -> GuBuff1; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4188] Summon Auto-Cannons I (`Gu_Dark_CannonServant_G1`)

1. **Skill ID:** `4188`
2. **Nome original:** `Gu_Dark_CannonServant_G1`
3. **Nome apresentado no cliente:** Summon Auto-Cannons I
4. **Descrição original:** Summons two fully automated cannons. These turrets are immobile and perform ranged attacks from their position that hit specific targets within 25m of the caster with [%e0.EternalServent_G1.e1.SpellATK_Instant.FixDamage] fire damage. The turrets disappear when their duration expires and consume HP with each attack. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=SummonServant.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1863`)
13. **Motion time:** motion=GuBuff1 (instant=True, speed=100); min=0.5666s / max=0.5666s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 200 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonServant(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_GU_CannonServant.G1.fire; hit_fx=FC_GU_CannonServant.G1.hit
24. **Animações e efeitos sonoros:** motion=GuBuff1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4188"`); `skill_tree.xml` (`skillId="4188"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonServantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonServant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 200 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_Gu_Dark_CannonServant_G1 -> Summon Auto-Cannons I; name_pt: STR_Gu_Dark_CannonServant_G1 -> Summon Auto-Cannons I; name: None -> GuBuff1; instant_skill: None -> true
30. **Correções realizadas:** name_en: STR_Gu_Dark_CannonServant_G1 -> Summon Auto-Cannons I; name_pt: STR_Gu_Dark_CannonServant_G1 -> Summon Auto-Cannons I; name: None -> GuBuff1; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4189] Greeting Grenade I (`Gu_CarpetBombing_G1`)

1. **Skill ID:** `4189`
2. **Nome original:** `Gu_CarpetBombing_G1`
3. **Nome apresentado no cliente:** Greeting Grenade I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] crushing magical damage to the target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius, and stuns them for [%e2.Stun.RemainTime]. If used on a target immune to stunning, the caster gains 1 pip of Overcharge Energy.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=15; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1864`)
13. **Motion time:** motion=AreaShot1 (instant=False, speed=100); min=1s / max=1s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 449 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1316 delta=33 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** e3 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_CarpetBombing.G1.fire; hit_fx=FC_Gu_CarpetBombing.G1.hit; status_fx=sts_stun.stun.status; pre_fx=FC_Gu_CarpetBombing.G1.Pre
24. **Animações e efeitos sonoros:** motion=AreaShot1; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4189"`); `skill_tree.xml` (`skillId="4189"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 449 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 15; name: None -> AreaShot1
30. **Correções realizadas:** cancel_rate: None -> 15; name: None -> AreaShot1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4190] Gravity Bomb I (`Gu_Light_BlackHall_G1`)

1. **Skill ID:** `4190`
2. **Nome original:** `Gu_Light_BlackHall_G1`
3. **Nome apresentado no cliente:** Gravity Bomb I
4. **Descrição original:** Summons a black hole at the designated location for 12 seconds. Draws up to 6 enemies within 10m around the black hole toward it and places them in a state of reduced movement speed. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1867`)
13. **Motion time:** motion=AreaShot2 (instant=False, speed=100); min=1.0656s / max=1.0656s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_GU_BlackHall.G1.fire; hit_fx=FC_GU_BlackHall.G1.hit; ammo_fx=FC_GU_BlackHall.G1.ammo
24. **Animações e efeitos sonoros:** motion=AreaShot2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4190"`); `skill_tree.xml` (`skillId="4190"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_Gu_Light_BlackHall_G1 -> Gravity Bomb I; name_pt: STR_Gu_Light_BlackHall_G1 -> Gravity Bomb I; name: None -> AreaShot2
30. **Correções realizadas:** name_en: STR_Gu_Light_BlackHall_G1 -> Gravity Bomb I; name_pt: STR_Gu_Light_BlackHall_G1 -> Gravity Bomb I; name: None -> AreaShot2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4191] Gravity Bomb I (`Gu_Dark_BlackHall_G1`)

1. **Skill ID:** `4191`
2. **Nome original:** `Gu_Dark_BlackHall_G1`
3. **Nome apresentado no cliente:** Gravity Bomb I
4. **Descrição original:** Summons a black hole at the designated location for 12 seconds. Draws up to 6 enemies within 10m around the black hole toward it and places them in a state of reduced movement speed. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1867`)
13. **Motion time:** motion=AreaShot2 (instant=False, speed=100); min=1.0656s / max=1.0656s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_GU_BlackHall.G1.fire; hit_fx=FC_GU_BlackHall.G1.hit; ammo_fx=FC_GU_BlackHall.G1.ammo
24. **Animações e efeitos sonoros:** motion=AreaShot2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4191"`); `skill_tree.xml` (`skillId="4191"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_Gu_Dark_BlackHall_G1 -> Gravity Bomb I; name_pt: STR_Gu_Dark_BlackHall_G1 -> Gravity Bomb I; name: None -> AreaShot2
30. **Correções realizadas:** name_en: STR_Gu_Dark_BlackHall_G1 -> Gravity Bomb I; name_pt: STR_Gu_Dark_BlackHall_G1 -> Gravity Bomb I; name: None -> AreaShot2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4192] Judgement Day I (`Gu_JudgmentDay_G1`)

1. **Skill ID:** `4192`
2. **Nome original:** `Gu_JudgmentDay_G1`
3. **Nome apresentado no cliente:** Judgement Day I
4. **Descrição original:** Deals up to [%e1.SpellATK_Instant.FixDamage] fire damage to up to 10 enemies within [%First_Target_Valid_Distance]m and inflicts the [%e1.SpellATK_Instant.AddEffect] state. Hitting an enemy with [%e1.SpellATK_Instant.AddEffect] immunity counts as an Overcharged Shot and charges 1 pip of Overcharge Energy.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Debuff` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=40m (awr=False), Range=Area, Opt1=5m, MaxCount=10, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1868`)
13. **Motion time:** motion=LightningBoltShot (instant=False, speed=100); min=0.4333s / max=0.4333s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 82 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1426 delta=21 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x10
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_JudgmentDay.G1.cast; fire_fx=FC_Gu_JudgmentDay.G1.fire; hit_fx=FC_Gu_JudgmentDay.G1.hit; ammo_fx=FC_Gu_JudgmentDay.G1.ammo
24. **Animações e efeitos sonoros:** motion=LightningBoltShot; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4192"`); `skill_tree.xml` (`skillId="4192"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SkillLauncher conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 82 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LightningBoltShot; enchant_add_dmg: None -> 10; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LightningBoltShot; enchant_add_dmg: None -> 10; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4193] Phoenix Awakening I (`Gu_Light_AvatarOfFireGod_G1`)

1. **Skill ID:** `4193`
2. **Nome original:** `Gu_Light_AvatarOfFireGod_G1`
3. **Nome apresentado no cliente:** Phoenix Awakening I
4. **Descrição original:** Transform into a Phoenix by consuming your Divine Power. While transformed, [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%, [%e2.StatUp.StatName4] by [%e2.StatUp.Value4]%% and [%e3.StatUp.StatName] by [%e3.StatUp.Value_type2]%%; additionally, the skills of players who are beyond [%e4.Reflector.MinRange]m are reflected.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Toggle`), efeitos: e1=ShapeChange, e2=StatUp, e3=statup, e4=Reflector.
6. **Tipo de habilidade:** `Toggle` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 50 (GUNNER, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=1869`)
13. **Motion time:** motion=GuBuff2 (instant=False, speed=100); min=0.6993s / max=0.6993s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 1000 (+0/lv), Toggle 600/6000ms
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(MagicalSkillBoost:500, MagicalHitAccuracy:500); e3 statup(PvEattackratio:300); e4 Reflector(:)
18. **Efeitos secundários:** e1 ShapeChange(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=skill prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_AvatarOfFireGod.G1.fire; hit_fx=FC_Gu_AvatarOfFireGod.G1.hit; status_fx=FC_Gu_AvatarOfFireGod.G1.sts
24. **Animações e efeitos sonoros:** motion=GuBuff2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4193"`); `skill_tree.xml` (`skillId="4193"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/PolymorphEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShapeChange, e2=StatUp, e3=statup, e4=Reflector conforme cliente 5.0 (cast=0ms, cd=10000ms, DP 1000 (+0/lv), Toggle 600/6000ms)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> GuBuff2
30. **Correções realizadas:** name: None -> GuBuff2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4194] Phoenix Awakening I (`Gu_Dark_AvatarOfFireGod_G1`)

1. **Skill ID:** `4194`
2. **Nome original:** `Gu_Dark_AvatarOfFireGod_G1`
3. **Nome apresentado no cliente:** Phoenix Awakening I
4. **Descrição original:** Transform into a Phoenix by consuming your Divine Power. While transformed, [%e2.StatUp.StatName] is increased by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3]%%, [%e2.StatUp.StatName4] by [%e2.StatUp.Value4]%% and [%e3.StatUp.StatName] by [%e3.StatUp.Value_type2]%%; additionally, the skills of players who are beyond [%e4.Reflector.MinRange]m are reflected.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Toggle`), efeitos: e1=ShapeChange, e2=StatUp, e3=statup, e4=Reflector.
6. **Tipo de habilidade:** `Toggle` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 50 (GUNNER, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=1869`)
13. **Motion time:** motion=GuBuff2 (instant=False, speed=100); min=0.6993s / max=0.6993s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 1000 (+0/lv), Toggle 600/6000ms
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(MagicalSkillBoost:500, MagicalHitAccuracy:500); e3 statup(PvEattackratio:300); e4 Reflector(:)
18. **Efeitos secundários:** e1 ShapeChange(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=skill prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_AvatarOfFireGod.G1.fire; hit_fx=FC_Gu_AvatarOfFireGod.G1.hit; status_fx=FC_Gu_AvatarOfFireGod.G1.sts
24. **Animações e efeitos sonoros:** motion=GuBuff2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4194"`); `skill_tree.xml` (`skillId="4194"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/PolymorphEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ShapeChange, e2=StatUp, e3=statup, e4=Reflector conforme cliente 5.0 (cast=0ms, cd=10000ms, DP 1000 (+0/lv), Toggle 600/6000ms)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> GuBuff2
30. **Correções realizadas:** name: None -> GuBuff2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4202] Overcharged Shot I (`GU_ArcaneDischarge_G1`)

1. **Skill ID:** `4202`
2. **Nome original:** `GU_ArcaneDischarge_G1`
3. **Nome apresentado no cliente:** Overcharged Shot I
4. **Descrição original:** When your skill attack results in a critical hit, Overcharge Energy I is charged once. When Overcharge Energy is charged 5 times, you enter a Fire Frenzy; the power of attack-spell skills is increased by [%e0.GU_ArcaneDischarge_G1_Proc_Blending.e1.BoostSpellAttackEffect.EffectBonus1]%% for [%e0.GU_ArcaneDischarge_G1_Proc_Blending.e1.BoostSpellAttackEffect.RemainTime]. If energy levels are combined, the higher-level Fire Frenzy will occur.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=ME, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4202`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=GU_ArcaneDischarge_G1_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=PhATK_Cri prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4202"`); `skill_tree.xml` (`skillId="4202"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4203] Overcharged Shot II (`GU_ArcaneDischarge_G2`)

1. **Skill ID:** `4203`
2. **Nome original:** `GU_ArcaneDischarge_G2`
3. **Nome apresentado no cliente:** Overcharged Shot II
4. **Descrição original:** When your skill attack results in a critical hit, Overcharge Energy II is charged once. When Overcharge Energy is charged 5 times, Fire Frenzy occurs and the power of attack-spell skills is increased by [%e0.GU_ArcaneDischarge_G2_Proc_Blending.e1.BoostSpellAttackEffect.EffectBonus1]%% for [%e0.GU_ArcaneDischarge_G2_Proc_Blending.e1.BoostSpellAttackEffect.RemainTime]. If energy levels are combined, the higher-level Fire Frenzy will occur. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=ME, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4203`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=GU_ArcaneDischarge_G2_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=PhATK_Cri prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4203"`); `skill_tree.xml` (`skillId="4203"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4204] Overcharged Shot III (`GU_ArcaneDischarge_G3`)

1. **Skill ID:** `4204`
2. **Nome original:** `GU_ArcaneDischarge_G3`
3. **Nome apresentado no cliente:** Overcharged Shot III
4. **Descrição original:** When your skill attack results in a critical hit, Overcharge Energy III is charged once. When Overcharge Energy is charged 5 times, Fire Frenzy occurs and the power of attack-spell skills is increased by [%e0.GU_ArcaneDischarge_G3_Proc_Blending.e1.BoostSpellAttackEffect.EffectBonus1]%% for [%e0.GU_ArcaneDischarge_G3_Proc_Blending.e1.BoostSpellAttackEffect.RemainTime]. If energy levels are combined, the higher-level Fire Frenzy will occur. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=ME, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4204`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=GU_ArcaneDischarge_G3_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=PhATK_Cri prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4204"`); `skill_tree.xml` (`skillId="4204"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4205] Crit Spell/Max HP Boost I (`GU_M_Cri_G1`)

1. **Skill ID:** `4205`
2. **Nome original:** `GU_M_Cri_G1`
3. **Nome apresentado no cliente:** Crit Spell/Max HP Boost I
4. **Descrição original:** [%e1.StatBoost.StatName] increases by [%e1.StatBoost.FixValue], [%e2.StatBoost.StatName] increases by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4205`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalCritical:20); e2 StatBoost(MaxHP:700)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4205"`); `skill_tree.xml` (`skillId="4205"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4206] Crit Spell/Max HP Boost II (`GU_M_Cri_G2`)

1. **Skill ID:** `4206`
2. **Nome original:** `GU_M_Cri_G2`
3. **Nome apresentado no cliente:** Crit Spell/Max HP Boost II
4. **Descrição original:** [%e1.StatBoost.StatName] increases by [%e1.StatBoost.FixValue], [%e2.StatBoost.StatName] increases by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4206`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalCritical:30); e2 StatBoost(MaxHP:900)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4206"`); `skill_tree.xml` (`skillId="4206"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4207] Crit Spell/Max HP Boost III (`GU_M_Cri_G3`)

1. **Skill ID:** `4207`
2. **Nome original:** `GU_M_Cri_G3`
3. **Nome apresentado no cliente:** Crit Spell/Max HP Boost III
4. **Descrição original:** [%e1.StatBoost.StatName] increases by [%e1.StatBoost.FixValue], [%e2.StatBoost.StatName] increases by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4207`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalCritical:50); e2 StatBoost(MaxHP:1200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4207"`); `skill_tree.xml` (`skillId="4207"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4208] Additional Attack Boost I (`GU_P_PvePvPAttack_G1`)

1. **Skill ID:** `4208`
2. **Nome original:** `GU_P_PvePvPAttack_G1`
3. **Nome apresentado no cliente:** Additional Attack Boost I
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4208`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4208"`); `skill_tree.xml` (`skillId="4208"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4209] Additional Attack Boost II (`GU_P_PvePvPAttack_G2`)

1. **Skill ID:** `4209`
2. **Nome original:** `GU_P_PvePvPAttack_G2`
3. **Nome apresentado no cliente:** Additional Attack Boost II
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4209`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4209"`); `skill_tree.xml` (`skillId="4209"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4210] Additional Defence Boost I (`GU_P_PvePvPDefence_G1`)

1. **Skill ID:** `4210`
2. **Nome original:** `GU_P_PvePvPDefence_G1`
3. **Nome apresentado no cliente:** Additional Defence Boost I
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4210`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4210"`); `skill_tree.xml` (`skillId="4210"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4211] Additional Defence Boost II (`GU_P_PvePvPDefence_G2`)

1. **Skill ID:** `4211`
2. **Nome original:** `GU_P_PvePvPDefence_G2`
3. **Nome apresentado no cliente:** Additional Defence Boost II
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4211`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4211"`); `skill_tree.xml` (`skillId="4211"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4222] Eye of the Phoenix (`Gu_BullsEye_AD_G1`)

1. **Skill ID:** `4222`
2. **Nome original:** `Gu_BullsEye_AD_G1`
3. **Nome apresentado no cliente:** Eye of the Phoenix
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e1.StatUp.StatName2] by [%e1.StatUp.Value2], and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`Noshow`)
7. **Nível e requisitos:** Lv 69 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4222`)
13. **Motion time:** motion=buff1 (instant=False, speed=100); min=1.089s / max=1.089s / anim=1.6666667s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalHitAccuracy:270, MagicalSkillBoost:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Gu_BullsEye.G1.fire
24. **Animações e efeitos sonoros:** motion=buff1; voice=N/A; sounds=vattack1, Sounds/motion/class_gun_put_in_01.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4222"`); `skill_tree.xml` (`skillId="4222"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4223] Restoration Volley II (`Gu_DrainAttack_G2`)

1. **Skill ID:** `4223`
2. **Nome original:** `Gu_DrainAttack_G2`
3. **Nome apresentado no cliente:** Restoration Volley II
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] fire damage to the target within [%First_Target_Valid_Distance]m and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the target’s HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of their MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=1849`)
13. **Motion time:** motion=Strikeshot1 (instant=False, speed=70); min=1.19s / max=1.19s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 86 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=389 delta=22 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x3
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainF_1th_1 (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_Gu_DrainAttack.G1.fire; hit_fx=FC_Gu_DrainAttack.G1.hit; ammo_fx=FC_Gu_DrainAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=Strikeshot1; voice=N/A; sounds=Sounds/motion/class_gun_put_in_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4223"`); `skill_tree.xml` (`skillId="4223"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 86 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 3; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 3; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4224] Heavy Projectile II (`Gu_HeavyFireChain_G2`)

1. **Skill ID:** `4224`
2. **Nome original:** `Gu_HeavyFireChain_G2`
3. **Nome apresentado no cliente:** Heavy Projectile II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and causes an additional [%e1.SpellATK_Instant.AddDamage] damage if the target is a player. Chain Skill Level 3 Chain Fire – Heavy Projectile  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (GUNNER, race=ALL, auto=False, stigma=False), Lv 61 (GUNNER, race=ALL, auto=False, stigma=False), Lv 62 (GUNNER, race=ALL, auto=False, stigma=False), Lv 63 (GUNNER, race=ALL, auto=False, stigma=False), Lv 64 (GUNNER, race=ALL, auto=False, stigma=False), Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN; Prechain: E_ChainA_2th_1 (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=1801`)
13. **Motion time:** motion=rapidshot4 (instant=False, speed=100); min=0.2997s / max=0.7992s / anim=1.6666667s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 256 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1635 delta=58 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=30%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainA_3th_1 (time=5000ms, prob=100%, alter=True, self=1); pre=E_ChainA_2th_1 (precount=1)
23. **Efeitos visuais:** fire_fx=FC_EN_FireChain.Heavy.fire; hit_fx=FC_EN_FireChain.Heavy.hit; ammo_fx=FC_EN_FireChain.Heavy.ammo
24. **Animações e efeitos sonoros:** motion=rapidshot4; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4224"`); `skill_tree.xml` (`skillId="4224"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=1000ms, MP 256 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: None -> 30; chain_skill_prob: 100 -> removed; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pvp_damage: None -> 30; chain_skill_prob: 100 -> removed; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4237] Remove Shock – Tornado (`SkillSkin_ALL_ShockReflect_G1`)

1. **Skill ID:** `4237`
2. **Nome original:** `SkillSkin_ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock – Tornado
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (GUNNER, race=ALL, auto=False, stigma=False)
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

### [4243] Magic Salvo (`GU_BlindlyShot_AD_G1`)

1. **Skill ID:** `4243`
2. **Nome original:** `GU_BlindlyShot_AD_G1`
3. **Nome apresentado no cliente:** Magic Salvo
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] fire damage to up to 6 enemies in front of you within [%First_Target_Valid_Distance]m, and restores [%e1.SpellATKDrain_Instant.HPHeal]%% of the HP dealt by the hit. Multicast 2 times. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=20m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1854`)
13. **Motion time:** motion=wideShot (instant=False, speed=100); min=1.0s / max=1.5s / anim=1.0333334s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 140 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=2773 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=45%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainC_1th_1 (time=5000ms, prob=100%, alter=False, self=2)
23. **Efeitos visuais:** fire_fx=fc_GU_BlindlyShot.G1.fire_N; hit_fx=fc_GU_BlindlyShot.G1.hit_N
24. **Animações e efeitos sonoros:** motion=wideShot; voice=N/A; sounds=Sounds/motion/swish_3.ogg, Sounds/motion/class_gun_draw_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4243"`); `skill_tree.xml` (`skillId="4243"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 140 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: 65 -> 45; weapon: None -> GUN
30. **Correções realizadas:** pvp_damage: 65 -> 45; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4244] Rapid Fire Readiness (`Gu_RapidStance_AD_G1`)

1. **Skill ID:** `4244`
2. **Nome original:** `Gu_RapidStance_AD_G1`
3. **Nome apresentado no cliente:** Rapid Fire Readiness
4. **Descrição original:** Increases your [%e1.StatBoost.StatName] by [%e1.StatBoost.RateValue]%% and increases attack range by 1m. Also, each time [%e2.provoker.Condition] occurs, there is a [%e2.provoker.ConditionProb]%% chance that your [%e2.provoker.OtherSkill.e1.StatUp.StatName] will be increased by [%e2.provoker.OtherSkill.e1.StatUp.Value] for 3 seconds. Passive Skill Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Statboost, e2=Provoker, e3=WeaponStatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4244`)
13. **Motion time:** motion=Reload (instant=False, speed=100); min=0.726s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statboost(attackDelay:0); e3 WeaponStatBoost(AttackRange:1)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=Gu_RapidStance_AD_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=Nmlatk prob=50; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_FireChainRefresh.G1.fire; hit_fx=fc_Gu_FireChainRefresh.G1.hit
24. **Animações e efeitos sonoros:** motion=Reload; voice=N/A; sounds=Sounds/motion/class_gun_reload_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4244"`); `skill_tree.xml` (`skillId="4244"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponStatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statboost, e2=Provoker, e3=WeaponStatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4245] Unwavering Eye (`Gu_MindReading_AD_G1`)

1. **Skill ID:** `4245`
2. **Nome original:** `Gu_MindReading_AD_G1`
3. **Nome apresentado no cliente:** Unwavering Eye
4. **Descrição original:** For [%e1.StatUp.RemainTime], your [%e1.StatUp.StatName2] is increased by [%e1.StatUp.Value2] (additionally [%e2.StatUp.StatName] by [%e2.StatUp.Value]), and [%e1.StatUp.StatName3] and [%e1.StatUp.StatName4] are increased by [%e1.StatUp.Value4]%%; damage taken is reduced, and attacking reduces the enemy’s aggravation.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=BoostHate.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1830`)
13. **Motion time:** motion=PhBuff (instant=True, speed=100); min=0.56666666s / max=0.56666666s / anim=1.6666667s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 196 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:500, arStunlike:500); e2 StatUp(arAll:500)
18. **Efeitos secundários:** e3 BoostHate(r1=, r2=-30, r17=)
19. **Duração dos efeitos:** e1: 13000ms; e2: 13000ms; e3: 13000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_MindReading.G1.fire_N; hit_fx=fc_Gu_MindReading.G1.hit_N; status_fx=fc_Gu_MindReading.G1.sts_N
24. **Animações e efeitos sonoros:** motion=PhBuff; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4245"`); `skill_tree.xml` (`skillId="4245"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostHateEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=BoostHate conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 196 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; duration2: None -> 13000
30. **Correções realizadas:** instant_skill: None -> true; duration2: None -> 13000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4268] Judgement Day II (`Gu_JudgmentDay_G2`)

1. **Skill ID:** `4268`
2. **Nome original:** `Gu_JudgmentDay_G2`
3. **Nome apresentado no cliente:** Judgement Day II
4. **Descrição original:** Deals up to [%e1.SpellATK_Instant.FixDamage] fire damage to up to 10 enemies within [%First_Target_Valid_Distance]m and inflicts the [%e1.SpellATK_Instant.AddEffect] state. Hitting an enemy with [%e1.SpellATK_Instant.AddEffect] immunity counts as an Overcharged Shot and charges 1 pip of Overcharge Energy.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Physical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Debuff` (slot=`None`)
7. **Nível e requisitos:** Lv 65 (GUNNER, race=ALL, auto=False, stigma=False), Lv 66 (GUNNER, race=ALL, auto=False, stigma=False), Lv 67 (GUNNER, race=ALL, auto=False, stigma=False), Lv 68 (GUNNER, race=ALL, auto=False, stigma=False), Lv 69 (GUNNER, race=ALL, auto=False, stigma=False), Lv 70 (GUNNER, race=ALL, auto=False, stigma=False), Lv 71 (GUNNER, race=ALL, auto=False, stigma=False), Lv 72 (GUNNER, race=ALL, auto=False, stigma=False), Lv 73 (GUNNER, race=ALL, auto=False, stigma=False), Lv 74 (GUNNER, race=ALL, auto=False, stigma=False), Lv 75 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=40m (awr=False), Range=Area, Opt1=5m, MaxCount=10, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1868`)
13. **Motion time:** motion=LightningBoltShot (instant=False, speed=100); min=0.4333s / max=0.4333s / anim=1.3s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 82 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1736 delta=25 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x10
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SkillLauncher(r1=GU_ArcaneDischarge_G1_Proc, r2=1, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Gu_JudgmentDay.G1.cast; fire_fx=FC_Gu_JudgmentDay.G1.fire; hit_fx=FC_Gu_JudgmentDay.G1.hit; ammo_fx=FC_Gu_JudgmentDay.G1.ammo
24. **Animações e efeitos sonoros:** motion=LightningBoltShot; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4268"`); `skill_tree.xml` (`skillId="4268"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SkillLauncher conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 82 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LightningBoltShot; enchant_add_dmg: None -> 10; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LightningBoltShot; enchant_add_dmg: None -> 10; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4269] Flight Instinct II (`EV_SurvivalInstinct_G2`)

1. **Skill ID:** `4269`
2. **Nome original:** `EV_SurvivalInstinct_G2`
3. **Nome apresentado no cliente:** Flight Instinct II
4. **Descrição original:** You move [%e1.RandomMoveLoc.Distance]m forward instantly, and all immobilisation and movement speed reduction debuffs are removed. Additionally, for [%e3.StatUp.RemainTime], [%e3.StatUp.StatName] is increased by [%e3.StatUp.Value]%% and resistance to movement-impairing effects is increased by [%e3.StatUp.Value3]. Multicast 2 times After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 65 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1825`)
13. **Motion time:** motion=normalfire2 (instant=True, speed=100); min=0.4s / max=0.4s / anim=1.6666667s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 StatUp(speed:30, arRoot:1000)
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=12, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** e3: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainG_1th_1 (time=10000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_CS_SurvivalStruggle.G1.fire
24. **Animações e efeitos sonoros:** motion=normalfire2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4269"`); `skill_tree.xml` (`skillId="4269"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; weapon: None -> GUN
30. **Correções realizadas:** instant_skill: None -> true; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4524] Magic Salvo (`GU_BlindlyShot_AD_G1_EVT`)

1. **Skill ID:** `4524`
2. **Nome original:** `GU_BlindlyShot_AD_G1_EVT`
3. **Nome apresentado no cliente:** Magic Salvo
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] fire damage to up to 6 enemies in front of you within [%First_Target_Valid_Distance]m, and restores [%e1.SpellATKDrain_Instant.HPHeal]%% of the HP dealt by the hit. Multicast 2 times. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 66 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=Area, Opt1=20m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1854`)
13. **Motion time:** motion=wideShot (instant=False, speed=100); min=1.0s / max=1.5s / anim=1.0333334s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 140 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=2773 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvP=45%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=E_ChainC_1th_1 (time=5000ms, prob=100%, alter=False, self=2)
23. **Efeitos visuais:** fire_fx=fc_GU_BlindlyShot.G1.fire_N; hit_fx=fc_GU_BlindlyShot.G1.hit_N
24. **Animações e efeitos sonoros:** motion=wideShot; voice=N/A; sounds=Sounds/motion/swish_3.ogg, Sounds/motion/class_gun_draw_02.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4524"`); `skill_tree.xml` (`skillId="4524"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 140 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pvp_damage: 65 -> 45; weapon: None -> GUN
30. **Correções realizadas:** pvp_damage: 65 -> 45; weapon: None -> GUN
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4525] Rapid Fire Readiness (`Gu_RapidStance_AD_G1_EVT`)

1. **Skill ID:** `4525`
2. **Nome original:** `Gu_RapidStance_AD_G1_EVT`
3. **Nome apresentado no cliente:** Rapid Fire Readiness
4. **Descrição original:** Increases your [%e1.StatBoost.StatName] by [%e1.StatBoost.RateValue]%% and increases attack range by 1m. Also, each time [%e2.provoker.Condition] occurs, there is a [%e2.provoker.ConditionProb]%% chance that your [%e2.provoker.OtherSkill.e1.StatUp.StatName] will be increased by [%e2.provoker.OtherSkill.e1.StatUp.Value] for 3 seconds. Passive Skill Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=Statboost, e2=Provoker, e3=WeaponStatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 66 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4525`)
13. **Motion time:** motion=Reload (instant=False, speed=100); min=0.726s / max=0.726s / anim=1.6666667s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statboost(attackDelay:0); e3 WeaponStatBoost(AttackRange:1)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=Gu_RapidStance_AD_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=Nmlatk prob=50; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_FireChainRefresh.G1.fire; hit_fx=fc_Gu_FireChainRefresh.G1.hit
24. **Animações e efeitos sonoros:** motion=Reload; voice=N/A; sounds=Sounds/motion/class_gun_reload_01.ogg, vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4525"`); `skill_tree.xml` (`skillId="4525"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponStatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statboost, e2=Provoker, e3=WeaponStatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_Gu_RapidStance_AD_G1 -> Rapid Fire Readiness; name_pt: STR_SKILL_Gu_RapidStance_AD_G1 -> Rapid Fire Readiness
30. **Correções realizadas:** name_en: STR_SKILL_Gu_RapidStance_AD_G1 -> Rapid Fire Readiness; name_pt: STR_SKILL_Gu_RapidStance_AD_G1 -> Rapid Fire Readiness
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4526] Unwavering Eye (`Gu_MindReading_AD_G1_EVT`)

1. **Skill ID:** `4526`
2. **Nome original:** `Gu_MindReading_AD_G1_EVT`
3. **Nome apresentado no cliente:** Unwavering Eye
4. **Descrição original:** For [%e1.StatUp.RemainTime], your [%e1.StatUp.StatName2] is increased by [%e1.StatUp.Value2] (additionally [%e2.StatUp.StatName] by [%e2.StatUp.Value]), and [%e1.StatUp.StatName3] and [%e1.StatUp.StatName4] are increased by [%e1.StatUp.Value4]%%; damage taken is reduced, and attacking reduces the enemy’s aggravation.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=BoostHate.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 66 (GUNNER, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: GUN
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1830`)
13. **Motion time:** motion=PhBuff (instant=True, speed=100); min=0.56666666s / max=0.56666666s / anim=1.6666667s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 196 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:500, arStunlike:500); e2 StatUp(arAll:500)
18. **Efeitos secundários:** e3 BoostHate(r1=, r2=-30, r17=)
19. **Duração dos efeitos:** e1: 13000ms; e2: 13000ms; e3: 13000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=fc_Gu_MindReading.G1.fire_N; hit_fx=fc_Gu_MindReading.G1.hit_N; status_fx=fc_Gu_MindReading.G1.sts_N
24. **Animações e efeitos sonoros:** motion=PhBuff; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4526"`); `skill_tree.xml` (`skillId="4526"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostHateEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=BoostHate conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 196 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_Gu_MindReading_AD_G1 -> Unwavering Eye; name_pt: STR_SKILL_Gu_MindReading_AD_G1 -> Unwavering Eye; instant_skill: None -> true; duration2: None -> 13000
30. **Correções realizadas:** name_en: STR_SKILL_Gu_MindReading_AD_G1 -> Unwavering Eye; name_pt: STR_SKILL_Gu_MindReading_AD_G1 -> Unwavering Eye; instant_skill: None -> true; duration2: None -> 13000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8224] Aether's Hold (`OpenAerial`)

1. **Skill ID:** `8224`
2. **Nome original:** `OpenAerial`
3. **Nome apresentado no cliente:** Aether's Hold
4. **Descrição original:** Test
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=OpenAerial.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4192 (effect1_reserved14)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** CancelRate=5; DispelCat=Stun (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3000 ms`
12. **Cooldown:** `0 ms` (`delay_id=8224`)
13. **Motion time:** motion=PhBurst (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 OpenAerial(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_STS.STS.Oaerial_STS
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8224"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/OpenAerialEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=OpenAerial conforme cliente 5.0 (cast=3000ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration1: 2000 -> 1000
30. **Correções realizadas:** duration1: 2000 -> 1000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8674] Signet Silence Effect (`ALL_StunLike_G1_Dispel`)

1. **Skill ID:** `8674`
2. **Nome original:** `ALL_StunLike_G1_Dispel`
3. **Nome apresentado no cliente:** Signet Silence Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4122 (penalty_skill_succ)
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

### [9143] Effect Enhance Magic Projectile I Effect (`Gu_EmpowerAmmo_G1_Proc`)

1. **Skill ID:** `9143`
2. **Nome original:** `Gu_EmpowerAmmo_G1_Proc`
3. **Nome apresentado no cliente:** Effect Enhance Magic Projectile I Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4060 (effect1_reserved17)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9143`)
13. **Motion time:** motion=NormalFire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=165 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=sys_proc.proc.hit_wind
24. **Animações e efeitos sonoros:** motion=NormalFire; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9143"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9149] Soul Shot I – Absorb (`GU_N_MentalicFireChain_G1_Proc`)

1. **Skill ID:** `9149`
2. **Nome original:** `GU_N_MentalicFireChain_G1_Proc`
3. **Nome apresentado no cliente:** Soul Shot I – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4123 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9149`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=258 delta=4 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9149"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9150] Soul Shot II – Absorb (`GU_N_MentalicFireChain_G2_Proc`)

1. **Skill ID:** `9150`
2. **Nome original:** `GU_N_MentalicFireChain_G2_Proc`
3. **Nome apresentado no cliente:** Soul Shot II – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4124 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9150`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=386 delta=6 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9150"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9151] Soul Shot III – Absorb (`GU_N_MentalicFireChain_G3_Proc`)

1. **Skill ID:** `9151`
2. **Nome original:** `GU_N_MentalicFireChain_G3_Proc`
3. **Nome apresentado no cliente:** Soul Shot III – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4125 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9151`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=514 delta=10 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9151"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9152] Soul Shot IV – Absorb (`GU_N_MentalicFireChain_G4_Proc`)

1. **Skill ID:** `9152`
2. **Nome original:** `GU_N_MentalicFireChain_G4_Proc`
3. **Nome apresentado no cliente:** Soul Shot IV – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4126 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9152`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=644 delta=12 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9152"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9153] Soul Shot V – Absorb (`GU_N_MentalicFireChain_G5_Proc`)

1. **Skill ID:** `9153`
2. **Nome original:** `GU_N_MentalicFireChain_G5_Proc`
3. **Nome apresentado no cliente:** Soul Shot V – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4127 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9153`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=772 delta=14 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9153"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9158] Rapid Fire Soul I – Absorb (`GU_N_MentalicRapidFire_G1_Proc`)

1. **Skill ID:** `9158`
2. **Nome original:** `GU_N_MentalicRapidFire_G1_Proc`
3. **Nome apresentado no cliente:** Rapid Fire Soul I – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4132 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9158`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=644 delta=12 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9158"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9159] Rapid Fire Soul II – Absorb (`GU_N_MentalicRapidFire_G2_Proc`)

1. **Skill ID:** `9159`
2. **Nome original:** `GU_N_MentalicRapidFire_G2_Proc`
3. **Nome apresentado no cliente:** Rapid Fire Soul II – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4133 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9159`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=708 delta=14 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9159"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9160] Rapid Fire Soul III – Absorb (`GU_N_MentalicRapidFire_G3_Proc`)

1. **Skill ID:** `9160`
2. **Nome original:** `GU_N_MentalicRapidFire_G3_Proc`
3. **Nome apresentado no cliente:** Rapid Fire Soul III – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4134 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9160`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=772 delta=14 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9160"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9164] Soul Volley I – Absorb (`GU_N_BreakingFireChain_G1_Proc`)

1. **Skill ID:** `9164`
2. **Nome original:** `GU_N_BreakingFireChain_G1_Proc`
3. **Nome apresentado no cliente:** Soul Volley I – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4138 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9164`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=644 delta=12 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9164"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9165] Soul Volley II – Absorb (`GU_N_BreakingFireChain_G2_Proc`)

1. **Skill ID:** `9165`
2. **Nome original:** `GU_N_BreakingFireChain_G2_Proc`
3. **Nome apresentado no cliente:** Soul Volley II – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4139 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9165`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=708 delta=14 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9165"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9166] Soul Volley III – Absorb (`GU_N_BreakingFireChain_G3_Proc`)

1. **Skill ID:** `9166`
2. **Nome original:** `GU_N_BreakingFireChain_G3_Proc`
3. **Nome apresentado no cliente:** Soul Volley III – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4140 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9166`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=772 delta=14 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9166"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9167] Soul Volley IV – Absorb (`GU_N_BreakingFireChain_G4_Proc`)

1. **Skill ID:** `9167`
2. **Nome original:** `GU_N_BreakingFireChain_G4_Proc`
3. **Nome apresentado no cliente:** Soul Volley IV – Absorb
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4141 (penalty_skill_succ)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9167`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=836 delta=16 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9167"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** weapon: None -> GUN RUNESWORD
30. **Correções realizadas:** weapon: None -> GUN RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9185] Overcharge Energy I (`GU_ArcaneDischarge_G1_Proc`)

1. **Skill ID:** `9185`
2. **Nome original:** `GU_ArcaneDischarge_G1_Proc`
3. **Nome apresentado no cliente:** Overcharge Energy I
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=statup, e2=Blending.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4064 (effect3_reserved1)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9185`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 statup(concentration:1)
18. **Efeitos secundários:** e2 Blending(r1=0, r2=GU_ArcaneDischarge_G1_Blending, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=300, critMod=100; e2: noresist=False, elem=GU_ArcaneDischarge_G3_Blending_5, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9185"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=statup, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9187] Overcharge Energy II (`GU_ArcaneDischarge_G2_Proc`)

1. **Skill ID:** `9187`
2. **Nome original:** `GU_ArcaneDischarge_G2_Proc`
3. **Nome apresentado no cliente:** Overcharge Energy II
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=statup, e2=Blending.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4203 (effect1_reserved17)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9187`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 statup(concentration:1)
18. **Efeitos secundários:** e2 Blending(r1=0, r2=GU_ArcaneDischarge_G2_Blending_1, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=300, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9187"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=statup, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9189] Overcharge Energy III (`GU_ArcaneDischarge_G3_Proc`)

1. **Skill ID:** `9189`
2. **Nome original:** `GU_ArcaneDischarge_G3_Proc`
3. **Nome apresentado no cliente:** Overcharge Energy III
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=statup, e2=Blending.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4204 (effect1_reserved17)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9189`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 statup(concentration:1)
18. **Efeitos secundários:** e2 Blending(r1=0, r2=GU_ArcaneDischarge_G3_Blending_1, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=300, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9189"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=statup, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9233] Flame of Judgement (`Gu_Judgment_Unbound_G1_Proc`)

1. **Skill ID:** `9233`
2. **Nome original:** `Gu_Judgment_Unbound_G1_Proc`
3. **Nome apresentado no cliente:** Flame of Judgement
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4110 (effect3_reserved1)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9233`)
13. **Motion time:** motion=NormalFire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=942 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=sys_proc.proc.hit_fire
24. **Animações e efeitos sonoros:** motion=NormalFire; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9233"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Consome 10 %% do HP do seu espírito para recuperar até 25 %% do seu MP máximo. -> Flame of Judgement
30. **Correções realizadas:** name_pt: Consome 10 %% do HP do seu espírito para recuperar até 25 %% do seu MP máximo. -> Flame of Judgement
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9254] Rapid Fire Readiness Bonus Effect (`Gu_RapidStance_AD_Proc`)

1. **Skill ID:** `9254`
2. **Nome original:** `Gu_RapidStance_AD_Proc`
3. **Nome apresentado no cliente:** Rapid Fire Readiness Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4244 (effect2_reserved17)
8. **Condições de utilização:** Armas: GUN, RUNESWORD
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9254`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(MagicalCritical:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 3000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=0
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9254"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)
