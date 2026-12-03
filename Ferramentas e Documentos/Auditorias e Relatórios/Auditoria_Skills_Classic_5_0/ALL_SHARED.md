# Inventário Técnico de Skills — ALL_SHARED (Skills compartilhadas ALL / GlideATK / Remove Shock) (Aion Classic 5.0)

## A. Identificação da Classe

- **Nome:** ALL_SHARED (Skills compartilhadas ALL / GlideATK / Remove Shock)
- **Class ID:** `26`
- **Classes de referência no cliente oficial:** `ALL`
- **Quantidade total de magias (diretas + subskills/procs/penalties):** `120` (`120` diretas + `0` relacionadas)
- **Quantidade de magias passivas:** `69`
- **Quantidade de magias ativas (Active/Toggle/Maintain/Charge/Provoked):** `51`
- **Quantidade de chains:** `0`
- **Quantidade de magias com comportamento Java próprio:** `6`
- **Quantidade de magias corrigidas:** `36`
- **Quantidade de magias que já estavam corretas:** `84`
- **Quantidade de magias que necessitaram de novos comportamentos Java:** `0`

> **Referências relativas:** Fonte oficial extraída em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data/skills/client_skills.xml` (confirmado via engenharia reversa do binário oficial como perfil `BASE` / `g_ServerType=1`); servidor de referência em `Código Fonte - Emulador/game-server-gameforge/`.

- Java/XML: `SkillTreeData` dedup `ALL`; `glide_only` em `PlayerRestrictions`; `MoveLocationEffect` AoE fix; `1968`/`4237` `+2000`; 12 `ALL_GlideATK_*`; `DispelEffect.java` + `4273 ALL_START_DISPEL` preenchido + `8844 ALL_GLIDEATK_EL_SYS` (`SPEED`/`FLY_SPEED PERCENT -60`).

---

## B. Inventário Individual das Magias

### [12] Advanced Leather Armour Proficiency I (`P_EQUIP_Leather_G1`)

1. **Skill ID:** `12`
2. **Nome original:** `P_EQUIP_Leather_G1`
3. **Nome apresentado no cliente:** Advanced Leather Armour Proficiency I
4. **Descrição original:** Grants Advanced Leather Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 80 (ALL, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 80 (ALL, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 80 (ALL, race=ALL, auto=False, stigma=False)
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

### [70] Advanced Cloth Armour Proficiency I (`P_EQUIP_Robe_G1`)

1. **Skill ID:** `70`
2. **Nome original:** `P_EQUIP_Robe_G1`
3. **Nome apresentado no cliente:** Advanced Cloth Armour Proficiency I
4. **Descrição original:** Grants Advanced Cloth Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 80 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=70`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="70"`); `skill_tree.xml` (`skillId="70"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ArmorMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Amr_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1801] Return (`Returnhome1`)

1. **Skill ID:** `1801`
2. **Nome original:** `Returnhome1`
3. **Nome apresentado no cliente:** Return
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.recall.cast; fire_fx=sys_recall.recall.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1801"`); `skill_tree.xml` (`skillId="1801"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1803] Bandage Heal (`Mending_G1`)

1. **Skill ID:** `1803`
2. **Nome original:** `Mending_G1`
3. **Nome apresentado no cliente:** Bandage Heal
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False), Lv 2 (ALL, race=ALL, auto=False, stigma=False), Lv 3 (ALL, race=ALL, auto=False, stigma=False), Lv 4 (ALL, race=ALL, auto=False, stigma=False), Lv 5 (ALL, race=ALL, auto=False, stigma=False), Lv 6 (ALL, race=ALL, auto=False, stigma=False), Lv 7 (ALL, race=ALL, auto=False, stigma=False), Lv 8 (ALL, race=ALL, auto=False, stigma=False), Lv 9 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=178 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast
24. **Animações e efeitos sonoros:** motion=mending; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1803"`); `skill_tree.xml` (`skillId="1803"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1804] Herb Treatment I (`Mending_G2`)

1. **Skill ID:** `1804`
2. **Nome original:** `Mending_G2`
3. **Nome apresentado no cliente:** Herb Treatment I
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False), Lv 2 (ALL, race=ALL, auto=False, stigma=False), Lv 3 (ALL, race=ALL, auto=False, stigma=False), Lv 4 (ALL, race=ALL, auto=False, stigma=False), Lv 5 (ALL, race=ALL, auto=False, stigma=False), Lv 6 (ALL, race=ALL, auto=False, stigma=False), Lv 7 (ALL, race=ALL, auto=False, stigma=False), Lv 8 (ALL, race=ALL, auto=False, stigma=False), Lv 9 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=262 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_odela
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1804"`); `skill_tree.xml` (`skillId="1804"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1805] Herb Treatment II (`Mending_G3`)

1. **Skill ID:** `1805`
2. **Nome original:** `Mending_G3`
3. **Nome apresentado no cliente:** Herb Treatment II
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 22 (ALL, race=ALL, auto=False, stigma=False), Lv 23 (ALL, race=ALL, auto=False, stigma=False), Lv 24 (ALL, race=ALL, auto=False, stigma=False), Lv 25 (ALL, race=ALL, auto=False, stigma=False), Lv 26 (ALL, race=ALL, auto=False, stigma=False), Lv 27 (ALL, race=ALL, auto=False, stigma=False), Lv 28 (ALL, race=ALL, auto=False, stigma=False), Lv 29 (ALL, race=ALL, auto=False, stigma=False), Lv 30 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=366 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_odela
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1805"`); `skill_tree.xml` (`skillId="1805"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1823] Mana Treatment I (`Aromatherapy_G1`)

1. **Skill ID:** `1823`
2. **Nome original:** `Aromatherapy_G1`
3. **Nome apresentado no cliente:** Mana Treatment I
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False), Lv 2 (ALL, race=ALL, auto=False, stigma=False), Lv 3 (ALL, race=ALL, auto=False, stigma=False), Lv 4 (ALL, race=ALL, auto=False, stigma=False), Lv 5 (ALL, race=ALL, auto=False, stigma=False), Lv 6 (ALL, race=ALL, auto=False, stigma=False), Lv 7 (ALL, race=ALL, auto=False, stigma=False), Lv 8 (ALL, race=ALL, auto=False, stigma=False), Lv 9 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=103 delta=6 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_MP
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1823"`); `skill_tree.xml` (`skillId="1823"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1824] Mana Treatment II (`Aromatherapy_G2`)

1. **Skill ID:** `1824`
2. **Nome original:** `Aromatherapy_G2`
3. **Nome apresentado no cliente:** Mana Treatment II
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 22 (ALL, race=ALL, auto=False, stigma=False), Lv 23 (ALL, race=ALL, auto=False, stigma=False), Lv 24 (ALL, race=ALL, auto=False, stigma=False), Lv 25 (ALL, race=ALL, auto=False, stigma=False), Lv 26 (ALL, race=ALL, auto=False, stigma=False), Lv 27 (ALL, race=ALL, auto=False, stigma=False), Lv 28 (ALL, race=ALL, auto=False, stigma=False), Lv 29 (ALL, race=ALL, auto=False, stigma=False), Lv 30 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=185 delta=6 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_MP
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1824"`); `skill_tree.xml` (`skillId="1824"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1825] Herb Treatment III (`Mending_G4`)

1. **Skill ID:** `1825`
2. **Nome original:** `Mending_G4`
3. **Nome apresentado no cliente:** Herb Treatment III
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (ALL, race=ALL, auto=False, stigma=False), Lv 35 (ALL, race=ALL, auto=False, stigma=False), Lv 36 (ALL, race=ALL, auto=False, stigma=False), Lv 37 (ALL, race=ALL, auto=False, stigma=False), Lv 38 (ALL, race=ALL, auto=False, stigma=False), Lv 39 (ALL, race=ALL, auto=False, stigma=False), Lv 40 (ALL, race=ALL, auto=False, stigma=False), Lv 41 (ALL, race=ALL, auto=False, stigma=False), Lv 42 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=485 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_odela
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1825"`); `skill_tree.xml` (`skillId="1825"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1826] Mana Treatment III (`Aromatherapy_G3`)

1. **Skill ID:** `1826`
2. **Nome original:** `Aromatherapy_G3`
3. **Nome apresentado no cliente:** Mana Treatment III
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 34 (ALL, race=ALL, auto=False, stigma=False), Lv 35 (ALL, race=ALL, auto=False, stigma=False), Lv 36 (ALL, race=ALL, auto=False, stigma=False), Lv 37 (ALL, race=ALL, auto=False, stigma=False), Lv 38 (ALL, race=ALL, auto=False, stigma=False), Lv 39 (ALL, race=ALL, auto=False, stigma=False), Lv 40 (ALL, race=ALL, auto=False, stigma=False), Lv 41 (ALL, race=ALL, auto=False, stigma=False), Lv 42 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=274 delta=8 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_MP
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1826"`); `skill_tree.xml` (`skillId="1826"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1827] Herb Treatment IV (`Mending_G5`)

1. **Skill ID:** `1827`
2. **Nome original:** `Mending_G5`
3. **Nome apresentado no cliente:** Herb Treatment IV
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=613 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_odela
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1827"`); `skill_tree.xml` (`skillId="1827"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1828] Mana Treatment IV (`Aromatherapy_G4`)

1. **Skill ID:** `1828`
2. **Nome original:** `Aromatherapy_G4`
3. **Nome apresentado no cliente:** Mana Treatment IV
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=369 delta=8 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_MP
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1828"`); `skill_tree.xml` (`skillId="1828"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2336] Retreat (`EM_Returnhome1`)

1. **Skill ID:** `2336`
2. **Nome original:** `EM_Returnhome1`
3. **Nome apresentado no cliente:** Retreat
4. **Descrição original:** Return to Landing.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=Escape.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `20000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=725`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Escape(r1=, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.recall.cast; fire_fx=sys_recall.recall.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2336"`); `skill_tree.xml` (`skillId="2336"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/EscapeEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Escape conforme cliente 5.0 (cast=20000ms, cd=1800000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2355] Herb Treatment: Harp Sounds V (`Mending_G5_skin_01`)

1. **Skill ID:** `2355`
2. **Nome original:** `Mending_G5_skin_01`
3. **Nome apresentado no cliente:** Herb Treatment: Harp Sounds V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingHarp (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.harp.cast
24. **Animações e efeitos sonoros:** motion=mendingHarp; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2355"`); `skill_tree.xml` (`skillId="2355"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2356] Mana Treatment: Harp Sounds V (`Aromatherapy_G4_skin_01`)

1. **Skill ID:** `2356`
2. **Nome original:** `Aromatherapy_G4_skin_01`
3. **Nome apresentado no cliente:** Mana Treatment: Harp Sounds V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingHarp (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.harp.cast
24. **Animações e efeitos sonoros:** motion=mendingHarp; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2356"`); `skill_tree.xml` (`skillId="2356"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2357] Return: Purga (`Returnhome1_skin_01`)

1. **Skill ID:** `2357`
2. **Nome original:** `Returnhome1_skin_01`
3. **Nome apresentado no cliente:** Return: Purga
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.Snowrecall.Cast; fire_fx=sys_recall.Snowrecall.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2357"`); `skill_tree.xml` (`skillId="2357"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2360] Herb Treatment : Blow Bubbles V (`Mending_G5_skin_02`)

1. **Skill ID:** `2360`
2. **Nome original:** `Mending_G5_skin_02`
3. **Nome apresentado no cliente:** Herb Treatment : Blow Bubbles V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Bubble.cast
24. **Animações e efeitos sonoros:** motion=mendingT2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2360"`); `skill_tree.xml` (`skillId="2360"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2361] Mana Treatment: Bubbles V (`Aromatherapy_G4_skin_02`)

1. **Skill ID:** `2361`
2. **Nome original:** `Aromatherapy_G4_skin_02`
3. **Nome apresentado no cliente:** Mana Treatment: Bubbles V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Bubble.cast
24. **Animações e efeitos sonoros:** motion=mendingT2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2361"`); `skill_tree.xml` (`skillId="2361"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2362] Return: Petals (`Returnhome1_skin_02`)

1. **Skill ID:** `2362`
2. **Nome original:** `Returnhome1_skin_02`
3. **Nome apresentado no cliente:** Return: Petals
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.blossomCall.cast; fire_fx=sys_recall.blossomCall.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2362"`); `skill_tree.xml` (`skillId="2362"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Você está absorvendo o calor concentrado, aumentando seu poder de ataque e velocidade de ataque, mas enfraquecendo bastante seu poder de defesa. -> Return: Petals
30. **Correções realizadas:** name_pt: Você está absorvendo o calor concentrado, aumentando seu poder de ataque e velocidade de ataque, mas enfraquecendo bastante seu poder de defesa. -> Return: Petals
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2363] Herb Treatment: Energy Concentration V (`Mending_G5_skin_03`)

1. **Skill ID:** `2363`
2. **Nome original:** `Mending_G5_skin_03`
3. **Nome apresentado no cliente:** Herb Treatment: Energy Concentration V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT3 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.EnergyBomb.Cast
24. **Animações e efeitos sonoros:** motion=mendingT3; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2363"`); `skill_tree.xml` (`skillId="2363"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2364] Mana Treatment: Energy Concentration V (`Aromatherapy_G4_skin_03`)

1. **Skill ID:** `2364`
2. **Nome original:** `Aromatherapy_G4_skin_03`
3. **Nome apresentado no cliente:** Mana Treatment: Energy Concentration V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT3 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.EnergyBomb.Cast
24. **Animações e efeitos sonoros:** motion=mendingT3; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2364"`); `skill_tree.xml` (`skillId="2364"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2365] Return: Bubbles (`Returnhome1_skin_03`)

1. **Skill ID:** `2365`
2. **Nome original:** `Returnhome1_skin_03`
3. **Nome apresentado no cliente:** Return: Bubbles
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.water drop.Cast; fire_fx=sys_recall.water drop.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2365"`); `skill_tree.xml` (`skillId="2365"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: A cabeça da pirâmide está enfurecida. Sua força de ataque e velocidade de ataque aumentam. -> Return: Bubbles
30. **Correções realizadas:** name_pt: A cabeça da pirâmide está enfurecida. Sua força de ataque e velocidade de ataque aumentam. -> Return: Bubbles
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2366] Herb Treatment: Meditate V (`Mending_G5_skin_04`)

1. **Skill ID:** `2366`
2. **Nome original:** `Mending_G5_skin_04`
3. **Nome apresentado no cliente:** Herb Treatment: Meditate V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT4 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.meditation.cast
24. **Animações e efeitos sonoros:** motion=mendingT4; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2366"`); `skill_tree.xml` (`skillId="2366"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2367] Mana Treatment: Meditate V (`Aromatherapy_G4_skin_04`)

1. **Skill ID:** `2367`
2. **Nome original:** `Aromatherapy_G4_skin_04`
3. **Nome apresentado no cliente:** Mana Treatment: Meditate V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT4 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.meditation.cast
24. **Animações e efeitos sonoros:** motion=mendingT4; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2367"`); `skill_tree.xml` (`skillId="2367"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2368] Return: Colourful Leaves (`Returnhome1_skin_04`)

1. **Skill ID:** `2368`
2. **Nome original:** `Returnhome1_skin_04`
3. **Nome apresentado no cliente:** Return: Colourful Leaves
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.MapleLeaf.cast; fire_fx=sys_recall.MapleLeaf.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2368"`); `skill_tree.xml` (`skillId="2368"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2369] Herb Treatment: Opera V (`Mending_G5_skin_05`)

1. **Skill ID:** `2369`
2. **Nome original:** `Mending_G5_skin_05`
3. **Nome apresentado no cliente:** Herb Treatment: Opera V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT5 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Opera.cast
24. **Animações e efeitos sonoros:** motion=mendingT5; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2369"`); `skill_tree.xml` (`skillId="2369"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2370] Mana Treatment: Opera V (`Aromatherapy_G4_skin_05`)

1. **Skill ID:** `2370`
2. **Nome original:** `Aromatherapy_G4_skin_05`
3. **Nome apresentado no cliente:** Mana Treatment: Opera V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT5 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Opera.cast
24. **Animações e efeitos sonoros:** motion=mendingT5; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2370"`); `skill_tree.xml` (`skillId="2370"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2371] Return: Sweetheart (`Returnhome1_skin_05`)

1. **Skill ID:** `2371`
2. **Nome original:** `Returnhome1_skin_05`
3. **Nome apresentado no cliente:** Return: Sweetheart
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.LovelyHeart.cast; fire_fx=sys_recall.LovelyHeart.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2371"`); `skill_tree.xml` (`skillId="2371"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2372] Herb Treatment: Scatter Petals V (`Mending_G5_skin_06`)

1. **Skill ID:** `2372`
2. **Nome original:** `Mending_G5_skin_06`
3. **Nome apresentado no cliente:** Herb Treatment: Scatter Petals V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT6 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Medicinal.Cast
24. **Animações e efeitos sonoros:** motion=mendingT6; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2372"`); `skill_tree.xml` (`skillId="2372"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2373] Mana Treatment: Scatter Petals V (`Aromatherapy_G4_skin_06`)

1. **Skill ID:** `2373`
2. **Nome original:** `Aromatherapy_G4_skin_06`
3. **Nome apresentado no cliente:** Mana Treatment: Scatter Petals V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT6 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Medicinal.Cast
24. **Animações e efeitos sonoros:** motion=mendingT6; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2373"`); `skill_tree.xml` (`skillId="2373"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2374] Return: Dandelion (`Returnhome1_skin_06`)

1. **Skill ID:** `2374`
2. **Nome original:** `Returnhome1_skin_06`
3. **Nome apresentado no cliente:** Return: Dandelion
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.Dandelion.Cast; fire_fx=sys_recall.Dandelion.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2374"`); `skill_tree.xml` (`skillId="2374"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2375] Herb Treatment: Fireworks V (`Mending_G5_skin_07`)

1. **Skill ID:** `2375`
2. **Nome original:** `Mending_G5_skin_07`
3. **Nome apresentado no cliente:** Herb Treatment: Fireworks V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT7 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Fireworks.Cast
24. **Animações e efeitos sonoros:** motion=mendingT7; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2375"`); `skill_tree.xml` (`skillId="2375"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2376] Mana Treatment: Fireworks V (`Aromatherapy_G4_skin_07`)

1. **Skill ID:** `2376`
2. **Nome original:** `Aromatherapy_G4_skin_07`
3. **Nome apresentado no cliente:** Mana Treatment: Fireworks V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT7 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Fireworks.Cast
24. **Animações e efeitos sonoros:** motion=mendingT7; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2376"`); `skill_tree.xml` (`skillId="2376"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2377] Return: Angel Feathers (`Returnhome1_skin_07`)

1. **Skill ID:** `2377`
2. **Nome original:** `Returnhome1_skin_07`
3. **Nome apresentado no cliente:** Return: Angel Feathers
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.Anglefeather.Cast; fire_fx=sys_recall.Anglefeather.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2377"`); `skill_tree.xml` (`skillId="2377"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: O espaço -tempo foi aberto e o alterar(-se) ego de Tiamat foi enviado para um futuro n archit portal. -> Return: Angel Feathers
30. **Correções realizadas:** name_pt: O espaço -tempo foi aberto e o alterar(-se) ego de Tiamat foi enviado para um futuro n archit portal. -> Return: Angel Feathers
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2378] Herb Treatment: Play Guitar V (`Mending_G5_skin_08`)

1. **Skill ID:** `2378`
2. **Nome original:** `Mending_G5_skin_08`
3. **Nome apresentado no cliente:** Herb Treatment: Play Guitar V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT8 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Guitar.cast
24. **Animações e efeitos sonoros:** motion=mendingT8; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2378"`); `skill_tree.xml` (`skillId="2378"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 613 -> 746
30. **Correções realizadas:** value: 613 -> 746
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2379] Mana Treatment: Play Guitar V (`Aromatherapy_G4_skin_08`)

1. **Skill ID:** `2379`
2. **Nome original:** `Aromatherapy_G4_skin_08`
3. **Nome apresentado no cliente:** Mana Treatment: Play Guitar V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT8 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.40000004s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Guitar.cast
24. **Animações e efeitos sonoros:** motion=mendingT8; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2379"`); `skill_tree.xml` (`skillId="2379"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 369 -> 465; delta: 8 -> 10
30. **Correções realizadas:** value: 369 -> 465; delta: 8 -> 10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2380] Return: Milky Way (`Returnhome1_skin_08`)

1. **Skill ID:** `2380`
2. **Nome original:** `Returnhome1_skin_08`
3. **Nome apresentado no cliente:** Return: Milky Way
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.Galaxy.Cast; fire_fx=sys_recall.Galaxy.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2380"`); `skill_tree.xml` (`skillId="2380"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2521] Gathering: Feeling of Success (`SB_Gather_Success_G1`)

1. **Skill ID:** `2521`
2. **Nome original:** `SB_Gather_Success_G1`
3. **Nome apresentado no cliente:** Gathering: Feeling of Success
4. **Descrição original:** The chance of successful gathering is increased by 10%% for [%e1.Utility.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Utility.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=100); Mantém ao morrer
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=2521`)
13. **Motion time:** motion=buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Utility(r1=gather_success, r2=90, r17=)
19. **Duração dos efeitos:** e1: 3600000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_regen.regen.hit
24. **Animações e efeitos sonoros:** motion=buff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2521"`); `skill_tree.xml` (`skillId="2521"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/UtilityEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Utility conforme cliente 5.0 (cast=0ms, cd=1000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: remoção todos os movimento-restricting estados e Aumenta sua resistência um movimento-restricting estados por 800 pontos por 10 segundos.  Habilidade de Estigma -> Gathering: Feeling of Success
30. **Correções realizadas:** name_pt: remoção todos os movimento-restricting estados e Aumenta sua resistência um movimento-restricting estados por 800 pontos por 10 segundos.  Habilidade de Estigma -> Gathering: Feeling of Success
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2522] Gathering: Propitious Moment (`SB_Gather_Double_G1`)

1. **Skill ID:** `2522`
2. **Nome original:** `SB_Gather_Double_G1`
3. **Nome apresentado no cliente:** Gathering: Propitious Moment
4. **Descrição original:** You have a [%e1.Utility.Value]%% chance to collect twice as many items for [%e1.Utility.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Utility.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=100); Mantém ao morrer
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=2522`)
13. **Motion time:** motion=buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Utility(r1=gather_double, r2=15, r17=)
19. **Duração dos efeitos:** e1: 3600000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_regen.regen.hit
24. **Animações e efeitos sonoros:** motion=buff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2522"`); `skill_tree.xml` (`skillId="2522"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/UtilityEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Utility conforme cliente 5.0 (cast=0ms, cd=1000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Sua resistência aos estados de restrição de movimento aumentou 800 pontos. -> Gathering: Propitious Moment
30. **Correções realizadas:** name_pt: Sua resistência aos estados de restrição de movimento aumentou 800 pontos. -> Gathering: Propitious Moment
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2523] Gathering: Speed Matters Most! (`SB_Gather_Speed_G1`)

1. **Skill ID:** `2523`
2. **Nome original:** `SB_Gather_Speed_G1`
3. **Nome apresentado no cliente:** Gathering: Speed Matters Most!
4. **Descrição original:** Gathering speed is increased by [%e1.Utility.Value]%% for [%e1.Utility.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Utility.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=100); Mantém ao morrer
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1000 ms` (`delay_id=2523`)
13. **Motion time:** motion=buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Utility(r1=gather_speed, r2=20, r17=)
19. **Duração dos efeitos:** e1: 3600000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_regen.regen.hit
24. **Animações e efeitos sonoros:** motion=buff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2523"`); `skill_tree.xml` (`skillId="2523"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/UtilityEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Utility conforme cliente 5.0 (cast=0ms, cd=1000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2669] Quick Glide I (`ALL_FlyBoost_G1`)

1. **Skill ID:** `2669`
2. **Nome original:** `ALL_FlyBoost_G1`
3. **Nome apresentado no cliente:** Quick Glide I
4. **Descrição original:** Consumes flight time and accelerates your gliding.\nPress the Ascend/Sprint button (R) twice to use the item.
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=flyboost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=2669`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 flyboost(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_sys_EvoFlight.Dark.Dash
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2669"`); `skill_tree.xml` (`skillId="2669"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/FlyBoostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=flyboost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_ALL_FlyBoost_G1 -> Quick Glide I; name_pt: STR_ALL_FlyBoost_G1 -> Quick Glide I
30. **Correções realizadas:** name_en: STR_ALL_FlyBoost_G1 -> Quick Glide I; name_pt: STR_ALL_FlyBoost_G1 -> Quick Glide I
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3146] Herb Treatment V (`Mending_G6`)

1. **Skill ID:** `3146`
2. **Nome original:** `Mending_G6`
3. **Nome apresentado no cliente:** Herb Treatment V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (ALL, race=ALL, auto=False, stigma=False), Lv 59 (ALL, race=ALL, auto=False, stigma=False), Lv 60 (ALL, race=ALL, auto=False, stigma=False), Lv 61 (ALL, race=ALL, auto=False, stigma=False), Lv 62 (ALL, race=ALL, auto=False, stigma=False), Lv 63 (ALL, race=ALL, auto=False, stigma=False), Lv 64 (ALL, race=ALL, auto=False, stigma=False), Lv 65 (ALL, race=ALL, auto=False, stigma=False), Lv 66 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_odela
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3146"`); `skill_tree.xml` (`skillId="3146"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3147] Mana Treatment V (`Aromatherapy_G5`)

1. **Skill ID:** `3147`
2. **Nome original:** `Aromatherapy_G5`
3. **Nome apresentado no cliente:** Mana Treatment V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 58 (ALL, race=ALL, auto=False, stigma=False), Lv 59 (ALL, race=ALL, auto=False, stigma=False), Lv 60 (ALL, race=ALL, auto=False, stigma=False), Lv 61 (ALL, race=ALL, auto=False, stigma=False), Lv 62 (ALL, race=ALL, auto=False, stigma=False), Lv 63 (ALL, race=ALL, auto=False, stigma=False), Lv 64 (ALL, race=ALL, auto=False, stigma=False), Lv 65 (ALL, race=ALL, auto=False, stigma=False), Lv 66 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_MP
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3147"`); `skill_tree.xml` (`skillId="3147"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3150] Herb Treatment: Stars V (`Mending_G5_skin_09`)

1. **Skill ID:** `3150`
2. **Nome original:** `Mending_G5_skin_09`
3. **Nome apresentado no cliente:** Herb Treatment: Stars V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT9 (instant=False, speed=100); min=0s / max=0s / anim=0.3333333s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.astrology.cast
24. **Animações e efeitos sonoros:** motion=mendingT9; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3150"`); `skill_tree.xml` (`skillId="3150"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> mendingT9
30. **Correções realizadas:** name: None -> mendingT9
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3151] Mana Treatment: Astrology V (`Aromatherapy_G4_skin_09`)

1. **Skill ID:** `3151`
2. **Nome original:** `Aromatherapy_G4_skin_09`
3. **Nome apresentado no cliente:** Mana Treatment: Astrology V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT9 (instant=False, speed=100); min=0s / max=0s / anim=0.3333333s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.astrology.cast
24. **Animações e efeitos sonoros:** motion=mendingT9; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3151"`); `skill_tree.xml` (`skillId="3151"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> mendingT9
30. **Correções realizadas:** name: None -> mendingT9
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3152] Return: Space Explosion (`Returnhome1_skin_09`)

1. **Skill ID:** `3152`
2. **Nome original:** `Returnhome1_skin_09`
3. **Nome apresentado no cliente:** Return: Space Explosion
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.SpaceBomb.Cast; fire_fx=sys_recall.SpaceBomb.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3152"`); `skill_tree.xml` (`skillId="3152"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3153] Herb Treatment: Rocking Chair V (`Mending_G5_skin_10`)

1. **Skill ID:** `3153`
2. **Nome original:** `Mending_G5_skin_10`
3. **Nome apresentado no cliente:** Herb Treatment: Rocking Chair V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT10 (instant=False, speed=100); min=0s / max=0s / anim=0.3333333s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Social.Rockingchair.Chair
24. **Animações e efeitos sonoros:** motion=mendingT10; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3153"`); `skill_tree.xml` (`skillId="3153"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> mendingT10
30. **Correções realizadas:** name: None -> mendingT10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3154] Mana Treatment: Rocking Chair V (`Aromatherapy_G4_skin_10`)

1. **Skill ID:** `3154`
2. **Nome original:** `Aromatherapy_G4_skin_10`
3. **Nome apresentado no cliente:** Mana Treatment: Rocking Chair V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT10 (instant=False, speed=100); min=0s / max=0s / anim=0.3333333s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Social.Rockingchair.Chair
24. **Animações e efeitos sonoros:** motion=mendingT10; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3154"`); `skill_tree.xml` (`skillId="3154"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> mendingT10
30. **Correções realizadas:** name: None -> mendingT10
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3155] Return: Corridor (`Returnhome1_skin_10`)

1. **Skill ID:** `3155`
2. **Nome original:** `Returnhome1_skin_10`
3. **Nome apresentado no cliente:** Return: Corridor
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.corridor.cast; fire_fx=sys_recall.corridor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3155"`); `skill_tree.xml` (`skillId="3155"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3156] Herb Treatment: Rainbow V (`Mending_G5_skin_11`)

1. **Skill ID:** `3156`
2. **Nome original:** `Mending_G5_skin_11`
3. **Nome apresentado no cliente:** Herb Treatment: Rainbow V
4. **Descrição original:** Heals you for [%e1.Heal_Instant.Heal] of your HP.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT11 (instant=False, speed=100); min=0s / max=0s / anim=0.3333333s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=746 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Rainbow.Cast
24. **Animações e efeitos sonoros:** motion=mendingT11; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3156"`); `skill_tree.xml` (`skillId="3156"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> mendingT11
30. **Correções realizadas:** name: None -> mendingT11
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3157] Mana Treatment: Rainbow V (`Aromatherapy_G4_skin_11`)

1. **Skill ID:** `3157`
2. **Nome original:** `Aromatherapy_G4_skin_11`
3. **Nome apresentado no cliente:** Mana Treatment: Rainbow V
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP immediately. Subsequently, [%e2.MPHeal.CheckTimeHeal] MP is restored every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (ALL, race=ALL, auto=False, stigma=False), Lv 47 (ALL, race=ALL, auto=False, stigma=False), Lv 48 (ALL, race=ALL, auto=False, stigma=False), Lv 49 (ALL, race=ALL, auto=False, stigma=False), Lv 50 (ALL, race=ALL, auto=False, stigma=False), Lv 51 (ALL, race=ALL, auto=False, stigma=False), Lv 52 (ALL, race=ALL, auto=False, stigma=False), Lv 53 (ALL, race=ALL, auto=False, stigma=False), Lv 54 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mendingT11 (instant=False, speed=100); min=0s / max=0s / anim=0.3333333s (68 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=465 delta=10 elem=water; e2 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_mending.Rainbow.Cast
24. **Animações e efeitos sonoros:** motion=mendingT11; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3157"`); `skill_tree.xml` (`skillId="3157"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> mendingT11
30. **Correções realizadas:** name: None -> mendingT11
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3158] Return: UFO (`Returnhome1_skin_11`)

1. **Skill ID:** `3158`
2. **Nome original:** `Returnhome1_skin_11`
3. **Nome apresentado no cliente:** Return: UFO
4. **Descrição original:** Returns to the bind point %0.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=ReturnHome.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** SelfFly=Ground; CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `6000 ms`
12. **Cooldown:** `1200000 ms` (`delay_id=447`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 ReturnHome(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=sys_recall.UFO.Cast; fire_fx=sys_recall.UFO.Fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3158"`); `skill_tree.xml` (`skillId="3158"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReturnEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=ReturnHome conforme cliente 5.0 (cast=6000ms, cd=1200000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3180] Quick Glide II (`ALL_FlyBoost_G2`)

1. **Skill ID:** `3180`
2. **Nome original:** `ALL_FlyBoost_G2`
3. **Nome apresentado no cliente:** Quick Glide II
4. **Descrição original:** Consumes flight time and accelerates your gliding.\nPress the Ascend/Sprint button (R) twice to use the item.
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=flyboost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3180`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 flyboost(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_sys_EvoFlight.Dark.Dash_EX
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3180"`); `skill_tree.xml` (`skillId="3180"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/FlyBoostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=flyboost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_ALL_FlyBoost_G2 -> Quick Glide II; name_pt: STR_ALL_FlyBoost_G2 -> Quick Glide II
30. **Correções realizadas:** name_en: STR_ALL_FlyBoost_G2 -> Quick Glide II; name_pt: STR_ALL_FlyBoost_G2 -> Quick Glide II
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3183] Flight Blessing (`ALL_SeraphicGift_G1`)

1. **Skill ID:** `3183`
2. **Nome original:** `ALL_SeraphicGift_G1`
3. **Nome apresentado no cliente:** Flight Blessing
4. **Descrição original:** Greatly increases max. flight time and restores flight time every 6 seconds.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 80 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3183`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxfp:86400); e2 StatUp(FPRegen:86400)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3183"`); `skill_tree.xml` (`skillId="3183"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3184] Free Fall (`ALL_DarknessWeb_G1`)

1. **Skill ID:** `3184`
2. **Nome original:** `ALL_DarknessWeb_G1`
3. **Nome apresentado no cliente:** Free Fall
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within [%First_Target_Valid_Distance]m and interrupts their flight. Also increases the target’s resistances to abnormal effects for 3 seconds.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Fall, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 80 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=838`)
13. **Motion time:** motion=debuff (instant=False, speed=50); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=106 delta=2 elem=Earth
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 StatUp(arAll:10000)
18. **Efeitos secundários:** e2 Fall(r1=, r2=, r17=)
19. **Duração dos efeitos:** e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=5000, critMod=100; e2: noresist=True, elem=earth, accMod=5000, critMod=0; e3: noresist=False, elem=None, accMod=5000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=Skill_FGTPHealth.FGTPHealth.cast_a; fire_fx=FC_FI_DarkWeb.G1.fire; hit_fx=FC_FI_DarkWeb.G1.hit
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3184"`); `skill_tree.xml` (`skillId="3184"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/FallEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Fall, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3851] Vital Instinct I (`New_Mending_G1`)

1. **Skill ID:** `3851`
2. **Nome original:** `New_Mending_G1`
3. **Nome apresentado no cliente:** Vital Instinct I
4. **Descrição original:** Cures one of your special physical conditions and instantly restores [%e1.Heal_Instant.Heal] of your HP and [%e2.MPHeal_Instant.Heal] MP, then continues to regenerate MP over [%e3.MPHeal.RemainTime] in intervals of [%e3.MPHeal.CheckTime], restoring [%e3.MPHeal.CheckTimeHeal] each time.
5. **Descrição técnica do comportamento:** `Physical/Heal` (`Active`), efeitos: e1=Heal_Instant, e2=MPHeal_Instant, e3=MPHeal, e4=DispelDebuffPhysical.
6. **Tipo de habilidade:** `Active` / `Physical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 65 (ALL, race=ALL, auto=False, stigma=False), Lv 66 (ALL, race=ALL, auto=False, stigma=False), Lv 67 (ALL, race=ALL, auto=False, stigma=False), Lv 68 (ALL, race=ALL, auto=False, stigma=False), Lv 69 (ALL, race=ALL, auto=False, stigma=False), Lv 70 (ALL, race=ALL, auto=False, stigma=False), Lv 71 (ALL, race=ALL, auto=False, stigma=False), Lv 72 (ALL, race=ALL, auto=False, stigma=False), Lv 73 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=100000
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `16000 ms` (`delay_id=449`)
13. **Motion time:** motion=mending2 (instant=False, speed=100); min=0.0s / max=0.0s / anim=0.16666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 Heal_Instant: base=818 delta=9 elem=water; e2 MPHeal_Instant: base=545 delta=10 elem=water; e3 MPHeal (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e4 DispelDebuffPhysical(r1=0, r2=1, r17=10)
19. **Duração dos efeitos:** e3: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=water, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_mending.mending.cast_odela
24. **Animações e efeitos sonoros:** motion=mending2; voice=s_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3851"`); `skill_tree.xml` (`skillId="3851"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffPhysicalEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant, e2=MPHeal_Instant, e3=MPHeal, e4=DispelDebuffPhysical conforme cliente 5.0 (cast=4000ms, cd=16000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3880] [Level 1] Destruction Incarnate (`All_P_Physical_G1`)

1. **Skill ID:** `3880`
2. **Nome original:** `All_P_Physical_G1`
3. **Nome apresentado no cliente:** [Level 1] Destruction Incarnate
4. **Descrição original:** Boosts [%e1.StatBoost.StatName] by [%e1.StatBoost.RateValue]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3880`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3880"`); `skill_tree.xml` (`skillId="3880"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3881] [Level 2] Destruction Incarnate (`All_P_Physical_G2`)

1. **Skill ID:** `3881`
2. **Nome original:** `All_P_Physical_G2`
3. **Nome apresentado no cliente:** [Level 2] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%% and [%e2.StatUp.StatName] by[%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3881`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3881"`); `skill_tree.xml` (`skillId="3881"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3882] [Level 3] Destruction Incarnate (`All_P_Physical_G3`)

1. **Skill ID:** `3882`
2. **Nome original:** `All_P_Physical_G3`
3. **Nome apresentado no cliente:** [Level 3] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%% and [%e2.StatUp.StatName] by[%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3882`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3882"`); `skill_tree.xml` (`skillId="3882"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3883] [Level 4] Destruction Incarnate (`All_P_Physical_G4`)

1. **Skill ID:** `3883`
2. **Nome original:** `All_P_Physical_G4`
3. **Nome apresentado no cliente:** [Level 4] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%% and [%e2.StatUp.StatName] by[%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3883`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3883"`); `skill_tree.xml` (`skillId="3883"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3884] [Level 5] Destruction Incarnate (`All_P_Physical_G5`)

1. **Skill ID:** `3884`
2. **Nome original:** `All_P_Physical_G5`
3. **Nome apresentado no cliente:** [Level 5] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3884`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:50, AllAttackRatio:2)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3884"`); `skill_tree.xml` (`skillId="3884"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3885] [Level 6] Destruction Incarnate (`All_P_Physical_G6`)

1. **Skill ID:** `3885`
2. **Nome original:** `All_P_Physical_G6`
3. **Nome apresentado no cliente:** [Level 6] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3885`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:50, AllAttackRatio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3885"`); `skill_tree.xml` (`skillId="3885"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3886] [Level 7] Destruction Incarnate (`All_P_Physical_G7`)

1. **Skill ID:** `3886`
2. **Nome original:** `All_P_Physical_G7`
3. **Nome apresentado no cliente:** [Level 7] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3886`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:60, AllAttackRatio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3886"`); `skill_tree.xml` (`skillId="3886"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3887] [Level 8] Destruction Incarnate (`All_P_Physical_G8`)

1. **Skill ID:** `3887`
2. **Nome original:** `All_P_Physical_G8`
3. **Nome apresentado no cliente:** [Level 8] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3887`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:60, AllAttackRatio:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3887"`); `skill_tree.xml` (`skillId="3887"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3888] [Level 9] Destruction Incarnate (`All_P_Physical_G9`)

1. **Skill ID:** `3888`
2. **Nome original:** `All_P_Physical_G9`
3. **Nome apresentado no cliente:** [Level 9] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3888`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:70, AllAttackRatio:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3888"`); `skill_tree.xml` (`skillId="3888"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3889] [Level 10] Destruction Incarnate (`All_P_Physical_G10`)

1. **Skill ID:** `3889`
2. **Nome original:** `All_P_Physical_G10`
3. **Nome apresentado no cliente:** [Level 10] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%, and your attack range is increased by 1m. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=WeaponStatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3889`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:70, AllAttackRatio:20); e3 WeaponStatBoost(AttackRange:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3889"`); `skill_tree.xml` (`skillId="3889"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=WeaponStatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3890] [Level 1] Abyssal Oath (`All_P_Magical_G1`)

1. **Skill ID:** `3890`
2. **Nome original:** `All_P_Magical_G1`
3. **Nome apresentado no cliente:** [Level 1] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3890`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:14)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3890"`); `skill_tree.xml` (`skillId="3890"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3891] [Level 2] Abyssal Oath (`All_P_Magical_G2`)

1. **Skill ID:** `3891`
2. **Nome original:** `All_P_Magical_G2`
3. **Nome apresentado no cliente:** [Level 2] Abyssal Oath
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue] and [%e2.StatUp.StatName] by [%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3891`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:29); e2 StatUp(MagicalHItAccuracy:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3891"`); `skill_tree.xml` (`skillId="3891"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3892] [Level 3] Abyssal Oath (`All_P_Magical_G3`)

1. **Skill ID:** `3892`
2. **Nome original:** `All_P_Magical_G3`
3. **Nome apresentado no cliente:** [Level 3] Abyssal Oath
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue] and [%e2.StatUp.StatName] by [%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3892`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:58); e2 StatUp(MagicalHItAccuracy:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3892"`); `skill_tree.xml` (`skillId="3892"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3893] [Level 4] Abyssal Oath (`All_P_Magical_G4`)

1. **Skill ID:** `3893`
2. **Nome original:** `All_P_Magical_G4`
3. **Nome apresentado no cliente:** [Level 4] Abyssal Oath
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue] and [%e2.StatUp.StatName] by [%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3893`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:58); e2 StatUp(MagicalHItAccuracy:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3893"`); `skill_tree.xml` (`skillId="3893"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3894] [Level 5] Abyssal Oath (`All_P_Magical_G5`)

1. **Skill ID:** `3894`
2. **Nome original:** `All_P_Magical_G5`
3. **Nome apresentado no cliente:** [Level 5] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3894`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:70); e2 StatUp(MagicalHItAccuracy:50, AllAttackRatio:2)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3894"`); `skill_tree.xml` (`skillId="3894"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3895] [Level 6] Abyssal Oath (`All_P_Magical_G6`)

1. **Skill ID:** `3895`
2. **Nome original:** `All_P_Magical_G6`
3. **Nome apresentado no cliente:** [Level 6] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3895`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:85); e2 StatUp(MagicalHItAccuracy:50, AllAttackRatio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3895"`); `skill_tree.xml` (`skillId="3895"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3896] [Level 7] Abyssal Oath (`All_P_Magical_G7`)

1. **Skill ID:** `3896`
2. **Nome original:** `All_P_Magical_G7`
3. **Nome apresentado no cliente:** [Level 7] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3896`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:98); e2 StatUp(MagicalHItAccuracy:60, AllAttackRatio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3896"`); `skill_tree.xml` (`skillId="3896"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3897] [Level 8] Abyssal Oath (`All_P_Magical_G8`)

1. **Skill ID:** `3897`
2. **Nome original:** `All_P_Magical_G8`
3. **Nome apresentado no cliente:** [Level 8] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3897`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:127); e2 StatUp(MagicalHItAccuracy:60, AllAttackRatio:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3897"`); `skill_tree.xml` (`skillId="3897"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3898] [Level 9] Abyssal Oath (`All_P_Magical_G9`)

1. **Skill ID:** `3898`
2. **Nome original:** `All_P_Magical_G9`
3. **Nome apresentado no cliente:** [Level 9] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3898`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:156); e2 StatUp(MagicalHItAccuracy:70, AllAttackRatio:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3898"`); `skill_tree.xml` (`skillId="3898"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3899] [Level 10] Abyssal Oath (`All_P_Magical_G10`)

1. **Skill ID:** `3899`
2. **Nome original:** `All_P_Magical_G10`
3. **Nome apresentado no cliente:** [Level 10] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Also increases your attack and casting speed by 3%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3899`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:171); e2 StatUp(MagicalHItAccuracy:70, AllAttackRatio:20); e3 StatUp(attackdelay:3, BoostCastingTime:3)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3899"`); `skill_tree.xml` (`skillId="3899"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3928] [Level 1] Guardian’s Will (`All_P_Defense_G1`)

1. **Skill ID:** `3928`
2. **Nome original:** `All_P_Defense_G1`
3. **Nome apresentado no cliente:** [Level 1] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3928`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3928"`); `skill_tree.xml` (`skillId="3928"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3929] [Level 2] Guardian’s Will (`All_P_Defense_G2`)

1. **Skill ID:** `3929`
2. **Nome original:** `All_P_Defense_G2`
3. **Nome apresentado no cliente:** [Level 2] Guardian’s Will
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue] and [%e2.StatUp.StatName] by [%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3929`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:165); e2 StatUp(physicaldefend:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3929"`); `skill_tree.xml` (`skillId="3929"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3930] [Level 3] Guardian’s Will (`All_P_Defense_G3`)

1. **Skill ID:** `3930`
2. **Nome original:** `All_P_Defense_G3`
3. **Nome apresentado no cliente:** [Level 3] Guardian’s Will
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue] and [%e2.StatUp.StatName] by [%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3930`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:250); e2 StatUp(physicaldefend:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3930"`); `skill_tree.xml` (`skillId="3930"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3931] [Level 4] Guardian’s Will (`All_P_Defense_G4`)

1. **Skill ID:** `3931`
2. **Nome original:** `All_P_Defense_G4`
3. **Nome apresentado no cliente:** [Level 4] Guardian’s Will
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue] and [%e2.StatUp.StatName] by [%e2.StatUp.Value]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3931`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:250); e2 StatUp(physicaldefend:120)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3931"`); `skill_tree.xml` (`skillId="3931"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3932] [Level 5] Guardian’s Will (`All_P_Defense_G5`)

1. **Skill ID:** `3932`
2. **Nome original:** `All_P_Defense_G5`
3. **Nome apresentado no cliente:** [Level 5] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3932`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:410); e2 StatUp(physicaldefend:120, MagicalSkillBoostResist:105); e3 StatUp(Critical:40, MagicalCritical:12)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3932"`); `skill_tree.xml` (`skillId="3932"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3933] [Level 6] Guardian’s Will (`All_P_Defense_G6`)

1. **Skill ID:** `3933`
2. **Nome original:** `All_P_Defense_G6`
3. **Nome apresentado no cliente:** [Level 6] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3933`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:525); e2 StatUp(physicaldefend:120, MagicalSkillBoostResist:105); e3 StatUp(Critical:40, MagicalCritical:12)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3933"`); `skill_tree.xml` (`skillId="3933"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3934] [Level 7] Guardian’s Will (`All_P_Defense_G7`)

1. **Skill ID:** `3934`
2. **Nome original:** `All_P_Defense_G7`
3. **Nome apresentado no cliente:** [Level 7] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3934`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:630); e2 StatUp(physicaldefend:250, MagicalSkillBoostResist:163); e3 StatUp(Critical:40, MagicalCritical:12)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3934"`); `skill_tree.xml` (`skillId="3934"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3935] [Level 8] Guardian’s Will (`All_P_Defense_G8`)

1. **Skill ID:** `3935`
2. **Nome original:** `All_P_Defense_G8`
3. **Nome apresentado no cliente:** [Level 8] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3935`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:810); e2 StatUp(physicaldefend:250, MagicalSkillBoostResist:201); e3 StatUp(Critical:50, MagicalCritical:16)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3935"`); `skill_tree.xml` (`skillId="3935"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3936] [Level 9] Guardian’s Will (`All_P_Defense_G9`)

1. **Skill ID:** `3936`
2. **Nome original:** `All_P_Defense_G9`
3. **Nome apresentado no cliente:** [Level 9] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3936`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:905); e2 StatUp(physicaldefend:400, MagicalSkillBoostResist:201); e3 StatUp(Critical:50, MagicalCritical:16)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3936"`); `skill_tree.xml` (`skillId="3936"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3937] [Level 10] Guardian’s Will (`All_P_Defense_G10`)

1. **Skill ID:** `3937`
2. **Nome original:** `All_P_Defense_G10`
3. **Nome apresentado no cliente:** [Level 10] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%, and your recovery effect is increased by 20 %%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp, e4=DeboostHealAmount.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3937`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:1000); e2 StatUp(physicaldefend:450, MagicalSkillBoostResist:252); e3 StatUp(Critical:50, MagicalCritical:16); e4 DeboostHealAmount(:-20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-; e4: pre=e3 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3937"`); `skill_tree.xml` (`skillId="3937"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp, e4=DeboostHealAmount conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3938] Radar Expansion I (`All_P_Rader_180`)

1. **Skill ID:** `3938`
2. **Nome original:** `All_P_Rader_180`
3. **Nome apresentado no cliente:** Radar Expansion I
4. **Descrição original:** Extends the radar viewing angle by [%e1.RadarAngle.Value] degrees.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=RadarAngle.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3938`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RadarAngle(r1=180, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3938"`); `skill_tree.xml` (`skillId="3938"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RadarAngle conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_All_P_Rader_180 -> Radar Expansion I; name_pt: STR_All_P_Rader_180 -> Radar Expansion I
30. **Correções realizadas:** name_en: STR_All_P_Rader_180 -> Radar Expansion I; name_pt: STR_All_P_Rader_180 -> Radar Expansion I
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3939] Radar Expansion II (`All_P_Rader_240`)

1. **Skill ID:** `3939`
2. **Nome original:** `All_P_Rader_240`
3. **Nome apresentado no cliente:** Radar Expansion II
4. **Descrição original:** Extends the radar viewing angle by [%e1.RadarAngle.Value] degrees.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=RadarAngle.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3939`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RadarAngle(r1=240, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3939"`); `skill_tree.xml` (`skillId="3939"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RadarAngle conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_All_P_Rader_240 -> Radar Expansion II; name_pt: STR_All_P_Rader_240 -> Radar Expansion II
30. **Correções realizadas:** name_en: STR_All_P_Rader_240 -> Radar Expansion II; name_pt: STR_All_P_Rader_240 -> Radar Expansion II
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3940] Radar Expansion III (`All_P_Rader_300`)

1. **Skill ID:** `3940`
2. **Nome original:** `All_P_Rader_300`
3. **Nome apresentado no cliente:** Radar Expansion III
4. **Descrição original:** Extends the radar viewing angle by [%e1.RadarAngle.Value] degrees.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=RadarAngle.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3940`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RadarAngle(r1=300, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3940"`); `skill_tree.xml` (`skillId="3940"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RadarAngle conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_All_P_Rader_300 -> Radar Expansion III; name_pt: STR_All_P_Rader_300 -> Radar Expansion III
30. **Correções realizadas:** name_en: STR_All_P_Rader_300 -> Radar Expansion III; name_pt: STR_All_P_Rader_300 -> Radar Expansion III
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3941] Radar Expansion IV (`All_P_Rader_360`)

1. **Skill ID:** `3941`
2. **Nome original:** `All_P_Rader_360`
3. **Nome apresentado no cliente:** Radar Expansion IV
4. **Descrição original:** Extends the radar viewing angle by [%e1.RadarAngle.Value] degrees.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=RadarAngle.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3941`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RadarAngle(r1=360, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3941"`); `skill_tree.xml` (`skillId="3941"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RadarAngle conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_All_P_Rader_360 -> Radar Expansion IV; name_pt: STR_All_P_Rader_360 -> Radar Expansion IV
30. **Correções realizadas:** name_en: STR_All_P_Rader_360 -> Radar Expansion IV; name_pt: STR_All_P_Rader_360 -> Radar Expansion IV
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4534] [Level 10] Destruction Incarnate (`All_P_Physical_G10_EVT`)

1. **Skill ID:** `4534`
2. **Nome original:** `All_P_Physical_G10_EVT`
3. **Nome apresentado no cliente:** [Level 10] Destruction Incarnate
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.RateValue]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%, and your attack range is increased by 1m. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=WeaponStatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 66 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4534`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(phyattack:0); e2 StatUp(hitAccuracy:70, AllAttackRatio:20); e3 WeaponStatBoost(AttackRange:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4534"`); `skill_tree.xml` (`skillId="4534"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponStatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=WeaponStatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_All_P_Physical_G10 -> [Level 10] Destruction Incarnate; name_pt: STR_All_P_Physical_G10 -> [Level 10] Destruction Incarnate
30. **Correções realizadas:** name_en: STR_All_P_Physical_G10 -> [Level 10] Destruction Incarnate; name_pt: STR_All_P_Physical_G10 -> [Level 10] Destruction Incarnate
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4535] [Level 10] Abyssal Oath (`All_P_Magical_G10_EVT`)

1. **Skill ID:** `4535`
2. **Nome original:** `All_P_Magical_G10_EVT`
3. **Nome apresentado no cliente:** [Level 10] Abyssal Oath
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%. Also increases your attack and casting speed by 3%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 66 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4535`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:171); e2 StatUp(MagicalHItAccuracy:70, AllAttackRatio:20); e3 StatUp(attackdelay:3, BoostCastingTime:3)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4535"`); `skill_tree.xml` (`skillId="4535"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4536] [Level 10] Guardian’s Will (`All_P_Defense_G10_EVT`)

1. **Skill ID:** `4536`
2. **Nome original:** `All_P_Defense_G10_EVT`
3. **Nome apresentado no cliente:** [Level 10] Guardian’s Will
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue], [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e3.StatUp.StatName2] by [%e3.StatUp.Value2], [%e2.StatUp.StatName3] by [%e2.StatUp.Value3_type2]%%, and your recovery effect is increased by 20 %%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatUp, e3=StatUp, e4=DeboostHealAmount.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 66 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4536`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxHp:1000); e2 StatUp(physicaldefend:450, MagicalSkillBoostResist:252); e3 StatUp(Critical:50, MagicalCritical:16); e4 DeboostHealAmount(:-20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-; e4: pre=e3 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4536"`); `skill_tree.xml` (`skillId="4536"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeboostHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatUp, e3=StatUp, e4=DeboostHealAmount conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_All_P_Defense_G10 -> [Level 10] Guardian’s Will; name_pt: STR_All_P_Defense_G10 -> [Level 10] Guardian’s Will
30. **Correções realizadas:** name_en: STR_All_P_Defense_G10 -> [Level 10] Guardian’s Will; name_pt: STR_All_P_Defense_G10 -> [Level 10] Guardian’s Will
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4599] (미사용) 생명력 I (`All_passive_maxHP_G1`)

1. **Skill ID:** `4599`
2. **Nome original:** `All_passive_maxHP_G1`
3. **Nome apresentado no cliente:** (미사용) 생명력 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4599`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(maxHP:70)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4599"`); `skill_tree.xml` (`skillId="4599"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4600] (미사용) 마법 증폭력 I (`All_passive_magicalskillboost_G1`)

1. **Skill ID:** `4600`
2. **Nome original:** `All_passive_magicalskillboost_G1`
3. **Nome apresentado no cliente:** (미사용) 마법 증폭력 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4600`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(magicalskillboost:22)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4600"`); `skill_tree.xml` (`skillId="4600"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4601] (미사용) 마법 적중 I (`All_passive_magicalhitAccuracy_G1`)

1. **Skill ID:** `4601`
2. **Nome original:** `All_passive_magicalhitAccuracy_G1`
3. **Nome apresentado no cliente:** (미사용) 마법 적중 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4601`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(magicalhitAccuracy:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4601"`); `skill_tree.xml` (`skillId="4601"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4602] (미사용) 마법 저항 I (`All_passive_MagicalResist_G1`)

1. **Skill ID:** `4602`
2. **Nome original:** `All_passive_MagicalResist_G1`
3. **Nome apresentado no cliente:** (미사용) 마법 저항 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4602`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalResist:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4602"`); `skill_tree.xml` (`skillId="4602"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4603] (미사용) 공격력 I (`All_passive_phyattack_G1`)

1. **Skill ID:** `4603`
2. **Nome original:** `All_passive_phyattack_G1`
3. **Nome apresentado no cliente:** (미사용) 공격력 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4603`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(phyattack:3)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4603"`); `skill_tree.xml` (`skillId="4603"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4604] (미사용) 마법 치명타 I (`All_passive_magicalCritical_G1`)

1. **Skill ID:** `4604`
2. **Nome original:** `All_passive_magicalCritical_G1`
3. **Nome apresentado no cliente:** (미사용) 마법 치명타 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4604`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(magicalCritical:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4604"`); `skill_tree.xml` (`skillId="4604"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4605] (미사용) 물리 치명타 I (`All_passive_Critical_G1`)

1. **Skill ID:** `4605`
2. **Nome original:** `All_passive_Critical_G1`
3. **Nome apresentado no cliente:** (미사용) 물리 치명타 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4605`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(Critical:14)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4605"`); `skill_tree.xml` (`skillId="4605"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4606] (미사용) 비행 속도 I (`All_passive_flyspped_G1`)

1. **Skill ID:** `4606`
2. **Nome original:** `All_passive_flyspped_G1`
3. **Nome apresentado no cliente:** (미사용) 비행 속도 I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4606`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(flyspeed:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4606"`); `skill_tree.xml` (`skillId="4606"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4607] Walk on Wings (`All_passive_speed_G1`)

1. **Skill ID:** `4607`
2. **Nome original:** `All_passive_speed_G1`
3. **Nome apresentado no cliente:** Walk on Wings
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4607`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(speedratio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4607"`); `skill_tree.xml` (`skillId="4607"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: O movimento é desacelerado. Você pode remover estados especiais usando magia ou poções de cura física. -> Walk on Wings
30. **Correções realizadas:** name_pt: O movimento é desacelerado. Você pode remover estados especiais usando magia ou poções de cura física. -> Walk on Wings
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4608] Lightning Attack (`All_passive_attackDelay_G1`)

1. **Skill ID:** `4608`
2. **Nome original:** `All_passive_attackDelay_G1`
3. **Nome apresentado no cliente:** Lightning Attack
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4608`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(attackDelayratio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4608"`); `skill_tree.xml` (`skillId="4608"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4609] Mental Block (`All_passive_BoostCastingTime_G1`)

1. **Skill ID:** `4609`
2. **Nome original:** `All_passive_BoostCastingTime_G1`
3. **Nome apresentado no cliente:** Mental Block
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4609`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(boostCastingTimeratio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4609"`); `skill_tree.xml` (`skillId="4609"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4610] Battle-Hardened (`All_passive_allattackratio_G1`)

1. **Skill ID:** `4610`
2. **Nome original:** `All_passive_allattackratio_G1`
3. **Nome apresentado no cliente:** Battle-Hardened
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4610`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(allattackratio:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4610"`); `skill_tree.xml` (`skillId="4610"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4611] Defensive Instinct (`All_passive_alldefendratio_G1`)

1. **Skill ID:** `4611`
2. **Nome original:** `All_passive_alldefendratio_G1`
3. **Nome apresentado no cliente:** Defensive Instinct
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4611`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(alldefendratio:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4611"`); `skill_tree.xml` (`skillId="4611"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4612] (미사용) 명중 I (`All_passive_hitAccuracy_G1`)

1. **Skill ID:** `4612`
2. **Nome original:** `All_passive_hitAccuracy_G1`
3. **Nome apresentado no cliente:** (미사용) 명중 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4612`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(hitAccuracy:22)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4612"`); `skill_tree.xml` (`skillId="4612"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4613] (미사용) 회피 I (`All_passive_dodge_G1`)

1. **Skill ID:** `4613`
2. **Nome original:** `All_passive_dodge_G1`
3. **Nome apresentado no cliente:** (미사용) 회피 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4613`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(dodge:14)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4613"`); `skill_tree.xml` (`skillId="4613"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4614] (미사용) 방패방어 I (`All_passive_block_G1`)

1. **Skill ID:** `4614`
2. **Nome original:** `All_passive_block_G1`
3. **Nome apresentado no cliente:** (미사용) 방패방어 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4614`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(block:22)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4614"`); `skill_tree.xml` (`skillId="4614"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4615] (미사용) 치유량 증가 I (`All_passive_healskillboost_G1`)

1. **Skill ID:** `4615`
2. **Nome original:** `All_passive_healskillboost_G1`
3. **Nome apresentado no cliente:** (미사용) 치유량 증가 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4615`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(healskillboost:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4615"`); `skill_tree.xml` (`skillId="4615"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4616] (미사용) 마법 상쇄 I (`All_passive_magicalskillboostresist_G1`)

1. **Skill ID:** `4616`
2. **Nome original:** `All_passive_magicalskillboostresist_G1`
3. **Nome apresentado no cliente:** (미사용) 마법 상쇄 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4616`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(magicalskillboostresist:14)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4616"`); `skill_tree.xml` (`skillId="4616"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4617] (미사용) 속성 방어력 I (`All_passive_elementalDefendAll_G1`)

1. **Skill ID:** `4617`
2. **Nome original:** `All_passive_elementalDefendAll_G1`
3. **Nome apresentado no cliente:** (미사용) 속성 방어력 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4617`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(elementalDefendAll:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4617"`); `skill_tree.xml` (`skillId="4617"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4618] (미사용) 정신력 I (`All_passive_maxMP_G1`)

1. **Skill ID:** `4618`
2. **Nome original:** `All_passive_maxMP_G1`
3. **Nome apresentado no cliente:** (미사용) 정신력 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4618`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(maxMP:70)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4618"`); `skill_tree.xml` (`skillId="4618"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4619] (미사용) 무기방어 I (`All_passive_parry_G1`)

1. **Skill ID:** `4619`
2. **Nome original:** `All_passive_parry_G1`
3. **Nome apresentado no cliente:** (미사용) 무기방어 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4619`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(parry:22)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4619"`); `skill_tree.xml` (`skillId="4619"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4620] (미사용) 최대 비행시간 I (`All_passive_maxFP_G1`)

1. **Skill ID:** `4620`
2. **Nome original:** `All_passive_maxFP_G1`
3. **Nome apresentado no cliente:** (미사용) 최대 비행시간 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4620`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(maxFP:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4620"`); `skill_tree.xml` (`skillId="4620"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4621] (미사용) 집중 I (`All_passive_concentration_G1`)

1. **Skill ID:** `4621`
2. **Nome original:** `All_passive_concentration_G1`
3. **Nome apresentado no cliente:** (미사용) 집중 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4621`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(concentration:6)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4621"`); `skill_tree.xml` (`skillId="4621"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4622] (미사용) 물리 치명타 저항 I (`All_passive_PhysicalCriticalReduceRate_G1`)

1. **Skill ID:** `4622`
2. **Nome original:** `All_passive_PhysicalCriticalReduceRate_G1`
3. **Nome apresentado no cliente:** (미사용) 물리 치명타 저항 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4622`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(PhysicalCriticalReduceRate:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4622"`); `skill_tree.xml` (`skillId="4622"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4623] (미사용) 마법 치명타 저항 I (`All_passive_MagicalCriticalReduceRate_G1`)

1. **Skill ID:** `4623`
2. **Nome original:** `All_passive_MagicalCriticalReduceRate_G1`
3. **Nome apresentado no cliente:** (미사용) 마법 치명타 저항 I
4. **Descrição original:** [%e1.StatUp.StatName] is increased by [%e1.StatUp.Value_type2].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (ALL, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4623`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalCriticalReduceRate:1)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4623"`); `skill_tree.xml` (`skillId="4623"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)
