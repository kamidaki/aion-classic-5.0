# Inventário Técnico de Skills — SOUL_REAPER (incl. base REAPER / RUNEBLADE) (Aion Classic 5.0)

## A. Identificação da Classe

- **Nome:** SOUL_REAPER (incl. base REAPER / RUNEBLADE)
- **Class ID:** `25`
- **Classes de referência no cliente oficial:** `RUNEBLADE`
- **Quantidade total de magias (diretas + subskills/procs/penalties):** `141` (`102` diretas + `39` relacionadas)
- **Quantidade de magias passivas:** `43`
- **Quantidade de magias ativas (Active/Toggle/Maintain/Charge/Provoked):** `98`
- **Quantidade de chains:** `13`
- **Quantidade de magias com comportamento Java próprio:** `85`
- **Quantidade de magias corrigidas:** `91`
- **Quantidade de magias que já estavam corretas:** `50`
- **Quantidade de magias que necessitaram de novos comportamentos Java:** `33`

> **Referências relativas:** Fonte oficial extraída em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data/skills/client_skills.xml` (confirmado via engenharia reversa do binário oficial como perfil `BASE` / `g_ServerType=1`); servidor de referência em `Código Fonte - Emulador/game-server-gameforge/`.

- Java/XML: NOVO sistema `SkillBooster` (`skill_boosters.xml` + `.xsd`, 153 regras `RB_*`); NOVOS `MpAtkDrainInstantEffect`/`ProcMpAtkDrainInstantEffect`; `ultra_skill`, `target_valid_hppercent`, `prob_permille`, `StatSynergyEffect` leak fix, `runesword` motions; `DispelEffect.java` (`8674` via `4439`).

---

## B. Inventário Individual das Magias

### [4] Basic Garment (`P_EQUIP_EnhancedCloth_G1`)

1. **Skill ID:** `4`
2. **Nome original:** `P_EQUIP_EnhancedCloth_G1`
3. **Nome apresentado no cliente:** Basic Garment
4. **Descrição original:** Allows you to wear clothing. A skill to be proud of.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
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

### [12] Advanced Leather Armour Proficiency I (`P_EQUIP_Leather_G1`)

1. **Skill ID:** `12`
2. **Nome original:** `P_EQUIP_Leather_G1`
3. **Nome apresentado no cliente:** Advanced Leather Armour Proficiency I
4. **Descrição original:** Grants Advanced Leather Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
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

### [13] Advanced Chain Armour Proficiency I (`P_EQUIP_Chain_G1`)

1. **Skill ID:** `13`
2. **Nome original:** `P_EQUIP_Chain_G1`
3. **Nome apresentado no cliente:** Advanced Chain Armour Proficiency I
4. **Descrição original:** Grants Advanced Chain Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=13`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="13"`); `skill_tree.xml` (`skillId="13"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [18] Advanced Plate Armour Proficiency I (`P_EQUIP_Plate_G1`)

1. **Skill ID:** `18`
2. **Nome original:** `P_EQUIP_Plate_G1`
3. **Nome apresentado no cliente:** Advanced Plate Armour Proficiency I
4. **Descrição original:** Grants Advanced Plate Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=18`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="18"`); `skill_tree.xml` (`skillId="18"`)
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
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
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

### [287] Unwavering Devotion I (`WA_Steadiness_G1`)

1. **Skill ID:** `287`
2. **Nome original:** `WA_Steadiness_G1`
3. **Nome apresentado no cliente:** Unwavering Devotion I
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=155`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 79 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arStunLike:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_defenseup.defenseup.cast; fire_fx=FC_KN_Steadness.G1.fire
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="287"`); `skill_tree.xml` (`skillId="287"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 79 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 90000 -> 60000
30. **Correções realizadas:** duration2: 90000 -> 60000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1968] Remove Shock I (`ALL_ShockReflect_G1`)

1. **Skill ID:** `1968`
2. **Nome original:** `ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock I
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (RUNEBLADE, race=ALL, auto=False, stigma=False)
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

### [3432] Unwavering Devotion I (Forte) (`WA_Steadiness_forte_G1`)

1. **Skill ID:** `3432`
2. **Nome original:** `WA_Steadiness_forte_G1`
3. **Nome apresentado no cliente:** Unwavering Devotion I (Forte)
4. **Descrição original:** [%e1.StatUp.StatName], [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] are increased by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=940`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 79 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arStunLike:1000, arRoot:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_defenseup.defenseup.cast; fire_fx=FC_KN_Steadness.G1.fire
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3432"`); `skill_tree.xml` (`skillId="3432"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 79 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3832] Unbreakable Devotion (`WA_Steadiness_AD_G1`)

1. **Skill ID:** `3832`
2. **Nome original:** `WA_Steadiness_AD_G1`
3. **Nome apresentado no cliente:** Unbreakable Devotion
4. **Descrição original:** [%e1.StatUp.StatName], [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] are increased by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=155`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 81 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arStunLike:2000, arRoot:2000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_defenseup.defenseup.cast; fire_fx=FC_WA_Steadiness_N.G1.Fire
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3832"`); `skill_tree.xml` (`skillId="3832"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 81 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3833] Unbreakable Devotion (Forte) (`WA_Steadiness_forte_AD_G1`)

1. **Skill ID:** `3833`
2. **Nome original:** `WA_Steadiness_forte_AD_G1`
3. **Nome apresentado no cliente:** Unbreakable Devotion (Forte)
4. **Descrição original:** Increases [%e1.StatUp.StatName], [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] and [%e2.StatUp.StatName] and [%e2.StatUp.StatName2] by [%e2.StatUp.Value] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=940`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 81 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arStunLike:2000, arRoot:2000); e2 StatUp(arSleep:500, arFear:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms; e2: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_defenseup.defenseup.cast; fire_fx=FC_WA_Steadiness_N.G1.Fire
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3833"`); `skill_tree.xml` (`skillId="3833"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 81 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4401] Advanced Soulblade Training I (`P_EQUIP_RuneSword_G1`)

1. **Skill ID:** `4401`
2. **Nome original:** `P_EQUIP_RuneSword_G1`
3. **Nome apresentado no cliente:** Advanced Soulblade Training I
4. **Descrição original:** You have mastered the Soulblade. Each time you use [%e2.Provoker.Condition], there is a [%e2.Provoker.ConditionProb]%% chance that your MP will be reduced by [%e2.Provoker.OtherSkill.e1.ProcMPATKDrain_Instant.Damage] and your [%StatName.DP] will be restored by [%e2.Provoker.OtherSkill.e1.ProcMPATKDrain_Instant.DPHeal]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery, e2=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4401`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=30, r17=); e2 Provoker(r1=, r2=, r17=P_EQUIP_RuneSword_G1_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=Nmlatk prob=150
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4401"`); `skill_tree.xml` (`skillId="4401"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery, e2=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4402] Winged Vitality (`RB_SeraphicRune_G1`)

1. **Skill ID:** `4402`
2. **Nome original:** `RB_SeraphicRune_G1`
3. **Nome apresentado no cliente:** Winged Vitality
4. **Descrição original:** While you are flying, [%e1.StatBoost.StatName] is increased.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4402`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxhp:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4402"`); `skill_tree.xml` (`skillId="4402"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4403] Flight: Soul Reaper God’s Blessing (`RB_RunebladeGift_G1`)

1. **Skill ID:** `4403`
2. **Nome original:** `RB_RunebladeGift_G1`
3. **Nome apresentado no cliente:** Flight: Soul Reaper God’s Blessing
4. **Descrição original:** When you are flying, [%e1.StatBoost.StatName] and [%e2.StatBoost.StatName] are increased, and your flight speed also increases.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost, e3=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4403`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(STR:10); e2 StatBoost(VIT:10); e3 StatBoost(FlySpeed:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4403"`); `skill_tree.xml` (`skillId="4403"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost, e3=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4404] Blade Avalanche I (`RB_BladeAssault_G1`)

1. **Skill ID:** `4404`
2. **Nome original:** `RB_BladeAssault_G1`
3. **Nome apresentado no cliente:** Blade Avalanche I
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m and slows the target. (The movement speed reduction effect can stack up to 2 times; at 2 stacks the target becomes immobilised and evasion and resist magic are reduced.) Additional hits are applied to NPCs. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]  Under certain conditions, it deals additional dark magic damage of [%e4.SkillLauncher.OtherSkill.e1.ProcATK_Instant.Damage] to up to [%e4.SkillLauncher.OtherSkill.Target_MaxCount] enemies located between you and the target within [%e4.SkillLauncher.OtherSkill.Target_Range_opt2]m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1900`)
13. **Motion time:** motion=RBPowerATK (instant=False, speed=100); min=0.3s / max=1s / anim=2s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 3 (+0/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=176 delta=6
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%
17. **Buffs e debuffs aplicados:** e4 SkillLauncher(1:1, 1:)
18. **Efeitos secundários:** e2 Absolutesnare(r1=0, r2=30, r17=); e3 Blending(r1=1, r2=Blending_RB_BladeAssault_G1, r17=)
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=0
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainA_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_RB_BladeAssault.G1.Fire; hit_fx=FC_RB_BladeAssault.G1.Hit
24. **Animações e efeitos sonoros:** motion=RBPowerATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4404"`); `skill_tree.xml` (`skillId="4404"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AbsoluteSnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=0ms, MP 3 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_BladeAssault_G1 -> Blade Avalanche I; name_pt: STR_RB_BladeAssault_G1 -> Blade Avalanche I; pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name_en: STR_RB_BladeAssault_G1 -> Blade Avalanche I; name_pt: STR_RB_BladeAssault_G1 -> Blade Avalanche I; pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4405] Blade Avalanche II (`RB_BladeAssault_G2`)

1. **Skill ID:** `4405`
2. **Nome original:** `RB_BladeAssault_G2`
3. **Nome apresentado no cliente:** Blade Avalanche II
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m and slows the target. (The movement speed reduction effect can stack up to 2 times; at 2 stacks the target becomes immobilised and evasion and resist magic are reduced.) Additional hits are applied to NPCs. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]  Under certain conditions, it deals additional dark magic damage of [%e4.SkillLauncher.OtherSkill.e1.ProcATK_Instant.Damage] to up to [%e4.SkillLauncher.OtherSkill.Target_MaxCount] enemies located between you and the target within [%e4.SkillLauncher.OtherSkill.Target_Range_opt2]m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 17 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 19 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 20 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 21 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 22 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 23 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 24 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1900`)
13. **Motion time:** motion=RBPowerATK (instant=False, speed=100); min=0.3s / max=1s / anim=2s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 20 (+3/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=390 delta=8
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=200%
17. **Buffs e debuffs aplicados:** e4 SkillLauncher(1:1, 1:)
18. **Efeitos secundários:** e2 Absolutesnare(r1=0, r2=30, r17=); e3 Blending(r1=1, r2=Blending_RB_BladeAssault_G1, r17=)
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=0
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainA_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_RB_BladeAssault.G1.Fire; hit_fx=FC_RB_BladeAssault.G1.Hit
24. **Animações e efeitos sonoros:** motion=RBPowerATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4405"`); `skill_tree.xml` (`skillId="4405"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AbsoluteSnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=0ms, MP 20 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_BladeAssault_G2 -> Blade Avalanche II; name_pt: STR_RB_BladeAssault_G2 -> Blade Avalanche II; pve_damage: None -> 200; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name_en: STR_RB_BladeAssault_G2 -> Blade Avalanche II; name_pt: STR_RB_BladeAssault_G2 -> Blade Avalanche II; pve_damage: None -> 200; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=200% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4406] Blade Avalanche III (`RB_BladeAssault_G3`)

1. **Skill ID:** `4406`
2. **Nome original:** `RB_BladeAssault_G3`
3. **Nome apresentado no cliente:** Blade Avalanche III
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m and slows the target. (The movement speed reduction effect can stack up to 2 times; at 2 stacks the target becomes immobilised and evasion and resist magic are reduced.) Additional hits are applied to NPCs. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]  Under certain conditions, it deals additional dark magic damage of [%e4.SkillLauncher.OtherSkill.e1.ProcATK_Instant.Damage] to up to [%e4.SkillLauncher.OtherSkill.Target_MaxCount] enemies located between you and the target within [%e4.SkillLauncher.OtherSkill.Target_Range_opt2]m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1900`)
13. **Motion time:** motion=RBPowerATK (instant=False, speed=100); min=0.3s / max=1s / anim=2s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 45 (+4/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=465 delta=8
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=300%
17. **Buffs e debuffs aplicados:** e4 SkillLauncher(1:1, 1:)
18. **Efeitos secundários:** e2 Absolutesnare(r1=0, r2=30, r17=); e3 Blending(r1=1, r2=Blending_RB_BladeAssault_G1, r17=)
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=0
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainA_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_RB_BladeAssault.G1.Fire; hit_fx=FC_RB_BladeAssault.G1.Hit
24. **Animações e efeitos sonoros:** motion=RBPowerATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4406"`); `skill_tree.xml` (`skillId="4406"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AbsoluteSnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=0ms, MP 45 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_BladeAssault_G3 -> Blade Avalanche III; name_pt: STR_RB_BladeAssault_G3 -> Blade Avalanche III; pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name_en: STR_RB_BladeAssault_G3 -> Blade Avalanche III; name_pt: STR_RB_BladeAssault_G3 -> Blade Avalanche III; pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4407] Blade Avalanche IV (`RB_BladeAssault_G4`)

1. **Skill ID:** `4407`
2. **Nome original:** `RB_BladeAssault_G4`
3. **Nome apresentado no cliente:** Blade Avalanche IV
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m and slows the target. (The movement speed reduction effect can stack up to 2 times; at 2 stacks the target becomes immobilised and evasion and resist magic are reduced.) Additional hits are applied to NPCs. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]  Under certain conditions, it deals additional dark magic damage of [%e4.SkillLauncher.OtherSkill.e1.ProcATK_Instant.Damage] to up to [%e4.SkillLauncher.OtherSkill.Target_MaxCount] enemies located between you and the target within [%e4.SkillLauncher.OtherSkill.Target_Range_opt2]m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 47 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 48 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 49 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 50 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 51 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 52 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 53 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 54 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1900`)
13. **Motion time:** motion=RBPowerATK (instant=False, speed=100); min=0.3s / max=1s / anim=2s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 81 (+5/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=531 delta=10
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=300%
17. **Buffs e debuffs aplicados:** e4 SkillLauncher(1:1, 1:)
18. **Efeitos secundários:** e2 Absolutesnare(r1=0, r2=30, r17=); e3 Blending(r1=1, r2=Blending_RB_BladeAssault_G1, r17=)
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=0
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainA_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_RB_BladeAssault.G1.Fire; hit_fx=FC_RB_BladeAssault.G1.Hit
24. **Animações e efeitos sonoros:** motion=RBPowerATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4407"`); `skill_tree.xml` (`skillId="4407"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AbsoluteSnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=0ms, MP 81 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_BladeAssault_G4 -> Blade Avalanche IV; name_pt: STR_RB_BladeAssault_G4 -> Blade Avalanche IV; pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name_en: STR_RB_BladeAssault_G4 -> Blade Avalanche IV; name_pt: STR_RB_BladeAssault_G4 -> Blade Avalanche IV; pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4408] Blade Avalanche V (`RB_BladeAssault_G5`)

1. **Skill ID:** `4408`
2. **Nome original:** `RB_BladeAssault_G5`
3. **Nome apresentado no cliente:** Blade Avalanche V
4. **Descrição original:** Deals [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage to a target within [%First_Target_Valid_Distance]m and slows the target. (The movement speed reduction effect can stack up to 2 times; at 2 stacks the target becomes immobilised and evasion and resist magic are reduced.) Additional hits are applied to NPCs. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current physical damage: +[%e1.SkillATK_Instant.EnchantAddDmg]  Under certain conditions, it deals additional dark magic damage of [%e4.SkillLauncher.OtherSkill.e1.ProcATK_Instant.Damage] to up to [%e4.SkillLauncher.OtherSkill.Target_MaxCount] enemies located between you and the target within [%e4.SkillLauncher.OtherSkill.Target_Range_opt2]m.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 67 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 68 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1900`)
13. **Motion time:** motion=RBPowerATK (instant=False, speed=100); min=0.3s / max=1s / anim=2s (12 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 120 (+6/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=663 delta=12
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=300%
17. **Buffs e debuffs aplicados:** e4 SkillLauncher(1:1, 1:)
18. **Efeitos secundários:** e2 Absolutesnare(r1=0, r2=30, r17=); e3 Blending(r1=1, r2=Blending_RB_BladeAssault_G1, r17=)
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=0
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainA_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_RB_BladeAssault.G1.Fire; hit_fx=FC_RB_BladeAssault.G1.Hit
24. **Animações e efeitos sonoros:** motion=RBPowerATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4408"`); `skill_tree.xml` (`skillId="4408"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AbsoluteSnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant, e2=Absolutesnare, e3=Blending, e4=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=0ms, MP 120 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_BladeAssault_G5 -> Blade Avalanche V; name_pt: STR_RB_BladeAssault_G5 -> Blade Avalanche V; pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name_en: STR_RB_BladeAssault_G5 -> Blade Avalanche V; name_pt: STR_RB_BladeAssault_G5 -> Blade Avalanche V; pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBPowerATK; weapon: None -> RUNESWORD; effects: added missing e3 stack-Blending (2 stacks -> 9639 sys_RB_BladeAssault); e4 SkillLauncher: set prob_permille=0 (boosted +20/500 MB up to 200 permille via SkillBooster); enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4409] Blade of Darkness I (`RB_DarkImpetus_G1`)

1. **Skill ID:** `4409`
2. **Nome original:** `RB_DarkImpetus_G1`
3. **Nome apresentado no cliente:** Blade of Darkness I
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1901`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 3 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=227 delta=5 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainB_1th (time=5000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4409"`); `skill_tree.xml` (`skillId="4409"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 3 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4410] Blade of Darkness II (`RB_DarkImpetus_G2`)

1. **Skill ID:** `4410`
2. **Nome original:** `RB_DarkImpetus_G2`
3. **Nome apresentado no cliente:** Blade of Darkness II
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 17 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 19 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 20 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 21 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 22 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 23 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 24 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1901`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 30 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=294 delta=10 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainB_1th (time=5000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4410"`); `skill_tree.xml` (`skillId="4410"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 30 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4411] Blade of Darkness III (`RB_DarkImpetus_G3`)

1. **Skill ID:** `4411`
2. **Nome original:** `RB_DarkImpetus_G3`
3. **Nome apresentado no cliente:** Blade of Darkness III
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1901`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 55 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=343 delta=12 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainB_1th (time=5000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4411"`); `skill_tree.xml` (`skillId="4411"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 55 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4412] Blade of Darkness IV (`RB_DarkImpetus_G4`)

1. **Skill ID:** `4412`
2. **Nome original:** `RB_DarkImpetus_G4`
3. **Nome apresentado no cliente:** Blade of Darkness IV
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 47 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 48 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 49 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 50 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 51 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 52 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 53 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 54 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1901`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 90 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=418 delta=13 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainB_1th (time=5000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4412"`); `skill_tree.xml` (`skillId="4412"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 90 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4413] Blade of Darkness V (`RB_DarkImpetus_G5`)

1. **Skill ID:** `4413`
2. **Nome original:** `RB_DarkImpetus_G5`
3. **Nome apresentado no cliente:** Blade of Darkness V
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC. Repeats [%Self_Chain_Count] times After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 67 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 68 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 69 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1901`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 130 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=504 delta=14 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainB_1th (time=5000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4413"`); `skill_tree.xml` (`skillId="4413"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 130 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; chain_skill_prob: 100 -> removed; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4414] Dark Pursuer I (`RB_Pursuit_G1`)

1. **Skill ID:** `4414`
2. **Nome original:** `RB_Pursuit_G1`
3. **Nome apresentado no cliente:** Dark Pursuer I
4. **Descrição original:** Sprints toward a target up to [%First_Target_Valid_Distance]m away, dealing [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage and stunning it.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1902`)
13. **Motion time:** motion=RBFrontdash (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 5 (+0/lv)
15. **Valores de dano ou cura:** e1 DashATK: base=10 delta=1
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Pursuit.G1.fire; hit_fx=FC_RB_Pursuit.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=RBFrontdash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4414"`); `skill_tree.xml` (`skillId="4414"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4415] Dark Pursuer II (`RB_Pursuit_G2`)

1. **Skill ID:** `4415`
2. **Nome original:** `RB_Pursuit_G2`
3. **Nome apresentado no cliente:** Dark Pursuer II
4. **Descrição original:** Sprints toward a target up to [%First_Target_Valid_Distance]m away, dealing [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage and stunning it.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 17 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 19 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 20 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 21 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 22 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 23 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 24 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1902`)
13. **Motion time:** motion=RBFrontdash (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 10 (+0/lv)
15. **Valores de dano ou cura:** e1 DashATK: base=26 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Pursuit.G1.fire; hit_fx=FC_RB_Pursuit.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=RBFrontdash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4415"`); `skill_tree.xml` (`skillId="4415"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4416] Dark Pursuer III (`RB_Pursuit_G3`)

1. **Skill ID:** `4416`
2. **Nome original:** `RB_Pursuit_G3`
3. **Nome apresentado no cliente:** Dark Pursuer III
4. **Descrição original:** Sprints toward a target up to [%First_Target_Valid_Distance]m away, dealing [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage and stunning it.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1902`)
13. **Motion time:** motion=RBFrontdash (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 15 (+0/lv)
15. **Valores de dano ou cura:** e1 DashATK: base=50 delta=2
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Pursuit.G1.fire; hit_fx=FC_RB_Pursuit.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=RBFrontdash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4416"`); `skill_tree.xml` (`skillId="4416"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 15 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4417] Dark Pursuer IV (`RB_Pursuit_G4`)

1. **Skill ID:** `4417`
2. **Nome original:** `RB_Pursuit_G4`
3. **Nome apresentado no cliente:** Dark Pursuer IV
4. **Descrição original:** Sprints toward a target up to [%First_Target_Valid_Distance]m away, dealing [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage and stunning it.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 47 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 48 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 49 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 50 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 51 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 52 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 53 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 54 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1902`)
13. **Motion time:** motion=RBFrontdash (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 20 (+0/lv)
15. **Valores de dano ou cura:** e1 DashATK: base=71 delta=3
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Pursuit.G1.fire; hit_fx=FC_RB_Pursuit.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=RBFrontdash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4417"`); `skill_tree.xml` (`skillId="4417"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 20 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4418] Dark Pursuer V (`RB_Pursuit_G5`)

1. **Skill ID:** `4418`
2. **Nome original:** `RB_Pursuit_G5`
3. **Nome apresentado no cliente:** Dark Pursuer V
4. **Descrição original:** Sprints toward a target up to [%First_Target_Valid_Distance]m away, dealing [%e1.DashATK.MinDamage]–[%e1.DashATK.MaxDamage] physical damage and stunning it.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=DashATK, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 59 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 60 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1902`)
13. **Motion time:** motion=RBFrontdash (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 25 (+0/lv)
15. **Valores de dano ou cura:** e1 DashATK: base=98 delta=3
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=2000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Pursuit.G1.fire; hit_fx=FC_RB_Pursuit.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=RBFrontdash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4418"`); `skill_tree.xml` (`skillId="4418"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DashEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DashATK, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 25 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBFrontdash; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4419] Soul Devourer I (`RB_SoulDevour_G1`)

1. **Skill ID:** `4419`
2. **Nome original:** `RB_SoulDevour_G1`
3. **Nome apresentado no cliente:** Soul Devourer I
4. **Descrição original:** Reduces the target’s MP within [%First_Target_Valid_Distance]m by [%e1.MPATKDrain_Instant.Damage] and binds and silences it for [%e2.Silence.RandomTime] to [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MPATKDrain_Instant, e2=Silence, e3=Bind.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1903`)
13. **Motion time:** motion=RBPointFire (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 10 (+0/lv)
15. **Valores de dano ou cura:** e1 MPATKDrain_Instant: base=92 delta=2 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:); e3 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms); e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulDevour.G1.fire; hit_fx=FC_RB_SoulDevour.G1.hit; status_fx=sts_silence.silence.status
24. **Animações e efeitos sonoros:** motion=RBPointFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4419"`); `skill_tree.xml` (`skillId="4419"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAtkDrainInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPATKDrain_Instant, e2=Silence, e3=Bind conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_SoulDevour_G1 -> Soul Devourer I; name_pt: STR_RB_SoulDevour_G1 -> Soul Devourer I; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=92, delta=2, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_en: STR_RB_SoulDevour_G1 -> Soul Devourer I; name_pt: STR_RB_SoulDevour_G1 -> Soul Devourer I; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=92, delta=2, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4420] Soul Devourer II (`RB_SoulDevour_G2`)

1. **Skill ID:** `4420`
2. **Nome original:** `RB_SoulDevour_G2`
3. **Nome apresentado no cliente:** Soul Devourer II
4. **Descrição original:** Reduces the target’s MP within [%First_Target_Valid_Distance]m by [%e1.MPATKDrain_Instant.Damage] and binds and silences it for [%e2.Silence.RandomTime] to [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MPATKDrain_Instant, e2=Silence, e3=Bind.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 17 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 19 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 20 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 21 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 22 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 23 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 24 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1903`)
13. **Motion time:** motion=RBPointFire (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 157 (+0/lv)
15. **Valores de dano ou cura:** e1 MPATKDrain_Instant: base=126 delta=5 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:); e3 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms); e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulDevour.G1.fire; hit_fx=FC_RB_SoulDevour.G1.hit; status_fx=sts_silence.silence.status
24. **Animações e efeitos sonoros:** motion=RBPointFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4420"`); `skill_tree.xml` (`skillId="4420"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAtkDrainInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPATKDrain_Instant, e2=Silence, e3=Bind conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 157 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_SoulDevour_G2 -> Soul Devourer II; name_pt: STR_RB_SoulDevour_G2 -> Soul Devourer II; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=126, delta=5, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_en: STR_RB_SoulDevour_G2 -> Soul Devourer II; name_pt: STR_RB_SoulDevour_G2 -> Soul Devourer II; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=126, delta=5, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4421] Soul Devourer III (`RB_SoulDevour_G3`)

1. **Skill ID:** `4421`
2. **Nome original:** `RB_SoulDevour_G3`
3. **Nome apresentado no cliente:** Soul Devourer III
4. **Descrição original:** Reduces the target’s MP within [%First_Target_Valid_Distance]m by [%e1.MPATKDrain_Instant.Damage] and binds and silences it for [%e2.Silence.RandomTime] to [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MPATKDrain_Instant, e2=Silence, e3=Bind.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1903`)
13. **Motion time:** motion=RBPointFire (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 204 (+0/lv)
15. **Valores de dano ou cura:** e1 MPATKDrain_Instant: base=147 delta=6 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:); e3 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms); e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulDevour.G1.fire; hit_fx=FC_RB_SoulDevour.G1.hit; status_fx=sts_silence.silence.status
24. **Animações e efeitos sonoros:** motion=RBPointFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4421"`); `skill_tree.xml` (`skillId="4421"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAtkDrainInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPATKDrain_Instant, e2=Silence, e3=Bind conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 204 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_SoulDevour_G3 -> Soul Devourer III; name_pt: STR_RB_SoulDevour_G3 -> Soul Devourer III; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=147, delta=6, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_en: STR_RB_SoulDevour_G3 -> Soul Devourer III; name_pt: STR_RB_SoulDevour_G3 -> Soul Devourer III; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=147, delta=6, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4422] Soul Devourer IV (`RB_SoulDevour_G4`)

1. **Skill ID:** `4422`
2. **Nome original:** `RB_SoulDevour_G4`
3. **Nome apresentado no cliente:** Soul Devourer IV
4. **Descrição original:** Reduces the target’s MP within [%First_Target_Valid_Distance]m by [%e1.MPATKDrain_Instant.Damage] and binds and silences it for [%e2.Silence.RandomTime] to [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MPATKDrain_Instant, e2=Silence, e3=Bind.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 47 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 48 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 49 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 50 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 51 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 52 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 53 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 54 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1903`)
13. **Motion time:** motion=RBPointFire (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 247 (+0/lv)
15. **Valores de dano ou cura:** e1 MPATKDrain_Instant: base=179 delta=6 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:); e3 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms); e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulDevour.G1.fire; hit_fx=FC_RB_SoulDevour.G1.hit; status_fx=sts_silence.silence.status
24. **Animações e efeitos sonoros:** motion=RBPointFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4422"`); `skill_tree.xml` (`skillId="4422"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAtkDrainInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPATKDrain_Instant, e2=Silence, e3=Bind conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 247 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_SoulDevour_G4 -> Soul Devourer IV; name_pt: STR_RB_SoulDevour_G4 -> Soul Devourer IV; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=179, delta=6, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_en: STR_RB_SoulDevour_G4 -> Soul Devourer IV; name_pt: STR_RB_SoulDevour_G4 -> Soul Devourer IV; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=179, delta=6, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4423] Soul Devourer V (`RB_SoulDevour_G5`)

1. **Skill ID:** `4423`
2. **Nome original:** `RB_SoulDevour_G5`
3. **Nome apresentado no cliente:** Soul Devourer V
4. **Descrição original:** Reduces the target’s MP within [%First_Target_Valid_Distance]m by [%e1.MPATKDrain_Instant.Damage] and binds and silences it for [%e2.Silence.RandomTime] to [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MPATKDrain_Instant, e2=Silence, e3=Bind.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 67 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 68 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 69 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1903`)
13. **Motion time:** motion=RBPointFire (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 302 (+0/lv)
15. **Valores de dano ou cura:** e1 MPATKDrain_Instant: base=216 delta=7 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:); e3 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms); e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulDevour.G1.fire; hit_fx=FC_RB_SoulDevour.G1.hit; status_fx=sts_silence.silence.status
24. **Animações e efeitos sonoros:** motion=RBPointFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4423"`); `skill_tree.xml` (`skillId="4423"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAtkDrainInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPATKDrain_Instant, e2=Silence, e3=Bind conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 302 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_SoulDevour_G5 -> Soul Devourer V; name_pt: STR_RB_SoulDevour_G5 -> Soul Devourer V; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=216, delta=7, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_en: STR_RB_SoulDevour_G5 -> Soul Devourer V; name_pt: STR_RB_SoulDevour_G5 -> Soul Devourer V; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=216, delta=7, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4424] Blade Dance I (`RB_FanOfBlade_G1`)

1. **Skill ID:** `4424`
2. **Nome original:** `RB_FanOfBlade_G1`
3. **Nome apresentado no cliente:** Blade Dance I
4. **Descrição original:** Hits up to [%Target_MaxCount] enemies in front of you for [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=1904`)
13. **Motion time:** motion=RBAreaATK (instant=False, speed=100); min=0.5s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 121 (+0/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=117 delta=4
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_FanOfBlade.G1.fire; hit_fx=FC_RB_FanOfBlade.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4424"`); `skill_tree.xml` (`skillId="4424"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=18000ms, MP 121 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBAreaATK; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBAreaATK; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4425] Blade Dance II (`RB_FanOfBlade_G2`)

1. **Skill ID:** `4425`
2. **Nome original:** `RB_FanOfBlade_G2`
3. **Nome apresentado no cliente:** Blade Dance II
4. **Descrição original:** Hits up to [%Target_MaxCount] enemies in front of you for [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=1904`)
13. **Motion time:** motion=RBAreaATK (instant=False, speed=100); min=0.5s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 152 (+0/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=260 delta=7
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_FanOfBlade.G1.fire; hit_fx=FC_RB_FanOfBlade.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4425"`); `skill_tree.xml` (`skillId="4425"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=18000ms, MP 152 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBAreaATK; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBAreaATK; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4426] Blade Dance III (`RB_FanOfBlade_G3`)

1. **Skill ID:** `4426`
2. **Nome original:** `RB_FanOfBlade_G3`
3. **Nome apresentado no cliente:** Blade Dance III
4. **Descrição original:** Hits up to [%Target_MaxCount] enemies in front of you for [%e1.SkillATK_Instant.MinDamage]–[%e1.SkillATK_Instant.MaxDamage] physical damage and knocks them back.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=SkillATK_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 59 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 60 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `18000 ms` (`delay_id=1904`)
13. **Motion time:** motion=RBAreaATK (instant=False, speed=100); min=0.5s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 200 (+0/lv)
15. **Valores de dano ou cura:** e1 SkillATK_Instant: base=310 delta=11
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_FanOfBlade.G1.fire; hit_fx=FC_RB_FanOfBlade.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4426"`); `skill_tree.xml` (`skillId="4426"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillATK_Instant conforme cliente 5.0 (cast=0ms, cd=18000ms, MP 200 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBAreaATK; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBAreaATK; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4427] Dark Whisper I (`RB_WhisperOfDarkness_G1`)

1. **Skill ID:** `4427`
2. **Nome original:** `RB_WhisperOfDarkness_G1`
3. **Nome apresentado no cliente:** Dark Whisper I
4. **Descrição original:** Consumes all [%StatName.DP] to deal magic damage (dark) of [%e1.SpellATK_Instant.FixDamage] to the target within [%First_Target_Valid_Distance]m and to up to [%Target_MaxCount] enemies within [%Target_Range_opt1]m around it, and to put them into a stunned state. Adds extra damage proportional to your current [%StatName.DP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1905`)
13. **Motion time:** motion=RBAreaFire (instant=False, speed=100); min=0.89s / max=0.89s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 1000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=260 delta=11 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=300%; UltraDPBoost=+300%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_WhisperOfDarkness.G1.fire; hit_fx=FC_RB_WhisperOfDarkness.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_RB_WhisperOfDarkness.G1.ammo; pre_fx=FC_RB_WhisperOfDarkness.G1.pre
24. **Animações e efeitos sonoros:** motion=RBAreaFire; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4427"`); `skill_tree.xml` (`skillId="4427"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, DP 1000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; ultra_skill: None -> true; ultra_damage_boost: None -> 300; name: None -> RBAreaFire; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: consumo total de DP + ultra_damage_boost=300% em DpUseAction/DamageEffect; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; ultra_skill: None -> true; ultra_damage_boost: None -> 300; name: None -> RBAreaFire; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: consumo total de DP + ultra_damage_boost=300% em DpUseAction/DamageEffect; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4428] Dark Whisper II (`RB_WhisperOfDarkness_G2`)

1. **Skill ID:** `4428`
2. **Nome original:** `RB_WhisperOfDarkness_G2`
3. **Nome apresentado no cliente:** Dark Whisper II
4. **Descrição original:** Consumes all [%StatName.DP] to deal magic damage (dark) of [%e1.SpellATK_Instant.FixDamage] to the target within [%First_Target_Valid_Distance]m and to up to [%Target_MaxCount] enemies within [%Target_Range_opt1]m around it, and to put them into a stunned state. Adds extra damage proportional to your current [%StatName.DP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1905`)
13. **Motion time:** motion=RBAreaFire (instant=False, speed=100); min=0.89s / max=0.89s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 1000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=390 delta=17 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=300%; UltraDPBoost=+300%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_WhisperOfDarkness.G1.fire; hit_fx=FC_RB_WhisperOfDarkness.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_RB_WhisperOfDarkness.G1.ammo; pre_fx=FC_RB_WhisperOfDarkness.G1.pre
24. **Animações e efeitos sonoros:** motion=RBAreaFire; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4428"`); `skill_tree.xml` (`skillId="4428"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, DP 1000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; ultra_skill: None -> true; ultra_damage_boost: None -> 300; name: None -> RBAreaFire; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: consumo total de DP + ultra_damage_boost=300% em DpUseAction/DamageEffect; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; ultra_skill: None -> true; ultra_damage_boost: None -> 300; name: None -> RBAreaFire; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: consumo total de DP + ultra_damage_boost=300% em DpUseAction/DamageEffect; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4429] Dark Whisper III (`RB_WhisperOfDarkness_G3`)

1. **Skill ID:** `4429`
2. **Nome original:** `RB_WhisperOfDarkness_G3`
3. **Nome apresentado no cliente:** Dark Whisper III
4. **Descrição original:** Consumes all [%StatName.DP] to deal magic damage (dark) of [%e1.SpellATK_Instant.FixDamage] to the target within [%First_Target_Valid_Distance]m and to up to [%Target_MaxCount] enemies within [%Target_Range_opt1]m around it, and to put them into a stunned state. Adds extra damage proportional to your current [%StatName.DP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase physical damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 67 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 68 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 69 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1905`)
13. **Motion time:** motion=RBAreaFire (instant=False, speed=100); min=0.89s / max=0.89s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 1000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=421 delta=27 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=300%; UltraDPBoost=+300%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_WhisperOfDarkness.G1.fire; hit_fx=FC_RB_WhisperOfDarkness.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_RB_WhisperOfDarkness.G1.ammo; pre_fx=FC_RB_WhisperOfDarkness.G1.pre
24. **Animações e efeitos sonoros:** motion=RBAreaFire; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4429"`); `skill_tree.xml` (`skillId="4429"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, DP 1000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; ultra_skill: None -> true; ultra_damage_boost: None -> 300; name: None -> RBAreaFire; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: consumo total de DP + ultra_damage_boost=300% em DpUseAction/DamageEffect; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; ultra_skill: None -> true; ultra_damage_boost: None -> 300; name: None -> RBAreaFire; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: consumo total de DP + ultra_damage_boost=300% em DpUseAction/DamageEffect; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4430] Evading Shadow I (`RB_ShadowEvasion_G1`)

1. **Skill ID:** `4430`
2. **Nome original:** `RB_ShadowEvasion_G1`
3. **Nome apresentado no cliente:** Evading Shadow I
4. **Descrição original:** Cures your special physical conditions and restores [%e1.DispelDebuffPhysical.Value] [%e4.Heal_Instant.Heal]%% HP. For [%e2.AlwaysDodge.RemainTime] you can dodge [%e2.AlwaysDodge.Count] physical attacks or resist [%e3.AlwaysResist.Count] magic attacks. [%e0.RB_ShadowEvasion_G1_Penalty.e1.StatUp.StatName] and [%e0.RB_ShadowEvasion_G1_Penalty.e1.StatUp.StatName2] are increased by [%e0.RB_ShadowEvasion_G1_Penalty.e1.StatUp.Value], and damage taken is reduced by [%e0.RB_ShadowEvasion_G1_Penalty.e2.Shield.CoverValue]%%.
5. **Descrição técnica do comportamento:** `magical/Buff` (`Active`), efeitos: e1=DispelDebuffPhysical, e2=AlwaysDodge, e3=AlwaysResist, e4=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1906`)
13. **Motion time:** motion=RBBuff (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e4 Heal_Instant: base=10 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 AlwaysDodge(2:); e3 AlwaysResist(1:)
18. **Efeitos secundários:** e1 DispelDebuffPhysical(r1=0, r2=1, r17=0)
19. **Duração dos efeitos:** e2: 5000ms; e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=RB_ShadowEvasion_G1_Penalty
23. **Efeitos visuais:** fire_fx=FC_RB_ShadowEvasion.G1.fire; hit_fx=FC_RB_ShadowEvasion.G1.hit
24. **Animações e efeitos sonoros:** motion=RBBuff; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4430"`); `skill_tree.xml` (`skillId="4430"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffPhysicalEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuffPhysical, e2=AlwaysDodge, e3=AlwaysResist, e4=Heal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBBuff; instant_skill: None -> true; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBBuff; instant_skill: None -> true; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4431] Penumbra I (`RB_OblivionDash_G1`)

1. **Skill ID:** `4431`
2. **Nome original:** `RB_OblivionDash_G1`
3. **Nome apresentado no cliente:** Penumbra I
4. **Descrição original:** You advance by [%e1.RandomMoveLoc.Distance]m, remove the immobilised state and movement speed reductions, and increase [%e3.StatUp.StatName] by [%e3.StatUp.Value]%% and resistance to movement-impairing states by [%e3.StatUp.Value3] for [%e3.StatUp.RemainTime]. Repeats [%Self_Chain_Count] times After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1907`)
13. **Motion time:** motion=RBFrontdash2 (instant=True, speed=100); min=0.233s / max=0.233s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 StatUp(speed:30, arRoot:1000)
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=10, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** e3: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainC_1th (time=10000ms, prob=100%, alter=True, self=2)
23. **Efeitos visuais:** fire_fx=FC_RB_OblivionDash.G1.fire; hit_fx=FC_RB_OblivionDash.G1.hit
24. **Animações e efeitos sonoros:** motion=RBFrontdash2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4431"`); `skill_tree.xml` (`skillId="4431"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBFrontdash2; instant_skill: None -> true; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBFrontdash2; instant_skill: None -> true; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4432] Final Execution I (`RB_Execution_G1`)

1. **Skill ID:** `4432`
2. **Nome original:** `RB_Execution_G1`
3. **Nome apresentado no cliente:** Final Execution I
4. **Descrição original:** Deals damage equal to [%e2.NoReduceSpellATK_Instant.Damage]%% of max. HP to a target within [%First_Target_Valid_Distance]m whose max. HP is [%Target_Valid_hppercent]%% or less.  With a certain probability, you additionally deal damage equal to [%e3.SkillLauncher.OtherSkill.e1.NoReduceSpellATK_Instant.Damage]%% of max. HP.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MoveBehindATK, e2=NoReduceSpellATK_Instant, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetHP <= 20%
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1908`)
13. **Motion time:** motion=RBFinalATK (instant=False, speed=100); min=0.46s / max=0.46s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** HP_RATIO 5 (+0/lv)
15. **Valores de dano ou cura:** e1 MoveBehindATK: base=1 delta=0; e2 NoReduceSpellATK_Instant: base=5 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 SkillLauncher(1:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=50
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Execution.G1.fire; hit_fx=FC_RB_Execution.G1.hit
24. **Animações e efeitos sonoros:** motion=RBFinalATK; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4432"`); `skill_tree.xml` (`skillId="4432"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveBehindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/NoReduceSpellATKInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveBehindATK, e2=NoReduceSpellATK_Instant, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=30000ms, HP_RATIO 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_Execution_G1 -> Final Execution I; name_pt: STR_RB_Execution_G1 -> Final Execution I; name: None -> RBFinalATK; target_valid_hppercent: None -> 20; e2 NoReduceSpellATK: set percent=true value=5% max_damage=200000; e3 SkillLauncher: set prob_permille=50 (base 5%, boosted up to 50% via SkillBooster) -> 9641; Java Core: validação target_valid_hppercent<=20% em Properties
30. **Correções realizadas:** name_en: STR_RB_Execution_G1 -> Final Execution I; name_pt: STR_RB_Execution_G1 -> Final Execution I; name: None -> RBFinalATK; target_valid_hppercent: None -> 20; e2 NoReduceSpellATK: set percent=true value=5% max_damage=200000; e3 SkillLauncher: set prob_permille=50 (base 5%, boosted up to 50% via SkillBooster) -> 9641; Java Core: validação target_valid_hppercent<=20% em Properties
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4433] Final Execution II (`RB_Execution_G2`)

1. **Skill ID:** `4433`
2. **Nome original:** `RB_Execution_G2`
3. **Nome apresentado no cliente:** Final Execution II
4. **Descrição original:** Deals damage equal to [%e2.NoReduceSpellATK_Instant.Damage]%% of max. HP to a target within [%First_Target_Valid_Distance]m whose max. HP is [%Target_Valid_hppercent]%% or less.  With a certain probability, you additionally deal damage equal to [%e3.SkillLauncher.OtherSkill.e1.NoReduceSpellATK_Instant.Damage]%% of max. HP.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MoveBehindATK, e2=NoReduceSpellATK_Instant, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetHP <= 30%
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1908`)
13. **Motion time:** motion=RBFinalATK (instant=False, speed=100); min=0.46s / max=0.46s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** HP_RATIO 10 (+0/lv)
15. **Valores de dano ou cura:** e1 MoveBehindATK: base=1 delta=0; e2 NoReduceSpellATK_Instant: base=10 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 SkillLauncher(1:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=50
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Execution.G1.fire; hit_fx=FC_RB_Execution.G1.hit
24. **Animações e efeitos sonoros:** motion=RBFinalATK; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4433"`); `skill_tree.xml` (`skillId="4433"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveBehindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/NoReduceSpellATKInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveBehindATK, e2=NoReduceSpellATK_Instant, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=30000ms, HP_RATIO 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_Execution_G2 -> Final Execution II; name_pt: STR_RB_Execution_G2 -> Final Execution II; name: None -> RBFinalATK; target_valid_hppercent: None -> 30; e2 NoReduceSpellATK: set percent=true value=10% max_damage=200000; e3 SkillLauncher: set prob_permille=50 (base 5%, boosted up to 50% via SkillBooster) -> 9642; Java Core: validação target_valid_hppercent<=30% em Properties
30. **Correções realizadas:** name_en: STR_RB_Execution_G2 -> Final Execution II; name_pt: STR_RB_Execution_G2 -> Final Execution II; name: None -> RBFinalATK; target_valid_hppercent: None -> 30; e2 NoReduceSpellATK: set percent=true value=10% max_damage=200000; e3 SkillLauncher: set prob_permille=50 (base 5%, boosted up to 50% via SkillBooster) -> 9642; Java Core: validação target_valid_hppercent<=30% em Properties
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4434] Final Execution III (`RB_Execution_G3`)

1. **Skill ID:** `4434`
2. **Nome original:** `RB_Execution_G3`
3. **Nome apresentado no cliente:** Final Execution III
4. **Descrição original:** Deals damage equal to [%e2.NoReduceSpellATK_Instant.Damage]%% of max. HP to a target within [%First_Target_Valid_Distance]m whose max. HP is [%Target_Valid_hppercent]%% or less.  With a certain probability, you additionally deal damage equal to [%e3.SkillLauncher.OtherSkill.e1.NoReduceSpellATK_Instant.Damage]%% of max. HP.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MoveBehindATK, e2=NoReduceSpellATK_Instant, e3=SkillLauncher.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetHP <= 40%
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1908`)
13. **Motion time:** motion=RBFinalATK (instant=False, speed=100); min=0.46s / max=0.46s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** HP_RATIO 15 (+0/lv)
15. **Valores de dano ou cura:** e1 MoveBehindATK: base=1 delta=0; e2 NoReduceSpellATK_Instant: base=15 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 SkillLauncher(1:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=50
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Execution.G1.fire; hit_fx=FC_RB_Execution.G1.hit
24. **Animações e efeitos sonoros:** motion=RBFinalATK; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4434"`); `skill_tree.xml` (`skillId="4434"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveBehindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/NoReduceSpellATKInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveBehindATK, e2=NoReduceSpellATK_Instant, e3=SkillLauncher conforme cliente 5.0 (cast=0ms, cd=30000ms, HP_RATIO 15 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_Execution_G3 -> Final Execution III; name_pt: STR_RB_Execution_G3 -> Final Execution III; name: None -> RBFinalATK; target_valid_hppercent: None -> 40; e2 NoReduceSpellATK: set percent=true value=15% max_damage=200000; e3 SkillLauncher: set prob_permille=50 (base 5%, boosted up to 50% via SkillBooster) -> 9643; Java Core: validação target_valid_hppercent<=40% em Properties
30. **Correções realizadas:** name_en: STR_RB_Execution_G3 -> Final Execution III; name_pt: STR_RB_Execution_G3 -> Final Execution III; name: None -> RBFinalATK; target_valid_hppercent: None -> 40; e2 NoReduceSpellATK: set percent=true value=15% max_damage=200000; e3 SkillLauncher: set prob_permille=50 (base 5%, boosted up to 50% via SkillBooster) -> 9643; Java Core: validação target_valid_hppercent<=40% em Properties
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4435] Soul Pact I (`RB_SoulRemnant_G1`)

1. **Skill ID:** `4435`
2. **Nome original:** `RB_SoulRemnant_G1`
3. **Nome apresentado no cliente:** Soul Pact I
4. **Descrição original:** If your HP is 0 for [%e1.DeathTriggerBuff.RemainTime], you will enter the Soul Rest state. While in the Soul Rest state you will be restored, with your HP increased to [%e1.DeathTriggerBuff.Value]%% of max. HP. At the same time, your max. HP is reduced by [%e1.DeathTriggerBuff.OtherSkill.e1.DeathTrialState.Value]%% per [%e1.DeathTriggerBuff.OtherSkill.e1.DeathTrialState.interval], and all resistances to abnormal status effects are greatly increased. If your HP drops to 0 while in the Soul Rest state, you die. If the creature receives the killing blow, the Soul Rest state ends and you return to your original state.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DeathTriggerBuff.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300000 ms` (`delay_id=1909`)
13. **Motion time:** motion=RBBuff2 (instant=False, speed=100); min=0.5s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DeathTriggerBuff(r1=RB_SoulRemnant_G1_Effect, r2=0, r17=)
19. **Duração dos efeitos:** e1: 240000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulRemnant.G1.fire
24. **Animações e efeitos sonoros:** motion=RBBuff2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4435"`); `skill_tree.xml` (`skillId="4435"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeathTriggerBuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DeathTriggerBuff conforme cliente 5.0 (cast=0ms, cd=300000ms, MP 150 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBBuff2
30. **Correções realizadas:** name: None -> RBBuff2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4437] Soul Pact II (`RB_SoulRemnant_G2`)

1. **Skill ID:** `4437`
2. **Nome original:** `RB_SoulRemnant_G2`
3. **Nome apresentado no cliente:** Soul Pact II
4. **Descrição original:** If your HP is 0 for [%e1.DeathTriggerBuff.RemainTime], you will enter the Soul Rest state. While in the Soul Rest state you will be restored, with your HP increased to [%e1.DeathTriggerBuff.Value]%% of max. HP. At the same time, your max. HP is reduced by [%e1.DeathTriggerBuff.OtherSkill.e1.DeathTrialState.Value]%% per [%e1.DeathTriggerBuff.OtherSkill.e1.DeathTrialState.interval], and all resistances to abnormal status effects are greatly increased. If your HP drops to 0 while in the Soul Rest state, you die. If the creature receives the killing blow, the Soul Rest state ends and you return to your original state.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DeathTriggerBuff.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300000 ms` (`delay_id=1909`)
13. **Motion time:** motion=RBBuff2 (instant=False, speed=100); min=0.5s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 198 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DeathTriggerBuff(r1=RB_SoulRemnant_G2_Effect, r2=0, r17=)
19. **Duração dos efeitos:** e1: 240000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_SoulRemnant.G1.fire
24. **Animações e efeitos sonoros:** motion=RBBuff2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4437"`); `skill_tree.xml` (`skillId="4437"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeathTriggerBuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DeathTriggerBuff conforme cliente 5.0 (cast=0ms, cd=300000ms, MP 198 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBBuff2
30. **Correções realizadas:** name: None -> RBBuff2
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4439] Soul Ripper I (`RB_SoulDevourShock_G1`)

1. **Skill ID:** `4439`
2. **Nome original:** `RB_SoulDevourShock_G1`
3. **Nome apresentado no cliente:** Soul Ripper I
4. **Descrição original:** Reduces the target’s MP within [%First_Target_Valid_Distance]m by [%e1.MPATKDrain_Instant.Damage] and binds and silences it for [%e2.Silence.RandomTime] to [%e2.Silence.RemainTime]. Chain Skill Level 2 Remove Shock – Soul Ripper I
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MPATKDrain_Instant, e2=Silence, e3=Bind.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=1910`)
13. **Motion time:** motion=RBPointFire (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 10 (+0/lv)
15. **Valores de dano ou cura:** e1 MPATKDrain_Instant: base=427 delta=13 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:); e3 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms (rand -2000ms); e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100; e3: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=RB_ChainC_1th (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=FC_RB_SoulDevour.G1.fire; hit_fx=FC_RB_SoulDevour.G1.hit; status_fx=sts_silence.silence.status
24. **Animações e efeitos sonoros:** motion=RBPointFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4439"`); `skill_tree.xml` (`skillId="4439"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MpAtkDrainInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPATKDrain_Instant, e2=Silence, e3=Bind conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_SoulDevourShock_G1 -> Soul Ripper I; name_pt: STR_RB_SoulDevourShock_G1 -> Soul Ripper I; penalty_skill_id: None -> 8674; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=427, delta=13, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_en: STR_RB_SoulDevourShock_G1 -> Soul Ripper I; name_pt: STR_RB_SoulDevourShock_G1 -> Soul Ripper I; penalty_skill_id: None -> 8674; name: None -> RBPointFire; weapon: None -> RUNESWORD; e1: replaced spellatkdraininstant with mpatkdraininstant (val=427, delta=13, mp_percent=100); randomtime: None -> 2000; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4440] Ice Blood I (`RB_Isolation_G1`)

1. **Skill ID:** `4440`
2. **Nome original:** `RB_Isolation_G1`
3. **Nome apresentado no cliente:** Ice Blood I
4. **Descrição original:** For [%e1.TargetLock.RemainTime], damage dealt to the target is increased by [%e1.TargetLock.FocusValue]%% and their movement speed is slowed. Reduces damage to you from anyone other than the targeted enemy by [%e1.TargetLock.CoverValue]%%; additionally, damage dealt when attacking targets other than the targeted one is reduced by [%e1.TargetLock.FocusDropValue]%%.
5. **Descrição técnica do comportamento:** `Physical/Debuff` (`Maintain`), efeitos: e1=TargetLock, e2=Absolutesnare.
6. **Tipo de habilidade:** `Maintain` / `Physical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 67 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 68 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 69 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 71 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 72 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 73 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 74 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 75 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1911`)
13. **Motion time:** motion=RBIsolation (instant=False, speed=100); min=0.43s / max=0.43s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 76 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 TargetLock(r1=1, r2=80, r17=); e2 Absolutesnare(r1=0, r2=50, r17=)
19. **Duração dos efeitos:** e1: 10000ms; e2: 6000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_Isolation.G1.fire; hit_fx=FC_RB_Isolation.G1.hit; status_fx=FC_RB_Isolation.G1.sts_target
24. **Animações e efeitos sonoros:** motion=RBIsolation; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4440"`); `skill_tree.xml` (`skillId="4440"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AbsoluteSnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/TargetLockEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=TargetLock, e2=Absolutesnare conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 76 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_Isolation_G1 -> Ice Blood I; name_pt: STR_RB_Isolation_G1 -> Ice Blood I; name: None -> RBIsolation; weapon: None -> RUNESWORD; effects: added missing e1 TargetLock (focus=80%, cover=80%, drop=10%, range=30m, caster_buff=9638)
30. **Correções realizadas:** name_en: STR_RB_Isolation_G1 -> Ice Blood I; name_pt: STR_RB_Isolation_G1 -> Ice Blood I; name: None -> RBIsolation; weapon: None -> RUNESWORD; effects: added missing e1 TargetLock (focus=80%, cover=80%, drop=10%, range=30m, caster_buff=9638)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4441] Final Vengeance I (`RB_Reflection_G1`)

1. **Skill ID:** `4441`
2. **Nome original:** `RB_Reflection_G1`
3. **Nome apresentado no cliente:** Final Vengeance I
4. **Descrição original:** When you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that players’ skills will be reflected [%e1.Provoker.OtherSkill.e1.Reflector.Count] times for [%e1.Provoker.OtherSkill.e1.Reflector.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4441`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Reflection_G1)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=20
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4441"`); `skill_tree.xml` (`skillId="4441"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4442] Spirit Weave I (`RB_Dodge_Regist_G1`)

1. **Skill ID:** `4442`
2. **Nome original:** `RB_Dodge_Regist_G1`
3. **Nome apresentado no cliente:** Spirit Weave I
4. **Descrição original:** Whenever you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that for [%e1.Provoker.OtherSkill.e1.AlwaysDodge.RemainTime] seconds you can evade [%e1.Provoker.OtherSkill.e1.AlwaysDodge.Count] physical attacks and resist [%e1.Provoker.OtherSkill.e2.AlwaysResist.Count] magic attacks.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4442`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Dodge_Regist_G1)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=20
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4442"`); `skill_tree.xml` (`skillId="4442"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4443] Breath of Life I (`RB_Purify_G1`)

1. **Skill ID:** `4443`
2. **Nome original:** `RB_Purify_G1`
3. **Nome apresentado no cliente:** Breath of Life I
4. **Descrição original:** When you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to remove your physical status ailments.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4443`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Purify_G1)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=20
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4443"`); `skill_tree.xml` (`skillId="4443"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4445] Wave of Life I (`RB_MassHeal_G1`)

1. **Skill ID:** `4445`
2. **Nome original:** `RB_MassHeal_G1`
3. **Nome apresentado no cliente:** Wave of Life I
4. **Descrição original:** Each time you trigger a single [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the HP of your allies within [%e1.Provoker.OtherSkill.Target_Range_opt1]m will be restored by [%e1.Provoker.OtherSkill.e1.ProcHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4445`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_MassHeal_G1)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4445"`); `skill_tree.xml` (`skillId="4445"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4446] Spirit Light I (`RB_Heal_G1`)

1. **Skill ID:** `4446`
2. **Nome original:** `RB_Heal_G1`
3. **Nome apresentado no cliente:** Spirit Light I
4. **Descrição original:** Each time you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to heal your HP by [%e1.Provoker.OtherSkill.e1.ProcHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4446`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Heal_G1); e2 Blending(r1=0, r2=RB_MassHeal_Blending_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4446"`); `skill_tree.xml` (`skillId="4446"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4447] Impregnable I (`RB_ArAllUp_G1`)

1. **Skill ID:** `4447`
2. **Nome original:** `RB_ArAllUp_G1`
3. **Nome apresentado no cliente:** Impregnable I
4. **Descrição original:** Each time you use [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the [%e1.Provoker.OtherSkill.e1.StatUp.StatName] will be increased by [%e1.Provoker.OtherSkill.e1.StatUp.Value] and the [%e1.Provoker.OtherSkill.e1.StatUp.StatName2] will be increased by [%e1.Provoker.OtherSkill.e1.StatUp.Value2] for [%e1.Provoker.OtherSkill.e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4447`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_ArAllUp_G1); e2 Blending(r1=0, r2=RB_MassHeal_Blending_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4447"`); `skill_tree.xml` (`skillId="4447"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4448] Life Oath I (`RB_P_MaxHpUp_G1`)

1. **Skill ID:** `4448`
2. **Nome original:** `RB_P_MaxHpUp_G1`
3. **Nome apresentado no cliente:** Life Oath I
4. **Descrição original:** Your [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] points of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue], and for every [%e2.StatSynergy.BaseValue2] points, [%e2.StatSynergy.TargetName2] increases by [%e2.StatSynergy.TargetValue2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4448`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(maxHp:1000, arall:100); e2 StatSynergy(:HitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=200, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4448"`); `skill_tree.xml` (`skillId="4448"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_MaxHpUp_G1 -> Life Oath I; name_pt: STR_RB_P_MaxHpUp_G1 -> Life Oath I; e1 StatUp: added missing ABNORMAL_RESISTANCE_ALL +100; e2: replaced placeholder statup with StatSynergy (MAXHP -> PHYSICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_MaxHpUp_G1 -> Life Oath I; name_pt: STR_RB_P_MaxHpUp_G1 -> Life Oath I; e1 StatUp: added missing ABNORMAL_RESISTANCE_ALL +100; e2: replaced placeholder statup with StatSynergy (MAXHP -> PHYSICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4449] Storm of Spirits I (`RB_DarkStorm_G1`)

1. **Skill ID:** `4449`
2. **Nome original:** `RB_DarkStorm_G1`
3. **Nome apresentado no cliente:** Storm of Spirits I
4. **Descrição original:** Whenever you perform a single melee [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the targets in front of you will suffer [%e1.Provoker.OtherSkill.e1.ProcATK_Instant.Damage] dark magic damage. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4449`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_DarkStorm_G1)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4449"`); `skill_tree.xml` (`skillId="4449"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4450] Baleful Whisper I (`RB_Dark_Weakening_G1`)

1. **Skill ID:** `4450`
2. **Nome original:** `RB_Dark_Weakening_G1`
3. **Nome apresentado no cliente:** Baleful Whisper I
4. **Descrição original:** Each time you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the target’s [%e1.Provoker.OtherSkill.e1.StatDown.StatName] will be reduced by [%e1.Provoker.OtherSkill.e1.StatDown.Value] and [%e1.Provoker.OtherSkill.e1.StatDown.StatName2] by [%e1.Provoker.OtherSkill.e1.StatDown.Value2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4450`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Weakening_G1); e2 Blending(r1=0, r2=RB_DarkStorm_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4450"`); `skill_tree.xml` (`skillId="4450"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4451] Covenant of Silence I (`RB_Silence_G1`)

1. **Skill ID:** `4451`
2. **Nome original:** `RB_Silence_G1`
3. **Nome apresentado no cliente:** Covenant of Silence I
4. **Descrição original:** Each time you trigger [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the target will be silenced for [%e1.Provoker.OtherSkill.e1.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4451`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Silence_G1); e2 Blending(r1=0, r2=RB_DarkStorm_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=20; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4451"`); `skill_tree.xml` (`skillId="4451"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4452] Blood and Runes I (`RB_P_MagicalSkillBoostUp_G1`)

1. **Skill ID:** `4452`
2. **Nome original:** `RB_P_MagicalSkillBoostUp_G1`
3. **Nome apresentado no cliente:** Blood and Runes I
4. **Descrição original:** [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] increase by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4452`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:100, Silence_Arp:300); e2 StatSynergy(:MagicalHitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4452"`); `skill_tree.xml` (`skillId="4452"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_MagicalSkillBoostUp_G1 -> Blood and Runes I; name_pt: STR_RB_P_MagicalSkillBoostUp_G1 -> Blood and Runes I; e1 StatUp: added missing SILENCE_RESISTANCE_PENETRATION +300; e1 StatUp: added missing BIND_RESISTANCE_PENETRATION +300; e2: replaced placeholder statup with StatSynergy (BOOST_MAGICAL_SKILL -> MAGICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_MagicalSkillBoostUp_G1 -> Blood and Runes I; name_pt: STR_RB_P_MagicalSkillBoostUp_G1 -> Blood and Runes I; e1 StatUp: added missing SILENCE_RESISTANCE_PENETRATION +300; e1 StatUp: added missing BIND_RESISTANCE_PENETRATION +300; e2: replaced placeholder statup with StatSynergy (BOOST_MAGICAL_SKILL -> MAGICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4453] Midnight Storm I (`RB_VoidVortex_G1`)

1. **Skill ID:** `4453`
2. **Nome original:** `RB_VoidVortex_G1`
3. **Nome apresentado no cliente:** Midnight Storm I
4. **Descrição original:** Each time you apply a single [%e1.Provoker.Condition] there is a [%e1.Provoker.ConditionProb]%% chance that up to [%e1.Provoker.OtherSkill.Target_MaxCount] enemies within [%e1.Provoker.OtherSkill.Target_Range_opt1]m around the target will take magic damage (dark) of [%e1.Provoker.OtherSkill.e1.ProcATK_Instant.Damage]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4453`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_VoidVortex_G1)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4453"`); `skill_tree.xml` (`skillId="4453"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4454] Soul Strike I (`RB_Dispel_G1`)

1. **Skill ID:** `4454`
2. **Nome original:** `RB_Dispel_G1`
3. **Nome apresentado no cliente:** Soul Strike I
4. **Descrição original:** Whenever you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that [%e1.Provoker.OtherSkill.e1.DispelBuff.Value] basic buff spells will be removed from the target.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4454`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Dispel_G1); e2 Blending(r1=, r2=RB_VoidVortex_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=50; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4454"`); `skill_tree.xml` (`skillId="4454"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4455] No Escape I (`RB_Bind_G1`)

1. **Skill ID:** `4455`
2. **Nome original:** `RB_Bind_G1`
3. **Nome apresentado no cliente:** No Escape I
4. **Descrição original:** Each time you use [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the target will be put into the Bind state for [%e1.Provoker.OtherSkill.e1.Bind.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4455`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Bind_G1); e2 Blending(r1=, r2=RB_VoidVortex_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=20; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4455"`); `skill_tree.xml` (`skillId="4455"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4456] Sardonic Laughter I (`RB_P_PhyAttackUp_G1`)

1. **Skill ID:** `4456`
2. **Nome original:** `RB_P_PhyAttackUp_G1`
3. **Nome apresentado no cliente:** Sardonic Laughter I
4. **Descrição original:** [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] increase by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4456`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:20, Stun_Arp:300); e2 StatSynergy(:HitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4456"`); `skill_tree.xml` (`skillId="4456"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_PhyAttackUp_G1 -> Sardonic Laughter I; name_pt: STR_RB_P_PhyAttackUp_G1 -> Sardonic Laughter I; e1 StatUp: added missing STUN_RESISTANCE_PENETRATION +300; e1 StatUp: added missing STAGGER_RESISTANCE_PENETRATION +300; e2: replaced placeholder statup with StatSynergy (PHYSICAL_ATTACK -> PHYSICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_PhyAttackUp_G1 -> Sardonic Laughter I; name_pt: STR_RB_P_PhyAttackUp_G1 -> Sardonic Laughter I; e1 StatUp: added missing STUN_RESISTANCE_PENETRATION +300; e1 StatUp: added missing STAGGER_RESISTANCE_PENETRATION +300; e2: replaced placeholder statup with StatSynergy (PHYSICAL_ATTACK -> PHYSICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4457] Final Vengeance II (`RB_Reflection_G2`)

1. **Skill ID:** `4457`
2. **Nome original:** `RB_Reflection_G2`
3. **Nome apresentado no cliente:** Final Vengeance II
4. **Descrição original:** When you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that players’ skills will be reflected [%e1.Provoker.OtherSkill.e1.Reflector.Count] times for [%e1.Provoker.OtherSkill.e1.Reflector.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4457`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Reflection_G2)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=40
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4457"`); `skill_tree.xml` (`skillId="4457"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4458] Spirit Weave II (`RB_Dodge_Regist_G2`)

1. **Skill ID:** `4458`
2. **Nome original:** `RB_Dodge_Regist_G2`
3. **Nome apresentado no cliente:** Spirit Weave II
4. **Descrição original:** Whenever you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that for [%e1.Provoker.OtherSkill.e1.AlwaysDodge.RemainTime] seconds you can evade [%e1.Provoker.OtherSkill.e1.AlwaysDodge.Count] physical attacks and resist [%e1.Provoker.OtherSkill.e2.AlwaysResist.Count] magic attacks.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4458`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Dodge_Regist_G2)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=40
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4458"`); `skill_tree.xml` (`skillId="4458"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4459] Breath of Life II (`RB_Purify_G2`)

1. **Skill ID:** `4459`
2. **Nome original:** `RB_Purify_G2`
3. **Nome apresentado no cliente:** Breath of Life II
4. **Descrição original:** When you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to remove your physical status ailments.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4459`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Purify_G2)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=40
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4459"`); `skill_tree.xml` (`skillId="4459"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4461] Wave of Life II (`RB_MassHeal_G2`)

1. **Skill ID:** `4461`
2. **Nome original:** `RB_MassHeal_G2`
3. **Nome apresentado no cliente:** Wave of Life II
4. **Descrição original:** Each time you trigger a single [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the HP of your allies within [%e1.Provoker.OtherSkill.Target_Range_opt1]m will be restored by [%e1.Provoker.OtherSkill.e1.ProcHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4461`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_MassHeal_G2)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4461"`); `skill_tree.xml` (`skillId="4461"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4462] Spirit Light II (`RB_Heal_G2`)

1. **Skill ID:** `4462`
2. **Nome original:** `RB_Heal_G2`
3. **Nome apresentado no cliente:** Spirit Light II
4. **Descrição original:** Each time you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to heal your HP by [%e1.Provoker.OtherSkill.e1.ProcHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4462`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Heal_G2); e2 Blending(r1=0, r2=RB_MassHeal_Blending_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4462"`); `skill_tree.xml` (`skillId="4462"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4463] Impregnable II (`RB_ArAllUp_G2`)

1. **Skill ID:** `4463`
2. **Nome original:** `RB_ArAllUp_G2`
3. **Nome apresentado no cliente:** Impregnable II
4. **Descrição original:** Each time you use [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the [%e1.Provoker.OtherSkill.e1.StatUp.StatName] will be increased by [%e1.Provoker.OtherSkill.e1.StatUp.Value] and the [%e1.Provoker.OtherSkill.e1.StatUp.StatName2] will be increased by [%e1.Provoker.OtherSkill.e1.StatUp.Value2] for [%e1.Provoker.OtherSkill.e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4463`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_ArAllUp_G2); e2 Blending(r1=0, r2=RB_MassHeal_Blending_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4463"`); `skill_tree.xml` (`skillId="4463"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4464] Life Oath II (`RB_P_MaxHpUp_G2`)

1. **Skill ID:** `4464`
2. **Nome original:** `RB_P_MaxHpUp_G2`
3. **Nome apresentado no cliente:** Life Oath II
4. **Descrição original:** Your [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] points of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue], and for every [%e2.StatSynergy.BaseValue2] points, [%e2.StatSynergy.TargetName2] increases by [%e2.StatSynergy.TargetValue2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4464`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(maxHp:2000, arall:200); e2 StatSynergy(:HitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=200, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4464"`); `skill_tree.xml` (`skillId="4464"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_MaxHpUp_G2 -> Life Oath II; name_pt: STR_RB_P_MaxHpUp_G2 -> Life Oath II; e1 StatUp: added missing ABNORMAL_RESISTANCE_ALL +200; e2: replaced placeholder statup with StatSynergy (MAXHP -> PHYSICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_MaxHpUp_G2 -> Life Oath II; name_pt: STR_RB_P_MaxHpUp_G2 -> Life Oath II; e1 StatUp: added missing ABNORMAL_RESISTANCE_ALL +200; e2: replaced placeholder statup with StatSynergy (MAXHP -> PHYSICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4465] Storm of Spirits II (`RB_DarkStorm_G2`)

1. **Skill ID:** `4465`
2. **Nome original:** `RB_DarkStorm_G2`
3. **Nome apresentado no cliente:** Storm of Spirits II
4. **Descrição original:** Whenever you perform a single melee [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the targets in front of you will suffer [%e1.Provoker.OtherSkill.e1.ProcATK_Instant.Damage] dark magic damage. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4465`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_DarkStorm_G2)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4465"`); `skill_tree.xml` (`skillId="4465"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4466] Baleful Whisper II (`RB_Dark_Weakening_G2`)

1. **Skill ID:** `4466`
2. **Nome original:** `RB_Dark_Weakening_G2`
3. **Nome apresentado no cliente:** Baleful Whisper II
4. **Descrição original:** Each time you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the target’s [%e1.Provoker.OtherSkill.e1.StatDown.StatName] will be reduced by [%e1.Provoker.OtherSkill.e1.StatDown.Value] and [%e1.Provoker.OtherSkill.e1.StatDown.StatName2] by [%e1.Provoker.OtherSkill.e1.StatDown.Value2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4466`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Weakening_G2); e2 Blending(r1=0, r2=RB_DarkStorm_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4466"`); `skill_tree.xml` (`skillId="4466"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4467] Covenant of Silence II (`RB_Silence_G2`)

1. **Skill ID:** `4467`
2. **Nome original:** `RB_Silence_G2`
3. **Nome apresentado no cliente:** Covenant of Silence II
4. **Descrição original:** Each time you trigger [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the target will be silenced for [%e1.Provoker.OtherSkill.e1.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4467`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Silence_G2); e2 Blending(r1=0, r2=RB_DarkStorm_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=40; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4467"`); `skill_tree.xml` (`skillId="4467"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4468] Blood and Runes II (`RB_P_MagicalSkillBoostUp_G2`)

1. **Skill ID:** `4468`
2. **Nome original:** `RB_P_MagicalSkillBoostUp_G2`
3. **Nome apresentado no cliente:** Blood and Runes II
4. **Descrição original:** [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] increase by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4468`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:150, Silence_Arp:400); e2 StatSynergy(:MagicalHitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4468"`); `skill_tree.xml` (`skillId="4468"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_MagicalSkillBoostUp_G2 -> Blood and Runes II; name_pt: STR_RB_P_MagicalSkillBoostUp_G2 -> Blood and Runes II; e1 StatUp: added missing SILENCE_RESISTANCE_PENETRATION +400; e1 StatUp: added missing BIND_RESISTANCE_PENETRATION +400; e2: replaced placeholder statup with StatSynergy (BOOST_MAGICAL_SKILL -> MAGICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_MagicalSkillBoostUp_G2 -> Blood and Runes II; name_pt: STR_RB_P_MagicalSkillBoostUp_G2 -> Blood and Runes II; e1 StatUp: added missing SILENCE_RESISTANCE_PENETRATION +400; e1 StatUp: added missing BIND_RESISTANCE_PENETRATION +400; e2: replaced placeholder statup with StatSynergy (BOOST_MAGICAL_SKILL -> MAGICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4469] Midnight Storm II (`RB_VoidVortex_G2`)

1. **Skill ID:** `4469`
2. **Nome original:** `RB_VoidVortex_G2`
3. **Nome apresentado no cliente:** Midnight Storm II
4. **Descrição original:** Each time you apply a single [%e1.Provoker.Condition] there is a [%e1.Provoker.ConditionProb]%% chance that up to [%e1.Provoker.OtherSkill.Target_MaxCount] enemies within [%e1.Provoker.OtherSkill.Target_Range_opt1]m around the target will take magic damage (dark) of [%e1.Provoker.OtherSkill.e1.ProcATK_Instant.Damage]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4469`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_VoidVortex_G2)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4469"`); `skill_tree.xml` (`skillId="4469"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4470] Soul Strike II (`RB_Dispel_G2`)

1. **Skill ID:** `4470`
2. **Nome original:** `RB_Dispel_G2`
3. **Nome apresentado no cliente:** Soul Strike II
4. **Descrição original:** Whenever you perform [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that [%e1.Provoker.OtherSkill.e1.DispelBuff.Value] basic buff spells will be removed from the target.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4470`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Dispel_G2); e2 Blending(r1=0, r2=RB_VoidVortex_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=100; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4470"`); `skill_tree.xml` (`skillId="4470"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4471] No Escape II (`RB_Bind_G2`)

1. **Skill ID:** `4471`
2. **Nome original:** `RB_Bind_G2`
3. **Nome apresentado no cliente:** No Escape II
4. **Descrição original:** Each time you use [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that the target will be put into the Bind state for [%e1.Provoker.OtherSkill.e1.Bind.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker, e2=Blending.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4471`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Bind_G2); e2 Blending(r1=0, r2=RB_VoidVortex_Lv1_2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=Nmlatk prob=40; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4471"`); `skill_tree.xml` (`skillId="4471"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4472] Sardonic Laughter II (`RB_P_PhyAttackUp_G2`)

1. **Skill ID:** `4472`
2. **Nome original:** `RB_P_PhyAttackUp_G2`
3. **Nome apresentado no cliente:** Sardonic Laughter II
4. **Descrição original:** [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] increase by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4472`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:30, Stun_Arp:400); e2 StatSynergy(:HitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4472"`); `skill_tree.xml` (`skillId="4472"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_PhyAttackUp_G2 -> Sardonic Laughter II; name_pt: STR_RB_P_PhyAttackUp_G2 -> Sardonic Laughter II; e1 StatUp: added missing STUN_RESISTANCE_PENETRATION +400; e1 StatUp: added missing STAGGER_RESISTANCE_PENETRATION +400; e2: replaced placeholder statup with StatSynergy (PHYSICAL_ATTACK -> PHYSICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_PhyAttackUp_G2 -> Sardonic Laughter II; name_pt: STR_RB_P_PhyAttackUp_G2 -> Sardonic Laughter II; e1 StatUp: added missing STUN_RESISTANCE_PENETRATION +400; e1 StatUp: added missing STAGGER_RESISTANCE_PENETRATION +400; e2: replaced placeholder statup with StatSynergy (PHYSICAL_ATTACK -> PHYSICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4489] Flying Soulblade (`RB_ShadowEvasion_AD_G1`)

1. **Skill ID:** `4489`
2. **Nome original:** `RB_ShadowEvasion_AD_G1`
3. **Nome apresentado no cliente:** Flying Soulblade
4. **Descrição original:** Cures your special physical conditions and restores [%e1.DispelDebuffPhysical.Value] [%e4.Heal_Instant.Heal]%% HP. For [%e2.AlwaysDodge.RemainTime] you can dodge [%e2.AlwaysDodge.Count] physical attacks or resist [%e3.AlwaysResist.Count] magic attacks. [%e0.RB_ShadowEvasion_AD_G1_Penalty.e1.StatUp.StatName], [%e0.RB_ShadowEvasion_AD_G1_Penalty.e1.StatUp.StatName2] increase by [%e0.RB_ShadowEvasion_AD_G1_Penalty.e1.StatUp.Value] (additionally [%e0.RB_ShadowEvasion_AD_G1_Penalty.e1.StatUp.StatName3] increases by [%e0.RB_ShadowEvasion_AD_G1_Penalty.e1.StatUp.Value3]), and damage you receive is reduced by [%e0.RB_ShadowEvasion_AD_G1_Penalty.e2.Shield.CoverValue]%%.
5. **Descrição técnica do comportamento:** `magical/Buff` (`Active`), efeitos: e1=DispelDebuffPhysical, e2=AlwaysDodge, e3=AlwaysResist, e4=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=1906`)
13. **Motion time:** motion=RBBuff (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e4 Heal_Instant: base=20 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 AlwaysDodge(2:); e3 AlwaysResist(1:)
18. **Efeitos secundários:** e1 DispelDebuffPhysical(r1=0, r2=2, r17=0)
19. **Duração dos efeitos:** e2: 5000ms; e3: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=RB_ShadowEvasion_AD_G1_Penalty
23. **Efeitos visuais:** fire_fx=FC_RB_ShadowEvasion.G2.fire; hit_fx=FC_RB_ShadowEvasion.G1.hit
24. **Animações e efeitos sonoros:** motion=RBBuff; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4489"`); `skill_tree.xml` (`skillId="4489"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffPhysicalEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuffPhysical, e2=AlwaysDodge, e3=AlwaysResist, e4=Heal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBBuff; instant_skill: None -> true; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBBuff; instant_skill: None -> true; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4490] Proficient Soulblade Training (`P_EQUIP_RuneSword_AD_G1`)

1. **Skill ID:** `4490`
2. **Nome original:** `P_EQUIP_RuneSword_AD_G1`
3. **Nome apresentado no cliente:** Proficient Soulblade Training
4. **Descrição original:** You have mastered the Soulblade and [%e3.WeaponStatBoost.StatName] is increased by [%e3.WeaponStatBoost.FixValue]m. Each time you use [%e2.Provoker.Condition], there is a [%e2.Provoker.ConditionProb]%% chance that your MP will be reduced by [%e2.Provoker.OtherSkill.e1.ProcMPATKDrain_Instant.Damage] and your [%StatName.DP] will be restored by [%e2.Provoker.OtherSkill.e1.ProcMPATKDrain_Instant.DPHeal]%%.
5. **Descrição técnica do comportamento:** `Physical/Buff` (`Passive`), efeitos: e1=Wpn_Mastery, e2=Provoker, e3=WeaponStatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4490`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 WeaponStatBoost(AttackRange:2)
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=30, r17=); e2 Provoker(r1=, r2=, r17=P_EQUIP_RuneSword_G1_Proc)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=Nmlatk prob=150; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4490"`); `skill_tree.xml` (`skillId="4490"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponStatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery, e2=Provoker, e3=WeaponStatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_P_EQUIP_RuneSword_AD_G1 -> Proficient Soulblade Training; name_pt: STR_P_EQUIP_RuneSword_AD_G1 -> Proficient Soulblade Training
30. **Correções realizadas:** name_en: STR_P_EQUIP_RuneSword_AD_G1 -> Proficient Soulblade Training; name_pt: STR_P_EQUIP_RuneSword_AD_G1 -> Proficient Soulblade Training
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4491] Life Blood (`RB_P_MaxHpUp_AD_G1`)

1. **Skill ID:** `4491`
2. **Nome original:** `RB_P_MaxHpUp_AD_G1`
3. **Nome apresentado no cliente:** Life Blood
4. **Descrição original:** Your [%e1.StatUp.StatName] increases by [%e1.StatUp.Value], and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]. For every [%e2.StatSynergy.BaseValue] points of [%e2.StatSynergy.BaseName], [%e2.StatSynergy.TargetName] increases by [%e2.StatSynergy.TargetValue], and for every [%e2.StatSynergy.BaseValue2] points, [%e2.StatSynergy.TargetName2] increases by [%e2.StatSynergy.TargetValue2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp, e2=StatSynergy.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 69 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4491`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(maxHp:2000, arall:200); e2 StatSynergy(:HitAccuracy)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=200, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4491"`); `skill_tree.xml` (`skillId="4491"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatSynergyEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatSynergy conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_RB_P_MaxHpUp_AD_G1 -> Life Blood; name_pt: STR_RB_P_MaxHpUp_AD_G1 -> Life Blood; e1 StatUp: added missing ABNORMAL_RESISTANCE_ALL +200; e2: replaced placeholder statup with StatSynergy (MAXHP -> PHYSICAL_ACCURACY)
30. **Correções realizadas:** name_en: STR_RB_P_MaxHpUp_AD_G1 -> Life Blood; name_pt: STR_RB_P_MaxHpUp_AD_G1 -> Life Blood; e1 StatUp: added missing ABNORMAL_RESISTANCE_ALL +200; e2: replaced placeholder statup with StatSynergy (MAXHP -> PHYSICAL_ACCURACY)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4492] Firestorm Illusion I (`RB_Light_HellFire_G1`)

1. **Skill ID:** `4492`
2. **Nome original:** `RB_Light_HellFire_G1`
3. **Nome apresentado no cliente:** Firestorm Illusion I
4. **Descrição original:** You deal [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. You summon a permanent attacking magic field.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SummonServant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1912`)
13. **Motion time:** motion=RBNormalFire3 (instant=False, speed=100); min=0.39s / max=0.39s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=350 delta=7 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SummonServant(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_HellFire.G1.cast; fire_fx=FC_RB_HellFire.G1.fire; hit_fx=FC_RB_HellFire.G1.hit; ammo_fx=FC_RB_HellFire.G1.Ammo
24. **Animações e efeitos sonoros:** motion=RBNormalFire3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4492"`); `skill_tree.xml` (`skillId="4492"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonServantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SummonServant conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name_pt: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name_pt: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4493] Firestorm Illusion I (`RB_Dark_HellFire_G1`)

1. **Skill ID:** `4493`
2. **Nome original:** `RB_Dark_HellFire_G1`
3. **Nome apresentado no cliente:** Firestorm Illusion I
4. **Descrição original:** You deal [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. You summon a permanent attacking magic field.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SummonServant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1912`)
13. **Motion time:** motion=RBNormalFire3 (instant=False, speed=100); min=0.39s / max=0.39s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=350 delta=7 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SummonServant(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_HellFire.G1.cast; fire_fx=FC_RB_HellFire.G1.fire; hit_fx=FC_RB_HellFire.G1.hit; ammo_fx=FC_RB_HellFire.G1.Ammo
24. **Animações e efeitos sonoros:** motion=RBNormalFire3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4493"`); `skill_tree.xml` (`skillId="4493"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonServantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SummonServant conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name_pt: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name_pt: STR_SKILL_RB_HellFire_G1 -> Firestorm Illusion I; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4494] Rocksteady I (`RB_Stonebody_G1`)

1. **Skill ID:** `4494`
2. **Nome original:** `RB_Stonebody_G1`
3. **Nome apresentado no cliente:** Rocksteady I
4. **Descrição original:** Each time you suffer [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance that a Rocksteady I stack will be triggered. (When Rocksteady I is stacked 5 times, a state is created in which damage is reduced [%e0.RB_Stonebody_blending.e1.ConvertHeal.Count] times by [%e0.RB_Stonebody_blending.e1.ConvertHeal.CoverValue]%%.)
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4494`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_Proc_Stonebody)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4494"`); `skill_tree.xml` (`skillId="4494"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** hittype: None -> EVERYHIT
30. **Correções realizadas:** hittype: None -> EVERYHIT
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4495] Rocksteady I Bonus Effect (`RB_Stonebody_blending`)

1. **Skill ID:** `4495`
2. **Nome original:** `RB_Stonebody_blending`
3. **Nome apresentado no cliente:** Rocksteady I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=convertheal.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=9644 (effect2_reserved2)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4495`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 convertheal(HP:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=1, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4495"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ConvertHealEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=convertheal conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty RB_Stonebody_blending with e1 ConvertHeal HP (50% dmg -> HP, 5s)
30. **Correções realizadas:** effects: populated empty RB_Stonebody_blending with e1 ConvertHeal HP (50% dmg -> HP, 5s)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [4498] Unbreakable Devotion (`WA_Steadiness_AD_G1_EVT`)

1. **Skill ID:** `4498`
2. **Nome original:** `WA_Steadiness_AD_G1_EVT`
3. **Nome apresentado no cliente:** Unbreakable Devotion
4. **Descrição original:** [%e1.StatUp.StatName], [%e1.StatUp.StatName2] and [%e1.StatUp.StatName3] are increased by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=155`)
13. **Motion time:** motion=PhBurst (instant=True, speed=70); min=0.8666667s / max=0.8666667s / anim=1.6666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 81 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(arStunLike:2000, arRoot:2000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_defenseup.defenseup.cast; fire_fx=FC_WA_Steadiness_N.G1.Fire
24. **Animações e efeitos sonoros:** motion=PhBurst; voice=N/A; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_1.ogg, Sounds/motion/stepnoise1.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4498"`); `skill_tree.xml` (`skillId="4498"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 81 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4537] Firestorm Illusion II (`RB_Light_HellFire_G2`)

1. **Skill ID:** `4537`
2. **Nome original:** `RB_Light_HellFire_G2`
3. **Nome apresentado no cliente:** Firestorm Illusion II
4. **Descrição original:** You deal [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. You summon a permanent attacking magic field.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SummonServant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1912`)
13. **Motion time:** motion=RBNormalFire3 (instant=False, speed=100); min=0.39s / max=0.39s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=511 delta=9 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SummonServant(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_HellFire.G1.cast; fire_fx=FC_RB_HellFire.G1.fire; hit_fx=FC_RB_HellFire.G1.hit; ammo_fx=FC_RB_HellFire.G1.Ammo
24. **Animações e efeitos sonoros:** motion=RBNormalFire3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4537"`); `skill_tree.xml` (`skillId="4537"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonServantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SummonServant conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 301 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name_pt: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name_pt: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4538] Firestorm Illusion II (`RB_Dark_HellFire_G2`)

1. **Skill ID:** `4538`
2. **Nome original:** `RB_Dark_HellFire_G2`
3. **Nome apresentado no cliente:** Firestorm Illusion II
4. **Descrição original:** You deal [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. You summon a permanent attacking magic field.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SummonServant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1912`)
13. **Motion time:** motion=RBNormalFire3 (instant=False, speed=100); min=0.39s / max=0.39s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=511 delta=9 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 SummonServant(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_HellFire.G1.cast; fire_fx=FC_RB_HellFire.G1.fire; hit_fx=FC_RB_HellFire.G1.hit; ammo_fx=FC_RB_HellFire.G1.Ammo
24. **Animações e efeitos sonoros:** motion=RBNormalFire3; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4538"`); `skill_tree.xml` (`skillId="4538"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonServantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SummonServant conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 301 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name_pt: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name_pt: STR_SKILL_RB_HellFire_G2 -> Firestorm Illusion II; name: None -> RBNormalFire3; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4539] Flashbolt Illusion I (`RB_Light_LightningStorm_G1`)

1. **Skill ID:** `4539`
2. **Nome original:** `RB_Light_LightningStorm_G1`
3. **Nome apresentado no cliente:** Flashbolt Illusion I
4. **Descrição original:** For the duration of [%e1.Provoker.RemainTime]: Each time targets within 10m receive [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to stun the target for [%e1.Provoker.OtherSkill.e1.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`buff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=All, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1913`)
13. **Motion time:** motion=RBNormalFire (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_LightningStorm_G1_Proc)
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=250
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_LightningStorm.G1.cast; fire_fx=FC_RB_LightningStorm.G1.fire; status_fx=FC_RB_LightningStorm.NPC.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4539"`); `skill_tree.xml` (`skillId="4539"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4540] Flashbolt Illusion I (`RB_Dark_LightningStorm_G1`)

1. **Skill ID:** `4540`
2. **Nome original:** `RB_Dark_LightningStorm_G1`
3. **Nome apresentado no cliente:** Flashbolt Illusion I
4. **Descrição original:** For the duration of [%e1.Provoker.RemainTime]: Each time targets within 10m receive [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to stun the target for [%e1.Provoker.OtherSkill.e1.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`buff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=All, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1913`)
13. **Motion time:** motion=RBNormalFire (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_LightningStorm_G1_Proc)
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=250
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_LightningStorm.G1.cast; fire_fx=FC_RB_LightningStorm.G1.fire; status_fx=FC_RB_LightningStorm.NPC.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4540"`); `skill_tree.xml` (`skillId="4540"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4541] Flashbolt Illusion II (`RB_Light_LightningStorm_G2`)

1. **Skill ID:** `4541`
2. **Nome original:** `RB_Light_LightningStorm_G2`
3. **Nome apresentado no cliente:** Flashbolt Illusion II
4. **Descrição original:** For the duration of [%e1.Provoker.RemainTime]: Each time targets within 10m receive [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to stun the target for [%e1.Provoker.OtherSkill.e1.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`buff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=All, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1913`)
13. **Motion time:** motion=RBNormalFire (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_LightningStorm_G1_Proc)
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=500
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_LightningStorm.G1.cast; fire_fx=FC_RB_LightningStorm.G1.fire; status_fx=FC_RB_LightningStorm.NPC.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4541"`); `skill_tree.xml` (`skillId="4541"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 301 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4542] Flashbolt Illusion II (`RB_Dark_LightningStorm_G2`)

1. **Skill ID:** `4542`
2. **Nome original:** `RB_Dark_LightningStorm_G2`
3. **Nome apresentado no cliente:** Flashbolt Illusion II
4. **Descrição original:** For the duration of [%e1.Provoker.RemainTime]: Each time targets within 10m receive [%e1.Provoker.Condition], there is a [%e1.Provoker.ConditionProb]%% chance to stun the target for [%e1.Provoker.OtherSkill.e1.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`buff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=All, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1913`)
13. **Motion time:** motion=RBNormalFire (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Provoker(r1=, r2=, r17=RB_LightningStorm_G1_Proc)
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=500
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_LightningStorm.G1.cast; fire_fx=FC_RB_LightningStorm.G1.fire; status_fx=FC_RB_LightningStorm.NPC.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4542"`); `skill_tree.xml` (`skillId="4542"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Provoker conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 301 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
30. **Correções realizadas:** name: None -> RBNormalFire; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4543] Icestorm Illusion I (`RB_Light_IceAge_G1`)

1. **Skill ID:** `4543`
2. **Nome original:** `RB_Light_IceAge_G1`
3. **Nome apresentado no cliente:** Icestorm Illusion I
4. **Descrição original:** For 10 seconds you summon a blizzard that continuously deals water damage to enemies within 10m of the target (for targets within [%First_Target_Valid_Distance]m) and reduces their movement speed.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1914`)
13. **Motion time:** motion=RBNormalFire2 (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_IceAge.G1.cast; fire_fx=FC_RB_IceAge.G1.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4543"`); `skill_tree.xml` (`skillId="4543"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=1000ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name_pt: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name_pt: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4544] Icestorm Illusion I (`RB_Dark_IceAge_G1`)

1. **Skill ID:** `4544`
2. **Nome original:** `RB_Dark_IceAge_G1`
3. **Nome apresentado no cliente:** Icestorm Illusion I
4. **Descrição original:** For 10 seconds you summon a blizzard that continuously deals water damage to enemies within 10m of the target (for targets within [%First_Target_Valid_Distance]m) and reduces their movement speed.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1914`)
13. **Motion time:** motion=RBNormalFire2 (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_IceAge.G1.cast; fire_fx=FC_RB_IceAge.G1.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4544"`); `skill_tree.xml` (`skillId="4544"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=1000ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name_pt: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name_pt: STR_SKILL_RB_IceAge_G1 -> Icestorm Illusion I; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4545] Icestorm Illusion II (`RB_Light_IceAge_G2`)

1. **Skill ID:** `4545`
2. **Nome original:** `RB_Light_IceAge_G2`
3. **Nome apresentado no cliente:** Icestorm Illusion II
4. **Descrição original:** For 10 seconds you summon a blizzard that continuously deals water damage to enemies within 10m of the target (for targets within [%First_Target_Valid_Distance]m) and reduces their movement speed.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1914`)
13. **Motion time:** motion=RBNormalFire2 (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_IceAge.G1.cast; fire_fx=FC_RB_IceAge.G1.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4545"`); `skill_tree.xml` (`skillId="4545"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=1000ms, cd=60000ms, MP 301 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name_pt: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name_pt: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4546] Icestorm Illusion II (`RB_Dark_IceAge_G2`)

1. **Skill ID:** `4546`
2. **Nome original:** `RB_Dark_IceAge_G2`
3. **Nome apresentado no cliente:** Icestorm Illusion II
4. **Descrição original:** For 10 seconds you summon a blizzard that continuously deals water damage to enemies within 10m of the target (for targets within [%First_Target_Valid_Distance]m) and reduces their movement speed.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=1914`)
13. **Motion time:** motion=RBNormalFire2 (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_RB_IceAge.G1.cast; fire_fx=FC_RB_IceAge.G1.fire
24. **Animações e efeitos sonoros:** motion=RBNormalFire2; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4546"`); `skill_tree.xml` (`skillId="4546"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=1000ms, cd=60000ms, MP 301 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name_pt: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
30. **Correções realizadas:** name_en: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name_pt: STR_SKILL_RB_IceAge_G2 -> Icestorm Illusion II; name: None -> RBNormalFire2; weapon: None -> RUNESWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4547] Blade of Darkness I (Forte) (`RB_DarkImpetus_Forte_G1`)

1. **Skill ID:** `4547`
2. **Nome original:** `RB_DarkImpetus_Forte_G1`
3. **Nome apresentado no cliente:** Blade of Darkness I (Forte)
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 2 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 3 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 4 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 5 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 6 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 7 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 8 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 9 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1915`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 3 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=375 delta=5 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4547"`); `skill_tree.xml` (`skillId="4547"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 3 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4548] Blade of Darkness II (Forte) (`RB_DarkImpetus_Forte_G2`)

1. **Skill ID:** `4548`
2. **Nome original:** `RB_DarkImpetus_Forte_G2`
3. **Nome apresentado no cliente:** Blade of Darkness II (Forte)
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 17 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 18 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 19 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 20 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 21 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 22 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 23 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 24 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1915`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 30 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=472 delta=10 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4548"`); `skill_tree.xml` (`skillId="4548"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 30 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4549] Blade of Darkness III (Forte) (`RB_DarkImpetus_Forte_G3`)

1. **Skill ID:** `4549`
2. **Nome original:** `RB_DarkImpetus_Forte_G3`
3. **Nome apresentado no cliente:** Blade of Darkness III (Forte)
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 32 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 33 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 34 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 35 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 36 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 37 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 38 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 39 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1915`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 55 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=521 delta=12 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4549"`); `skill_tree.xml` (`skillId="4549"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 55 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4550] Blade of Darkness IV (Forte) (`RB_DarkImpetus_Forte_G4`)

1. **Skill ID:** `4550`
2. **Nome original:** `RB_DarkImpetus_Forte_G4`
3. **Nome apresentado no cliente:** Blade of Darkness IV (Forte)
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 47 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 48 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 49 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 50 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 51 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 52 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 53 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 54 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1915`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 90 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=621 delta=13 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4550"`); `skill_tree.xml` (`skillId="4550"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 90 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4551] Blade of Darkness V (Forte) (`RB_DarkImpetus_Forte_G5`)

1. **Skill ID:** `4551`
2. **Nome original:** `RB_DarkImpetus_Forte_G5`
3. **Nome apresentado no cliente:** Blade of Darkness V (Forte)
4. **Descrição original:** You deal [%e1.SpellATKDrain_Instant.FixDamage] dark magic damage to up to [%Target_MaxCount] enemies within [%Target_Range_opt1] m each, and absorb [%e1.SpellATKDrain_Instant.HPHeal]%% of it as [%StatName.HP] and [%e1.SpellATKDrain_Instant.MPHeal]%% as [%StatName.MP]. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 62 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 63 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 64 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 65 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 66 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 67 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 68 (RUNEBLADE, race=ALL, auto=False, stigma=False), Lv 69 (RUNEBLADE, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: RUNESWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=1915`)
13. **Motion time:** motion=RBAreaATK2 (instant=False, speed=100); min=0.433333s / max=0.433333s / anim=2s (8 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 130 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=740 delta=14 elem=Dark
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_RB_DarkImpetus.G1.fire; hit_fx=FC_RB_DarkImpetus.G1.hit
24. **Animações e efeitos sonoros:** motion=RBAreaATK2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4551"`); `skill_tree.xml` (`skillId="4551"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 130 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 300; name: None -> RBAreaATK2; weapon: None -> RUNESWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4552] Additional Attack Boost I (`RB_P_PvePvPAttack_G1`)

1. **Skill ID:** `4552`
2. **Nome original:** `RB_P_PvePvPAttack_G1`
3. **Nome apresentado no cliente:** Additional Attack Boost I
4. **Descrição original:** Your [%e1.StatUp.StatName] increases by [%e1.StatUp.Value_type2]%% and your [%e1.StatUp.StatName2] increases by [%e1.StatUp.Value2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4552`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:30, attackdelay:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4552"`); `skill_tree.xml` (`skillId="4552"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4554] Additional Defence Boost I (`RB_P_PvePvPDefence_G1`)

1. **Skill ID:** `4554`
2. **Nome original:** `RB_P_PvePvPDefence_G1`
3. **Nome apresentado no cliente:** Additional Defence Boost I
4. **Descrição original:** Your [%e1.StatUp.StatName] increases by [%e1.StatUp.Value_type2]%% and your [%e1.StatUp.StatName2] increases by [%e1.StatUp.Value2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (RUNEBLADE, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4554`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:30, AllSpeed:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4554"`); `skill_tree.xml` (`skillId="4554"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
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
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4439 (penalty_skill_succ)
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

### [9600] Final Vengeance I Bonus Effect (`RB_Proc_Reflection_G1`)

1. **Skill ID:** `9600`
2. **Nome original:** `RB_Proc_Reflection_G1`
3. **Nome apresentado no cliente:** Final Vengeance I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=Reflector.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4441 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9600`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 2000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=skill prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Reflection_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9600"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9601] Spirit Weave I Bonus Effect (`RB_Proc_Dodge_Regist_G1`)

1. **Skill ID:** `9601`
2. **Nome original:** `RB_Proc_Dodge_Regist_G1`
3. **Nome apresentado no cliente:** Spirit Weave I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=AlwaysDodge, e2=AlwaysResist.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4442 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9601`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 AlwaysDodge(3:); e2 AlwaysResist(3:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms; e2: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Dodge_Regist_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9601"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge, e2=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9602] Breath of Life I Bonus Effect (`RB_Proc_Purify_G1`)

1. **Skill ID:** `9602`
2. **Nome original:** `RB_Proc_Purify_G1`
3. **Nome apresentado no cliente:** Breath of Life I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=DispelDebuff.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4443 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9602`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelDebuff(r1=0, r2=100, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Purify_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9602"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuff conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9603] Wave of Life I Bonus Effect (`RB_Proc_MassHeal_G1`)

1. **Skill ID:** `9603`
2. **Nome original:** `RB_Proc_MassHeal_G1`
3. **Nome apresentado no cliente:** Wave of Life I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=ProcHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4445 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Party, Opt1=10m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9603`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcHeal_Instant: base=532 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_MassHeal_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9603"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty proc with ProcHealInstant 532 (DARK)
30. **Correções realizadas:** effects: populated empty proc with ProcHealInstant 532 (DARK)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9604] Spirit Light I Bonus Effect (`RB_Proc_Heal_G1`)

1. **Skill ID:** `9604`
2. **Nome original:** `RB_Proc_Heal_G1`
3. **Nome apresentado no cliente:** Spirit Light I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=ProcHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4446 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9604`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcHeal_Instant: base=1063 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Heal_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9604"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty proc with ProcHealInstant 1063 (DARK)
30. **Correções realizadas:** effects: populated empty proc with ProcHealInstant 1063 (DARK)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9605] Impregnable I Bonus Effect (`RB_Proc_ArAllUp_G1`)

1. **Skill ID:** `9605`
2. **Nome original:** `RB_Proc_ArAllUp_G1`
3. **Nome apresentado no cliente:** Impregnable I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4447 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9605`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(ArAll:500, maxhp:3000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_ArAllUp_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9605"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9606] Storm of Spirits I Bonus Effect (`RB_Proc_DarkStorm_G1`)

1. **Skill ID:** `9606`
2. **Nome original:** `RB_Proc_DarkStorm_G1`
3. **Nome apresentado no cliente:** Storm of Spirits I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4449 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9606`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=907 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_DarkStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9606"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9607] Baleful Whisper I Bonus Effect (`RB_Proc_Weakening_G1`)

1. **Skill ID:** `9607`
2. **Nome original:** `RB_Proc_Weakening_G1`
3. **Nome apresentado no cliente:** Baleful Whisper I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=StatDown.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4450 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9607`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatDown(ElementalDefendDark:100, PhysicalDefend:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Weakening_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9607"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatDown conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty RB_Proc_Weakening with StatDown DARK_RES -100, PDEF -1000 (10s)
30. **Correções realizadas:** effects: populated empty RB_Proc_Weakening with StatDown DARK_RES -100, PDEF -1000 (10s)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9608] Covenant of Silence I Bonus Effect (`RB_Proc_Silence_G1`)

1. **Skill ID:** `9608`
2. **Nome original:** `RB_Proc_Silence_G1`
3. **Nome apresentado no cliente:** Covenant of Silence I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Silence.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4451 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9608`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_RB_Silence_Proc.G1.sts; interval_hit_fx=FC_RB_Silence_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9608"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Silence conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9609] Midnight Storm I Bonus Effect (`RB_Proc_VoidVortex_G1`)

1. **Skill ID:** `9609`
2. **Nome original:** `RB_Proc_VoidVortex_G1`
3. **Nome apresentado no cliente:** Midnight Storm I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4453 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9609`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=907 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Proc_VoidVortex.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9609"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9610] Soul Strike I Bonus Effect (`RB_Proc_Dispel_G1`)

1. **Skill ID:** `9610`
2. **Nome original:** `RB_Proc_Dispel_G1`
3. **Nome apresentado no cliente:** Soul Strike I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=DispelBuff.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4454 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9610`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelBuff(r1=0, r2=1, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Dispel_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9610"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelBuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelBuff conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9611] No Escape I Bonus Effect (`RB_Proc_Bind_g1`)

1. **Skill ID:** `9611`
2. **Nome original:** `RB_Proc_Bind_g1`
3. **Nome apresentado no cliente:** No Escape I Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Bind.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4455 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9611`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_RB_Bind_Proc.G1.sts; interval_hit_fx=FC_RB_Bind_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9611"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Bind conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9612] Final Vengeance II Bonus Effect (`RB_Proc_Reflection_g2`)

1. **Skill ID:** `9612`
2. **Nome original:** `RB_Proc_Reflection_g2`
3. **Nome apresentado no cliente:** Final Vengeance II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=Reflector.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4457 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9612`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 3000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=skill prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Reflection_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9612"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9613] Spirit Weave II Bonus Effect (`RB_Proc_Dodge_Regist_g2`)

1. **Skill ID:** `9613`
2. **Nome original:** `RB_Proc_Dodge_Regist_g2`
3. **Nome apresentado no cliente:** Spirit Weave II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=AlwaysDodge, e2=AlwaysResist.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4458 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9613`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 AlwaysDodge(3:); e2 AlwaysResist(3:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms; e2: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Dodge_Regist_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9613"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge, e2=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9614] Breath of Life II Bonus Effect (`RB_Proc_Purify_g2`)

1. **Skill ID:** `9614`
2. **Nome original:** `RB_Proc_Purify_g2`
3. **Nome apresentado no cliente:** Breath of Life II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=DispelDebuff.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4459 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9614`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelDebuff(r1=0, r2=100, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Purify_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9614"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuff conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9615] Wave of Life II Bonus Effect (`RB_Proc_MassHeal_g2`)

1. **Skill ID:** `9615`
2. **Nome original:** `RB_Proc_MassHeal_g2`
3. **Nome apresentado no cliente:** Wave of Life II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=ProcHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4461 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Party, Opt1=10m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9615`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcHeal_Instant: base=798 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_MassHeal_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9615"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty proc with ProcHealInstant 798 (DARK)
30. **Correções realizadas:** effects: populated empty proc with ProcHealInstant 798 (DARK)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9616] Spirit Light II Bonus Effect (`RB_Proc_Heal_g2`)

1. **Skill ID:** `9616`
2. **Nome original:** `RB_Proc_Heal_g2`
3. **Nome apresentado no cliente:** Spirit Light II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Provoked`), efeitos: e1=ProcHeal_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4462 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9616`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcHeal_Instant: base=1595 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Heal_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9616"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcHeal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty proc with ProcHealInstant 1595 (DARK)
30. **Correções realizadas:** effects: populated empty proc with ProcHealInstant 1595 (DARK)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9617] Impregnable II Bonus Effect (`RB_Proc_ArAllUp_g2`)

1. **Skill ID:** `9617`
2. **Nome original:** `RB_Proc_ArAllUp_g2`
3. **Nome apresentado no cliente:** Impregnable II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=Statup.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4463 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9617`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(ArAll:600, maxhp:6000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_ArAllUp_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9617"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9618] Storm of Spirits II Bonus Effect (`RB_Proc_DarkStorm_g2`)

1. **Skill ID:** `9618`
2. **Nome original:** `RB_Proc_DarkStorm_g2`
3. **Nome apresentado no cliente:** Storm of Spirits II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4465 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9618`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=1361 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_DarkStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9618"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9619] Baleful Whisper II Bonus Effect (`RB_Proc_Weakening_G2`)

1. **Skill ID:** `9619`
2. **Nome original:** `RB_Proc_Weakening_G2`
3. **Nome apresentado no cliente:** Baleful Whisper II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=StatDown.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4466 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9619`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatDown(ElementalDefendDark:150, PhysicalDefend:2000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Weakening_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9619"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatDown conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty RB_Proc_Weakening with StatDown DARK_RES -150, PDEF -2000 (10s)
30. **Correções realizadas:** effects: populated empty RB_Proc_Weakening with StatDown DARK_RES -150, PDEF -2000 (10s)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9620] Covenant of Silence II Bonus Effect (`RB_Proc_Silence_g2`)

1. **Skill ID:** `9620`
2. **Nome original:** `RB_Proc_Silence_g2`
3. **Nome apresentado no cliente:** Covenant of Silence II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Silence.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4467 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9620`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 8000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_RB_Silence_Proc.G1.sts; interval_hit_fx=FC_RB_Silence_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9620"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Silence conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9621] Midnight Storm II Bonus Effect (`RB_Proc_VoidVortex_g2`)

1. **Skill ID:** `9621`
2. **Nome original:** `RB_Proc_VoidVortex_g2`
3. **Nome apresentado no cliente:** Midnight Storm II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4469 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9621`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=1361 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Proc_VoidVortex.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9621"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 300; Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9622] Soul Strike II Bonus Effect (`RB_Proc_Dispel_g2`)

1. **Skill ID:** `9622`
2. **Nome original:** `RB_Proc_Dispel_g2`
3. **Nome apresentado no cliente:** Soul Strike II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=DispelBuff.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4470 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9622`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelBuff(r1=0, r2=1, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=3000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_Dispel_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9622"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelBuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelBuff conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9623] No Escape II Bonus Effect (`RB_Proc_Bind_g2`)

1. **Skill ID:** `9623`
2. **Nome original:** `RB_Proc_Bind_g2`
3. **Nome apresentado no cliente:** No Escape II Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Bind.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4471 (effect1_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9623`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Bind(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 8000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_RB_Bind_Proc.G1.sts; interval_hit_fx=FC_RB_Bind_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9623"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BindEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Bind conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9636] Blade Avalanche Bonus Effect (`RB_BladeAssault_G1_Proc`)

1. **Skill ID:** `9636`
2. **Nome original:** `RB_BladeAssault_G1_Proc`
3. **Nome apresentado no cliente:** Blade Avalanche Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=ProcATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4404 (effect4_reserved1)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9636`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcATK_Instant: base=1814 delta=0 elem=Dark
16. **Multiplicadores e atributos envolvidos:** PvE=450%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Dark, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_BladeAssault_Proc.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9636"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcAtkInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 450; Java Core: suporte a pve_damage=450% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 450; Java Core: suporte a pve_damage=450% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9637] Soulblade Training Bonus Effect (`P_EQUIP_RuneSword_G1_Proc`)

1. **Skill ID:** `9637`
2. **Nome original:** `P_EQUIP_RuneSword_G1_Proc`
3. **Nome apresentado no cliente:** Soulblade Training Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=ProcMPATKDrain_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4401 (effect2_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9637`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 ProcMPATKDrain_Instant: base=100 delta=1 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=300%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** interval_hit_fx=FC_RB_RuneSword.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9637"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProcMpAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ProcMPATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Você está atordoado. Você não pode usar habilidades ou itens físicos. Você também não pode se mover ou atacar. -> Soulblade Training Bonus Effect; pve_damage: None -> 300; effects: populated empty P_EQUIP_RuneSword_G1_Proc with ProcMPAtkDrainInstant (100/+1, 100% MP drain); Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
30. **Correções realizadas:** name_pt: Você está atordoado. Você não pode usar habilidades ou itens físicos. Você também não pode se mover ou atacar. -> Soulblade Training Bonus Effect; pve_damage: None -> 300; effects: populated empty P_EQUIP_RuneSword_G1_Proc with ProcMPAtkDrainInstant (100/+1, 100% MP drain); Java Core: suporte a pve_damage=300% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: novos handlers MpAtkDrainInstantEffect / ProcMpAtkDrainInstantEffect
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9638] Ice Blood I (`RB_Isolation_G1_Caster`)

1. **Skill ID:** `9638`
2. **Nome original:** `RB_Isolation_G1_Caster`
3. **Nome apresentado no cliente:** Ice Blood I
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4440 (effect1_reserved8)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9638`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MPRegen:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_RB_Isolation.G1.sts_PC
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9638"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9641] Final Execution Bonus Effect (`RB_Proc_Execution_G1`)

1. **Skill ID:** `9641`
2. **Nome original:** `RB_Proc_Execution_G1`
3. **Nome apresentado no cliente:** Final Execution Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=NoReduceSpellATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4432 (effect3_reserved1)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9641`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 NoReduceSpellATK_Instant: base=16 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9641"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/NoReduceSpellATKInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=NoReduceSpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty RB_Proc_Execution with NoReduceSpellATK 16% MaxHP (cap 200000)
30. **Correções realizadas:** effects: populated empty RB_Proc_Execution with NoReduceSpellATK 16% MaxHP (cap 200000)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9642] Final Execution Bonus Effect (`RB_Proc_Execution_G2`)

1. **Skill ID:** `9642`
2. **Nome original:** `RB_Proc_Execution_G2`
3. **Nome apresentado no cliente:** Final Execution Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=NoReduceSpellATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4433 (effect3_reserved1)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9642`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 NoReduceSpellATK_Instant: base=21 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9642"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/NoReduceSpellATKInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=NoReduceSpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty RB_Proc_Execution with NoReduceSpellATK 21% MaxHP (cap 200000)
30. **Correções realizadas:** effects: populated empty RB_Proc_Execution with NoReduceSpellATK 21% MaxHP (cap 200000)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9643] Final Execution Bonus Effect (`RB_Proc_Execution_G3`)

1. **Skill ID:** `9643`
2. **Nome original:** `RB_Proc_Execution_G3`
3. **Nome apresentado no cliente:** Final Execution Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/none` (`Provoked`), efeitos: e1=NoReduceSpellATK_Instant.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4434 (effect3_reserved1)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9643`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 NoReduceSpellATK_Instant: base=26 delta=0 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9643"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/NoReduceSpellATKInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=NoReduceSpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: populated empty RB_Proc_Execution with NoReduceSpellATK 26% MaxHP (cap 200000)
30. **Correções realizadas:** effects: populated empty RB_Proc_Execution with NoReduceSpellATK 26% MaxHP (cap 200000)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9644] Rocksteady I stack(s) (`RB_Proc_Stonebody`)

1. **Skill ID:** `9644`
2. **Nome original:** `RB_Proc_Stonebody`
3. **Nome apresentado no cliente:** Rocksteady I stack(s)
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Provoked`), efeitos: e1=StatUp, e2=Blending.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4494 (effect1_reserved17)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9644`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MPRegen:1)
18. **Efeitos secundários:** e2 Blending(r1=0, r2=RB_Stonebody_blending, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9644"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=Blending conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: added missing e2 stack-Blending (5 stacks -> 4495 RB_Stonebody_blending)
30. **Correções realizadas:** effects: added missing e2 stack-Blending (5 stacks -> 4495 RB_Stonebody_blending)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9645] Soul Rest I (`RB_SoulRemnant_G1_Heal`)

1. **Skill ID:** `9645`
2. **Nome original:** `RB_SoulRemnant_G1_Heal`
3. **Nome apresentado no cliente:** Soul Rest I
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=9653 (effect1_reserved6)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9645`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=100 delta=0 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9645"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9646] Fleeing Shadows Bonus Effect (`RB_ShadowEvasion_G1_Penalty`)

1. **Skill ID:** `9646`
2. **Nome original:** `RB_ShadowEvasion_G1_Penalty`
3. **Nome apresentado no cliente:** Fleeing Shadows Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup, e2=Shield.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4430 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9646`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(ArSilence:500, ArBind:500); e2 Shield(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms; e2: 1000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9646"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup, e2=Shield conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9647] Flying Soulblade Bonus Effect (`RB_ShadowEvasion_AD_G1_Penalty`)

1. **Skill ID:** `9647`
2. **Nome original:** `RB_ShadowEvasion_AD_G1_Penalty`
3. **Nome apresentado no cliente:** Flying Soulblade Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup, e2=Shield.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4489 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9647`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(ArSilence:500, ArBind:500); e2 Shield(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms; e2: 1000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Dark, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9647"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup, e2=Shield conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9651] Flashbolt Illusion Bonus Effect (`RB_LightningStorm_G1_Proc`)

1. **Skill ID:** `9651`
2. **Nome original:** `RB_LightningStorm_G1_Proc`
3. **Nome apresentado no cliente:** Flashbolt Illusion Bonus Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Provoked`), efeitos: e1=stun.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `None` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4539 (effect1_reserved17)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=Stun (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9651`)
13. **Motion time:** motion=NormalFire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=NormalFire; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9651"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=stun conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9653] Soul Rest I (`RB_SoulRemnant_G1_Effect`)

1. **Skill ID:** `9653`
2. **Nome original:** `RB_SoulRemnant_G1_Effect`
3. **Nome apresentado no cliente:** Soul Rest I
4. **Descrição original:** (Under consideration)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DeathTrialState, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4435 (effect1_reserved1)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=9653`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(arAll:3000)
18. **Efeitos secundários:** e1 DeathTrialState(r1=0, r2=7, r17=)
19. **Duração dos efeitos:** e1: 3600000ms; e2: 120000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=air, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9653"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeathTrialStateEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DeathTrialState, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=1000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9654] Soul Rest II (`RB_SoulRemnant_G2_Effect`)

1. **Skill ID:** `9654`
2. **Nome original:** `RB_SoulRemnant_G2_Effect`
3. **Nome apresentado no cliente:** Soul Rest II
4. **Descrição original:** (Under consideration)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DeathTrialState, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4437 (effect1_reserved1)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=9654`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatUp(arAll:3000)
18. **Efeitos secundários:** e1 DeathTrialState(r1=0, r2=7, r17=)
19. **Duração dos efeitos:** e1: 3600000ms; e2: 120000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=air, accMod=0, critMod=100; e2: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9654"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeathTrialStateEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DeathTrialState, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=1000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)
