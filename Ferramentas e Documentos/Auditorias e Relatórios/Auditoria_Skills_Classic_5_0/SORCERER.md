# Inventário Técnico de Skills — SORCERER (incl. base MAGE) (Aion Classic 5.0)

## A. Identificação da Classe

- **Nome:** SORCERER (incl. base MAGE)
- **Class ID:** `7`
- **Classes de referência no cliente oficial:** `MAGE, WIZARD`
- **Quantidade total de magias (diretas + subskills/procs/penalties):** `307` (`297` diretas + `10` relacionadas)
- **Quantidade de magias passivas:** `32`
- **Quantidade de magias ativas (Active/Toggle/Maintain/Charge/Provoked):** `275`
- **Quantidade de chains:** `44`
- **Quantidade de magias com comportamento Java próprio:** `64`
- **Quantidade de magias corrigidas:** `134`
- **Quantidade de magias que já estavam corretas:** `173`
- **Quantidade de magias que necessitaram de novos comportamentos Java:** `41`

> **Referências relativas:** Fonte oficial extraída em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data/skills/client_skills.xml` (confirmado via engenharia reversa do binário oficial como perfil `BASE` / `g_ServerType=1`); servidor de referência em `Código Fonte - Emulador/game-server-gameforge/`.

- Java/XML: `DelayedSpellAttackInstantEffect.java` guarda de alvo morto/despawnado; `DispelEffect.java` corrigido (`1424`, `1463`, `2534`); `WI_WindCutter`, `WI_Sleep_G1`, `WI_TurnedMirror`, `WI_IcyShield`/`8590` sincronizados com Classic 5.0.

---

## B. Inventário Individual das Magias

### [4] Basic Garment (`P_EQUIP_EnhancedCloth_G1`)

1. **Skill ID:** `4`
2. **Nome original:** `P_EQUIP_EnhancedCloth_G1`
3. **Nome apresentado no cliente:** Basic Garment
4. **Descrição original:** Allows you to wear clothing. A skill to be proud of.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 80 (MAGE, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 80 (MAGE, race=ALL, auto=False, stigma=False)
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

### [64] Spellbook (`P_EQUIP_EnhancedBook_G1`)

1. **Skill ID:** `64`
2. **Nome original:** `P_EQUIP_EnhancedBook_G1`
3. **Nome apresentado no cliente:** Spellbook
4. **Descrição original:** Allows you to use spellbooks.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=64`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="64"`); `skill_tree.xml` (`skillId="64"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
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
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [70] Advanced Cloth Armour Proficiency I (`P_EQUIP_Robe_G1`)

1. **Skill ID:** `70`
2. **Nome original:** `P_EQUIP_Robe_G1`
3. **Nome apresentado no cliente:** Advanced Cloth Armour Proficiency I
4. **Descrição original:** Grants Advanced Cloth Armour Proficiency.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 2 (WIZARD, race=ALL, auto=False, stigma=False), Lv 3 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [71] Advanced Spellbook Training I (`P_EQUIP_Book_G1`)

1. **Skill ID:** `71`
2. **Nome original:** `P_EQUIP_Book_G1`
3. **Nome apresentado no cliente:** Advanced Spellbook Training I
4. **Descrição original:** Allows you to use spellbooks skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 2 (WIZARD, race=ALL, auto=False, stigma=False), Lv 3 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=71`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=2, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="71"`); `skill_tree.xml` (`skillId="71"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [75] Advanced Orb Training I (`P_EQUIP_Orb_G1`)

1. **Skill ID:** `75`
2. **Nome original:** `P_EQUIP_Orb_G1`
3. **Nome apresentado no cliente:** Advanced Orb Training I
4. **Descrição original:** Allows you to use orbs skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 2 (WIZARD, race=ALL, auto=False, stigma=False), Lv 3 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=75`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=28, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="75"`); `skill_tree.xml` (`skillId="75"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [105] Concentration I (`P_Concentration_G1`)

1. **Skill ID:** `105`
2. **Nome original:** `P_Concentration_G1`
3. **Nome apresentado no cliente:** Concentration I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=107`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(concentration:25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="105"`); `skill_tree.xml` (`skillId="105"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [117] Boost Magical Attack I (`P_StatBoostMagiclOffense_G1`)

1. **Skill ID:** `117`
2. **Nome original:** `P_StatBoostMagiclOffense_G1`
3. **Nome apresentado no cliente:** Boost Magical Attack I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 10 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=354`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_offensepowerup.offensepowerup.fire; fire_fx=skill_mindboost.mindboost.cast; hit_fx=skill_body_powerup.body_powerup.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="117"`); `skill_tree.xml` (`skillId="117"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [119] Boost Maximum MP I (`P_StatBoostMaxMP_G1`)

1. **Skill ID:** `119`
2. **Nome original:** `P_StatBoostMaxMP_G1`
3. **Nome apresentado no cliente:** Boost Maximum MP I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 16 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=355`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxMp:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=skill_offensepowerup.offensepowerup.fire; fire_fx=skill_mindboost.mindboost.cast; hit_fx=skill_body_powerup.body_powerup.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="119"`); `skill_tree.xml` (`skillId="119"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [139] Boost Magical Attack III (`P_StatBoostMagiclOffense_G3`)

1. **Skill ID:** `139`
2. **Nome original:** `P_StatBoostMagiclOffense_G3`
3. **Nome apresentado no cliente:** Boost Magical Attack III
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 50 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=354`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:180)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="139"`); `skill_tree.xml` (`skillId="139"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [140] Raise Elemental Defence I (`P_StatBoostElementalDefendAll_G1`)

1. **Skill ID:** `140`
2. **Nome original:** `P_StatBoostElementalDefendAll_G1`
3. **Nome apresentado no cliente:** Raise Elemental Defence I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue].
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 19 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=140`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(ElementalDefendAll:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="140"`); `skill_tree.xml` (`skillId="140"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [141] Boost Spell Resist I (`P_StatBoostMCReduceRate_G1`)

1. **Skill ID:** `141`
2. **Nome original:** `P_StatBoostMCReduceRate_G1`
3. **Nome apresentado no cliente:** Boost Spell Resist I
4. **Descrição original:** Increases Crit Spell resistance.
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 30 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalCriticalReduceRate:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="141"`); `skill_tree.xml` (`skillId="141"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [142] Boost Spell Resist II (`P_StatBoostMCReduceRate_G2`)

1. **Skill ID:** `142`
2. **Nome original:** `P_StatBoostMCReduceRate_G2`
3. **Nome apresentado no cliente:** Boost Spell Resist II
4. **Descrição original:** Increases Crit Spell resistance.
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 51 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=4`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalCriticalReduceRate:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="142"`); `skill_tree.xml` (`skillId="142"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1351] Flame Bolt I (`MA_FlameBolt_G1`)

1. **Skill ID:** `1351`
2. **Nome original:** `MA_FlameBolt_G1`
3. **Nome apresentado no cliente:** Flame Bolt I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 2 (WIZARD, race=ALL, auto=False, stigma=False), Lv 3 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1000 ms` (`delay_id=111`)
13. **Motion time:** motion=Pointfire (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 38 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=53 delta=17 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_1h_lv1; fire_fx=FC_fire_evopoint.pointfire1.fire_lv1; hit_fx=skill_fireammodd.fireammodd.hit_lv1; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv1
24. **Animações e efeitos sonoros:** motion=Pointfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_9.ogg, Sounds/motion/swishverb2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1351"`); `skill_tree.xml` (`skillId="1351"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1000ms, MP 38 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1352] Flame Bolt II (`MA_FlameBolt_G2`)

1. **Skill ID:** `1352`
2. **Nome original:** `MA_FlameBolt_G2`
3. **Nome apresentado no cliente:** Flame Bolt II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 12 (WIZARD, race=ALL, auto=False, stigma=False), Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 14 (WIZARD, race=ALL, auto=False, stigma=False), Lv 15 (WIZARD, race=ALL, auto=False, stigma=False), Lv 16 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1000 ms` (`delay_id=111`)
13. **Motion time:** motion=Pointfire (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 66 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=206 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_1h_lv2; fire_fx=FC_fire_evopoint.pointfire1.fire_lv2; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_9.ogg, Sounds/motion/swishverb2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1352"`); `skill_tree.xml` (`skillId="1352"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1000ms, MP 66 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1353] Flame Bolt III (`MA_FlameBolt_G3`)

1. **Skill ID:** `1353`
2. **Nome original:** `MA_FlameBolt_G3`
3. **Nome apresentado no cliente:** Flame Bolt III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1000 ms` (`delay_id=111`)
13. **Motion time:** motion=Pointfire (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 76 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=296 delta=13 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_1h_lv2; fire_fx=FC_fire_evopoint.pointfire1.fire_lv2; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_9.ogg, Sounds/motion/swishverb2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1353"`); `skill_tree.xml` (`skillId="1353"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1000ms, MP 76 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1354] Flame Bolt IV (`MA_FlameBolt_G4`)

1. **Skill ID:** `1354`
2. **Nome original:** `MA_FlameBolt_G4`
3. **Nome apresentado no cliente:** Flame Bolt IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1000 ms` (`delay_id=111`)
13. **Motion time:** motion=Pointfire (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 127 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=439 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_1h_lv3; fire_fx=FC_fire_evopoint.pointfire1.fire_lv3; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_9.ogg, Sounds/motion/swishverb2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1354"`); `skill_tree.xml` (`skillId="1354"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1000ms, MP 127 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1355] Frozen Shock I (`MA_FrozenShock_G1`)

1. **Skill ID:** `1355`
2. **Nome original:** `MA_FrozenShock_G1`
3. **Nome apresentado no cliente:** Frozen Shock I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m; the target receives the status [%e1.SpellATK_Instant.AddEffect]. Chain Skill Level 2 Ice Chain, Frost – Frozen Shock
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainB_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=115`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 50 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=101 delta=9 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainB_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv1; fire_fx=FC_fire_evopoint.pointfire3.water_lv1; hit_fx=skill_frozenshock.frozenshock.hit_lv1
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1355"`); `skill_tree.xml` (`skillId="1355"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 50 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1356] Frozen Shock II (`MA_FrozenShock_G2`)

1. **Skill ID:** `1356`
2. **Nome original:** `MA_FrozenShock_G2`
3. **Nome apresentado no cliente:** Frozen Shock II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m; the target receives the status [%e1.SpellATK_Instant.AddEffect]. Chain Skill Level 2 Ice Chain, Frost – Frozen Shock
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainB_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=115`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 88 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=194 delta=8 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainB_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv2; fire_fx=FC_fire_evopoint.pointfire3.water_lv2; hit_fx=skill_frozenshock.frozenshock.hit_lv2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1356"`); `skill_tree.xml` (`skillId="1356"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 88 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1357] Frozen Shock III (`MA_FrozenShock_G3`)

1. **Skill ID:** `1357`
2. **Nome original:** `MA_FrozenShock_G3`
3. **Nome apresentado no cliente:** Frozen Shock III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m; the target receives the status [%e1.SpellATK_Instant.AddEffect]. Chain Skill Level 2 Ice Chain, Frost – Frozen Shock
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainB_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=115`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 147 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=300 delta=7 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainB_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.water_lv3; hit_fx=skill_frozenshock.frozenshock.hit_lv2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1357"`); `skill_tree.xml` (`skillId="1357"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 147 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1358] Erosion I (`MA_GravityCage_G1`)

1. **Skill ID:** `1358`
2. **Nome original:** `MA_GravityCage_G1`
3. **Nome apresentado no cliente:** Erosion I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical earth damage on a target within [%First_Target_Valid_Distance]m of you, and deals further [%e2.SpellATK.Damage] damage every [%e2.SpellATK.CheckTime] for [%e2.SpellATK.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SpellATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 12 (WIZARD, race=ALL, auto=False, stigma=False), Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 3 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `3000 ms` (`delay_id=113`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 37 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=30 delta=3 elem=Earth; e2 SpellATK (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 15000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100; e2: noresist=True, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_earth_1h_lv1; fire_fx=FC_fire_evonormal.fire_evonormal.earth_lv1; hit_fx=skill_dimensionalclow.dimensionalclow.hit_earth1; interval_hit_fx=skill_dimensionalclow.dimensionalclow.hit_earth1
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1358"`); `skill_tree.xml` (`skillId="1358"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SpellATK conforme cliente 5.0 (cast=0ms, cd=3000ms, MP 37 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1362] Ice Chain I (`MA_IceGrab_G1`)

1. **Skill ID:** `1362`
2. **Nome original:** `MA_IceGrab_G1`
3. **Nome apresentado no cliente:** Ice Chain I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within [%First_Target_Valid_Distance]m of you, and reduces its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 3 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `10000 ms` (`delay_id=116`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 42 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=66 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=100, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv1; fire_fx=FC_fire_evopoint.pointfire4.water_lv1; hit_fx=FC_WI_icegrap.G1.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_water_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1362"`); `skill_tree.xml` (`skillId="1362"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=2000ms, cd=10000ms, MP 42 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1363] Ice Chain II (`MA_IceGrab_G2`)

1. **Skill ID:** `1363`
2. **Nome original:** `MA_IceGrab_G2`
3. **Nome apresentado no cliente:** Ice Chain II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within [%First_Target_Valid_Distance]m of you, and reduces its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `10000 ms` (`delay_id=116`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 70 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=212 delta=6 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=100, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv2; fire_fx=FC_fire_evopoint.pointfire4.water_lv2; hit_fx=FC_WI_icegrap.G2.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_water_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1363"`); `skill_tree.xml` (`skillId="1363"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=2000ms, cd=10000ms, MP 70 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1364] Ice Chain III (`MA_IceGrab_G3`)

1. **Skill ID:** `1364`
2. **Nome original:** `MA_IceGrab_G3`
3. **Nome apresentado no cliente:** Ice Chain III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within [%First_Target_Valid_Distance]m of you, and reduces its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `10000 ms` (`delay_id=116`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 100 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=289 delta=9 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=100, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv2; fire_fx=FC_fire_evopoint.pointfire4.water_lv2; hit_fx=FC_WI_icegrap.G2.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_water_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1364"`); `skill_tree.xml` (`skillId="1364"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=2000ms, cd=10000ms, MP 100 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1365] Ice Chain IV (`MA_IceGrab_G4`)

1. **Skill ID:** `1365`
2. **Nome original:** `MA_IceGrab_G4`
3. **Nome apresentado no cliente:** Ice Chain IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within [%First_Target_Valid_Distance]m of you, and reduces its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `10000 ms` (`delay_id=116`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 145 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=375 delta=8 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=100, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.water_lv3; hit_fx=FC_WI_icegrap.G2.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_water_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1365"`); `skill_tree.xml` (`skillId="1365"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=2000ms, cd=10000ms, MP 145 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1366] Blaze I (`MA_IgnicBurn_G1`)

1. **Skill ID:** `1366`
2. **Nome original:** `MA_IgnicBurn_G1`
3. **Nome apresentado no cliente:** Blaze I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Reduces the target’s [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Chain Skill Level 2 Flame Bolt – Blaze
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 4 (WIZARD, race=ALL, auto=False, stigma=False), Lv 5 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=118`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 60 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=92 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalResist:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv1; fire_fx=FC_fire_evopoint.pointfire4.fire_lv1; hit_fx=skill_ignicburn.ignicburn.hit_lv1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1366"`); `skill_tree.xml` (`skillId="1366"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 60 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -30 -> -200
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -30 -> -200
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1367] Blaze II (`MA_IgnicBurn_G2`)

1. **Skill ID:** `1367`
2. **Nome original:** `MA_IgnicBurn_G2`
3. **Nome apresentado no cliente:** Blaze II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Reduces the target’s [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Chain Skill Level 2 Flame Bolt – Blaze
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 14 (WIZARD, race=ALL, auto=False, stigma=False), Lv 15 (WIZARD, race=ALL, auto=False, stigma=False), Lv 16 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=118`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 93 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=198 delta=5 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalResist:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv2; fire_fx=FC_fire_evopoint.pointfire4.fire_lv2; hit_fx=skill_ignicburn.ignicburn.hit_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1367"`); `skill_tree.xml` (`skillId="1367"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 93 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -35 -> -200
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -35 -> -200
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1368] Blaze III (`MA_IgnicBurn_G3`)

1. **Skill ID:** `1368`
2. **Nome original:** `MA_IgnicBurn_G3`
3. **Nome apresentado no cliente:** Blaze III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Reduces the target’s [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Chain Skill Level 2 Flame Bolt – Blaze
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=118`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 126 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=288 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalResist:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv2; fire_fx=FC_fire_evopoint.pointfire4.fire_lv2; hit_fx=skill_ignicburn.ignicburn.hit_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1368"`); `skill_tree.xml` (`skillId="1368"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 126 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -40 -> -200
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -40 -> -200
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1369] Blaze IV (`MA_IgnicBurn_G4`)

1. **Skill ID:** `1369`
2. **Nome original:** `MA_IgnicBurn_G4`
3. **Nome apresentado no cliente:** Blaze IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Reduces the target’s [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Chain Skill Level 2 Flame Bolt – Blaze
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=118`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 174 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=401 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalResist:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.fire_lv3; hit_fx=skill_ignicburn.ignicburn.hit_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1369"`); `skill_tree.xml` (`skillId="1369"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 174 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -45 -> -200
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -45 -> -200
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1370] Absorb Energy I (`MA_RefreshMind_G1`)

1. **Skill ID:** `1370`
2. **Nome original:** `MA_RefreshMind_G1`
3. **Nome apresentado no cliente:** Absorb Energy I
4. **Descrição original:** Restores your MP by [%e1.MPHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 12 (WIZARD, race=ALL, auto=False, stigma=False), Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 14 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=120`)
13. **Motion time:** motion=heal (instant=True, speed=50); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=172 delta=6 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_conjnormal.conjnormal.cast_heal; fire_fx=fire_conjnormal.conjnormal.fire_heal; hit_fx=skill_refreshmind.refreshmind.hit_lv1
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1370"`); `skill_tree.xml` (`skillId="1370"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1371] Absorb Energy II (`MA_RefreshMind_G2`)

1. **Skill ID:** `1371`
2. **Nome original:** `MA_RefreshMind_G2`
3. **Nome apresentado no cliente:** Absorb Energy II
4. **Descrição original:** Restores your MP by [%e1.MPHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=120`)
13. **Motion time:** motion=heal (instant=True, speed=50); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=326 delta=6 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_conjnormal.conjnormal.cast_heal; fire_fx=fire_conjnormal.conjnormal.fire_heal; hit_fx=skill_refreshmind.refreshmind.hit_lv2
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1371"`); `skill_tree.xml` (`skillId="1371"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1372] Absorb Energy III (`MA_RefreshMind_G3`)

1. **Skill ID:** `1372`
2. **Nome original:** `MA_RefreshMind_G3`
3. **Nome apresentado no cliente:** Absorb Energy III
4. **Descrição original:** Restores [%e1.MPHeal_Instant.Heal] MP.
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=120`)
13. **Motion time:** motion=heal (instant=True, speed=50); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=469 delta=6 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_conjnormal.conjnormal.cast_heal; fire_fx=fire_conjnormal.conjnormal.fire_heal; hit_fx=skill_refreshmind.refreshmind.hit_lv2
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1372"`); `skill_tree.xml` (`skillId="1372"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1373] Root I (`MA_Root_G1`)

1. **Skill ID:** `1373`
2. **Nome original:** `MA_Root_G1`
3. **Nome apresentado no cliente:** Root I
4. **Descrição original:** Immobilizes a target within [%First_Target_Valid_Distance]m for [%e1.Root.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=117`)
13. **Motion time:** motion=debuff (instant=True, speed=50); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 35 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Root(:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=500, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_debuff.debuff.debuff_normal; fire_fx=fire_debuff.debuff.debuff_normal; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1373"`); `skill_tree.xml` (`skillId="1373"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 35 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1377] Stone Skin I (`MA_StoneSkin_G1`)

1. **Skill ID:** `1377`
2. **Nome original:** `MA_StoneSkin_G1`
3. **Nome apresentado no cliente:** Stone Skin I
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 10 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 12 (WIZARD, race=ALL, auto=False, stigma=False), Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 6 (WIZARD, race=ALL, auto=False, stigma=False), Lv 7 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False), Lv 8 (WIZARD, race=ALL, auto=False, stigma=False), Lv 9 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 88 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:246); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1377"`); `skill_tree.xml` (`skillId="1377"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 88 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
30. **Correções realizadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1378] Stone Skin II (`MA_StoneSkin_G2`)

1. **Skill ID:** `1378`
2. **Nome original:** `MA_StoneSkin_G2`
3. **Nome apresentado no cliente:** Stone Skin II
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 181 (+5/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:620); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1378"`); `skill_tree.xml` (`skillId="1378"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 181 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
30. **Correções realizadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1379] Stone Skin III (`MA_StoneSkin_G3`)

1. **Skill ID:** `1379`
2. **Nome original:** `MA_StoneSkin_G3`
3. **Nome apresentado no cliente:** Stone Skin III
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 256 (+5/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:1013); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1379"`); `skill_tree.xml` (`skillId="1379"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 256 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
30. **Correções realizadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1380] Stone Skin IV (`MA_StoneSkin_G4`)

1. **Skill ID:** `1380`
2. **Nome original:** `MA_StoneSkin_G4`
3. **Nome apresentado no cliente:** Stone Skin IV
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 308 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:1210); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1380"`); `skill_tree.xml` (`skillId="1380"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 308 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
30. **Correções realizadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1381] Aetheric Spell I (`MA_CeletialOdd_G1`)

1. **Skill ID:** `1381`
2. **Nome original:** `MA_CeletialOdd_G1`
3. **Nome apresentado no cliente:** Aetheric Spell I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 11 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 12 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 13 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 14 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 15 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 16 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 17 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 18 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 5 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=545`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=752 delta=34 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1381"`); `skill_tree.xml` (`skillId="1381"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1382] Pandaemonium Focus I (`MA_PandemoniumFocus_G1`)

1. **Skill ID:** `1382`
2. **Nome original:** `MA_PandemoniumFocus_G1`
3. **Nome apresentado no cliente:** Pandaemonium Focus I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 11 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 12 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 13 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 14 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 15 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 16 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 17 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 18 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 5 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=546`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=752 delta=34 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1382"`); `skill_tree.xml` (`skillId="1382"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1383] Frozen Shock IV (`MA_FrozenShock_G4`)

1. **Skill ID:** `1383`
2. **Nome original:** `MA_FrozenShock_G4`
3. **Nome apresentado no cliente:** Frozen Shock IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m; the target receives the status [%e1.SpellATK_Instant.AddEffect]. Chain Skill Level 2 Ice Chain, Frost – Frozen Shock
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainB_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=115`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 185 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=378 delta=7 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainB_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.water_lv3; hit_fx=skill_frozenshock.frozenshock.hit_lv2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1383"`); `skill_tree.xml` (`skillId="1383"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 185 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1384] Flame Bolt V (`MA_FlameBolt_G5`)

1. **Skill ID:** `1384`
2. **Nome original:** `MA_FlameBolt_G5`
3. **Nome apresentado no cliente:** Flame Bolt V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1000 ms` (`delay_id=111`)
13. **Motion time:** motion=Pointfire (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 158 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=538 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_1h_lv3; fire_fx=FC_fire_evopoint.pointfire1.fire_lv3; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_9.ogg, Sounds/motion/swishverb2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1384"`); `skill_tree.xml` (`skillId="1384"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1000ms, MP 158 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1385] Absorb Energy IV (`MA_RefreshMind_G4`)

1. **Skill ID:** `1385`
2. **Nome original:** `MA_RefreshMind_G4`
3. **Nome apresentado no cliente:** Absorb Energy IV
4. **Descrição original:** Restores your MP by [%e1.MPHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=120`)
13. **Motion time:** motion=heal (instant=True, speed=50); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=589 delta=6 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_conjnormal.conjnormal.cast_heal; fire_fx=fire_conjnormal.conjnormal.fire_heal; hit_fx=skill_refreshmind.refreshmind.hit_lv2
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1385"`); `skill_tree.xml` (`skillId="1385"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1386] Blaze V (`MA_IgnicBurn_G5`)

1. **Skill ID:** `1386`
2. **Nome original:** `MA_IgnicBurn_G5`
3. **Nome apresentado no cliente:** Blaze V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Reduces the target’s [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Chain Skill Level 2 Flame Bolt – Blaze
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=118`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 224 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=498 delta=9 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalResist:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.fire_lv3; hit_fx=skill_ignicburn.ignicburn.hit_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1386"`); `skill_tree.xml` (`skillId="1386"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 224 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -50 -> -200
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; e2 StatDown MAGICAL_RESIST: -50 -> -200
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1388] Ice Chain V (`MA_IceGrab_G5`)

1. **Skill ID:** `1388`
2. **Nome original:** `MA_IceGrab_G5`
3. **Nome apresentado no cliente:** Ice Chain V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within [%First_Target_Valid_Distance]m of you, and reduces its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `10000 ms` (`delay_id=116`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 180 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=462 delta=11 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=100, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.water_lv3; hit_fx=FC_WI_icegrap.G2.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_water_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1388"`); `skill_tree.xml` (`skillId="1388"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=2000ms, cd=10000ms, MP 180 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1390] Stone Skin V (`MA_StoneSkin_G5`)

1. **Skill ID:** `1390`
2. **Nome original:** `MA_StoneSkin_G5`
3. **Nome apresentado no cliente:** Stone Skin V
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 395 (+10/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:1365); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1390"`); `skill_tree.xml` (`skillId="1390"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 395 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
30. **Correções realizadas:** e2 StatUp PVP_DEFEND_RATIO: 400 -> 500
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1391] Aetheric Spell II (`MA_CeletialOdd_G2`)

1. **Skill ID:** `1391`
2. **Nome original:** `MA_CeletialOdd_G2`
3. **Nome apresentado no cliente:** Aetheric Spell II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 22 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 23 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 24 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 25 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 26 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 27 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 28 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 29 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 30 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=545`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1116 delta=50 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1391"`); `skill_tree.xml` (`skillId="1391"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1392] Aetheric Spell III (`MA_CeletialOdd_G3`)

1. **Skill ID:** `1392`
2. **Nome original:** `MA_CeletialOdd_G3`
3. **Nome apresentado no cliente:** Aetheric Spell III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 35 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 36 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 37 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 38 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 39 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 40 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 41 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 42 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=545`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1721 delta=39 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1392"`); `skill_tree.xml` (`skillId="1392"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1393] Pandaemonium Focus II (`MA_PandemoniumFocus_G2`)

1. **Skill ID:** `1393`
2. **Nome original:** `MA_PandemoniumFocus_G2`
3. **Nome apresentado no cliente:** Pandaemonium Focus II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 22 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 23 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 24 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 25 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 26 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 27 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 28 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 29 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 30 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=546`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1116 delta=50 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1393"`); `skill_tree.xml` (`skillId="1393"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1394] Pandaemonium Focus III (`MA_PandemoniumFocus_G3`)

1. **Skill ID:** `1394`
2. **Nome original:** `MA_PandemoniumFocus_G3`
3. **Nome apresentado no cliente:** Pandaemonium Focus III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 34 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 35 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 36 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 37 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 38 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 39 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 40 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 41 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 42 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=546`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1721 delta=39 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1394"`); `skill_tree.xml` (`skillId="1394"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1424] Time and Space Jump I (`WI_DiemsionJump_G1`)

1. **Skill ID:** `1424`
2. **Nome original:** `WI_DiemsionJump_G1`
3. **Nome apresentado no cliente:** Time and Space Jump I
4. **Descrição original:** Teleport instantly [%e1.RandomMoveLoc.Distance]m ahead. Chain Skill Level 2 Remove Shock - Time and Space Jump
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=548`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 100 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Dispel(0:119682, 255:)
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=30, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainH_1th (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1)
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1424"`); `skill_tree.xml` (`skillId="1424"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 100 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1425] Refracting Shard I (`WI_MagicalChain_G1`)

1. **Skill ID:** `1425`
2. **Nome original:** `WI_MagicalChain_G1`
3. **Nome apresentado no cliente:** Refracting Shard I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you, and absorbs MP equal to [%e1.SpellATKDrain_Instant.MPHeal]%% of the inflicted damage.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `3000 ms` (`delay_id=549`)
13. **Motion time:** motion=Pointfire5 (instant=False, speed=100); min=0.8s / max=0.8s / anim=1.5000001s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=208 delta=5 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_MagicalChain.G1.cast; fire_fx=FC_WI_MagicalChain.G1.fire; hit_fx=FC_WI_MagicalChain.G1.hit; ammo_fx=FC_WI_MagicalChain.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire5; voice=b_attack_water_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1425"`); `skill_tree.xml` (`skillId="1425"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=1000ms, cd=3000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1426] Elemental Ward I (`WI_ElementalSeal_G1`)

1. **Skill ID:** `1426`
2. **Nome original:** `WI_ElementalSeal_G1`
3. **Nome apresentado no cliente:** Elemental Ward I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e1.StatUp.RemainTime]. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=550`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 263 (+7/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(ElementalDefendAll:300); e2 StatUp(MagicalResist:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 40000ms; e2: 40000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=air, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_ElementalSeal.G1.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1426"`); `skill_tree.xml` (`skillId="1426"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 263 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 60000 -> 40000
30. **Correções realizadas:** duration2: 60000 -> 40000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1428] Arcane Thunderbolt I (`WI_StormShock_G1`)

1. **Skill ID:** `1428`
2. **Nome original:** `WI_StormShock_G1`
3. **Nome apresentado no cliente:** Arcane Thunderbolt I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to the target within [%First_Target_Valid_Distance]m, and stuns them for a short time. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `40000 ms` (`delay_id=551`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 387 (+18/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=817 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_StormShock.G1.cast; fire_fx=FC_WI_StormShock.G1.fire; hit_fx=FC_WI_StormShock.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1428"`); `skill_tree.xml` (`skillId="1428"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=stun conforme cliente 5.0 (cast=1000ms, cd=40000ms, MP 387 (+18/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1429] Arcane Thunderbolt II (`WI_StormShock_G2`)

1. **Skill ID:** `1429`
2. **Nome original:** `WI_StormShock_G2`
3. **Nome apresentado no cliente:** Arcane Thunderbolt II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to the target within [%First_Target_Valid_Distance]m, and stuns them for a short time. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `40000 ms` (`delay_id=551`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 417 (+9/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=880 delta=18 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_StormShock.G1.cast; fire_fx=FC_WI_StormShock.G1.fire; hit_fx=FC_WI_StormShock.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1429"`); `skill_tree.xml` (`skillId="1429"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=stun conforme cliente 5.0 (cast=1000ms, cd=40000ms, MP 417 (+9/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1430] Curse of Old Roots I (`WI_CursedCorruptTree_G1`)

1. **Skill ID:** `1430`
2. **Nome original:** `WI_CursedCorruptTree_G1`
3. **Nome apresentado no cliente:** Curse of Old Roots I
4. **Descrição original:** Transforms a target within a [%First_Target_Valid_Distance]m radius into a cursed tree for [%e1.Deform.RemainTime]. The transformed target cannot move or act. Once the target is attacked, the effect disappears immediately. If the target is a player, the duration is reduced. Chain Skill Level 2 Remove Shock – Curse of Old Roots
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Deform, e2=Sleep.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`DeBuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=10m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=552`)
13. **Motion time:** motion=Debuff (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 269 (+12/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=25%
17. **Buffs e debuffs aplicados:** e2 Sleep(:)
18. **Efeitos secundários:** e1 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainH_1th (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** cast_fx=FC_WI_Cursedtree.G1.cast; fire_fx=FC_WI_Cursedtree.G1.fire; hit_fx=FC_WI_Cursedtree.G1.hit
24. **Animações e efeitos sonoros:** motion=Debuff; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1430"`); `skill_tree.xml` (`skillId="1430"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Deform, e2=Sleep conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 269 (+12/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: removed obsolete Classic 4.x effects e3:statup
30. **Correções realizadas:** effects: removed obsolete Classic 4.x effects e3:statup
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1431] Exchange Vitality I (`WI_HPMPExchange_G1`)

1. **Skill ID:** `1431`
2. **Nome original:** `WI_HPMPExchange_G1`
3. **Nome apresentado no cliente:** Exchange Vitality I
4. **Descrição original:** Exchanges your current HP with your MP. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SwitchHPMP_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=553`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SwitchHPMP_Instant(r1=0, r2=100, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_HPMPExchange.G1.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1431"`); `skill_tree.xml` (`skillId="1431"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SwitchHpMpEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SwitchHPMP_Instant conforme cliente 5.0 (cast=0ms, cd=180000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1432] Magic Assist I (`WI_ManaBoost_G1`)

1. **Skill ID:** `1432`
2. **Nome original:** `WI_ManaBoost_G1`
3. **Nome apresentado no cliente:** Magic Assist I
4. **Descrição original:** For [%e1.BoostSkillCastingTime.RemainTime], reduces the casting time of your magical skills by [%e1.BoostSkillCastingTime.CastingBonus]%% and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e3.StatUp.StatName] by [%e3.StatUp.Value] and [%e4.StatUp.StatName] by [%e4.StatUp.Value].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=554`)
13. **Motion time:** motion=debuff2 (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 734 (+15/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:10); e2 statup(MagicalSkillBoost:300); e3 StatUp(MagicalHitAccuracy:300); e4 statup(MagicalCritical:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms; e2: 60000ms; e3: 60000ms; e4: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-; e4: pre=e3 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_ManaBoost.G1.fire
24. **Animações e efeitos sonoros:** motion=debuff2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1432"`); `skill_tree.xml` (`skillId="1432"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 734 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1433] Wintry Armour I (`Wi_IcyShield_G1`)

1. **Skill ID:** `1433`
2. **Nome original:** `Wi_IcyShield_G1`
3. **Nome apresentado no cliente:** Wintry Armour I
4. **Descrição original:** You reflect [%e1.Reflector.FixedDamage] damage back to the enemy for [%e1.Reflector.RemainTime] when an enemy within [%e1.Reflector.MaxRange]m attacks you with [%e1.Reflector.Condition]. Also decreases their movement and attack speed for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime] and the casting time of magic skills increases. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=555`)
13. **Motion time:** motion=elsummon2 (instant=True, speed=100); min=0.6333333s / max=0.6333333s / anim=1.3333333s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 734 (+15/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:1000)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=WI_IcyShield_G1_Proc)
19. **Duração dos efeitos:** e1: 30000ms; e2: 15000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Wi_IcyShield.G1.fire
24. **Animações e efeitos sonoros:** motion=elsummon2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1433"`); `skill_tree.xml` (`skillId="1433"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 734 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e1 Reflector effectid: 153 -> 155
30. **Correções realizadas:** e1 Reflector effectid: 153 -> 155
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1434] Glacial Shard I (`WI_ZeroPoint_G1`)

1. **Skill ID:** `1434`
2. **Nome original:** `WI_ZeroPoint_G1`
3. **Nome apresentado no cliente:** Glacial Shard I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=556`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1169 (+25/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3852 delta=78 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=45%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_ZeroPoint.G1.cast; fire_fx=FC_WI_ZeroPoint.G1.fire; hit_fx=FC_WI_ZeroPoint.G1.hit; pre_fx=FC_WI_ZeroPoint.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_swater_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1434"`); `skill_tree.xml` (`skillId="1434"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 1169 (+25/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; pvp_damage: 65 -> 45; value: 3669 -> 3852; delta: 75 -> 78; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; pvp_damage: 65 -> 45; value: 3669 -> 3852; delta: 75 -> 78; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1435] Wind Cut Down I (`WI_WindCutter_G1`)

1. **Skill ID:** `1435`
2. **Nome original:** `WI_WindCutter_G1`
3. **Nome apresentado no cliente:** Wind Cut Down I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `16000 ms` (`delay_id=557`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 196 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=598 delta=10 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendAll:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_WindCutter.G1.cast; fire_fx=FC_WI_WindCutter.G1.fire; hit_fx=FC_WI_WindCutter.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int; pre_fx=FC_WI_WindCutter.G1.pre
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_water_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1435"`); `skill_tree.xml` (`skillId="1435"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=800ms, cd=16000ms, MP 196 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=0)
30. **Correções realizadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=0)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1436] Wind Cut Down II (`WI_WindCutter_G2`)

1. **Skill ID:** `1436`
2. **Nome original:** `WI_WindCutter_G2`
3. **Nome apresentado no cliente:** Wind Cut Down II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `16000 ms` (`delay_id=557`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 217 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=664 delta=12 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendAll:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_WindCutter.G1.cast; fire_fx=FC_WI_WindCutter.G1.fire; hit_fx=FC_WI_WindCutter.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int; pre_fx=FC_WI_WindCutter.G1.pre
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_water_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1436"`); `skill_tree.xml` (`skillId="1436"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=800ms, cd=16000ms, MP 217 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=20)
30. **Correções realizadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=20)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1437] Wind Cut Down III (`WI_WindCutter_G3`)

1. **Skill ID:** `1437`
2. **Nome original:** `WI_WindCutter_G3`
3. **Nome apresentado no cliente:** Wind Cut Down III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `16000 ms` (`delay_id=557`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 257 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=746 delta=12 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendAll:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_WindCutter.G1.cast; fire_fx=FC_WI_WindCutter.G1.fire; hit_fx=FC_WI_WindCutter.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int; pre_fx=FC_WI_WindCutter.G1.pre
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_water_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1437"`); `skill_tree.xml` (`skillId="1437"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=800ms, cd=16000ms, MP 257 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=40)
30. **Correções realizadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=40)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1438] Wind Cut Down IV (`WI_WindCutter_G4`)

1. **Skill ID:** `1438`
2. **Nome original:** `WI_WindCutter_G4`
3. **Nome apresentado no cliente:** Wind Cut Down IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `16000 ms` (`delay_id=557`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 287 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=814 delta=14 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendAll:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_WindCutter.G1.cast; fire_fx=FC_WI_WindCutter.G1.fire; hit_fx=FC_WI_WindCutter.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int; pre_fx=FC_WI_WindCutter.G1.pre
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_water_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1438"`); `skill_tree.xml` (`skillId="1438"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=800ms, cd=16000ms, MP 287 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=60)
30. **Correções realizadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=60)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1439] Illusion Storm I (`WI_IllusionStorm_G1`)

1. **Skill ID:** `1439`
2. **Nome original:** `WI_IllusionStorm_G1`
3. **Nome apresentado no cliente:** Illusion Storm I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 targets within a 10m radius. Targets are stunned for [%e2.Stun.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=558`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 538 (+10/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=475 delta=8 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IllusionStorm.G1.fire; hit_fx=FC_WI_IllusionStorm.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1439"`); `skill_tree.xml` (`skillId="1439"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 538 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1440] Illusion I (`WI_IllusionDance_G1`)

1. **Skill ID:** `1440`
2. **Nome original:** `WI_IllusionDance_G1`
3. **Nome apresentado no cliente:** Illusion I
4. **Descrição original:** Heals one of your special physical conditions and allows you to evade physical attacks [%e2.AlwaysDodge.Count] times and resist magic attacks [%e3.AlwaysResist.Count] times for [%e2.AlwaysDodge.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DispelDebuffPhysical, e2=AlwaysDodge, e3=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=560`)
13. **Motion time:** motion=alterfire (instant=True, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 269 (+5/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 AlwaysDodge(2:); e3 AlwaysResist(1:)
18. **Efeitos secundários:** e1 DispelDebuffPhysical(r1=0, r2=1, r17=0)
19. **Duração dos efeitos:** e2: 10000ms; e3: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_IllusionDance.G1.cast; fire_fx=FC_WI_IllusionDance.G1.fire
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1440"`); `skill_tree.xml` (`skillId="1440"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffPhysicalEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuffPhysical, e2=AlwaysDodge, e3=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 269 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: added missing e3 AlwaysResist (value=2, 10000ms, effectid=204)
30. **Correções realizadas:** effects: added missing e3 AlwaysResist (value=2, 10000ms, effectid=204)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1441] Summon Rock I (`WI_RockFall_G1`)

1. **Skill ID:** `1441`
2. **Nome original:** `WI_RockFall_G1`
3. **Nome apresentado no cliente:** Summon Rock I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within a [%First_Target_Valid_Distance]m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=561`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 404 (+8/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=713 delta=12 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_RockFall.G1.fire; hit_fx=FC_WI_RockFall.G1.hit; pre_fx=FC_WI_RockFall.G1.Pre
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1441"`); `skill_tree.xml` (`skillId="1441"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 404 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1442] Supplication of Focus I (`WI_SoulGain_G1`)

1. **Skill ID:** `1442`
2. **Nome original:** `WI_SoulGain_G1`
3. **Nome apresentado no cliente:** Supplication of Focus I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=562`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 134 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalHitAccuracy:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_Soulgain.g1.fire
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1442"`); `skill_tree.xml` (`skillId="1442"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 134 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1443] Sleeping Storm I (`WI_SleepingStorm_G1`)

1. **Skill ID:** `1443`
2. **Nome original:** `WI_SleepingStorm_G1`
3. **Nome apresentado no cliente:** Sleeping Storm I
4. **Descrição original:** Forces a target up to [%First_Target_Valid_Distance]m away and up to 6 enemies within a 12m radius of the target to fall asleep for [%e1.Sleep.RemainTime]. If the target is a player, the duration is reduced. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=12m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=563`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 512 (+10/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=40%
17. **Buffs e debuffs aplicados:** e1 Sleep(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SleepingStorm.G1.cast; fire_fx=FC_WI_SleepingStorm.G1.fire; hit_fx=FC_WI_SleepingStorm.G1.hit; status_fx=sts_sleep.sleep.status; pre_fx=FC_WI_SleepingStorm.G1.pre
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1443"`); `skill_tree.xml` (`skillId="1443"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 512 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: removed obsolete Classic 4.x effects e2:statup
30. **Correções realizadas:** effects: removed obsolete Classic 4.x effects e2:statup
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1444] Flame Spray I (`WI_FlameStrike_G1`)

1. **Skill ID:** `1444`
2. **Nome original:** `WI_FlameStrike_G1`
3. **Nome apresentado no cliente:** Flame Spray I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3500 ms`
12. **Cooldown:** `30000 ms` (`delay_id=564`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 878 (+17/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2549 delta=48 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=70%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_FlameStrike.G1.cast; fire_fx=FC_WI_FlameStrike.G1.fire; hit_fx=FC_WI_FlameStrike.G1.hit; pre_fx=FC_WI_FlameStrike.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1444"`); `skill_tree.xml` (`skillId="1444"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=3500ms, cd=30000ms, MP 878 (+17/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1445] Boon of Iron-Clad I (`WI_PhysicalWall_G1`)

1. **Skill ID:** `1445`
2. **Nome original:** `WI_PhysicalWall_G1`
3. **Nome apresentado no cliente:** Boon of Iron-Clad I
4. **Descrição original:** Creates a protective shield that blocks all attacks and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e1.Shield.RemainTime]. (The shield blocks a total of [%e1.Shield.ShieldValue] damage).
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=565`)
13. **Motion time:** motion=alterfire (instant=True, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 352 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:100); e2 StatUp(arStunLike:1000)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 5000ms; e2: 5000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_PhysicalWall.G1.cast; fire_fx=FC_WI_PhysicalWall.G1.fire
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1445"`); `skill_tree.xml` (`skillId="1445"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 352 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1446] Ice Harpoon I (`WI_Stigma_IceLance_G1`)

1. **Skill ID:** `1446`
2. **Nome original:** `WI_Stigma_IceLance_G1`
3. **Nome apresentado no cliente:** Ice Harpoon I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2500 ms`
12. **Cooldown:** `6000 ms` (`delay_id=591`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 281 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1120 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_IceLance.G1.cast; fire_fx=FC_WI_IceLance.G1.fire; hit_fx=FC_WI_IceLance.G1.hit; ammo_fx=FC_WI_IceLance.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1446"`); `skill_tree.xml` (`skillId="1446"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2500ms, cd=6000ms, MP 281 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1447] Big Magma Eruption I (`WI_Light_Stigma_VolcanicFlame_G1`)

1. **Skill ID:** `1447`
2. **Nome original:** `WI_Light_Stigma_VolcanicFlame_G1`
3. **Nome apresentado no cliente:** Big Magma Eruption I
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=570`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 562 (+8/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1613 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_VolcanicFlame.G1.cast; fire_fx=FC_wi_VolcanicFlame.G1.fire; hit_fx=FC_wi_VolcanicFlame.G1.hit; interval_hit_fx=FC_wi_VolcanicFlame.G1.interval; pre_fx=skill_wi_VolcanicFlame.VolcanicFlame.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1447"`); `skill_tree.xml` (`skillId="1447"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 562 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1448] Lava Tempest I (`WI_Dark_Stigma_LavaWave_G1`)

1. **Skill ID:** `1448`
2. **Nome original:** `WI_Dark_Stigma_LavaWave_G1`
3. **Nome apresentado no cliente:** Lava Tempest I
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=571`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 562 (+8/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1613 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_LavaWave.G1.cast; fire_fx=FC_wi_LavaWave.G1.fire; hit_fx=FC_wi_LavaWave.G1.hit; interval_hit_fx=FC_wi_LavaWave.G1.interval; pre_fx=skill_wi_LavaWave.LavaWave.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1448"`); `skill_tree.xml` (`skillId="1448"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 562 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1449] Ancestral Magma Eruption I (`WI_Light_Stigma_AtomicEnergy_G1`)

1. **Skill ID:** `1449`
2. **Nome original:** `WI_Light_Stigma_AtomicEnergy_G1`
3. **Nome apresentado no cliente:** Ancestral Magma Eruption I
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=570`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 499 (+7/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1313 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AtomicEnergy.G1.cast; fire_fx=FC_WI_AtomicEnergy.G1.fire; hit_fx=FC_WI_AtomicEnergy.G1.hit; interval_hit_fx=FC_WI_AtomicEnergy.G1.interval; pre_fx=skill_WI_AtomicEnergy.AtomicEnergy.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1449"`); `skill_tree.xml` (`skillId="1449"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 499 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1450] Ancestral Lava Tsunami I (`WI_Dark_Stigma_AtomicEnergy_G1`)

1. **Skill ID:** `1450`
2. **Nome original:** `WI_Dark_Stigma_AtomicEnergy_G1`
3. **Nome apresentado no cliente:** Ancestral Lava Tsunami I
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=571`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 499 (+7/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1313 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AtomicEnergy.G1.cast; fire_fx=FC_WI_AtomicEnergy.G1.fire; hit_fx=FC_WI_AtomicEnergy.G1.hit; interval_hit_fx=FC_WI_AtomicEnergy.G1.interval; pre_fx=skill_WI_AtomicEnergy.AtomicEnergy.pre_dark
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1450"`); `skill_tree.xml` (`skillId="1450"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 499 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1451] Soul Absorption II (`WI_SoulEater_G2`)

1. **Skill ID:** `1451`
2. **Nome original:** `WI_SoulEater_G2`
3. **Nome apresentado no cliente:** Soul Absorption II
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you, and absorbs MP equal to [%e1.SpellATKDrain_Instant.MPHeal]%% of the inflicted damage.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=605`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** HP_RATIO 10 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=729 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_water_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.water_lv3; hit_fx=FC_WI_SoulEater.G1.hit
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_swater_a; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1451"`); `skill_tree.xml` (`skillId="1451"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, HP_RATIO 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1452] Kaisinel's Wrath I (`WI_DivineSlayer_G1`)

1. **Skill ID:** `1452`
2. **Nome original:** `WI_DivineSlayer_G1`
3. **Nome apresentado no cliente:** Kaisinel's Wrath I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 5 enemies within a 10m radius of the target. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Asmodian or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=567`)
13. **Motion time:** motion=elsummon3 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.6000001s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1783 delta=32 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_DivineSlayer.G1.cast; fire_fx=FC_WI_DivineSlayer.G1.fire; hit_fx=FC_WI_DivineSlayer.G1.hit; interval_hit_fx=FC_WI_DivineSlayer.G1.interval; pre_fx=skill_WI_DivineSlayer.DivineSlayer.pre_beam
24. **Animações e efeitos sonoros:** motion=elsummon3; voice=b_attack_sfire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1452"`); `skill_tree.xml` (`skillId="1452"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1453] Lumiel's Wrath I (`WI_AbysalSlayer_G1`)

1. **Skill ID:** `1453`
2. **Nome original:** `WI_AbysalSlayer_G1`
3. **Nome apresentado no cliente:** Lumiel's Wrath I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 5 enemies within a 10m radius of the target. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Elyos or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=568`)
13. **Motion time:** motion=elsummon3 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.6000001s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1783 delta=32 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AbysalSlayer.G1.cast; fire_fx=FC_WI_AbysalSlayer.G1.fire; hit_fx=FC_WI_AbysalSlayer.G1.hit; pre_fx=skill_WI_AbysalSlayer.AbysalSlayer_G1.pre
24. **Animações e efeitos sonoros:** motion=elsummon3; voice=b_attack_sfire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1453"`); `skill_tree.xml` (`skillId="1453"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1454] Curse of Roots I (`WI_CursedTree_G1`)

1. **Skill ID:** `1454`
2. **Nome original:** `WI_CursedTree_G1`
3. **Nome apresentado no cliente:** Curse of Roots I
4. **Descrição original:** Transforms the target into a tree for [%e1.Deform.RemainTime] seconds. The transformed target cannot move or act. Once the target is attacked, the effect disappears immediately. If the target is a player, the duration is reduced. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Deform, e2=Sleep.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`DeBuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `30000 ms` (`delay_id=569`)
13. **Motion time:** motion=Debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 74 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=40%
17. **Buffs e debuffs aplicados:** e2 Sleep(:)
18. **Efeitos secundários:** e1 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=-50, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_Cursedtree.G1.cast; fire_fx=FC_WI_Cursedtree.G1.fire; hit_fx=FC_WI_Cursedtree.G1.hit; interval_hit_fx=skill_delayburst.delayburst.inteval_lv1
24. **Animações e efeitos sonoros:** motion=Debuff; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1454"`); `skill_tree.xml` (`skillId="1454"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Deform, e2=Sleep conforme cliente 5.0 (cast=1500ms, cd=30000ms, MP 74 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: removed obsolete Classic 4.x effects e3:statup
30. **Correções realizadas:** effects: removed obsolete Classic 4.x effects e3:statup
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1455] Magma Eruption I (`WI_Light_AtomicEnergy_G1`)

1. **Skill ID:** `1455`
2. **Nome original:** `WI_Light_AtomicEnergy_G1`
3. **Nome apresentado no cliente:** Magma Eruption I
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 26 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 27 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 28 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 29 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 30 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 31 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 32 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 33 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=570`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 499 (+7/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1313 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AtomicEnergy.G1.cast; fire_fx=FC_WI_AtomicEnergy.G1.fire; hit_fx=FC_WI_AtomicEnergy.G1.hit; interval_hit_fx=FC_WI_AtomicEnergy.G1.interval; pre_fx=skill_WI_AtomicEnergy.AtomicEnergy.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1455"`); `skill_tree.xml` (`skillId="1455"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 499 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1456] Lava Tsunami I (`WI_Dark_AtomicEnergy_G1`)

1. **Skill ID:** `1456`
2. **Nome original:** `WI_Dark_AtomicEnergy_G1`
3. **Nome apresentado no cliente:** Lava Tsunami I
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 26 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 27 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 28 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 29 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 30 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 31 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 32 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 33 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=571`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 499 (+7/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1313 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AtomicEnergy.G1.cast; fire_fx=FC_WI_AtomicEnergy.G1.fire; hit_fx=FC_WI_AtomicEnergy.G1.hit; interval_hit_fx=FC_WI_AtomicEnergy.G1.interval; pre_fx=skill_WI_AtomicEnergy.AtomicEnergy.pre_dark
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1456"`); `skill_tree.xml` (`skillId="1456"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 499 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1457] Ice Sheet I (`WI_Dark_FrostPillar_G1`)

1. **Skill ID:** `1457`
2. **Nome original:** `WI_Dark_FrostPillar_G1`
3. **Nome apresentado no cliente:** Ice Sheet I
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv2; fire_fx=FC_fire_evopoint.pointfire2.water_lv2; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1457"`); `skill_tree.xml` (`skillId="1457"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1458] Illusion Gate I (`WI_Dark_IllusionGate_G1`)

1. **Skill ID:** `1458`
2. **Nome original:** `WI_Dark_IllusionGate_G1`
3. **Nome apresentado no cliente:** Illusion Gate I
4. **Descrição original:** Summons the Magical Gate through which the group members including the caster can return to Pandaemonium.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SummonGroupGate.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=3m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `5000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=379`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 383 (+11/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonGroupGate(r1=0, r2=60, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1458"`); `skill_tree.xml` (`skillId="1458"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonGroupGateEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonGroupGate conforme cliente 5.0 (cast=5000ms, cd=60000ms, MP 383 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1459] Delayed Blast I (`WI_DelayedExplosion_G1`)

1. **Skill ID:** `1459`
2. **Nome original:** `WI_DelayedExplosion_G1`
3. **Nome apresentado no cliente:** Delayed Blast I
4. **Descrição original:** Inflicts [%e1.DelayedSpellATK_Instant.Damage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, after a delay of [%e1.DelayedSpellATK_Instant.DelayedTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=112`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 63 (+3/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=291 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv2; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv2; hit_fx=FC_WI_delayedexplosion.G1.hit; interval_hit_fx=skill_delayburst.delayburst.inteval_lv1
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1459"`); `skill_tree.xml` (`skillId="1459"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=30000ms, MP 63 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1460] Delayed Blast II (`WI_DelayedExplosion_G2`)

1. **Skill ID:** `1460`
2. **Nome original:** `WI_DelayedExplosion_G2`
3. **Nome apresentado no cliente:** Delayed Blast II
4. **Descrição original:** Inflicts [%e1.DelayedSpellATK_Instant.Damage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, after a delay of [%e1.DelayedSpellATK_Instant.DelayedTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=112`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 106 (+2/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=450 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv3; hit_fx=FC_WI_delayedexplosion.G1.hit; interval_hit_fx=skill_delayburst.delayburst.inteval_lv1
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1460"`); `skill_tree.xml` (`skillId="1460"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=30000ms, MP 106 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1463] Blind Leap I (`WI_DimensionDoor_G1`)

1. **Skill ID:** `1463`
2. **Nome original:** `WI_DimensionDoor_G1`
3. **Nome apresentado no cliente:** Blind Leap I
4. **Descrição original:** Instantly teleports the caster up to [%e1.RandomMoveLoc.Distance]m, and restores mobility and full movement speed.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=375`)
13. **Motion time:** motion=Nenhum (instant=True, speed=50); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=15, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1463"`); `skill_tree.xml` (`skillId="1463"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1464] Aether Flame I (`WI_FireShooter_G1`)

1. **Skill ID:** `1464`
2. **Nome original:** `WI_FireShooter_G1`
3. **Nome apresentado no cliente:** Aether Flame I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target immobilized in mid-air and within [%First_Target_Valid_Distance]m of you.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: OpenAerial
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=574`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 118 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=360 delta=8 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=skill_fireshooter.FireShooter.fire; hit_fx=FC_wi_FireShooter.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_sfire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1464"`); `skill_tree.xml` (`skillId="1464"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=500ms, MP 118 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1465] Flame Cage I (`WI_FlameCage_G1`)

1. **Skill ID:** `1465`
2. **Nome original:** `WI_FlameCage_G1`
3. **Nome apresentado no cliente:** Flame Cage I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, and deals further [%e2.SpellATK.Damage] damage every [%e2.SpellATK.CheckTime] for [%e2.SpellATK.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SpellATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=114`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 47 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=69 delta=2 elem=Fire; e2 SpellATK (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 15000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv2; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv2; hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2; interval_hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1465"`); `skill_tree.xml` (`skillId="1465"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SpellATK conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 47 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1466] Flame Cage II (`WI_FlameCage_G2`)

1. **Skill ID:** `1466`
2. **Nome original:** `WI_FlameCage_G2`
3. **Nome apresentado no cliente:** Flame Cage II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, and deals further [%e2.SpellATK.Damage] damage every [%e2.SpellATK.CheckTime] for [%e2.SpellATK.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SpellATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=114`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 58 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=99 delta=3 elem=Fire; e2 SpellATK (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 15000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv2; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv2; hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2; interval_hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1466"`); `skill_tree.xml` (`skillId="1466"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SpellATK conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 58 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1467] Flame Cage III (`WI_FlameCage_G3`)

1. **Skill ID:** `1467`
2. **Nome original:** `WI_FlameCage_G3`
3. **Nome apresentado no cliente:** Flame Cage III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, and deals further [%e2.SpellATK.Damage] damage every [%e2.SpellATK.CheckTime] for [%e2.SpellATK.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SpellATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=114`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 74 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=135 delta=3 elem=Fire; e2 SpellATK (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 15000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv3; hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2; interval_hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1467"`); `skill_tree.xml` (`skillId="1467"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SpellATK conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 74 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1469] Winter Binding I (`WI_FrozenField_G1`)

1. **Skill ID:** `1469`
2. **Nome original:** `WI_FrozenField_G1`
3. **Nome apresentado no cliente:** Winter Binding I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on the enemies within a 15m radius of you, and immobilises them for [%e2.Root.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=15m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=373`)
13. **Motion time:** motion=Areafire2 (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 82 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=23 delta=1 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainN_1th (time=3000ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h; fire_fx=FC_WI_frozenfield.G1.fire; hit_fx=skill_areadd.areadd.hit_water1; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Areafire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1469"`); `skill_tree.xml` (`skillId="1469"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 82 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1470] Winter Binding II (`WI_FrozenField_G2`)

1. **Skill ID:** `1470`
2. **Nome original:** `WI_FrozenField_G2`
3. **Nome apresentado no cliente:** Winter Binding II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on the enemies within a 15m radius of you, and immobilises them for [%e2.Root.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=15m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=373`)
13. **Motion time:** motion=Areafire2 (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 117 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=32 delta=1 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainN_1th (time=3000ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h; fire_fx=FC_WI_frozenfield.G2.fire; hit_fx=skill_areadd.areadd.hit_water1; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Areafire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1470"`); `skill_tree.xml` (`skillId="1470"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 117 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1471] Winter Binding III (`WI_FrozenField_G3`)

1. **Skill ID:** `1471`
2. **Nome original:** `WI_FrozenField_G3`
3. **Nome apresentado no cliente:** Winter Binding III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on the enemies within a 15m radius of you, and immobilises them for [%e2.Root.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=15m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=373`)
13. **Motion time:** motion=Areafire2 (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 169 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=44 delta=1 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 14000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainN_1th (time=3000ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h; fire_fx=FC_WI_frozenfield.G2.fire; hit_fx=skill_areadd.areadd.hit_water1; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Areafire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1471"`); `skill_tree.xml` (`skillId="1471"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 169 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1472] Gain Mana I (`WI_GainMana_G1`)

1. **Skill ID:** `1472`
2. **Nome original:** `WI_GainMana_G1`
3. **Nome apresentado no cliente:** Gain Mana I
4. **Descrição original:** Immediately restores [%e1.MPHeal_Instant.Heal] MP and then [%e2.MPHeal.CheckTimeHeal] MP every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=BUFF (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=576`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=210 delta=2 elem=Water; e2 MPHeal (DoT/HoT): val=0 tick=1000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_wi_gainmana.G1.fire; status_fx=FC_wi_gainmana.G1.sts; interval_hit_fx=skill_healing.healing.hit_normal
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1472"`); `skill_tree.xml` (`skillId="1472"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1481] Ice Sheet I (`WI_Light_FrostPillar_G1`)

1. **Skill ID:** `1481`
2. **Nome original:** `WI_Light_FrostPillar_G1`
3. **Nome apresentado no cliente:** Ice Sheet I
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 150 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv2; fire_fx=FC_fire_evopoint.pointfire2.water_lv2; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1481"`); `skill_tree.xml` (`skillId="1481"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 150 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1482] Illusion Gate I (`WI_Light_IllusionGate_G1`)

1. **Skill ID:** `1482`
2. **Nome original:** `WI_Light_IllusionGate_G1`
3. **Nome apresentado no cliente:** Illusion Gate I
4. **Descrição original:** Summons the Magical Gate through which the group members including the caster can return to Sanctum.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SummonGroupGate.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=3m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `5000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=379`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 383 (+11/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonGroupGate(r1=0, r2=60, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1482"`); `skill_tree.xml` (`skillId="1482"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonGroupGateEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonGroupGate conforme cliente 5.0 (cast=5000ms, cd=60000ms, MP 383 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1483] Magic Fist I (`WI_MagicFist_G1`)

1. **Skill ID:** `1483`
2. **Nome original:** `WI_MagicFist_G1`
3. **Nome apresentado no cliente:** Magic Fist I
4. **Descrição original:** Strikes down a target immobilized in mid-air that is within [%First_Target_Valid_Distance]m of you and inflicts [%e1.SpellATK_Instant.FixDamage] damage.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: OpenAerial
9. **Restrições:** CancelRate=5
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=436`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 214 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1031 delta=24 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=skill_magicfist.magicfist.fire; hit_fx=FC_wi_MagicFist.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1483"`); `skill_tree.xml` (`skillId="1483"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 214 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1484] Fire Burst I (`WI_MassExplosion_G1`)

1. **Skill ID:** `1484`
2. **Nome original:** `WI_MassExplosion_G1`
3. **Nome apresentado no cliente:** Fire Burst I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m of you and on up to 6 enemies within a 7m radius of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `12000 ms` (`delay_id=371`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 178 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=650 delta=14 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.fire_lv3; hit_fx=skill_areadd.areadd.hit_fire_1; pre_fx=skill_areadd.areadd.pre_fire1
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1484"`); `skill_tree.xml` (`skillId="1484"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=12000ms, MP 178 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 542 -> 650; delta: 12 -> 14
30. **Correções realizadas:** value: 542 -> 650; delta: 12 -> 14
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1485] Fire Burst II (`WI_MassExplosion_G2`)

1. **Skill ID:** `1485`
2. **Nome original:** `WI_MassExplosion_G2`
3. **Nome apresentado no cliente:** Fire Burst II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m of you and on up to 6 enemies within a 7m radius of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `12000 ms` (`delay_id=371`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 228 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=842 delta=13 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.fire_lv3; hit_fx=skill_areadd.areadd.hit_fire_1; pre_fx=skill_areadd.areadd.pre_fire2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1485"`); `skill_tree.xml` (`skillId="1485"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=12000ms, MP 228 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 702 -> 842; delta: 11 -> 13
30. **Correções realizadas:** value: 702 -> 842; delta: 11 -> 13
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1486] Fire Burst III (`WI_MassExplosion_G3`)

1. **Skill ID:** `1486`
2. **Nome original:** `WI_MassExplosion_G3`
3. **Nome apresentado no cliente:** Fire Burst III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m of you and on up to 6 enemies within a 7m radius of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `12000 ms` (`delay_id=371`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 255 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=980 delta=24 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.fire_lv3; hit_fx=skill_areadd.areadd.hit_fire_1; pre_fx=skill_areadd.areadd.pre_fire2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1486"`); `skill_tree.xml` (`skillId="1486"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=12000ms, MP 255 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 817 -> 980; delta: 20 -> 24
30. **Correções realizadas:** value: 817 -> 980; delta: 20 -> 24
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1495] Sleep I (`WI_Sleep_G1`)

1. **Skill ID:** `1495`
2. **Nome original:** `WI_Sleep_G1`
3. **Nome apresentado no cliente:** Sleep I
4. **Descrição original:** Forces a target within [%First_Target_Valid_Distance]m to fall asleep for [%e1.Sleep.RemainTime]. If the target is a player, the duration is reduced.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep, e2=Deform.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `15000 ms` (`delay_id=374`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 110 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=40%
17. **Buffs e debuffs aplicados:** e1 Sleep(:)
18. **Efeitos secundários:** e2 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=-50, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_debuff.debuff.debuff_normal; fire_fx=fire_debuff.debuff.debuff_normal; hit_fx=sts_sleep.sleep.hit; status_fx=sts_sleep.sleep.status
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1495"`); `skill_tree.xml` (`skillId="1495"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep, e2=Deform conforme cliente 5.0 (cast=2000ms, cd=15000ms, MP 110 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2: replaced obsolete statup with official Deform (model=0, effectid=175, 20s)
30. **Correções realizadas:** e2: replaced obsolete statup with official Deform (model=0, effectid=175, 20s)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1497] Tranquillising Cloud I (`WI_SleepingCloud_G1`)

1. **Skill ID:** `1497`
2. **Nome original:** `WI_SleepingCloud_G1`
3. **Nome apresentado no cliente:** Tranquillising Cloud I
4. **Descrição original:** Forces a target within [%First_Target_Valid_Distance]m of you and enemies within a 5m radius of the target to fall asleep for [%e1.Sleep.RandomTime]~[%e1.Sleep.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=5m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `180000 ms` (`delay_id=388`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Sleep(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms (rand -10000ms)
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=100, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SleepingCloud.G1.cast; fire_fx=FC_WI_SleepingCloud.G1.fire; hit_fx=FC_WI_SleepingCloud.G1.hit; status_fx=sts_sleep.sleep.status; pre_fx=FC_WI_SleepingCloud.G1.pre
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1497"`); `skill_tree.xml` (`skillId="1497"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep conforme cliente 5.0 (cast=2000ms, cd=180000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1498] Soul Freeze I (`WI_SoulFreeze_G1`)

1. **Skill ID:** `1498`
2. **Nome original:** `WI_SoulFreeze_G1`
3. **Nome apresentado no cliente:** Soul Freeze I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical damage on a target within [%First_Target_Valid_Distance]m as well as silencing it for [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Silence.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 22 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=389`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 233 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=614 delta=13 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3; hit_fx=FC_WI_SoulFreeze.G1.hit; status_fx=FC_WI_SoulFreeze.G1.sts
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_water_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1498"`); `skill_tree.xml` (`skillId="1498"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Silence conforme cliente 5.0 (cast=1000ms, cd=30000ms, MP 233 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1503] Aether's Hold I (`WI_WizardryHook_G1`)

1. **Skill ID:** `1503`
2. **Nome original:** `WI_WizardryHook_G1`
3. **Nome apresentado no cliente:** Aether's Hold I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic damage to a target within [%First_Target_Valid_Distance]m, and causes it to become [%e1.SpellATK_Instant.AddEffect].
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2800 ms`
12. **Cooldown:** `60000 ms` (`delay_id=435`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 134 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=266 delta=8 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv2; fire_fx=skill_wizardryhook.wizardryhook.fire; hit_fx=FC_WI_wizardryhook.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1503"`); `skill_tree.xml` (`skillId="1503"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2800ms, cd=60000ms, MP 134 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1504] Aether's Hold II (`WI_WizardryHook_G2`)

1. **Skill ID:** `1504`
2. **Nome original:** `WI_WizardryHook_G2`
3. **Nome apresentado no cliente:** Aether's Hold II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic damage to a target within [%First_Target_Valid_Distance]m, and causes it to become [%e1.SpellATK_Instant.AddEffect].
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2800 ms`
12. **Cooldown:** `60000 ms` (`delay_id=435`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 193 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=362 delta=8 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_wizardryhook.wizardryhook.fire; hit_fx=FC_WI_wizardryhook.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1504"`); `skill_tree.xml` (`skillId="1504"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2800ms, cd=60000ms, MP 193 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1506] Aether's Hold III (`WI_WizardryHook_G3`)

1. **Skill ID:** `1506`
2. **Nome original:** `WI_WizardryHook_G3`
3. **Nome apresentado no cliente:** Aether's Hold III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic damage to a target within [%First_Target_Valid_Distance]m, and causes it to become [%e1.SpellATK_Instant.AddEffect].
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2800 ms`
12. **Cooldown:** `60000 ms` (`delay_id=435`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 240 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=462 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_wizardryhook.wizardryhook.fire; hit_fx=FC_WI_wizardryhook.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1506"`); `skill_tree.xml` (`skillId="1506"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2800ms, cd=60000ms, MP 240 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1508] Aether Flame II (`WI_FireShooter_G2`)

1. **Skill ID:** `1508`
2. **Nome original:** `WI_FireShooter_G2`
3. **Nome apresentado no cliente:** Aether Flame II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target immobilized in mid-air and within [%First_Target_Valid_Distance]m of you.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: OpenAerial
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=574`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 154 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=476 delta=8 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=skill_fireshooter.FireShooter.fire; hit_fx=FC_wi_FireShooter.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_sfire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1508"`); `skill_tree.xml` (`skillId="1508"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=500ms, MP 154 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1509] Gain Mana II (`WI_GainMana_G2`)

1. **Skill ID:** `1509`
2. **Nome original:** `WI_GainMana_G2`
3. **Nome apresentado no cliente:** Gain Mana II
4. **Descrição original:** Immediately restores [%e1.MPHeal_Instant.Heal] MP and then [%e2.MPHeal.CheckTimeHeal] MP every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=BUFF (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=576`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=300 delta=2 elem=Water; e2 MPHeal (DoT/HoT): val=0 tick=1000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_wi_gainmana.G1.fire; status_fx=FC_wi_gainmana.G1.sts; interval_hit_fx=skill_healing.healing.hit_normal
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1509"`); `skill_tree.xml` (`skillId="1509"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1512] Delayed Blast III (`WI_DelayedExplosion_G3`)

1. **Skill ID:** `1512`
2. **Nome original:** `WI_DelayedExplosion_G3`
3. **Nome apresentado no cliente:** Delayed Blast III
4. **Descrição original:** Inflicts [%e1.DelayedSpellATK_Instant.Damage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, after a delay of [%e1.DelayedSpellATK_Instant.DelayedTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=112`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 136 (+3/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=578 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv3; hit_fx=FC_WI_delayedexplosion.G1.hit; interval_hit_fx=skill_delayburst.delayburst.inteval_lv1
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1512"`); `skill_tree.xml` (`skillId="1512"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=30000ms, MP 136 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1516] Ice Sheet II (`WI_Light_FrostPillar_G2`)

1. **Skill ID:** `1516`
2. **Nome original:** `WI_Light_FrostPillar_G2`
3. **Nome apresentado no cliente:** Ice Sheet II
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 209 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1516"`); `skill_tree.xml` (`skillId="1516"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 209 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1517] Ice Sheet II (`WI_Dark_FrostPillar_G2`)

1. **Skill ID:** `1517`
2. **Nome original:** `WI_Dark_FrostPillar_G2`
3. **Nome apresentado no cliente:** Ice Sheet II
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 209 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1517"`); `skill_tree.xml` (`skillId="1517"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 209 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1520] Winter Binding IV (`WI_FrozenField_G4`)

1. **Skill ID:** `1520`
2. **Nome original:** `WI_FrozenField_G4`
3. **Nome apresentado no cliente:** Winter Binding IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on the enemies within a 15m radius of you, and immobilises them for [%e2.Root.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=15m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=373`)
13. **Motion time:** motion=Areafire2 (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 210 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=59 delta=1 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 14000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainN_1th (time=3000ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h; fire_fx=FC_WI_frozenfield.G2.fire; hit_fx=skill_areadd.areadd.hit_water1; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Areafire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1520"`); `skill_tree.xml` (`skillId="1520"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 210 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1523] Magic Fist II (`WI_MagicFist_G2`)

1. **Skill ID:** `1523`
2. **Nome original:** `WI_MagicFist_G2`
3. **Nome apresentado no cliente:** Magic Fist II
4. **Descrição original:** Strikes down a target immobilized in mid-air that is within [%First_Target_Valid_Distance]m of you and inflicts [%e1.SpellATK_Instant.FixDamage] damage.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: OpenAerial
9. **Restrições:** CancelRate=5
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=436`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 284 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1312 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=skill_magicfist.magicfist.fire; hit_fx=FC_wi_MagicFist.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1523"`); `skill_tree.xml` (`skillId="1523"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 284 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1524] Soul Freeze II (`WI_SoulFreeze_G2`)

1. **Skill ID:** `1524`
2. **Nome original:** `WI_SoulFreeze_G2`
3. **Nome apresentado no cliente:** Soul Freeze II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical damage on a target within [%First_Target_Valid_Distance]m as well as silencing it for [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Silence.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=389`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 294 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=783 delta=19 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3; hit_fx=FC_WI_SoulFreeze.G1.hit; status_fx=FC_WI_SoulFreeze.G1.sts
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_water_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1524"`); `skill_tree.xml` (`skillId="1524"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Silence conforme cliente 5.0 (cast=1000ms, cd=30000ms, MP 294 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1527] Flame Cage IV (`WI_FlameCage_G4`)

1. **Skill ID:** `1527`
2. **Nome original:** `WI_FlameCage_G4`
3. **Nome apresentado no cliente:** Flame Cage IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, and deals further [%e2.SpellATK.Damage] damage every [%e2.SpellATK.CheckTime] for [%e2.SpellATK.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SpellATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=114`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 90 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=165 delta=4 elem=Fire; e2 SpellATK (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 15000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv3; hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2; interval_hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1527"`); `skill_tree.xml` (`skillId="1527"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SpellATK conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 90 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1541] Winged Magic I (`WI_SeraphicEnergy_G1`)

1. **Skill ID:** `1541`
2. **Nome original:** `WI_SeraphicEnergy_G1`
3. **Nome apresentado no cliente:** Winged Magic I
4. **Descrição original:** Boosts magical attack by [%e1.BoostSpellAttackEffect.EffectBonus1]%% while flying.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=BoostSpellAttackEffect.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 10 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1541`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostSpellAttackEffect(r1=0, r2=5, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1541"`); `skill_tree.xml` (`skillId="1541"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSpellAttackEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSpellAttackEffect conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1548] Winged Sage I (`WI_WizardsGift_G1`)

1. **Skill ID:** `1548`
2. **Nome original:** `WI_WizardsGift_G1`
3. **Nome apresentado no cliente:** Winged Sage I
4. **Descrição original:** While flying, increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue], [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue], and [%e3.StatBoost.StatName] by [%e3.StatBoost.RateValue]%%.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost, e3=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 25 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=1548`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(KNO:10); e2 StatBoost(WIL:10); e3 StatBoost(FlySpeed:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1548"`); `skill_tree.xml` (`skillId="1548"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost, e3=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1551] Advanced Spellbook Training II (`P_EQUIP_Book_G2`)

1. **Skill ID:** `1551`
2. **Nome original:** `P_EQUIP_Book_G2`
3. **Nome apresentado no cliente:** Advanced Spellbook Training II
4. **Descrição original:** Allows you to use spellbooks skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 25 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=592`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=4, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1551"`); `skill_tree.xml` (`skillId="1551"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1552] Advanced Spellbook Training III (`P_EQUIP_Book_G3`)

1. **Skill ID:** `1552`
2. **Nome original:** `P_EQUIP_Book_G3`
3. **Nome apresentado no cliente:** Advanced Spellbook Training III
4. **Descrição original:** Allows you to use spellbooks skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=593`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=6, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1552"`); `skill_tree.xml` (`skillId="1552"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1553] Boon of Peace I (`WI_AbsenceSoul_G1`)

1. **Skill ID:** `1553`
2. **Nome original:** `WI_AbsenceSoul_G1`
3. **Nome apresentado no cliente:** Boon of Peace I
4. **Descrição original:** Decreases the Enmity of all enemies within 5m.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=HostileUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=NPC
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=594`)
13. **Motion time:** motion=alterfire (instant=True, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 87 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 HostileUp(r1=0, r2=-80000, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_AbsenceSoul.G1.fire; hit_fx=FC_WI_AbsenceSoul.G1.hit
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1553"`); `skill_tree.xml` (`skillId="1553"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HostileUpEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=HostileUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 87 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1554] Vaizel's Wisdom I (`WI_ArcaneBoost_G1`)

1. **Skill ID:** `1554`
2. **Nome original:** `WI_ArcaneBoost_G1`
3. **Nome apresentado no cliente:** Vaizel's Wisdom I
4. **Descrição original:** Spell casting time decreased by [%e1.BoostSkillCastingTime.CastingBonus]%% for [%e1.BoostSkillCastingTime.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=595`)
13. **Motion time:** motion=Buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 229 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_QuickCasting.G1.cast; fire_fx=FC_wi_QuickCasting.G1.fire
24. **Animações e efeitos sonoros:** motion=Buff; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1554"`); `skill_tree.xml` (`skillId="1554"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 229 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 15000 -> 20000
30. **Correções realizadas:** duration2: 15000 -> 20000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1555] Zikel's Wisdom I (`WI_ArcanePower_G1`)

1. **Skill ID:** `1555`
2. **Nome original:** `WI_ArcanePower_G1`
3. **Nome apresentado no cliente:** Zikel's Wisdom I
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=596`)
13. **Motion time:** motion=Buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 229 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 15000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_arcane.Power.fire
24. **Animações e efeitos sonoros:** motion=Buff; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1555"`); `skill_tree.xml` (`skillId="1555"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 229 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1556] Lumiel's Wisdom I (`WI_ArcaneWisdom_G1`)

1. **Skill ID:** `1556`
2. **Nome original:** `WI_ArcaneWisdom_G1`
3. **Nome apresentado no cliente:** Lumiel's Wisdom I
4. **Descrição original:** For [%e1.BoostSkillCost.RemainTime], you can use skills with only [%e1.BoostSkillCost.BonusRate]%% of the required MP. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCost.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=595`)
13. **Motion time:** motion=Buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostSkillCost(r1=0, r2=50, r17=)
19. **Duração dos efeitos:** e1: 15000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_arcane.Wisdom.fire
24. **Animações e efeitos sonoros:** motion=Buff; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1556"`); `skill_tree.xml` (`skillId="1556"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCost conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1557] Flame Harpoon I (`WI_BurningSoul_G1`)

1. **Skill ID:** `1557`
2. **Nome original:** `WI_BurningSoul_G1`
3. **Nome apresentado no cliente:** Flame Harpoon I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 14 (WIZARD, race=ALL, auto=False, stigma=False), Lv 15 (WIZARD, race=ALL, auto=False, stigma=False), Lv 16 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 19 (WIZARD, race=ALL, auto=False, stigma=False), Lv 20 (WIZARD, race=ALL, auto=False, stigma=False), Lv 21 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `6000 ms` (`delay_id=597`)
13. **Motion time:** motion=MaPointfire (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 88 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=350 delta=9 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_firebolt.firebolt.cast; fire_fx=FC_wi_firebolt.firebolt.fire; hit_fx=FC_wi_firebolt.firebolt.hit_burningsoul; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv3
24. **Animações e efeitos sonoros:** motion=MaPointfire; voice=b_attack_fire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1557"`); `skill_tree.xml` (`skillId="1557"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=6000ms, MP 88 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1558] Flame Harpoon II (`WI_BurningSoul_G2`)

1. **Skill ID:** `1558`
2. **Nome original:** `WI_BurningSoul_G2`
3. **Nome apresentado no cliente:** Flame Harpoon II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `6000 ms` (`delay_id=597`)
13. **Motion time:** motion=MaPointfire (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 118 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=509 delta=17 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_firebolt.firebolt.cast; fire_fx=FC_wi_firebolt.firebolt.fire; hit_fx=FC_wi_firebolt.firebolt.hit_burningsoul; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv3
24. **Animações e efeitos sonoros:** motion=MaPointfire; voice=b_attack_fire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1558"`); `skill_tree.xml` (`skillId="1558"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=6000ms, MP 118 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1559] Flame Harpoon III (`WI_BurningSoul_G3`)

1. **Skill ID:** `1559`
2. **Nome original:** `WI_BurningSoul_G3`
3. **Nome apresentado no cliente:** Flame Harpoon III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `6000 ms` (`delay_id=597`)
13. **Motion time:** motion=MaPointfire (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 164 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=709 delta=16 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_firebolt.firebolt.cast; fire_fx=FC_wi_firebolt.firebolt.fire; hit_fx=FC_wi_firebolt.firebolt.hit_burningsoul; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv3
24. **Animações e efeitos sonoros:** motion=MaPointfire; voice=b_attack_fire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1559"`); `skill_tree.xml` (`skillId="1559"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=6000ms, MP 164 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1560] Curse of Weakness I (`WI_CounterMagic_G1`)

1. **Skill ID:** `1560`
2. **Nome original:** `WI_CounterMagic_G1`
3. **Nome apresentado no cliente:** Curse of Weakness I
4. **Descrição original:** Curses a target within [%First_Target_Valid_Distance]m. For [%e1.MagicCounterATK.RemainTime], each time they use magical skills, they take magic damage equal to [%e1.MagicCounterATK.Damage]%% of their Max HP. This damage will not exceed [%e1.MagicCounterATK.MaxDamage]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=MagicCounterATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=598`)
13. **Motion time:** motion=debuff (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 103 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 MagicCounterATK(r1=0, r2=5, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_CounterMagic.G1.cast; fire_fx=FC_WI_CounterMagic.G1.fire; hit_fx=FC_WI_CounterMagic.G1.hit
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1560"`); `skill_tree.xml` (`skillId="1560"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MagicCounterAtkEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MagicCounterATK conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 103 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1561] Curse of Weakness II (`WI_CounterMagic_G2`)

1. **Skill ID:** `1561`
2. **Nome original:** `WI_CounterMagic_G2`
3. **Nome apresentado no cliente:** Curse of Weakness II
4. **Descrição original:** Curses a target within [%First_Target_Valid_Distance]m. For [%e1.MagicCounterATK.RemainTime], each time they use magical skills, they take magic damage equal to [%e1.MagicCounterATK.Damage]%% of their Max HP. This damage will not exceed [%e1.MagicCounterATK.MaxDamage]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=MagicCounterATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=598`)
13. **Motion time:** motion=debuff (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 148 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 MagicCounterATK(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_CounterMagic.G1.cast; fire_fx=FC_WI_CounterMagic.G1.fire; hit_fx=FC_WI_CounterMagic.G1.hit
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1561"`); `skill_tree.xml` (`skillId="1561"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MagicCounterAtkEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MagicCounterATK conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 148 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1564] Robe of Flame I (`WI_FlameSeal_G1`)

1. **Skill ID:** `1564`
2. **Nome original:** `WI_FlameSeal_G1`
3. **Nome apresentado no cliente:** Robe of Flame I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 23 (WIZARD, race=ALL, auto=False, stigma=False), Lv 24 (WIZARD, race=ALL, auto=False, stigma=False), Lv 25 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 102 (+5/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.FlameArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1564"`); `skill_tree.xml` (`skillId="1564"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 102 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1565] Robe of Flame II (`WI_FlameSeal_G2`)

1. **Skill ID:** `1565`
2. **Nome original:** `WI_FlameSeal_G2`
3. **Nome apresentado no cliente:** Robe of Flame II
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 169 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.FlameArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1565"`); `skill_tree.xml` (`skillId="1565"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 169 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1566] Robe of Cold I (`WI_FrozenSeal_G1`)

1. **Skill ID:** `1566`
2. **Nome original:** `WI_FrozenSeal_G1`
3. **Nome apresentado no cliente:** Robe of Cold I
4. **Descrição original:** For [%e1.Reflector.RemainTime], each time an enemy within [%e1.Reflector.MaxRange]m attacks you, you reflect [%e1.Reflector.FixedDamage] damage to the enemy and slow down its movement speed for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 157 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:20)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=WI_FrozenSeal_G1_Proc)
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.frozenArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1566"`); `skill_tree.xml` (`skillId="1566"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 157 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e1 Reflector effectid: 153 -> 155
30. **Correções realizadas:** e1 Reflector effectid: 153 -> 155
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [1567] Inferno I (`WI_HellFire_G1`)

1. **Skill ID:** `1567`
2. **Nome original:** `WI_HellFire_G1`
3. **Nome apresentado no cliente:** Inferno I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 34 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=601`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 433 (+8/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1524 delta=37 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_hellfire.G1.cast; fire_fx=FC_wi_hellfire.G1.Fire; hit_fx=FC_wi_hellfire.G1.hit; status_fx=sts_stun.stun.status; pre_fx=skill_wi_hellfire.hellfire.pre
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1567"`); `skill_tree.xml` (`skillId="1567"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=4000ms, cd=60000ms, MP 433 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1568] Freezing Wind I (`WI_HydroImpact_G1`)

1. **Skill ID:** `1568`
2. **Nome original:** `WI_HydroImpact_G1`
3. **Nome apresentado no cliente:** Freezing Wind I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 26 (WIZARD, race=ALL, auto=False, stigma=False), Lv 27 (WIZARD, race=ALL, auto=False, stigma=False), Lv 28 (WIZARD, race=ALL, auto=False, stigma=False), Lv 29 (WIZARD, race=ALL, auto=False, stigma=False), Lv 30 (WIZARD, race=ALL, auto=False, stigma=False), Lv 31 (WIZARD, race=ALL, auto=False, stigma=False), Lv 32 (WIZARD, race=ALL, auto=False, stigma=False), Lv 33 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `2000 ms` (`delay_id=602`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=50); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 177 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=412 delta=14 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_F_WI_IceLance.G1.cast; fire_fx=FC_F_WI_IceLance.G1.fire; hit_fx=FC_F_WI_IceLance.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1568"`); `skill_tree.xml` (`skillId="1568"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=2000ms, MP 177 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1569] Freezing Wind II (`WI_HydroImpact_G2`)

1. **Skill ID:** `1569`
2. **Nome original:** `WI_HydroImpact_G2`
3. **Nome apresentado no cliente:** Freezing Wind II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `2000 ms` (`delay_id=602`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=50); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 238 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=573 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_F_WI_IceLance.G1.cast; fire_fx=FC_F_WI_IceLance.G1.fire; hit_fx=FC_F_WI_IceLance.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1569"`); `skill_tree.xml` (`skillId="1569"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=2000ms, MP 238 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1570] Flame Fusion I (`WI_MeltDown_G1`)

1. **Skill ID:** `1570`
2. **Nome original:** `WI_MeltDown_G1`
3. **Nome apresentado no cliente:** Flame Fusion I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Statdown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 35 (WIZARD, race=ALL, auto=False, stigma=False), Lv 36 (WIZARD, race=ALL, auto=False, stigma=False), Lv 37 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `10000 ms` (`delay_id=603`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 116 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=314 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Statdown(ElementalDefendFire:120)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.fire_lv3; hit_fx=FC_WI_MagmaBlazing.G1.hit; pre_fx=FC_WI_MagmaBlazing.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1570"`); `skill_tree.xml` (`skillId="1570"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Statdown conforme cliente 5.0 (cast=800ms, cd=10000ms, MP 116 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 10000 -> 20000
30. **Correções realizadas:** duration2: 10000 -> 20000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1571] Boon of Clairvoyance I (`WI_MindsEye_G1`)

1. **Skill ID:** `1571`
2. **Nome original:** `WI_MindsEye_G1`
3. **Nome apresentado no cliente:** Boon of Clairvoyance I
4. **Descrição original:** For [%e1.Search.RemainTime], you can see through basic stealth.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Search.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=604`)
13. **Motion time:** motion=buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 90 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Search(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_Mindeye.G1.fire
24. **Animações e efeitos sonoros:** motion=buff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1571"`); `skill_tree.xml` (`skillId="1571"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SearchEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Search conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 90 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1572] Soul Absorption I (`WI_SoulEater_G1`)

1. **Skill ID:** `1572`
2. **Nome original:** `WI_SoulEater_G1`
3. **Nome apresentado no cliente:** Soul Absorption I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you, and absorbs MP equal to [%e1.SpellATKDrain_Instant.MPHeal]%% of the inflicted damage.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 38 (WIZARD, race=ALL, auto=False, stigma=False), Lv 39 (WIZARD, race=ALL, auto=False, stigma=False), Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=605`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** HP_RATIO 10 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=573 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_water_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.water_lv3; hit_fx=FC_WI_SoulEater.G1.hit
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_swater_a; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1572"`); `skill_tree.xml` (`skillId="1572"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, HP_RATIO 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1573] Flaming Meteor I (`WI_Meteor_G1`)

1. **Skill ID:** `1573`
2. **Nome original:** `WI_Meteor_G1`
3. **Nome apresentado no cliente:** Flaming Meteor I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to enemies around 5m from a point within [%First_Target_Valid_Distance]m of you, and also has a chance to stun them for [%e2.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 41 (WIZARD, race=ALL, auto=False, stigma=False), Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=606`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 203 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=491 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.fire_lv3; hit_fx=FC_WI_Meteor.G1.hit; pre_fx=skill_wi_meteor.meteor.pre
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_fire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1573"`); `skill_tree.xml` (`skillId="1573"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 203 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1574] Robe of Earth I (`WI_WizardrySeal_G1`)

1. **Skill ID:** `1574`
2. **Nome original:** `WI_WizardrySeal_G1`
3. **Nome apresentado no cliente:** Robe of Earth I
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e3.StatUp.StatName] by [%e3.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 87 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(mpRegen:21); e2 StatUp(ElementalDefendFire:20); e3 StatUp(ElementalDefendWater:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms; e3: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1_2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.WizardryArmor.fire; hit_fx=aura_dexup.dexup.status1
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1574"`); `skill_tree.xml` (`skillId="1574"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 87 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1575] Robe of Earth II (`WI_WizardrySeal_G2`)

1. **Skill ID:** `1575`
2. **Nome original:** `WI_WizardrySeal_G2`
3. **Nome apresentado no cliente:** Robe of Earth II
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e3.StatUp.StatName] by [%e3.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 25 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 118 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(mpRegen:33); e2 StatUp(ElementalDefendFire:25); e3 StatUp(ElementalDefendWater:25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms; e3: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1_2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.WizardryArmor.fire; hit_fx=aura_dexup.dexup.status1
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1575"`); `skill_tree.xml` (`skillId="1575"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 118 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1576] Robe of Earth III (`WI_WizardrySeal_G3`)

1. **Skill ID:** `1576`
2. **Nome original:** `WI_WizardrySeal_G3`
3. **Nome apresentado no cliente:** Robe of Earth III
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e3.StatUp.StatName] by [%e3.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 37 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 163 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(mpRegen:45); e2 StatUp(ElementalDefendFire:30); e3 StatUp(ElementalDefendWater:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms; e3: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1_2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.WizardryArmor.fire; hit_fx=aura_dexup.dexup.status1
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1576"`); `skill_tree.xml` (`skillId="1576"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 163 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1578] Boost Magical Attack II (`P_StatBoostMagiclOffense_G2`)

1. **Skill ID:** `1578`
2. **Nome original:** `P_StatBoostMagiclOffense_G2`
3. **Nome apresentado no cliente:** Boost Magical Attack II
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 41 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=354`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1578"`); `skill_tree.xml` (`skillId="1578"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1579] Boost Maximum MP II (`P_StatBoostMaxMP_G2`)

1. **Skill ID:** `1579`
2. **Nome original:** `P_StatBoostMaxMP_G2`
3. **Nome apresentado no cliente:** Boost Maximum MP II
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=355`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxMp:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1579"`); `skill_tree.xml` (`skillId="1579"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1580] Advanced Spellbook Training IV (`P_EQUIP_Book_G4`)

1. **Skill ID:** `1580`
2. **Nome original:** `P_EQUIP_Book_G4`
3. **Nome apresentado no cliente:** Advanced Spellbook Training IV
4. **Descrição original:** Allows you to use spellbooks skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 50 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=593`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=8, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1580"`); `skill_tree.xml` (`skillId="1580"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1581] Lightburst I (`WI_DivineStalker_G1`)

1. **Skill ID:** `1581`
2. **Nome original:** `WI_DivineStalker_G1`
3. **Nome apresentado no cliente:** Lightburst I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Asmodian or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=608`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=80); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1855 delta=40 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_DivineStalker.G1.cast; fire_fx=FC_WI_DivineStalker.G1.fire; hit_fx=FC_WI_DivineStalker.G1.hit; ammo_fx=FC_WI_DivineStalker.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1581"`); `skill_tree.xml` (`skillId="1581"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1582] Shadowburst I (`WI_AbysalStalker_G1`)

1. **Skill ID:** `1582`
2. **Nome original:** `WI_AbysalStalker_G1`
3. **Nome apresentado no cliente:** Shadowburst I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Elyos or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=608`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=80); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1855 delta=40 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AbysalStalker.G1.cast; fire_fx=FC_WI_AbysalStalker.G1.fire; hit_fx=FC_WI_AbysalStalker.G1.hit; ammo_fx=FC_WI_AbysalStalker.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1582"`); `skill_tree.xml` (`skillId="1582"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1583] Inferno II (`WI_HellFire_G2`)

1. **Skill ID:** `1583`
2. **Nome original:** `WI_HellFire_G2`
3. **Nome apresentado no cliente:** Inferno II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 42 (WIZARD, race=ALL, auto=False, stigma=False), Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=601`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 555 (+8/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1982 delta=38 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_hellfire.G1.cast; fire_fx=FC_wi_hellfire.G1.Fire; hit_fx=FC_wi_hellfire.G1.hit; status_fx=sts_stun.stun.status; pre_fx=skill_wi_hellfire.hellfire.pre
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1583"`); `skill_tree.xml` (`skillId="1583"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=4000ms, cd=60000ms, MP 555 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1584] Frost I (`WI_Light_FrozenCore_G1`)

1. **Skill ID:** `1584`
2. **Nome original:** `WI_Light_FrozenCore_G1`
3. **Nome apresentado no cliente:** Frost I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m and decreases its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 43 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 44 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 45 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 46 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 47 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 48 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 49 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 50 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=611`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 193 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=642 delta=12 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_WI_FrozenCore.FrozenCore.fire; hit_fx=FC_WI_FrozenCore_G1.G1.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_swater_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1584"`); `skill_tree.xml` (`skillId="1584"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 193 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1585] Frostbite I (`WI_Dark_FrozenCore_G1`)

1. **Skill ID:** `1585`
2. **Nome original:** `WI_Dark_FrozenCore_G1`
3. **Nome apresentado no cliente:** Frostbite I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m and decreases its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 43 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 44 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 45 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 46 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 47 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 48 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 49 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 50 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=611`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 194 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=642 delta=12 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_WI_FrozenCore.FrozenCore.fire; hit_fx=FC_WI_FrozenCore_G1.G1.hit; interval_hit_fx=FC_WI_FrozenCore_G1.G1.interval
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_swater_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1585"`); `skill_tree.xml` (`skillId="1585"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 194 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1586] Robe of Cold II (`WI_FrozenSeal_G2`)

1. **Skill ID:** `1586`
2. **Nome original:** `WI_FrozenSeal_G2`
3. **Nome apresentado no cliente:** Robe of Cold II
4. **Descrição original:** For [%e1.Reflector.RemainTime], each time an enemy within [%e1.Reflector.MaxRange]m attacks you, you reflect [%e1.Reflector.FixedDamage] damage to the enemy and slow down its movement speed for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 43 (WIZARD, race=ALL, auto=False, stigma=False), Lv 44 (WIZARD, race=ALL, auto=False, stigma=False), Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 206 (+4/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:40)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=WI_FrozenSeal_G2_Proc)
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.frozenArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1586"`); `skill_tree.xml` (`skillId="1586"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 206 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e1 Reflector effectid: 153 -> 155
30. **Correções realizadas:** e1 Reflector effectid: 153 -> 155
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1587] Boon of Strength I (`WI_Light_icyVeins_G1`)

1. **Skill ID:** `1587`
2. **Nome original:** `WI_Light_icyVeins_G1`
3. **Nome apresentado no cliente:** Boon of Strength I
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=612`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 201 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:500, MagicalHitAccuracy:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 15000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IcyVeins.G1.fire_light
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1587"`); `skill_tree.xml` (`skillId="1587"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 201 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1588] Boon of Quickness I (`WI_Dark_icyVeins_G1`)

1. **Skill ID:** `1588`
2. **Nome original:** `WI_Dark_icyVeins_G1`
3. **Nome apresentado no cliente:** Boon of Quickness I
4. **Descrição original:** Reduces the casting time of all your magic skills by [%e1.BoostSkillCastingTime.CastingBonus]%% for [%e1.BoostSkillCastingTime.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=612`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 201 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 15000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IcyVeins.G1.fire_dark
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1588"`); `skill_tree.xml` (`skillId="1588"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 201 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1590] Robe of Flame III (`WI_FlameSeal_G3`)

1. **Skill ID:** `1590`
2. **Nome original:** `WI_FlameSeal_G3`
3. **Nome apresentado no cliente:** Robe of Flame III
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False), Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 216 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.FlameArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1590"`); `skill_tree.xml` (`skillId="1590"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 216 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1591] Aetheric Spell IV (`MA_CeletialOdd_G4`)

1. **Skill ID:** `1591`
2. **Nome original:** `MA_CeletialOdd_G4`
3. **Nome apresentado no cliente:** Aetheric Spell IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 47 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 48 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 49 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 50 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 51 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 52 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 53 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 54 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=545`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2227 delta=37 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1591"`); `skill_tree.xml` (`skillId="1591"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1592] Pandaemonium Focus IV (`MA_PandemoniumFocus_G4`)

1. **Skill ID:** `1592`
2. **Nome original:** `MA_PandemoniumFocus_G4`
3. **Nome apresentado no cliente:** Pandaemonium Focus IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 46 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 47 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 48 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 49 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 50 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 51 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 52 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 53 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 54 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=546`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2227 delta=37 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1592"`); `skill_tree.xml` (`skillId="1592"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1593] Flame Fusion II (`WI_MeltDown_G2`)

1. **Skill ID:** `1593`
2. **Nome original:** `WI_MeltDown_G2`
3. **Nome apresentado no cliente:** Flame Fusion II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Statdown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 46 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `10000 ms` (`delay_id=603`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 149 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=406 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Statdown(ElementalDefendFire:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.fire_lv3; hit_fx=FC_WI_MagmaBlazing.G1.hit; pre_fx=FC_WI_MagmaBlazing.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1593"`); `skill_tree.xml` (`skillId="1593"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Statdown conforme cliente 5.0 (cast=800ms, cd=10000ms, MP 149 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** duration2: 10000 -> 20000
30. **Correções realizadas:** duration2: 10000 -> 20000
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1594] Cometfall I (`WI_Napalm_G1`)

1. **Skill ID:** `1594`
2. **Nome original:** `WI_Napalm_G1`
3. **Nome apresentado no cliente:** Cometfall I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage on a ground target within [%First_Target_Valid_Distance]m and to up to 5 enemies within a 10m radius of the target.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 47 (WIZARD, race=ALL, auto=False, stigma=False), Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `15000 ms` (`delay_id=613`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 519 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=702 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_F_WI_GroundBurst.G1.cast; fire_fx=FC_F_WI_GroundBurst.G1.fire; hit_fx=FC_F_WI_GroundBurst.G1.hit; ammo_fx=FC_F_WI_GroundBurst.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_sfire_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1594"`); `skill_tree.xml` (`skillId="1594"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=15000ms, MP 519 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** value: 399 -> 519; delta: 5 -> 7
30. **Correções realizadas:** value: 399 -> 519; delta: 5 -> 7
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1595] Flame Harpoon IV (`WI_BurningSoul_G4`)

1. **Skill ID:** `1595`
2. **Nome original:** `WI_BurningSoul_G4`
3. **Nome apresentado no cliente:** Flame Harpoon IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (WIZARD, race=ALL, auto=False, stigma=False), Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `6000 ms` (`delay_id=597`)
13. **Motion time:** motion=MaPointfire (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 215 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=891 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_firebolt.firebolt.cast; fire_fx=FC_wi_firebolt.firebolt.fire; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv3
24. **Animações e efeitos sonoros:** motion=MaPointfire; voice=b_attack_fire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1595"`); `skill_tree.xml` (`skillId="1595"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=6000ms, MP 215 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1596] Robe of Earth IV (`WI_WizardrySeal_G4`)

1. **Skill ID:** `1596`
2. **Nome original:** `WI_WizardrySeal_G4`
3. **Nome apresentado no cliente:** Robe of Earth IV
4. **Descrição original:** Increases your [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e2.StatUp.StatName] by [%e2.StatUp.Value], and [%e3.StatUp.StatName] by [%e3.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 48 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 214 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(mpRegen:56); e2 StatUp(ElementalDefendFire:35); e3 StatUp(ElementalDefendWater:35)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms; e3: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1_2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.WizardryArmor.fire; hit_fx=aura_dexup.dexup.status1
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1596"`); `skill_tree.xml` (`skillId="1596"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 214 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1597] Barrier of Severance I (`WI_iceBarrier_G1`)

1. **Skill ID:** `1597`
2. **Nome original:** `WI_iceBarrier_G1`
3. **Nome apresentado no cliente:** Barrier of Severance I
4. **Descrição original:** Creates a shield that blocks [%e1.Shield.CoverValue] damage for [%e1.Shield.RemainTime] each time the caster receives [%e1.Shield.Condition]. The caster is stunned. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=BuffStun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=614`)
13. **Motion time:** motion=elsummon2 (instant=True, speed=135); min=0.6333333s / max=0.6333333s / anim=1.3333333s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 214 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:20000)
18. **Efeitos secundários:** e2 BuffStun(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 8000ms; e2: 8000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_icebarrier.G1.cast; fire_fx=FC_wi_icebarrier.G1.fire; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=elsummon2; voice=b_buff_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1597"`); `skill_tree.xml` (`skillId="1597"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BuffStunEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=BuffStun conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 214 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1598] Freezing Wind III (`WI_HydroImpact_G3`)

1. **Skill ID:** `1598`
2. **Nome original:** `WI_HydroImpact_G3`
3. **Nome apresentado no cliente:** Freezing Wind III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 49 (WIZARD, race=ALL, auto=False, stigma=False), Lv 50 (WIZARD, race=ALL, auto=False, stigma=False), Lv 51 (WIZARD, race=ALL, auto=False, stigma=False), Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `2000 ms` (`delay_id=602`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=50); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 316 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=729 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_F_WI_IceLance.G1.cast; fire_fx=FC_F_WI_IceLance.G1.fire; hit_fx=FC_F_WI_IceLance.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1598"`); `skill_tree.xml` (`skillId="1598"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=2000ms, MP 316 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1599] Ice Sheet III (`WI_Light_FrostPillar_G3`)

1. **Skill ID:** `1599`
2. **Nome original:** `WI_Light_FrostPillar_G3`
3. **Nome apresentado no cliente:** Ice Sheet III
4. **Descrição original:** Deals magical water damage to up to 6 enemies within a selected area of effect and reduces their movement speeds for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 276 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1599"`); `skill_tree.xml` (`skillId="1599"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 276 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1600] Ice Sheet III (`WI_Dark_FrostPillar_G3`)

1. **Skill ID:** `1600`
2. **Nome original:** `WI_Dark_FrostPillar_G3`
3. **Nome apresentado no cliente:** Ice Sheet III
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 276 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1600"`); `skill_tree.xml` (`skillId="1600"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 276 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1743] Advanced Orb Training II (`P_EQUIP_Orb_G2`)

1. **Skill ID:** `1743`
2. **Nome original:** `P_EQUIP_Orb_G2`
3. **Nome apresentado no cliente:** Advanced Orb Training II
4. **Descrição original:** Allows you to use orbs skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 25 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=642`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1743"`); `skill_tree.xml` (`skillId="1743"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1745] Advanced Orb Training III (`P_EQUIP_Orb_G3`)

1. **Skill ID:** `1745`
2. **Nome original:** `P_EQUIP_Orb_G3`
3. **Nome apresentado no cliente:** Advanced Orb Training III
4. **Descrição original:** Allows you to use orbs skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=644`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1745"`); `skill_tree.xml` (`skillId="1745"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [1777] Advanced Orb Training IV (`P_EQUIP_Orb_G4`)

1. **Skill ID:** `1777`
2. **Nome original:** `P_EQUIP_Orb_G4`
3. **Nome apresentado no cliente:** Advanced Orb Training IV
4. **Descrição original:** Allows you to use orbs skilfully.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 50 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=644`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 Wpn_Mastery(r1=0, r2=44, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="1777"`); `skill_tree.xml` (`skillId="1777"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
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
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [2184] Illusion Storm II (`WI_IllusionStorm_G2`)

1. **Skill ID:** `2184`
2. **Nome original:** `WI_IllusionStorm_G2`
3. **Nome apresentado no cliente:** Illusion Storm II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 targets within a 10m radius. Targets are stunned for [%e2.Stun.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=558`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 564 (+14/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=493 delta=13 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IllusionStorm.G1.fire; hit_fx=FC_WI_IllusionStorm.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2184"`); `skill_tree.xml` (`skillId="2184"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 564 (+14/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2186] Summon Rock II (`WI_RockFall_G2`)

1. **Skill ID:** `2186`
2. **Nome original:** `WI_RockFall_G2`
3. **Nome apresentado no cliente:** Summon Rock II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within a [%First_Target_Valid_Distance]m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=561`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 423 (+10/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=740 delta=19 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_RockFall.G1.fire; hit_fx=FC_WI_RockFall.G1.hit; pre_fx=FC_WI_RockFall.G1.Pre
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2186"`); `skill_tree.xml` (`skillId="2186"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 423 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2188] Illusion Storm III (`WI_IllusionStorm_G3`)

1. **Skill ID:** `2188`
2. **Nome original:** `WI_IllusionStorm_G3`
3. **Nome apresentado no cliente:** Illusion Storm III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 targets within a 10m radius. Targets are stunned for [%e2.Stun.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=558`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 601 (+15/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=528 delta=13 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IllusionStorm.G1.fire; hit_fx=FC_WI_IllusionStorm.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2188"`); `skill_tree.xml` (`skillId="2188"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 601 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2190] Summon Rock III (`WI_RockFall_G3`)

1. **Skill ID:** `2190`
2. **Nome original:** `WI_RockFall_G3`
3. **Nome apresentado no cliente:** Summon Rock III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within a [%First_Target_Valid_Distance]m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=561`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 451 (+11/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=793 delta=19 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_RockFall.G1.fire; hit_fx=FC_WI_RockFall.G1.hit; pre_fx=FC_WI_RockFall.G1.Pre
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2190"`); `skill_tree.xml` (`skillId="2190"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 451 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2192] Ice Harpoon II (`WI_Stigma_IceLance_G2`)

1. **Skill ID:** `2192`
2. **Nome original:** `WI_Stigma_IceLance_G2`
3. **Nome apresentado no cliente:** Ice Harpoon II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2500 ms`
12. **Cooldown:** `6000 ms` (`delay_id=591`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 315 (+8/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1223 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_IceLance.G1.cast; fire_fx=FC_WI_IceLance.G1.fire; hit_fx=FC_WI_IceLance.G1.hit; ammo_fx=FC_WI_IceLance.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2192"`); `skill_tree.xml` (`skillId="2192"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2500ms, cd=6000ms, MP 315 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2193] Lightburst II (`WI_DivineStalker_G2`)

1. **Skill ID:** `2193`
2. **Nome original:** `WI_DivineStalker_G2`
3. **Nome apresentado no cliente:** Lightburst II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Asmodian or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 52 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=608`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=80); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2351 delta=59 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_DivineStalker.G1.cast; fire_fx=FC_WI_DivineStalker.G1.fire; hit_fx=FC_WI_DivineStalker.G1.hit; ammo_fx=FC_WI_DivineStalker.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2193"`); `skill_tree.xml` (`skillId="2193"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2194] Shadowburst II (`WI_AbysalStalker_G2`)

1. **Skill ID:** `2194`
2. **Nome original:** `WI_AbysalStalker_G2`
3. **Nome apresentado no cliente:** Shadowburst II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Elyos or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 52 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=608`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=80); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2351 delta=59 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AbysalStalker.G1.cast; fire_fx=FC_WI_AbysalStalker.G1.fire; hit_fx=FC_WI_AbysalStalker.G1.hit; ammo_fx=FC_WI_AbysalStalker.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2194"`); `skill_tree.xml` (`skillId="2194"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2195] Flaming Meteor II (`WI_Meteor_G2`)

1. **Skill ID:** `2195`
2. **Nome original:** `WI_Meteor_G2`
3. **Nome apresentado no cliente:** Flaming Meteor II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to enemies around 5m from a point within [%First_Target_Valid_Distance]m of you, and also has a chance to stun them for [%e2.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=606`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 263 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=613 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.fire_lv3; hit_fx=FC_WI_Meteor.G1.hit; pre_fx=skill_wi_meteor.meteor.pre
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_fire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2195"`); `skill_tree.xml` (`skillId="2195"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 263 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2196] Curse of Weakness III (`WI_CounterMagic_G3`)

1. **Skill ID:** `2196`
2. **Nome original:** `WI_CounterMagic_G3`
3. **Nome apresentado no cliente:** Curse of Weakness III
4. **Descrição original:** Curses a target within [%First_Target_Valid_Distance]m. For [%e1.MagicCounterATK.RemainTime], each time they use magical skills, they take magic damage equal to [%e1.MagicCounterATK.Damage]%% of their Max HP. This damage will not exceed [%e1.MagicCounterATK.MaxDamage]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=MagicCounterATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=598`)
13. **Motion time:** motion=debuff (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 190 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 MagicCounterATK(r1=0, r2=12, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_CounterMagic.G1.cast; fire_fx=FC_WI_CounterMagic.G1.fire; hit_fx=FC_WI_CounterMagic.G1.hit
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2196"`); `skill_tree.xml` (`skillId="2196"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MagicCounterAtkEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MagicCounterATK conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 190 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2197] Frozen Shock V (`MA_FrozenShock_G5`)

1. **Skill ID:** `2197`
2. **Nome original:** `MA_FrozenShock_G5`
3. **Nome apresentado no cliente:** Frozen Shock V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m; the target receives the status [%e1.SpellATK_Instant.AddEffect]. Chain Skill Level 2 Ice Chain, Frost – Frozen Shock
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainB_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=115`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 237 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=489 delta=11 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainB_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.water_lv3; hit_fx=skill_frozenshock.frozenshock.hit_lv2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2197"`); `skill_tree.xml` (`skillId="2197"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 237 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2199] Flame Spray II (`WI_FlameStrike_G2`)

1. **Skill ID:** `2199`
2. **Nome original:** `WI_FlameStrike_G2`
3. **Nome apresentado no cliente:** Flame Spray II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3500 ms`
12. **Cooldown:** `30000 ms` (`delay_id=564`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 948 (+24/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2797 delta=67 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=70%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_FlameStrike.G1.cast; fire_fx=FC_WI_FlameStrike.G1.fire; hit_fx=FC_WI_FlameStrike.G1.hit; pre_fx=FC_WI_FlameStrike.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2199"`); `skill_tree.xml` (`skillId="2199"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=3500ms, cd=30000ms, MP 948 (+24/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2200] Delayed Blast IV (`WI_DelayedExplosion_G4`)

1. **Skill ID:** `2200`
2. **Nome original:** `WI_DelayedExplosion_G4`
3. **Nome apresentado no cliente:** Delayed Blast IV
4. **Descrição original:** Inflicts [%e1.DelayedSpellATK_Instant.Damage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, after a delay of [%e1.DelayedSpellATK_Instant.DelayedTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=112`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 180 (+4/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=716 delta=16 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv3; hit_fx=FC_WI_delayedexplosion.G1.hit; interval_hit_fx=skill_delayburst.delayburst.inteval_lv1
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2200"`); `skill_tree.xml` (`skillId="2200"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=30000ms, MP 180 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2201] Inferno III (`WI_HellFire_G3`)

1. **Skill ID:** `2201`
2. **Nome original:** `WI_HellFire_G3`
3. **Nome apresentado no cliente:** Inferno III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=601`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 720 (+16/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2507 delta=56 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_hellfire.G1.cast; fire_fx=FC_wi_hellfire.G1.Fire; hit_fx=FC_wi_hellfire.G1.hit; status_fx=sts_stun.stun.status; pre_fx=skill_wi_hellfire.hellfire.pre
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2201"`); `skill_tree.xml` (`skillId="2201"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=4000ms, cd=60000ms, MP 720 (+16/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; pvp_duration: 80 -> removed; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; pvp_duration: 80 -> removed; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2202] Frost II (`WI_Light_FrozenCore_G2`)

1. **Skill ID:** `2202`
2. **Nome original:** `WI_Light_FrozenCore_G2`
3. **Nome apresentado no cliente:** Frost II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m and decreases its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 54 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 55 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 56 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 57 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 58 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 59 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 60 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 61 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 62 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=611`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 253 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=824 delta=18 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_WI_FrozenCore.FrozenCore.fire; hit_fx=FC_WI_FrozenCore_G1.G1.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_swater_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2202"`); `skill_tree.xml` (`skillId="2202"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 253 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2203] Frostbite II (`WI_Dark_FrozenCore_G2`)

1. **Skill ID:** `2203`
2. **Nome original:** `WI_Dark_FrozenCore_G2`
3. **Nome apresentado no cliente:** Frostbite II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m and decreases its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 54 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 55 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 56 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 57 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 58 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 59 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 60 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 61 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 62 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=611`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 253 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=824 delta=18 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_WI_FrozenCore.FrozenCore.fire; hit_fx=FC_WI_FrozenCore_G1.G1.hit; interval_hit_fx=FC_WI_FrozenCore_G1.G1.interval
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_swater_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2203"`); `skill_tree.xml` (`skillId="2203"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 253 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2205] Illusion Storm IV (`WI_IllusionStorm_G4`)

1. **Skill ID:** `2205`
2. **Nome original:** `WI_IllusionStorm_G4`
3. **Nome apresentado no cliente:** Illusion Storm IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 targets within a 10m radius. Targets are stunned for [%e2.Stun.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=558`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 654 (+15/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=573 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IllusionStorm.G1.fire; hit_fx=FC_WI_IllusionStorm.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2205"`); `skill_tree.xml` (`skillId="2205"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 654 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2207] Summon Rock IV (`WI_RockFall_G4`)

1. **Skill ID:** `2207`
2. **Nome original:** `WI_RockFall_G4`
3. **Nome apresentado no cliente:** Summon Rock IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within a [%First_Target_Valid_Distance]m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=561`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 491 (+11/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=859 delta=19 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_RockFall.G1.fire; hit_fx=FC_WI_RockFall.G1.hit; pre_fx=FC_WI_RockFall.G1.Pre
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2207"`); `skill_tree.xml` (`skillId="2207"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 491 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2209] Aether Flame III (`WI_FireShooter_G3`)

1. **Skill ID:** `2209`
2. **Nome original:** `WI_FireShooter_G3`
3. **Nome apresentado no cliente:** Aether Flame III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target immobilized in mid-air and within [%First_Target_Valid_Distance]m of you.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: OpenAerial
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=574`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 200 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=587 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=skill_fireshooter.FireShooter.fire; hit_fx=FC_wi_FireShooter.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_sfire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2209"`); `skill_tree.xml` (`skillId="2209"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=500ms, MP 200 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2210] Robe of Cold III (`WI_FrozenSeal_G3`)

1. **Skill ID:** `2210`
2. **Nome original:** `WI_FrozenSeal_G3`
3. **Nome apresentado no cliente:** Robe of Cold III
4. **Descrição original:** For [%e1.Reflector.RemainTime], each time an enemy within [%e1.Reflector.MaxRange]m attacks you, you reflect [%e1.Reflector.FixedDamage] damage to the enemy and slow down its movement speed for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 267 (+5/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:60)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=WI_FrozenSeal_G3_Proc)
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.frozenArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2210"`); `skill_tree.xml` (`skillId="2210"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 267 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e1 Reflector effectid: 153 -> 155
30. **Correções realizadas:** e1 Reflector effectid: 153 -> 155
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2211] Ice Sheet IV (`WI_Light_FrostPillar_G4`)

1. **Skill ID:** `2211`
2. **Nome original:** `WI_Light_FrostPillar_G4`
3. **Nome apresentado no cliente:** Ice Sheet IV
4. **Descrição original:** Deals magical water damage to up to 6 enemies within a selected area of effect and reduces their movement speeds for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 317 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2211"`); `skill_tree.xml` (`skillId="2211"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 317 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2212] Ice Sheet IV (`WI_Dark_FrostPillar_G4`)

1. **Skill ID:** `2212`
2. **Nome original:** `WI_Dark_FrostPillar_G4`
3. **Nome apresentado no cliente:** Ice Sheet IV
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 317 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2212"`); `skill_tree.xml` (`skillId="2212"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 317 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2213] Wind Cut Down V (`WI_WindCutter_G5`)

1. **Skill ID:** `2213`
2. **Nome original:** `WI_WindCutter_G5`
3. **Nome apresentado no cliente:** Wind Cut Down V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `16000 ms` (`delay_id=557`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 334 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=954 delta=18 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendAll:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_WindCutter.G1.cast; fire_fx=FC_WI_WindCutter.G1.fire; hit_fx=FC_WI_WindCutter.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int; pre_fx=FC_WI_WindCutter.G1.pre
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_water_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2213"`); `skill_tree.xml` (`skillId="2213"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=800ms, cd=16000ms, MP 334 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=80)
30. **Correções realizadas:** e2: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s, basiclvl=80)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2289] Stamina Absorption I (`WI_VitalityDrain_G1`)

1. **Skill ID:** `2289`
2. **Nome original:** `WI_VitalityDrain_G1`
3. **Nome apresentado no cliente:** Stamina Absorption I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage dealt as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% as MP.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 11 (WIZARD, race=ALL, auto=False, stigma=False), Lv 12 (WIZARD, race=ALL, auto=False, stigma=False), Lv 13 (WIZARD, race=ALL, auto=False, stigma=False), Lv 14 (WIZARD, race=ALL, auto=False, stigma=False), Lv 15 (WIZARD, race=ALL, auto=False, stigma=False), Lv 16 (WIZARD, race=ALL, auto=False, stigma=False), Lv 17 (WIZARD, race=ALL, auto=False, stigma=False), Lv 18 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=610`)
13. **Motion time:** motion=VitalityDrain (instant=True, speed=100); min=0.16666667s / max=0.16666667s / anim=1.3s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 346 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=540 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_VitalityDrain.G1.cast; fire_fx=FC_WI_VitalityDrain.G1.fire; hit_fx=FC_WI_VitalityDrain.G1.hit
24. **Animações e efeitos sonoros:** motion=VitalityDrain; voice=b_attack_sfire_a; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2289"`); `skill_tree.xml` (`skillId="2289"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 346 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2290] Stamina Absorption II (`WI_VitalityDrain_G2`)

1. **Skill ID:** `2290`
2. **Nome original:** `WI_VitalityDrain_G2`
3. **Nome apresentado no cliente:** Stamina Absorption II
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage dealt as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% as MP.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 52 (WIZARD, race=ALL, auto=False, stigma=False), Lv 53 (WIZARD, race=ALL, auto=False, stigma=False), Lv 54 (WIZARD, race=ALL, auto=False, stigma=False), Lv 55 (WIZARD, race=ALL, auto=False, stigma=False), Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=610`)
13. **Motion time:** motion=VitalityDrain (instant=True, speed=100); min=0.16666667s / max=0.16666667s / anim=1.3s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 442 (+11/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=673 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_VitalityDrain.G1.cast; fire_fx=FC_WI_VitalityDrain.G1.fire; hit_fx=FC_WI_VitalityDrain.G1.hit
24. **Animações e efeitos sonoros:** motion=VitalityDrain; voice=b_attack_sfire_a; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2290"`); `skill_tree.xml` (`skillId="2290"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 442 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2291] Summon Whirlwind I (`WI_Light_SummonTornado_G1`)

1. **Skill ID:** `2291`
2. **Nome original:** `WI_Light_SummonTornado_G1`
3. **Nome apresentado no cliente:** Summon Whirlwind I
4. **Descrição original:** Summons a tornado for 10 sec. which continuously deals magical wind damage to a target within [%First_Target_Valid_Distance]m and other enemies within 10m of them. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=14`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 644 (+14/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SummonTornado.G1.cast; fire_fx=FC_WI_SummonTornado.G1.fire; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_debuff_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2291"`); `skill_tree.xml` (`skillId="2291"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 644 (+14/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2292] Summon Whirlwind I (`WI_Dark_SummonTornado_G1`)

1. **Skill ID:** `2292`
2. **Nome original:** `WI_Dark_SummonTornado_G1`
3. **Nome apresentado no cliente:** Summon Whirlwind I
4. **Descrição original:** Summons a tornado for 10 sec. which continuously deals magical wind damage to a target within [%First_Target_Valid_Distance]m and other enemies within 10m of them. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=14`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 644 (+14/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SummonTornado.G1.cast; fire_fx=FC_WI_SummonTornado.G1.fire; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_debuff_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2292"`); `skill_tree.xml` (`skillId="2292"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 644 (+14/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2293] Summon Whirlwind II (`WI_Light_SummonTornado_G2`)

1. **Skill ID:** `2293`
2. **Nome original:** `WI_Light_SummonTornado_G2`
3. **Nome apresentado no cliente:** Summon Whirlwind II
4. **Descrição original:** Summons a tornado for 10 sec. which continuously deals magical wind damage to a target within [%First_Target_Valid_Distance]m and other enemies within 10m of them. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=14`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 835 (+18/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SummonTornado.G1.cast; fire_fx=FC_WI_SummonTornado.G1.fire; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_debuff_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2293"`); `skill_tree.xml` (`skillId="2293"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 835 (+18/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2294] Summon Whirlwind II (`WI_Dark_SummonTornado_G2`)

1. **Skill ID:** `2294`
2. **Nome original:** `WI_Dark_SummonTornado_G2`
3. **Nome apresentado no cliente:** Summon Whirlwind II
4. **Descrição original:** Summons a tornado for 10 sec. which continuously deals magical wind damage to a target within [%First_Target_Valid_Distance]m and other enemies within 10m of them. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=14`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 835 (+18/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=1, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SummonTornado.G1.cast; fire_fx=FC_WI_SummonTornado.G1.fire; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_debuff_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2294"`); `skill_tree.xml` (`skillId="2294"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 835 (+18/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2316] Sleep: Scarecrow I (`WI_Sleep_Scarecrow_G1`)

1. **Skill ID:** `2316`
2. **Nome original:** `WI_Sleep_Scarecrow_G1`
3. **Nome apresentado no cliente:** Sleep: Scarecrow I
4. **Descrição original:** Transforms a target within a [%First_Target_Valid_Distance] m radius of you into a scarecrow. The target is put to sleep for [%e1.Sleep.RemainTime]. If the target is a player, the duration is reduced.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep, e2=Deform.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `15000 ms` (`delay_id=374`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 110 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=40%
17. **Buffs e debuffs aplicados:** e1 Sleep(:)
18. **Efeitos secundários:** e2 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=-50, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_debuff.debuff.debuff_normal; fire_fx=fire_debuff.debuff.debuff_normal; hit_fx=sts_sleep.sleep.hit; status_fx=sts_sleep.sleep.status
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2316"`); `skill_tree.xml` (`skillId="2316"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep, e2=Deform conforme cliente 5.0 (cast=2000ms, cd=15000ms, MP 110 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: removed obsolete Classic 4.x effects e2:statup; effects: removed obsolete Classic 4.x effects e2:deform; effects: restored e2 Deform (model=217386, 20s)
30. **Correções realizadas:** effects: removed obsolete Classic 4.x effects e2:statup; effects: removed obsolete Classic 4.x effects e2:deform; effects: restored e2 Deform (model=217386, 20s)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2317] Sleep: Frightcorn I (`WI_Sleep_Corn_G1`)

1. **Skill ID:** `2317`
2. **Nome original:** `WI_Sleep_Corn_G1`
3. **Nome apresentado no cliente:** Sleep: Frightcorn I
4. **Descrição original:** Transforms a target within a [%First_Target_Valid_Distance]m radius of you into a Frightcorn. The target is put to sleep for [%e1.Sleep.RemainTime]. If the target is a player, the duration is reduced.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep, e2=Deform.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `15000 ms` (`delay_id=374`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 110 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=40%
17. **Buffs e debuffs aplicados:** e1 Sleep(:)
18. **Efeitos secundários:** e2 Deform(r1=, r2=, r17=)
19. **Duração dos efeitos:** e1: 20000ms; e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=-50, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_debuff.debuff.debuff_normal; fire_fx=fire_debuff.debuff.debuff_normal; hit_fx=sts_sleep.sleep.hit; status_fx=sts_sleep.sleep.status
24. **Animações e efeitos sonoros:** motion=debuff; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2317"`); `skill_tree.xml` (`skillId="2317"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DeformEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep, e2=Deform conforme cliente 5.0 (cast=2000ms, cd=15000ms, MP 110 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: removed obsolete Classic 4.x effects e2:statup; effects: removed obsolete Classic 4.x effects e2:deform; effects: restored e2 Deform (model=212995, 20s)
30. **Correções realizadas:** effects: removed obsolete Classic 4.x effects e2:statup; effects: removed obsolete Classic 4.x effects e2:deform; effects: restored e2 Deform (model=212995, 20s)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2533] Hurricane Strike I (`WI_StormStrike_G1`)

1. **Skill ID:** `2533`
2. **Nome original:** `WI_StormStrike_G1`
3. **Nome apresentado no cliente:** Hurricane Strike I
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] wind damage on a target within [%First_Target_Valid_Distance]m. Also drains [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% as MP. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3500 ms`
12. **Cooldown:** `120000 ms` (`delay_id=747`)
13. **Motion time:** motion=CycloneStrike (instant=False, speed=100); min=0.36s / max=0.36s / anim=1.5000005s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 58 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=3688 delta=33 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=53%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_CycloneStrike.G1.cast; fire_fx=FC_WI_CycloneStrike.G1.fire; hit_fx=FC_WI_CycloneStrike.G1.hit; ammo_fx=FC_WI_CycloneStrike.G1.ammo
24. **Animações e efeitos sonoros:** motion=CycloneStrike; voice=b_attack_swater_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2533"`); `skill_tree.xml` (`skillId="2533"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=3500ms, cd=120000ms, MP 58 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; pvp_damage: 50 -> 53; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; pvp_damage: 50 -> 53; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2534] Dark Illusions I (`WI_TurnedMirror_G1`)

1. **Skill ID:** `2534`
2. **Nome original:** `WI_TurnedMirror_G1`
3. **Nome apresentado no cliente:** Dark Illusions I
4. **Descrição original:** Instantly move backwards [%e1.RandomMoveLoc.Distance]m, restoring mobility and full movement speed. The next magic attack has a very high chance to hit and it inflicts 20%% more damage. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=748`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 322 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=15, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=WI_TurnedMirror_G1_sys
23. **Efeitos visuais:** hit_fx=FC_WI_CrystalMirror.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2534"`); `skill_tree.xml` (`skillId="2534"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 322 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: removed colliding duplicate e1 statup (fixed RandomMoveLoc collision; penalty 8771 handles buff)
30. **Correções realizadas:** effects: removed colliding duplicate e1 statup (fixed RandomMoveLoc collision; penalty 8771 handles buff)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [2561] Robe of Nature I (`WI_WizardrySeal_UP_G1`)

1. **Skill ID:** `2561`
2. **Nome original:** `WI_WizardrySeal_UP_G1`
3. **Nome apresentado no cliente:** Robe of Nature I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 243 (+3/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(mpRegen:73); e2 StatUp(ElementalDefendall:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.WizardryArmor.fire; hit_fx=aura_dexup.dexup.status1
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2561"`); `skill_tree.xml` (`skillId="2561"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 243 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2570] Temperature Drop I (`WI_Hibernation_UP_G1`)

1. **Skill ID:** `2570`
2. **Nome original:** `WI_Hibernation_UP_G1`
3. **Nome apresentado no cliente:** Temperature Drop I
4. **Descrição original:** Freezes a target within [%First_Target_Valid_Distance]m. This stuns them for [%e1.Stun.RemainTime] and prevents them being attacked.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=stun, e2=AlwaysResist, e3=ConvertHeal.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=68`)
13. **Motion time:** motion=hellcurse (instant=False, speed=100); min=0.33333334s / max=0.33333334s / anim=1.0999999s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 446 (+18/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 stun(:); e2 AlwaysResist(2:); e3 ConvertHeal(hp:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 2000ms; e2: 2000ms; e3: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=False, elem=earth, accMod=100, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_Hibernation.G1.fire; hit_fx=FC_WI_Hibernation.G1.hit; status_fx=FC_WI_Hibernation.G1.sts
24. **Animações e efeitos sonoros:** motion=hellcurse; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2570"`); `skill_tree.xml` (`skillId="2570"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ConvertHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=stun, e2=AlwaysResist, e3=ConvertHeal conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 446 (+18/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_WI_Hibernation_UP_G1 -> Temperature Drop I; name_pt: STR_WI_Hibernation_UP_G1 -> Temperature Drop I
30. **Correções realizadas:** name_en: STR_WI_Hibernation_UP_G1 -> Temperature Drop I; name_pt: STR_WI_Hibernation_UP_G1 -> Temperature Drop I
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2610] Boost Maximum MP III (`P_StatBoostMaxMP_G3`)

1. **Skill ID:** `2610`
2. **Nome original:** `P_StatBoostMaxMP_G3`
3. **Nome apresentado no cliente:** Boost Maximum MP III
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 56 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=355`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(maxMp:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2610"`); `skill_tree.xml` (`skillId="2610"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2611] Flame Bolt VI (`MA_FlameBolt_G6`)

1. **Skill ID:** `2611`
2. **Nome original:** `MA_FlameBolt_G6`
3. **Nome apresentado no cliente:** Flame Bolt VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1000 ms` (`delay_id=111`)
13. **Motion time:** motion=Pointfire (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 187 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=602 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_1h_lv3; fire_fx=FC_fire_evopoint.pointfire1.fire_lv3; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise2.ogg, Sounds/motion/swish_9.ogg, Sounds/motion/swishverb2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2611"`); `skill_tree.xml` (`skillId="2611"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1000ms, MP 187 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2612] Absorb Energy V (`MA_RefreshMind_G5`)

1. **Skill ID:** `2612`
2. **Nome original:** `MA_RefreshMind_G5`
3. **Nome apresentado no cliente:** Absorb Energy V
4. **Descrição original:** Restores your MP by [%e1.MPHeal_Instant.Heal].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (WIZARD, race=ALL, auto=False, stigma=False), Lv 57 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=120`)
13. **Motion time:** motion=heal (instant=True, speed=50); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=651 delta=6 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=cast_conjnormal.conjnormal.cast_heal; fire_fx=fire_conjnormal.conjnormal.fire_heal; hit_fx=skill_refreshmind.refreshmind.hit_lv2
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2612"`); `skill_tree.xml` (`skillId="2612"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2613] Aetheric Spell V (`MA_CeletialOdd_G5`)

1. **Skill ID:** `2613`
2. **Nome original:** `MA_CeletialOdd_G5`
3. **Nome apresentado no cliente:** Aetheric Spell V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 59 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 60 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 61 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 62 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 63 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 64 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 65 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 66 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=545`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2601 delta=37 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2613"`); `skill_tree.xml` (`skillId="2613"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2614] Pandaemonium Focus V (`MA_PandemoniumFocus_G5`)

1. **Skill ID:** `2614`
2. **Nome original:** `MA_PandemoniumFocus_G5`
3. **Nome apresentado no cliente:** Pandaemonium Focus V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 59 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 60 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 61 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 62 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 63 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 64 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 65 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 66 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=546`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 2000
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2601 delta=37 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_elementalmix.elementalmix.cast; fire_fx=FC_wi_elementalmix.elementalmix.fire; hit_fx=FC_wi_elementalmix.elementalmix.hit; ammo_fx=FC_wi_elementalmix.elementalmix.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2614"`); `skill_tree.xml` (`skillId="2614"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, DP 2000)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2615] Flame Fusion III (`WI_MeltDown_G3`)

1. **Skill ID:** `2615`
2. **Nome original:** `WI_MeltDown_G3`
3. **Nome apresentado no cliente:** Flame Fusion III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to a target within [%First_Target_Valid_Distance]m, and decreases their [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Statdown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `10000 ms` (`delay_id=603`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 165 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=486 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Statdown(ElementalDefendFire:170)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.fire_lv3; hit_fx=FC_WI_MagmaBlazing.G1.hit; pre_fx=FC_WI_MagmaBlazing.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2615"`); `skill_tree.xml` (`skillId="2615"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Statdown conforme cliente 5.0 (cast=800ms, cd=10000ms, MP 165 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2616] Gain Mana III (`WI_GainMana_G3`)

1. **Skill ID:** `2616`
2. **Nome original:** `WI_GainMana_G3`
3. **Nome apresentado no cliente:** Gain Mana III
4. **Descrição original:** Immediately restores [%e1.MPHeal_Instant.Heal] MP and then [%e2.MPHeal.CheckTimeHeal] MP every [%e2.MPHeal.CheckTime] for [%e2.MPHeal.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=MPHeal_Instant, e2=MPHeal.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`Buff`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=BUFF (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=576`)
13. **Motion time:** motion=heal (instant=False, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e1 MPHeal_Instant: base=340 delta=2 elem=Water; e2 MPHeal (DoT/HoT): val=0 tick=1000ms
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 5000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_wi_gainmana.G1.fire; status_fx=FC_wi_gainmana.G1.sts; interval_hit_fx=skill_healing.healing.hit_normal
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2616"`); `skill_tree.xml` (`skillId="2616"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MPHeal_Instant, e2=MPHeal conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2617] Cometfall II (`WI_Napalm_G2`)

1. **Skill ID:** `2617`
2. **Nome original:** `WI_Napalm_G2`
3. **Nome apresentado no cliente:** Cometfall II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage on a ground target within [%First_Target_Valid_Distance]m and to up to 5 enemies within a 10m radius of the target.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `15000 ms` (`delay_id=613`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 561 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=801 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_F_WI_GroundBurst.G1.cast; fire_fx=FC_F_WI_GroundBurst.G1.fire; hit_fx=FC_F_WI_GroundBurst.G1.hit; ammo_fx=FC_F_WI_GroundBurst.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_sfire_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2617"`); `skill_tree.xml` (`skillId="2617"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=15000ms, MP 561 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2618] Big Magma Eruption II (`WI_Light_Stigma_VolcanicFlame_G2`)

1. **Skill ID:** `2618`
2. **Nome original:** `WI_Light_Stigma_VolcanicFlame_G2`
3. **Nome apresentado no cliente:** Big Magma Eruption II
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=570`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 572 (+8/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1855 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_VolcanicFlame.G1.cast; fire_fx=FC_wi_VolcanicFlame.G1.fire; hit_fx=FC_wi_VolcanicFlame.G1.hit; interval_hit_fx=FC_wi_VolcanicFlame.G1.interval; pre_fx=skill_wi_VolcanicFlame.VolcanicFlame.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2618"`); `skill_tree.xml` (`skillId="2618"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 572 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2619] Lava Tempest II (`WI_Dark_Stigma_LavaWave_G2`)

1. **Skill ID:** `2619`
2. **Nome original:** `WI_Dark_Stigma_LavaWave_G2`
3. **Nome apresentado no cliente:** Lava Tempest II
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=571`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 572 (+8/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=1855 delta=23 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_LavaWave.G1.cast; fire_fx=FC_wi_LavaWave.G1.fire; hit_fx=FC_wi_LavaWave.G1.hit; interval_hit_fx=FC_wi_LavaWave.G1.interval; pre_fx=skill_wi_LavaWave.LavaWave.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2619"`); `skill_tree.xml` (`skillId="2619"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 572 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2620] Ice Harpoon III (`WI_Stigma_IceLance_G3`)

1. **Skill ID:** `2620`
2. **Nome original:** `WI_Stigma_IceLance_G3`
3. **Nome apresentado no cliente:** Ice Harpoon III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2500 ms`
12. **Cooldown:** `6000 ms` (`delay_id=591`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 362 (+8/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1387 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_IceLance.G1.cast; fire_fx=FC_WI_IceLance.G1.fire; hit_fx=FC_WI_IceLance.G1.hit; ammo_fx=FC_WI_IceLance.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2620"`); `skill_tree.xml` (`skillId="2620"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2500ms, cd=6000ms, MP 362 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2621] Fire Burst IV (`WI_MassExplosion_G4`)

1. **Skill ID:** `2621`
2. **Nome original:** `WI_MassExplosion_G4`
3. **Nome apresentado no cliente:** Fire Burst IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m of you and on up to 6 enemies within a 7m radius of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `12000 ms` (`delay_id=371`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 298 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1149 delta=24 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.fire_lv3; hit_fx=skill_areadd.areadd.hit_fire_1; pre_fx=skill_areadd.areadd.pre_fire2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_sfire_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2621"`); `skill_tree.xml` (`skillId="2621"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=12000ms, MP 298 (+6/lv))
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=PC_LIGHT, auto=False, stigma=False), Lv 60 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=PC_DARK, auto=False, stigma=False), Lv 60 (WIZARD, race=PC_DARK, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [2674] Rolling Storm (`ALL_GlideATK_WI`)

1. **Skill ID:** `2674`
2. **Nome original:** `ALL_GlideATK_WI`
3. **Nome apresentado no cliente:** Rolling Storm
4. **Descrição original:** Charges at a target within [%First_Target_Valid_Distance]m, inflicts [%e2.SpellATK_Instant.FixDamage] fire damage to enemies within 3m, and immobilises them for 3 sec. even if they are attacked. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=MoveLocation, e2=SpellATK_Instant, e3=Root.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Requer planando (gliding)
9. **Restrições:** TargetFly=ground; CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=756`)
13. **Motion time:** motion=AirDash (instant=False, speed=100); min=0.1s / max=0.1s / anim=0.3333333s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=958 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Root(:100)
18. **Efeitos secundários:** e1 MoveLocation(r1=0, r2=35, r17=)
19. **Duração dos efeitos:** e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=WI_GlideATK_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** fire_fx=FC_AirDash.A.Fire; hit_fx=FC_AirDash.A.Hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=AirDash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="2674"`); `skill_tree.xml` (`skillId="2674"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveLocationEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveLocation, e2=SpellATK_Instant, e3=Root conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_ALL_GlideATK_WI -> Rolling Storm; name_pt: STR_ALL_GlideATK_WI -> Rolling Storm; glide_only: None -> true; name: None -> AirDash; Java Core: restrição glide_only em PlayerRestrictions + correção MoveLocationEffect AoE
30. **Correções realizadas:** name_en: STR_ALL_GlideATK_WI -> Rolling Storm; name_pt: STR_ALL_GlideATK_WI -> Rolling Storm; glide_only: None -> true; name: None -> AirDash; Java Core: restrição glide_only em PlayerRestrictions + correção MoveLocationEffect AoE
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [2705] Area Explosion (`ALL_areaATK`)

1. **Skill ID:** `2705`
2. **Nome original:** `ALL_areaATK`
3. **Nome apresentado no cliente:** Area Explosion
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to enemies within 10m. Multicast 3 times.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [3103] Arcane Thunderbolt III (`WI_StormShock_G3`)

1. **Skill ID:** `3103`
2. **Nome original:** `WI_StormShock_G3`
3. **Nome apresentado no cliente:** Arcane Thunderbolt III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to the target within [%First_Target_Valid_Distance]m, and stuns them for a short time. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `40000 ms` (`delay_id=551`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 454 (+9/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=950 delta=18 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_StormShock.G1.cast; fire_fx=FC_WI_StormShock.G1.fire; hit_fx=FC_WI_StormShock.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3103"`); `skill_tree.xml` (`skillId="3103"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=stun conforme cliente 5.0 (cast=1000ms, cd=40000ms, MP 454 (+9/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3104] Summon Stone V (`WI_RockFall_G5`)

1. **Skill ID:** `3104`
2. **Nome original:** `WI_RockFall_G5`
3. **Nome apresentado no cliente:** Summon Stone V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within a [%First_Target_Valid_Distance]m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=561`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 535 (+11/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=927 delta=19 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_RockFall.G1.fire; hit_fx=FC_WI_RockFall.G1.hit; pre_fx=FC_WI_RockFall.G1.Pre
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3104"`); `skill_tree.xml` (`skillId="3104"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 535 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3105] Blaze VI (`MA_IgnicBurn_G6`)

1. **Skill ID:** `3105`
2. **Nome original:** `MA_IgnicBurn_G6`
3. **Nome apresentado no cliente:** Blaze VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Reduces the target’s [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Chain Skill Level 2 Flame Bolt – Blaze
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=118`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 244 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=617 delta=9 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalResist:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 30000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.fire_lv3; hit_fx=skill_ignicburn.ignicburn.hit_lv2
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3105"`); `skill_tree.xml` (`skillId="3105"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 244 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3106] Boon of Peace II (`WI_AbsenceSoul_G2`)

1. **Skill ID:** `3106`
2. **Nome original:** `WI_AbsenceSoul_G2`
3. **Nome apresentado no cliente:** Boon of Peace II
4. **Descrição original:** Decreases the Enmity of all enemies within 5m.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=HostileUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`None`)
7. **Nível e requisitos:** Lv 59 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=NPC
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=594`)
13. **Motion time:** motion=alterfire (instant=True, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 94 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 HostileUp(r1=0, r2=-100000, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_AbsenceSoul.G1.fire; hit_fx=FC_WI_AbsenceSoul.G1.hit
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3106"`); `skill_tree.xml` (`skillId="3106"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HostileUpEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=HostileUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 94 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3107] Flame Spray III (`WI_FlameStrike_G3`)

1. **Skill ID:** `3107`
2. **Nome original:** `WI_FlameStrike_G3`
3. **Nome apresentado no cliente:** Flame Spray III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3500 ms`
12. **Cooldown:** `30000 ms` (`delay_id=564`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1033 (+24/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3048 delta=67 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=70%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_FlameStrike.G1.cast; fire_fx=FC_WI_FlameStrike.G1.fire; hit_fx=FC_WI_FlameStrike.G1.hit; pre_fx=FC_WI_FlameStrike.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3107"`); `skill_tree.xml` (`skillId="3107"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=3500ms, cd=30000ms, MP 1033 (+24/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3108] Illusion Storm V (`WI_IllusionStorm_G5`)

1. **Skill ID:** `3108`
2. **Nome original:** `WI_IllusionStorm_G5`
3. **Nome apresentado no cliente:** Illusion Storm V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 targets within a 10m radius. Targets are stunned for [%e2.Stun.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=558`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 712 (+15/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=619 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IllusionStorm.G1.fire; hit_fx=FC_WI_IllusionStorm.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3108"`); `skill_tree.xml` (`skillId="3108"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 712 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3109] Lumiel’s Wrath II (`WI_AbysalSlayer_G2`)

1. **Skill ID:** `3109`
2. **Nome original:** `WI_AbysalSlayer_G2`
3. **Nome apresentado no cliente:** Lumiel’s Wrath II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 5 enemies within a 10m radius of the target. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Elyos or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 61 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 62 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 63 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 64 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 65 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 66 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 67 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 68 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_DARK, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_DARK, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=568`)
13. **Motion time:** motion=elsummon3 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.6000001s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1961 delta=32 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AbysalSlayer.G1.cast; fire_fx=FC_WI_AbysalSlayer.G1.fire; hit_fx=FC_WI_AbysalSlayer.G1.hit; pre_fx=skill_WI_AbysalSlayer.AbysalSlayer_G1.pre
24. **Animações e efeitos sonoros:** motion=elsummon3; voice=b_attack_sfire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3109"`); `skill_tree.xml` (`skillId="3109"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3110] Kaisinel’s Wrath II (`WI_DivineSlayer_G2`)

1. **Skill ID:** `3110`
2. **Nome original:** `WI_DivineSlayer_G2`
3. **Nome apresentado no cliente:** Kaisinel’s Wrath II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 5 enemies within a 10m radius of the target. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Asmodian or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 61 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 62 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 63 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 64 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 65 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 66 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 67 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 68 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 71 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 72 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 73 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 74 (WIZARD, race=PC_LIGHT, auto=False, stigma=False), Lv 75 (WIZARD, race=PC_LIGHT, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=5, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=567`)
13. **Motion time:** motion=elsummon3 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.6000001s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1961 delta=32 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_DivineSlayer.G1.cast; fire_fx=FC_WI_DivineSlayer.G1.fire; hit_fx=FC_WI_DivineSlayer.G1.hit; interval_hit_fx=FC_WI_DivineSlayer.G1.interval; pre_fx=skill_WI_DivineSlayer.DivineSlayer.pre_beam
24. **Animações e efeitos sonoros:** motion=elsummon3; voice=b_attack_sfire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3110"`); `skill_tree.xml` (`skillId="3110"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3111] Flame Harpoon V (`WI_BurningSoul_G5`)

1. **Skill ID:** `3111`
2. **Nome original:** `WI_BurningSoul_G5`
3. **Nome apresentado no cliente:** Flame Harpoon V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `6000 ms` (`delay_id=597`)
13. **Motion time:** motion=MaPointfire (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 234 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1113 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_firebolt.firebolt.cast; fire_fx=FC_wi_firebolt.firebolt.fire; hit_fx=skill_fireammodd.fireammodd.hit_lv2; ammo_fx=FC_wi_firebolt.firebolt.ammo_lv3
24. **Animações e efeitos sonoros:** motion=MaPointfire; voice=b_attack_fire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3111"`); `skill_tree.xml` (`skillId="3111"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=6000ms, MP 234 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** enchant_add_dmg: None -> 2; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3112] Glacial Shard II (`WI_ZeroPoint_G2`)

1. **Skill ID:** `3112`
2. **Nome original:** `WI_ZeroPoint_G2`
3. **Nome apresentado no cliente:** Glacial Shard II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=556`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1274 (+25/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4160 delta=78 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=45%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_ZeroPoint.G1.cast; fire_fx=FC_WI_ZeroPoint.G1.fire; hit_fx=FC_WI_ZeroPoint.G1.hit; pre_fx=FC_WI_ZeroPoint.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_swater_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3112"`); `skill_tree.xml` (`skillId="3112"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 1274 (+25/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; pvp_damage: 65 -> 45; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; pvp_damage: 65 -> 45; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3113] Hurricane Strike II (`WI_StormStrike_G2`)

1. **Skill ID:** `3113`
2. **Nome original:** `WI_StormStrike_G2`
3. **Nome apresentado no cliente:** Hurricane Strike II
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] wind damage on a target within [%First_Target_Valid_Distance]m. Also drains [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% as MP. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3500 ms`
12. **Cooldown:** `120000 ms` (`delay_id=747`)
13. **Motion time:** motion=CycloneStrike (instant=False, speed=100); min=0.36s / max=0.36s / anim=1.5000005s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 63 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=3983 delta=33 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=53%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_CycloneStrike.G1.cast; fire_fx=FC_WI_CycloneStrike.G1.fire; hit_fx=FC_WI_CycloneStrike.G1.hit; ammo_fx=FC_WI_CycloneStrike.G1.ammo
24. **Animações e efeitos sonoros:** motion=CycloneStrike; voice=b_attack_swater_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3113"`); `skill_tree.xml` (`skillId="3113"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=3500ms, cd=120000ms, MP 63 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; pvp_damage: 50 -> 53; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; pvp_damage: 50 -> 53; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3114] Wind Spear I (`WI_WindSpear_G1`)

1. **Skill ID:** `3114`
2. **Nome original:** `WI_WindSpear_G1`
3. **Nome apresentado no cliente:** Wind Spear I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m. Also reduces the target’s movement speed. Multicast 3 times.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=816`)
13. **Motion time:** motion=hellcurse (instant=False, speed=100); min=0.33333334s / max=0.33333334s / anim=1.0999999s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 172 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=405 delta=5 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=200, critMod=100; e2: noresist=False, elem=air, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainJ_1th (time=3000ms, prob=100%, alter=False, self=3)
23. **Efeitos visuais:** fire_fx=FC_WI_WindSpear.G1.fire; hit_fx=FC_WI_WindSpear.G1.hit; ammo_fx=FC_WI_WindSpear.G1.ammo
24. **Animações e efeitos sonoros:** motion=hellcurse; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3114"`); `skill_tree.xml` (`skillId="3114"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 172 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3115] Wind Robes I (`WI_DefendSeal_G1`)

1. **Skill ID:** `3115`
2. **Nome original:** `WI_DefendSeal_G1`
3. **Nome apresentado no cliente:** Wind Robes I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%% for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 271 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoostResist:200, Speed:7)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.DefendArmor.fire
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3115"`); `skill_tree.xml` (`skillId="3115"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 271 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3116] Meteorite I (`WI_RaisingStorm_G1`)

1. **Skill ID:** `3116`
2. **Nome original:** `WI_RaisingStorm_G1`
3. **Nome apresentado no cliente:** Meteorite I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to enemies within a 10m radius and knocks them back with a certain probability. Multicast 4 times. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=815`)
13. **Motion time:** motion=RaisingStorm (instant=False, speed=100); min=0.3s / max=0.3s / anim=0.70000005s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 326 (+10/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=694 delta=9 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainK_1th (time=3000ms, prob=100%, alter=False, self=4)
23. **Efeitos visuais:** cast_fx=FC_WI_RaisingStorm.G1.cast; fire_fx=FC_WI_RaisingStorm.G1.fire; hit_fx=FC_WI_RaisingStorm.G1.hit
24. **Animações e efeitos sonoros:** motion=RaisingStorm; voice=b_attack_sfire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3116"`); `skill_tree.xml` (`skillId="3116"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 326 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3149] Ice Harpoon IV (`WI_Stigma_IceLance_G4`)

1. **Skill ID:** `3149`
2. **Nome original:** `WI_Stigma_IceLance_G4`
3. **Nome apresentado no cliente:** Ice Harpoon IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2500 ms`
12. **Cooldown:** `6000 ms` (`delay_id=591`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 392 (+8/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1511 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_IceLance.G1.cast; fire_fx=FC_WI_IceLance.G1.fire; hit_fx=FC_WI_IceLance.G1.hit; ammo_fx=FC_WI_IceLance.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3149"`); `skill_tree.xml` (`skillId="3149"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2500ms, cd=6000ms, MP 392 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3162] Storm Cover (`WI_GlideBackDash`)

1. **Skill ID:** `3162`
2. **Nome original:** `WI_GlideBackDash`
3. **Nome apresentado no cliente:** Storm Cover
4. **Descrição original:** Teleports you backwards [%e1.RandomMoveLoc.Distance]m, restoring mobility and full movement speed. Chain Skill Level 2 Rolling Storm – Storm Cover
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: WI_GlideATK_1th (count=1)
9. **Restrições:** SelfFly=Ground; CancelRate=30
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=376`)
13. **Motion time:** motion=Nenhum (instant=True, speed=50); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=15, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=WI_GlideATK_2th (time=0ms, prob=100%, alter=False, self=1); pre=WI_GlideATK_1th (precount=1)
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3162"`); `skill_tree.xml` (`skillId="3162"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; speed: None -> 50
30. **Correções realizadas:** instant_skill: None -> true; speed: None -> 50
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3163] Electric Armour I (`EN_TH_ElectricBody_pvp`)

1. **Skill ID:** `3163`
2. **Nome original:** `EN_TH_ElectricBody_pvp`
3. **Nome apresentado no cliente:** Electric Armour I
4. **Descrição original:** Provides powerful resistance to movement effects.  [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] are increased by [%e1.StatUp.Value] and [%e1.StatUp.StatName3] by [%e1.StatUp.Value3] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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
7. **Nível e requisitos:** Lv 60 (MAGE, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [3185] Rage of Destruction (`WI_HellFlame_G1`)

1. **Skill ID:** `3185`
2. **Nome original:** `WI_HellFlame_G1`
3. **Nome apresentado no cliente:** Rage of Destruction
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m of you and on up to 12 enemies within a 10m radius of the target and causes them to become [%e1.SpellATK_Instant.AddEffect].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=12, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=839`)
13. **Motion time:** motion=normalfireC (instant=False, speed=100); min=0.4666s / max=0.4666s / anim=2s (52 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 228 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2407 delta=26 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=1000, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_Skill_Arc.Haetae.Cast; fire_fx=FC_Skill_Arc.Haetae.Fire; hit_fx=FC_Skill_Arc.Haetae.Hit; pre_fx=FC_Skill_Arc.Haetae.Pre
24. **Animações e efeitos sonoros:** motion=normalfireC; voice=b_attack_sfire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3185"`); `skill_tree.xml` (`skillId="3185"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 228 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> normalfireC
30. **Correções realizadas:** name: None -> normalfireC
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3449] Sleeping Storm I (Forte) (`WI_SleepingStorm_forte_G1`)

1. **Skill ID:** `3449`
2. **Nome original:** `WI_SleepingStorm_forte_G1`
3. **Nome apresentado no cliente:** Sleeping Storm I (Forte)
4. **Descrição original:** Forces a target up to [%First_Target_Valid_Distance]m away and up to 10 enemies within a 15m radius of the target to fall asleep for [%e1.Sleep.RemainTime]. If the target is a player, the duration is reduced. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=Sleep.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffMen (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=15m, MaxCount=10, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=949`)
13. **Motion time:** motion=debuff (instant=False, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 512 (+10/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** PvPDuration=40%
17. **Buffs e debuffs aplicados:** e1 Sleep(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_SleepingStorm.G1.cast; fire_fx=FC_WI_SleepingStorm.G1.fire; hit_fx=FC_WI_SleepingStorm.G1.hit; status_fx=sts_sleep.sleep.status; pre_fx=FC_WI_SleepingStorm.G1.pre
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3449"`); `skill_tree.xml` (`skillId="3449"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SleepEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Sleep conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 512 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3450] Magic Assist I (Forte) (`WI_ManaBoost_forte_G1`)

1. **Skill ID:** `3450`
2. **Nome original:** `WI_ManaBoost_forte_G1`
3. **Nome apresentado no cliente:** Magic Assist I (Forte)
4. **Descrição original:** For [%e1.BoostSkillCastingTime.RemainTime], reduces the casting time of your magical skills by [%e1.BoostSkillCastingTime.CastingBonus]%% and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e3.StatUp.StatName] by [%e3.StatUp.Value] and [%e4.StatUp.StatName] by [%e4.StatUp.Value].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 55 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=950`)
13. **Motion time:** motion=debuff2 (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 734 (+15/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:10); e2 statup(MagicalSkillBoost:300); e3 StatUp(MagicalHitAccuracy:300); e4 statup(MagicalCritical:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms; e2: 60000ms; e3: 60000ms; e4: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-; e4: pre=e3 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_ManaBoost.G1.fire
24. **Animações e efeitos sonoros:** motion=debuff2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3450"`); `skill_tree.xml` (`skillId="3450"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 734 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3596] Stone Skin VI (`MA_StoneSkin_G6`)

1. **Skill ID:** `3596`
2. **Nome original:** `MA_StoneSkin_G6`
3. **Nome apresentado no cliente:** Stone Skin VI
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 412 (+10/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:1788); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3596"`); `skill_tree.xml` (`skillId="3596"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 412 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3626] Winter Binding V (`WI_FrozenField_G5`)

1. **Skill ID:** `3626`
2. **Nome original:** `WI_FrozenField_G5`
3. **Nome apresentado no cliente:** Winter Binding V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on the enemies within a 15m radius of you, and immobilises them for [%e2.Root.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=15m, MaxCount=8, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=373`)
13. **Motion time:** motion=Areafire2 (instant=False, speed=100); min=0.4s / max=0.4s / anim=1.0666666s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 212 (+5/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=62 delta=5 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 14000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainN_1th (time=3000ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h; fire_fx=FC_WI_frozenfield.G2.fire; hit_fx=skill_areadd.areadd.hit_water1; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Areafire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3626"`); `skill_tree.xml` (`skillId="3626"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 212 (+5/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3627] Aether’s Hold IV (`WI_WizardryHook_G4`)

1. **Skill ID:** `3627`
2. **Nome original:** `WI_WizardryHook_G4`
3. **Nome apresentado no cliente:** Aether’s Hold IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magic damage to a target within [%First_Target_Valid_Distance]m, and causes it to become [%e1.SpellATK_Instant.AddEffect].
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2800 ms`
12. **Cooldown:** `60000 ms` (`delay_id=435`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 249 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=587 delta=40 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=skill_wizardryhook.wizardryhook.fire; hit_fx=FC_WI_wizardryhook.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3627"`); `skill_tree.xml` (`skillId="3627"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2800ms, cd=60000ms, MP 249 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3628] Magic Fist III (`WI_MagicFist_G3`)

1. **Skill ID:** `3628`
2. **Nome original:** `WI_MagicFist_G3`
3. **Nome apresentado no cliente:** Magic Fist III
4. **Descrição original:** Strikes down a target immobilized in mid-air that is within [%First_Target_Valid_Distance]m of you and inflicts [%e1.SpellATK_Instant.FixDamage] damage.
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=SpellATK_Instant, e2=CloseAerial.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** TargetStatus: OpenAerial
9. **Restrições:** CancelRate=5
10. **Alvo e alcance:** FirstTarget=Target, Dist=20m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=436`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 301 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1666 delta=45 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e2 CloseAerial(r1=, r2=, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=skill_magicfist.magicfist.fire; hit_fx=FC_wi_MagicFist.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3628"`); `skill_tree.xml` (`skillId="3628"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CloseAerialEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=CloseAerial conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 301 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3629] Arcane Thunderbolt IV (`WI_StormShock_G4`)

1. **Skill ID:** `3629`
2. **Nome original:** `WI_StormShock_G4`
3. **Nome apresentado no cliente:** Arcane Thunderbolt IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to the target within [%First_Target_Valid_Distance]m, and stuns them for a short time. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `40000 ms` (`delay_id=551`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 467 (+9/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1092 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_StormShock.G1.cast; fire_fx=FC_WI_StormShock.G1.fire; hit_fx=FC_WI_StormShock.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_fire_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3629"`); `skill_tree.xml` (`skillId="3629"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=stun conforme cliente 5.0 (cast=1000ms, cd=40000ms, MP 467 (+9/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3630] Freezing Wind IV (`WI_HydroImpact_G4`)

1. **Skill ID:** `3630`
2. **Nome original:** `WI_HydroImpact_G4`
3. **Nome apresentado no cliente:** Freezing Wind IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `2000 ms` (`delay_id=602`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=50); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 329 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=911 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_F_WI_IceLance.G1.cast; fire_fx=FC_F_WI_IceLance.G1.fire; hit_fx=FC_F_WI_IceLance.G1.hit
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3630"`); `skill_tree.xml` (`skillId="3630"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=2000ms, MP 329 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3631] Frozen Shock VI (`MA_FrozenShock_G6`)

1. **Skill ID:** `3631`
2. **Nome original:** `MA_FrozenShock_G6`
3. **Nome apresentado no cliente:** Frozen Shock VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m; the target receives the status [%e1.SpellATK_Instant.AddEffect]. Chain Skill Level 2 Ice Chain, Frost – Frozen Shock
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainB_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `20000 ms` (`delay_id=115`)
13. **Motion time:** motion=pointfire3 (instant=False, speed=100); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 252 (+6/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=491 delta=35 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainB_1th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire3.water_lv3; hit_fx=skill_frozenshock.frozenshock.hit_lv2
24. **Animações e efeitos sonoros:** motion=pointfire3; voice=b_attack_swater_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3631"`); `skill_tree.xml` (`skillId="3631"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=20000ms, MP 252 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3632] Soul Absorption III (`WI_SoulEater_G3`)

1. **Skill ID:** `3632`
2. **Nome original:** `WI_SoulEater_G3`
3. **Nome apresentado no cliente:** Soul Absorption III
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you, and absorbs MP equal to [%e1.SpellATKDrain_Instant.MPHeal]%% of the inflicted damage.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=605`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** HP_RATIO 10 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=857 delta=40 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_water_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.water_lv3; hit_fx=FC_WI_SoulEater.G1.hit
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_swater_a; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3632"`); `skill_tree.xml` (`skillId="3632"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, HP_RATIO 10 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3633] Wind Cut Down VI (`WI_WindCutter_G6`)

1. **Skill ID:** `3633`
2. **Nome original:** `WI_WindCutter_G6`
3. **Nome apresentado no cliente:** Wind Cut Down VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `800 ms`
12. **Cooldown:** `16000 ms` (`delay_id=557`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 359 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1052 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendAll:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 20000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=False, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_WindCutter.G1.cast; fire_fx=FC_WI_WindCutter.G1.fire; hit_fx=FC_WI_WindCutter.G1.hit; interval_hit_fx=FC_STS.sts.Bleed_int; pre_fx=FC_WI_WindCutter.G1.pre
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_water_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3633"`); `skill_tree.xml` (`skillId="3633"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown conforme cliente 5.0 (cast=800ms, cd=16000ms, MP 359 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3634] Wintry Armour II (`Wi_IcyShield_G2`)

1. **Skill ID:** `3634`
2. **Nome original:** `Wi_IcyShield_G2`
3. **Nome apresentado no cliente:** Wintry Armour II
4. **Descrição original:** You reflect [%e1.Reflector.FixedDamage] damage back to the enemy for [%e1.Reflector.RemainTime] when an enemy within [%e1.Reflector.MaxRange]m attacks you with [%e1.Reflector.Condition]. Also decreases their movement and attack speed for [%e2.Provoker.OtherSkill.e1.Snare.RemainTime] and the casting time of magic skills increases. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Reflector, e2=Provoker.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=555`)
13. **Motion time:** motion=elsummon2 (instant=True, speed=100); min=0.6333333s / max=0.6333333s / anim=1.3333333s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 759 (+15/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Reflector(:1200)
18. **Efeitos secundários:** e2 Provoker(r1=, r2=, r17=WI_IcyShield_G1_Proc)
19. **Duração dos efeitos:** e1: 30000ms; e2: 15000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_Wi_IcyShield.G1.fire
24. **Animações e efeitos sonoros:** motion=elsummon2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3634"`); `skill_tree.xml` (`skillId="3634"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ProvokerEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ReflectorEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Reflector, e2=Provoker conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 759 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true; e1: set hittype=EVERYHIT; e2: set hittype=EVERYHIT
30. **Correções realizadas:** instant_skill: None -> true; e1: set hittype=EVERYHIT; e2: set hittype=EVERYHIT
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3635] Ice Sheet V (`WI_Light_FrostPillar_G5`)

1. **Skill ID:** `3635`
2. **Nome original:** `WI_Light_FrostPillar_G5`
3. **Nome apresentado no cliente:** Ice Sheet V
4. **Descrição original:** Deals magical water damage to up to 6 enemies within a selected area of effect and reduces their movement speeds for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 328 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3635"`); `skill_tree.xml` (`skillId="3635"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 328 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3636] Ice Sheet V (`WI_Dark_FrostPillar_G5`)

1. **Skill ID:** `3636`
2. **Nome original:** `WI_Dark_FrostPillar_G5`
3. **Nome apresentado no cliente:** Ice Sheet V
4. **Descrição original:** Inflicts magical water damage on up to 6 enemies within a selected area and reduces their movement speed for 20 seconds. Stigma Skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SummonSkillArea.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Point, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=572`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 328 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SummonSkillArea(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_debuff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3636"`); `skill_tree.xml` (`skillId="3636"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SummonSkillAreaEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SummonSkillArea conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 328 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3637] Glacial Shard III (`WI_ZeroPoint_G3`)

1. **Skill ID:** `3637`
2. **Nome original:** `WI_ZeroPoint_G3`
3. **Nome apresentado no cliente:** Glacial Shard III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical water damage to a target within [%First_Target_Valid_Distance]m of you. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=556`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1355 (+25/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=4364 delta=80 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=45%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_ZeroPoint.G1.cast; fire_fx=FC_WI_ZeroPoint.G1.fire; hit_fx=FC_WI_ZeroPoint.G1.hit; pre_fx=FC_WI_ZeroPoint.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_swater_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3637"`); `skill_tree.xml` (`skillId="3637"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 1355 (+25/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; pvp_damage: 65 -> 45; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; pvp_damage: 65 -> 45; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3638] Curse of Weakness IV (`WI_CounterMagic_G4`)

1. **Skill ID:** `3638`
2. **Nome original:** `WI_CounterMagic_G4`
3. **Nome apresentado no cliente:** Curse of Weakness IV
4. **Descrição original:** Curses a target within [%First_Target_Valid_Distance]m. For [%e1.MagicCounterATK.RemainTime], each time they use magical skills, they take magic damage equal to [%e1.MagicCounterATK.Damage]%% of their Max HP. This damage will not exceed [%e1.MagicCounterATK.MaxDamage]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=MagicCounterATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=598`)
13. **Motion time:** motion=debuff (instant=True, speed=100); min=0.8666667s / max=0.8666667s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 201 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 MagicCounterATK(r1=0, r2=14, r17=)
19. **Duração dos efeitos:** e1: 60000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_CounterMagic.G1.cast; fire_fx=FC_WI_CounterMagic.G1.fire; hit_fx=FC_WI_CounterMagic.G1.hit
24. **Animações e efeitos sonoros:** motion=debuff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3638"`); `skill_tree.xml` (`skillId="3638"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MagicCounterAtkEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MagicCounterATK conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 201 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3639] Lightburst III (`WI_DivineStalker_G3`)

1. **Skill ID:** `3639`
2. **Nome original:** `WI_DivineStalker_G3`
3. **Nome apresentado no cliente:** Lightburst III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Asmodian or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=608`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=80); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2356 delta=60 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_DivineStalker.G1.cast; fire_fx=FC_WI_DivineStalker.G1.fire; hit_fx=FC_WI_DivineStalker.G1.hit; ammo_fx=FC_WI_DivineStalker.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3639"`); `skill_tree.xml` (`skillId="3639"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3640] Summon Stone VI (`WI_RockFall_G6`)

1. **Skill ID:** `3640`
2. **Nome original:** `WI_RockFall_G6`
3. **Nome apresentado no cliente:** Summon Stone VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] earth damage on a target within a [%First_Target_Valid_Distance]m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=561`)
13. **Motion time:** motion=alterfire (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 559 (+11/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1015 delta=23 elem=Earth
16. **Multiplicadores e atributos envolvidos:** PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_RockFall.G1.fire; hit_fx=FC_WI_RockFall.G1.hit; pre_fx=FC_WI_RockFall.G1.Pre
24. **Animações e efeitos sonoros:** motion=alterfire; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3640"`); `skill_tree.xml` (`skillId="3640"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 559 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3641] Shadowburst III (`WI_AbysalStalker_G3`)

1. **Skill ID:** `3641`
2. **Nome original:** `WI_AbysalStalker_G3`
3. **Nome apresentado no cliente:** Shadowburst III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional [%e1.SpellATK_Instant.AddDamage] damage if the target is an Elyos or a Balaur.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=608`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=80); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000 (consome todo DP)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2356 delta=60 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_AbysalStalker.G1.cast; fire_fx=FC_WI_AbysalStalker.G1.fire; hit_fx=FC_WI_AbysalStalker.G1.hit; ammo_fx=FC_WI_AbysalStalker.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_swater_a; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3641"`); `skill_tree.xml` (`skillId="3641"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=1800000ms, DP 4000 (consome todo DP))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
30. **Correções realizadas:** ultra_skill: None -> true; Java Core: consumo total de DP + ultra_damage_boost=0% em DpUseAction/DamageEffect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3642] Ice Chain VI (`MA_IceGrab_G6`)

1. **Skill ID:** `3642`
2. **Nome original:** `MA_IceGrab_G6`
3. **Nome apresentado no cliente:** Ice Chain VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical water damage on a target within [%First_Target_Valid_Distance]m of you, and reduces its movement speed for [%e2.Snare.RemainTime]. Chain Skill Level 1.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `10000 ms` (`delay_id=116`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 198 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=461 delta=30 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=100, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainB_1th (time=0ms, prob=100%, alter=False, self=1)
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire4.water_lv3; hit_fx=FC_WI_icegrap.G2.hit; status_fx=skill_areadd.areadd.status_water1
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_water_b; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3642"`); `skill_tree.xml` (`skillId="3642"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=2000ms, cd=10000ms, MP 198 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3643] Soul Freeze III (`WI_SoulFreeze_G3`)

1. **Skill ID:** `3643`
2. **Nome original:** `WI_SoulFreeze_G3`
3. **Nome apresentado no cliente:** Soul Freeze III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical damage on a target within [%First_Target_Valid_Distance]m as well as silencing it for [%e2.Silence.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Silence.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=30; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `30000 ms` (`delay_id=389`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 325 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=912 delta=40 elem=water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Silence(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 8000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=water, accMod=0, critMod=100; e2: noresist=False, elem=water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_water_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.water_lv3; hit_fx=FC_WI_SoulFreeze.G1.hit; status_fx=FC_WI_SoulFreeze.G1.sts
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_water_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3643"`); `skill_tree.xml` (`skillId="3643"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SilenceEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Silence conforme cliente 5.0 (cast=1000ms, cd=30000ms, MP 325 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3644] Lava Tempest III (`WI_Dark_Stigma_LavaWave_G3`)

1. **Skill ID:** `3644`
2. **Nome original:** `WI_Dark_Stigma_LavaWave_G3`
3. **Nome apresentado no cliente:** Lava Tempest III
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_DARK, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=571`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 601 (+8/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=2043 delta=25 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_LavaWave.G1.cast; fire_fx=FC_wi_LavaWave.G1.fire; hit_fx=FC_wi_LavaWave.G1.hit; interval_hit_fx=FC_wi_LavaWave.G1.interval; pre_fx=skill_wi_LavaWave.LavaWave.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3644"`); `skill_tree.xml` (`skillId="3644"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 601 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3645] Stamina Absorption III (`WI_VitalityDrain_G3`)

1. **Skill ID:** `3645`
2. **Nome original:** `WI_VitalityDrain_G3`
3. **Nome apresentado no cliente:** Stamina Absorption III
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target at a distance of up to [%First_Target_Valid_Distance]m away and absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage dealt as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% as MP.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=610`)
13. **Motion time:** motion=VitalityDrain (instant=True, speed=100); min=0.16666667s / max=0.16666667s / anim=1.3s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 487 (+11/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=925 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_VitalityDrain.G1.cast; fire_fx=FC_WI_VitalityDrain.G1.fire; hit_fx=FC_WI_VitalityDrain.G1.hit
24. **Animações e efeitos sonoros:** motion=VitalityDrain; voice=b_attack_sfire_a; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3645"`); `skill_tree.xml` (`skillId="3645"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 487 (+11/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3646] Boon of Peace III (`WI_AbsenceSoul_G3`)

1. **Skill ID:** `3646`
2. **Nome original:** `WI_AbsenceSoul_G3`
3. **Nome apresentado no cliente:** Boon of Peace III
4. **Descrição original:** Decreases the Enmity of all enemies within 5m.
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Active`), efeitos: e1=HostileUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Debuff` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=NPC
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=594`)
13. **Motion time:** motion=alterfire (instant=True, speed=100); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 105 (+2/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 HostileUp(r1=0, r2=-120000, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_AbsenceSoul.G1.fire; hit_fx=FC_WI_AbsenceSoul.G1.hit
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3646"`); `skill_tree.xml` (`skillId="3646"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HostileUpEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=HostileUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 105 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3647] Big Magma Eruption III (`WI_Light_Stigma_VolcanicFlame_G3`)

1. **Skill ID:** `3647`
2. **Nome original:** `WI_Light_Stigma_VolcanicFlame_G3`
3. **Nome apresentado no cliente:** Big Magma Eruption III
4. **Descrição original:** Deals [%e1.DelayedSpellATK_Instant.Damage] magical fire damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within a 10m radius of the target after [%e1.DelayedSpellATK_Instant.DelayedTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=DelayedSpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=PC_LIGHT, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `2000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=570`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 592 (+8/lv)
15. **Valores de dano ou cura:** e1 DelayedSpellATK_Instant: base=2043 delta=25 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_VolcanicFlame.G1.cast; fire_fx=FC_wi_VolcanicFlame.G1.fire; hit_fx=FC_wi_VolcanicFlame.G1.hit; interval_hit_fx=FC_wi_VolcanicFlame.G1.interval; pre_fx=skill_wi_VolcanicFlame.VolcanicFlame.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3647"`); `skill_tree.xml` (`skillId="3647"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DelayedSpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DelayedSpellATK_Instant conforme cliente 5.0 (cast=2000ms, cd=60000ms, MP 592 (+8/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3648] Flame Cage V (`WI_FlameCage_G5`)

1. **Skill ID:** `3648`
2. **Nome original:** `WI_FlameCage_G5`
3. **Nome apresentado no cliente:** Flame Cage V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] magical fire damage on a target within [%First_Target_Valid_Distance]m of you, and deals further [%e2.SpellATK.Damage] damage every [%e2.SpellATK.CheckTime] for [%e2.SpellATK.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=SpellATK.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=114`)
13. **Motion time:** motion=Normalfire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 102 (+2/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=295 delta=7 elem=Fire; e2 SpellATK (DoT/HoT): val=0 tick=3000ms
16. **Multiplicadores e atributos envolvidos:** PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 15000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evonormal.cast_evonormal.cast_fire_lv3; fire_fx=FC_fire_evonormal.fire_evonormal.fire_lv3; hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2; interval_hit_fx=skill_dimensionalclow.dimensionalclow.hit_fire2
24. **Animações e efeitos sonoros:** motion=Normalfire; voice=b_attack_fire_b; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3648"`); `skill_tree.xml` (`skillId="3648"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=SpellATK conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 102 (+2/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3649] Flame Spray IV (`WI_FlameStrike_G4`)

1. **Skill ID:** `3649`
2. **Nome original:** `WI_FlameStrike_G4`
3. **Nome apresentado no cliente:** Flame Spray IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on a target within a [%First_Target_Valid_Distance]m radius. Deals additional damage when the target is an NPC. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `3500 ms`
12. **Cooldown:** `30000 ms` (`delay_id=564`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1105 (+24/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3259 delta=70 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=70%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_FlameStrike.G1.cast; fire_fx=FC_WI_FlameStrike.G1.fire; hit_fx=FC_WI_FlameStrike.G1.hit; pre_fx=FC_WI_FlameStrike.G1.pre
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=b_attack_sfire_a; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3649"`); `skill_tree.xml` (`skillId="3649"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=3500ms, cd=30000ms, MP 1105 (+24/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3650] Flaming Meteor III (`WI_Meteor_G3`)

1. **Skill ID:** `3650`
2. **Nome original:** `WI_Meteor_G3`
3. **Nome apresentado no cliente:** Flaming Meteor III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] magical fire damage to enemies around 5m from a point within [%First_Target_Valid_Distance]m of you, and also has a chance to stun them for [%e2.Stun.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Point, Dist=25m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=606`)
13. **Motion time:** motion=Pointfire2 (instant=False, speed=100); min=0.73333335s / max=0.73333335s / anim=1.3333334s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 298 (+7/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=782 delta=17 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (30%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_evopoint.cast_evopoint.cast_fire_2h_lv3; fire_fx=FC_fire_evopoint.pointfire2.fire_lv3; hit_fx=FC_WI_Meteor.G1.hit; pre_fx=skill_wi_meteor.meteor.pre
24. **Animações e efeitos sonoros:** motion=Pointfire2; voice=b_attack_fire_a; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3650"`); `skill_tree.xml` (`skillId="3650"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 298 (+7/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3651] Illusion Storm VI (`WI_IllusionStorm_G6`)

1. **Skill ID:** `3651`
2. **Nome original:** `WI_IllusionStorm_G6`
3. **Nome apresentado no cliente:** Illusion Storm VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 targets within a 10m radius. Targets are stunned for [%e2.Stun.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=10m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=558`)
13. **Motion time:** motion=Pointfire4 (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=1.1666667s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 759 (+15/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=624 delta=13 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_IllusionStorm.G1.fire; hit_fx=FC_WI_IllusionStorm.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=Pointfire4; voice=N/A; sounds=Sounds/motion/swish_2.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3651"`); `skill_tree.xml` (`skillId="3651"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 759 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3796] Boost Magic Suppression I (`P_StatBoostMSBR_G1`)

1. **Skill ID:** `3796`
2. **Nome original:** `P_StatBoostMSBR_G1`
3. **Nome apresentado no cliente:** Boost Magic Suppression I
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 10 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3796`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoostResist:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3796"`); `skill_tree.xml` (`skillId="3796"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3797] Boost Magic Suppression II (`P_StatBoostMSBR_G2`)

1. **Skill ID:** `3797`
2. **Nome original:** `P_StatBoostMSBR_G2`
3. **Nome apresentado no cliente:** Boost Magic Suppression II
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 22 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3797`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoostResist:120)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3797"`); `skill_tree.xml` (`skillId="3797"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3798] Boost Magic Suppression III (`P_StatBoostMSBR_G3`)

1. **Skill ID:** `3798`
2. **Nome original:** `P_StatBoostMSBR_G3`
3. **Nome apresentado no cliente:** Boost Magic Suppression III
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 34 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3798`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoostResist:140)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3798"`); `skill_tree.xml` (`skillId="3798"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3799] Boost Magic Suppression IV (`P_StatBoostMSBR_G4`)

1. **Skill ID:** `3799`
2. **Nome original:** `P_StatBoostMSBR_G4`
3. **Nome apresentado no cliente:** Boost Magic Suppression IV
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 48 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3799`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoostResist:160)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3799"`); `skill_tree.xml` (`skillId="3799"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3800] Boost Magic Suppression V (`P_StatBoostMSBR_G5`)

1. **Skill ID:** `3800`
2. **Nome original:** `P_StatBoostMSBR_G5`
3. **Nome apresentado no cliente:** Boost Magic Suppression V
4. **Descrição original:** Boosts [%e1.StatBoost.StatName].
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 60 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3800`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoostResist:180)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3800"`); `skill_tree.xml` (`skillId="3800"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3803] Graspbreaker I (`WI_CrystalMirror_G1`)

1. **Skill ID:** `3803`
2. **Nome original:** `WI_CrystalMirror_G1`
3. **Nome apresentado no cliente:** Graspbreaker I
4. **Descrição original:** Teleports you backwards [%e1.RandomMoveLoc.Distance]m, restoring mobility and full movement speed. Chain Skill Level 2 Winter Binding – Graspbreaker
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 58 (WIZARD, race=ALL, auto=False, stigma=False), Lv 59 (WIZARD, race=ALL, auto=False, stigma=False), Lv 60 (WIZARD, race=ALL, auto=False, stigma=False), Lv 61 (WIZARD, race=ALL, auto=False, stigma=False), Lv 62 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainN_1th (count=1)
9. **Restrições:** CancelRate=30
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=925`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 100 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=10, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainN_2th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainN_1th (precount=1)
23. **Efeitos visuais:** hit_fx=FC_WI_CrystalMirror.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3803"`); `skill_tree.xml` (`skillId="3803"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 100 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; instant_skill: None -> true
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3804] Fire of Magic Power I (`WI_MagicalFlame_G1`)

1. **Skill ID:** `3804`
2. **Nome original:** `WI_MagicalFlame_G1`
3. **Nome apresentado no cliente:** Fire of Magic Power I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and knocks them back. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=926`)
13. **Motion time:** motion=MagicalFlame (instant=False, speed=100); min=0.36s / max=0.36s / anim=1.5000005s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1133 (+33/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2840 delta=62 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=-60, critMod=50
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_MagicalFlame.G1.cast; fire_fx=FC_WI_MagicalFlame.G1.fire; hit_fx=FC_WI_MagicalFlame.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_WI_MagicalFlame.G1.ammo
24. **Animações e efeitos sonoros:** motion=MagicalFlame; voice=b_attack_sfire_a; sounds=Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3804"`); `skill_tree.xml` (`skillId="3804"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=4000ms, cd=60000ms, MP 1133 (+33/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3805] Embers I (`WI_ChainBurn_G1`)

1. **Skill ID:** `3805`
2. **Nome original:** `WI_ChainBurn_G1`
3. **Nome apresentado no cliente:** Embers I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m. Chain Skill Level 3 Blaze – Embers
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False), Lv 63 (WIZARD, race=ALL, auto=False, stigma=False), Lv 64 (WIZARD, race=ALL, auto=False, stigma=False), Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Prechain: MWE_ChainA_2th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `16000 ms` (`delay_id=927`)
13. **Motion time:** motion=ChainBurn (instant=False, speed=100); min=0.7s / max=0.7s / anim=1.8000001s (60 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 113 (+3/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=986 delta=26 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=MWE_ChainA_3th (time=3000ms, prob=100%, alter=False, self=1); pre=MWE_ChainA_2th (precount=1)
23. **Efeitos visuais:** cast_fx=FC_WI_ChainBurn.G1.cast; fire_fx=FC_WI_ChainBurn.G1.fire; hit_fx=FC_WI_ChainBurn.G1.hit
24. **Animações e efeitos sonoros:** motion=ChainBurn; voice=b_attack_sfire_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3805"`); `skill_tree.xml` (`skillId="3805"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=16000ms, MP 113 (+3/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed
30. **Correções realizadas:** chain_skill_prob: 100 -> removed
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3828] Vaizel's Wisdom I (`WI_ArcaneBoost_new_G1`)

1. **Skill ID:** `3828`
2. **Nome original:** `WI_ArcaneBoost_new_G1`
3. **Nome apresentado no cliente:** Vaizel's Wisdom I
4. **Descrição original:** Spell casting time decreased by [%e1.BoostSkillCastingTime.CastingBonus]%% for [%e1.BoostSkillCastingTime.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 13 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=595`)
13. **Motion time:** motion=Buff (instant=True, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 229 (+0/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:25)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_wi_QuickCasting.G1.cast; fire_fx=FC_wi_QuickCasting.G1.fire
24. **Animações e efeitos sonoros:** motion=Buff; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3828"`); `skill_tree.xml` (`skillId="3828"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 229 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_WI_ArcaneBoost_G1 -> Vaizel's Wisdom I; name_pt: STR_SKILL_WI_ArcaneBoost_G1 -> Vaizel's Wisdom I; instant_skill: None -> true
30. **Correções realizadas:** name_en: STR_SKILL_WI_ArcaneBoost_G1 -> Vaizel's Wisdom I; name_pt: STR_SKILL_WI_ArcaneBoost_G1 -> Vaizel's Wisdom I; instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3849] Breath of the Wind (`WI_DefendSeal_AD_G1`)

1. **Skill ID:** `3849`
2. **Nome original:** `WI_DefendSeal_AD_G1`
3. **Nome apresentado no cliente:** Breath of the Wind
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value] and [%e4.StatUp.StatName] by [%e4.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=StatUp, e4=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 276 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoostResist:200, Speed:7); e2 StatUp(MagicalSkillBoost:150, MagicalHItAccuracy:100); e3 StatUp(mpRegen:90); e4 StatUp(ElementalDefendall:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms; e3: 1800000ms; e4: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.DefendArmor.fire_N
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3849"`); `skill_tree.xml` (`skillId="3849"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=StatUp, e4=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 276 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3987] Zikel’s Eye (`WI_ArcanePower_AD_G1`)

1. **Skill ID:** `3987`
2. **Nome original:** `WI_ArcanePower_AD_G1`
3. **Nome apresentado no cliente:** Zikel’s Eye
4. **Descrição original:** Your [%e1.StatUp.StatName] has been increased by [%e1.StatUp.Value]. Passive Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 69 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=596`)
13. **Motion time:** motion=Buff (instant=False, speed=100); min=0.666666s / max=0.666666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:350)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_arcane.Power.fire
24. **Animações e efeitos sonoros:** motion=Buff; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3987"`); `skill_tree.xml` (`skillId="3987"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4237] Remove Shock – Tornado (`SkillSkin_ALL_ShockReflect_G1`)

1. **Skill ID:** `4237`
2. **Nome original:** `SkillSkin_ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock – Tornado
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (WIZARD, race=ALL, auto=False, stigma=False)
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

### [4248] Frost Orb (`WI_HydroImpact_AD_G1`)

1. **Skill ID:** `4248`
2. **Nome original:** `WI_HydroImpact_AD_G1`
3. **Nome apresentado no cliente:** Frost Orb
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Reduces the cooldown of Glacial Shard, Flame Spray, Fire of Magic Power, Inferno, Hurricane Strike and Magic Explosion (Magic Boost) by 2%%.  Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `2000 ms` (`delay_id=602`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=50); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 329 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1331 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=WI_HydroImpact_AD_Proc
23. **Efeitos visuais:** cast_fx=FC_F_WI_IceLance.G1.cast; fire_fx=FC_F_WI_IceLance.G1.fire; hit_fx=FC_F_WI_IceLance.G1.hit_N; ammo_fx=FC_F_WI_IceLance.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4248"`); `skill_tree.xml` (`skillId="4248"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=2000ms, MP 329 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4249] Magic Boost (`WI_ManaBoost_AD_G1`)

1. **Skill ID:** `4249`
2. **Nome original:** `WI_ManaBoost_AD_G1`
3. **Nome apresentado no cliente:** Magic Boost
4. **Descrição original:** For [%e1.BoostSkillCastingTime.RemainTime], you reduce the casting time of your magical skills by [%e1.BoostSkillCastingTime.CastingBonus]%% and increase [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e4.StatUp.StatName] by [%e4.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 1 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=554`)
13. **Motion time:** motion=debuff2 (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 734 (+15/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:20); e2 statup(MagicalSkillBoost:400, PVEAttackRatio:200); e3 StatUp(MagicalHitAccuracy:400); e4 statup(MagicalCritical:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms; e2: 60000ms; e3: 60000ms; e4: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-; e4: pre=e3 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_ManaBoost.G1.fire_N
24. **Animações e efeitos sonoros:** motion=debuff2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4249"`); `skill_tree.xml` (`skillId="4249"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 734 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4258] Stone Skin VII (`MA_StoneSkin_G7`)

1. **Skill ID:** `4258`
2. **Nome original:** `MA_StoneSkin_G7`
3. **Nome apresentado no cliente:** Stone Skin VII
4. **Descrição original:** Forms a protective shield for [%e1.Shield.RemainTime] that has a [%e1.Shield.ConditionProb]%% chance to absorb damage when you receive [%e1.Shield.Condition]. If attacked by another PC, you will suffer less damage. The protective shield remains until it absorbs a total of [%e1.Shield.ShieldValue] damage.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=544`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 412 (+10/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:2146); e2 StatUp(PVPDefendRatio:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 300000ms; e2: 300000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000; e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4258"`); `skill_tree.xml` (`skillId="4258"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield, e2=StatUp conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 412 (+10/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4259] Fire of Magic Power II (`WI_MagicalFlame_G2`)

1. **Skill ID:** `4259`
2. **Nome original:** `WI_MagicalFlame_G2`
3. **Nome apresentado no cliente:** Fire of Magic Power II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m and knocks them back. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 65 (WIZARD, race=ALL, auto=False, stigma=False), Lv 66 (WIZARD, race=ALL, auto=False, stigma=False), Lv 67 (WIZARD, race=ALL, auto=False, stigma=False), Lv 68 (WIZARD, race=ALL, auto=False, stigma=False), Lv 69 (WIZARD, race=ALL, auto=False, stigma=False), Lv 70 (WIZARD, race=ALL, auto=False, stigma=False), Lv 71 (WIZARD, race=ALL, auto=False, stigma=False), Lv 72 (WIZARD, race=ALL, auto=False, stigma=False), Lv 73 (WIZARD, race=ALL, auto=False, stigma=False), Lv 74 (WIZARD, race=ALL, auto=False, stigma=False), Lv 75 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `4000 ms`
12. **Cooldown:** `60000 ms` (`delay_id=926`)
13. **Motion time:** motion=MagicalFlame (instant=False, speed=100); min=0.36s / max=0.36s / anim=1.5000005s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 1133 (+33/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3160 delta=68 elem=Fire
16. **Multiplicadores e atributos envolvidos:** PvE=163%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=-60, critMod=50
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_WI_MagicalFlame.G1.cast; fire_fx=FC_WI_MagicalFlame.G1.fire; hit_fx=FC_WI_MagicalFlame.G1.hit; status_fx=sts_stun.stun.status; ammo_fx=FC_WI_MagicalFlame.G1.ammo
24. **Animações e efeitos sonoros:** motion=MagicalFlame; voice=b_attack_sfire_a; sounds=Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4259"`); `skill_tree.xml` (`skillId="4259"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=4000ms, cd=60000ms, MP 1133 (+33/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 163; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4511] Breath of the Wind (`WI_DefendSeal_AD_G1_EVT`)

1. **Skill ID:** `4511`
2. **Nome original:** `WI_DefendSeal_AD_G1_EVT`
3. **Nome apresentado no cliente:** Breath of the Wind
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value], [%e1.StatUp.StatName2] by [%e1.StatUp.Value2]%%, [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e2.StatUp.StatName2] by [%e2.StatUp.Value2], [%e3.StatUp.StatName] by [%e3.StatUp.Value] and [%e4.StatUp.StatName] by [%e4.StatUp.Value] for [%e1.StatUp.RemainTime].
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=StatUp, e3=StatUp, e4=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 66 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=600`)
13. **Motion time:** motion=heal (instant=True, speed=100); min=0.5s / max=0.5s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 276 (+6/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoostResist:200, Speed:7); e2 StatUp(MagicalSkillBoost:150, MagicalHItAccuracy:100); e3 StatUp(mpRegen:90); e4 StatUp(ElementalDefendall:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 1800000ms; e2: 1800000ms; e3: 1800000ms; e4: 1800000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_WI_Armor.DefendArmor.fire_N
24. **Animações e efeitos sonoros:** motion=heal; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4511"`); `skill_tree.xml` (`skillId="4511"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=StatUp, e3=StatUp, e4=StatUp conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 276 (+6/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4529] Frost Orb (`WI_HydroImpact_AD_G1_EVT`)

1. **Skill ID:** `4529`
2. **Nome original:** `WI_HydroImpact_AD_G1_EVT`
3. **Nome apresentado no cliente:** Frost Orb
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Reduces the cooldown of Glacial Shard, Flame Spray, Fire of Magic Power, Inferno, Hurricane Strike and Magic Explosion (Magic Boost) by 2%%.  Deals additional damage when the target is an NPC.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 66 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `2000 ms` (`delay_id=602`)
13. **Motion time:** motion=Pointfire3 (instant=False, speed=50); min=0.9s / max=0.9s / anim=1.3000001s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 329 (+4/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1331 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=163%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=WI_HydroImpact_AD_Proc
23. **Efeitos visuais:** cast_fx=FC_F_WI_IceLance.G1.cast; fire_fx=FC_F_WI_IceLance.G1.fire; hit_fx=FC_F_WI_IceLance.G1.hit_N; ammo_fx=FC_F_WI_IceLance.G1.ammo
24. **Animações e efeitos sonoros:** motion=Pointfire3; voice=b_attack_water_b; sounds=vattack2, Sounds/motion/swishverb3.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4529"`); `skill_tree.xml` (`skillId="4529"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=2000ms, MP 329 (+4/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 163; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=163% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4530] Magic Boost (`WI_ManaBoost_AD_G1_EVT`)

1. **Skill ID:** `4530`
2. **Nome original:** `WI_ManaBoost_AD_G1_EVT`
3. **Nome apresentado no cliente:** Magic Boost
4. **Descrição original:** For [%e1.BoostSkillCastingTime.RemainTime], you reduce the casting time of your magical skills by [%e1.BoostSkillCastingTime.CastingBonus]%% and increase [%e2.StatUp.StatName] by [%e2.StatUp.Value], [%e3.StatUp.StatName] by [%e3.StatUp.Value], [%e4.StatUp.StatName] by [%e4.StatUp.Value], and [%e2.StatUp.StatName2] by [%e2.StatUp.Value2_type2]%%.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 66 (WIZARD, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `120000 ms` (`delay_id=554`)
13. **Motion time:** motion=debuff2 (instant=False, speed=100); min=0.76666665s / max=0.76666665s / anim=1.0666667s (44 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 734 (+15/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 BoostSkillCastingTime(:20); e2 statup(MagicalSkillBoost:400, PVEAttackRatio:200); e3 StatUp(MagicalHitAccuracy:400); e4 statup(MagicalCritical:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 60000ms; e2: 60000ms; e3: 60000ms; e4: 60000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-; e4: pre=e3 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100; e3: noresist=True, elem=Fire, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_WI_ManaBoost.G1.fire_N
24. **Animações e efeitos sonoros:** motion=debuff2; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4530"`); `skill_tree.xml` (`skillId="4530"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSkillCastingTime, e2=statup, e3=StatUp, e4=statup conforme cliente 5.0 (cast=0ms, cd=120000ms, MP 734 (+15/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_en: STR_SKILL_WI_ManaBoost_AD_G1 -> Magic Boost; name_pt: STR_SKILL_WI_ManaBoost_AD_G1 -> Magic Boost
30. **Correções realizadas:** name_en: STR_SKILL_WI_ManaBoost_AD_G1 -> Magic Boost; name_pt: STR_SKILL_WI_ManaBoost_AD_G1 -> Magic Boost
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8224] Aether's Hold (`OpenAerial`)

1. **Skill ID:** `8224`
2. **Nome original:** `OpenAerial`
3. **Nome apresentado no cliente:** Aether's Hold
4. **Descrição original:** Test
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=OpenAerial.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=1503 (effect1_reserved14)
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

### [8471] Robe of Cold I Effect (`WI_FrozenSeal_G1_Proc`)

1. **Skill ID:** `8471`
2. **Nome original:** `WI_FrozenSeal_G1_Proc`
3. **Nome apresentado no cliente:** Robe of Cold I Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Snare.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=1566 (effect2_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8471`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Snare(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=Skill_FgtStSnacher.FgtStSnacher.Sts_Snacher
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8471"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Snare conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8526] Robe of Cold II Effect (`WI_FrozenSeal_G2_Proc`)

1. **Skill ID:** `8526`
2. **Nome original:** `WI_FrozenSeal_G2_Proc`
3. **Nome apresentado no cliente:** Robe of Cold II Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Snare.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=1586 (effect2_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8526`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Snare(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=Skill_FgtStSnacher.FgtStSnacher.Sts_Snacher
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8526"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Snare conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8590] Wintry Armour I Effect (`WI_IcyShield_G1_Proc`)

1. **Skill ID:** `8590`
2. **Nome original:** `WI_IcyShield_G1_Proc`
3. **Nome apresentado no cliente:** Wintry Armour I Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Snare, e2=slow, e3=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=1433 (effect2_reserved17)
8. **Condições de utilização:** Armas: SWORD, DAGGER, MACE, GREATSWORD, POLEARM, STAFF, BOW, ORB, SPELLBOOK, CHAINBLADE, GAUNTLET, DIMENSIONSWORD, GUN, RUNESWORD
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8590`)
13. **Motion time:** motion=NormalFire (instant=False, speed=100); min=0.66666s / max=0.66666s / anim=1.3333334s (80 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Snare(:30); e2 slow(:-30); e3 BoostSkillCastingTime(:-20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 2000ms; e2: 2000ms; e3: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=100; e2: noresist=True, elem=Air, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=Skill_FgtStSnacher.FgtStSnacher.Sts_Snacher
24. **Animações e efeitos sonoros:** motion=NormalFire; voice=N/A; sounds=Sounds/motion/stepnoise1.ogg, Sounds/motion/swing07.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8590"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SlowEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Snare, e2=slow, e3=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** effects: added missing e3 BoostSkillCastingTime BOOST_CASTING_TIME -20% (2000ms)
30. **Correções realizadas:** effects: added missing e3 BoostSkillCastingTime BOOST_CASTING_TIME -20% (2000ms)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [8674] Signet Silence Effect (`ALL_StunLike_G1_Dispel`)

1. **Skill ID:** `8674`
2. **Nome original:** `ALL_StunLike_G1_Dispel`
3. **Nome apresentado no cliente:** Signet Silence Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/None` (`Active`), efeitos: e1=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `None` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=1430 (penalty_skill_succ)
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

### [8690] Robe of Cold III Effect (`WI_FrozenSeal_G3_Proc`)

1. **Skill ID:** `8690`
2. **Nome original:** `WI_FrozenSeal_G3_Proc`
3. **Nome apresentado no cliente:** Robe of Cold III Effect
4. **Descrição original:** Sem descrição textual no cliente
5. **Descrição técnica do comportamento:** `Magical/Debuff` (`Provoked`), efeitos: e1=Snare.
6. **Tipo de habilidade:** `Provoked` / `Magical` / `Debuff` (slot=`Debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2210 (effect2_reserved17)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=DebuffPhy (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8690`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Snare(:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=Skill_FgtStSnacher.FgtStSnacher.Sts_Snacher
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8690"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Snare conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8771] Dark Illusions I (Effect) (`WI_TurnedMirror_G1_sys`)

1. **Skill ID:** `8771`
2. **Nome original:** `WI_TurnedMirror_G1_sys`
3. **Nome apresentado no cliente:** Dark Illusions I (Effect)
4. **Descrição original:** Dark Illusions I (Effect)
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=OneTimeBoostSkillAttack.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=2534 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=8771`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 OneTimeBoostSkillAttack(r1=0, r2=20, r17=)
19. **Duração dos efeitos:** e1: 10000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** status_fx=FC_WI_TurnedMirror.G1.sts
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="8771"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/OneTimeBoostSkillAttackEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=OneTimeBoostSkillAttack conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e1 OneTimeBoostSkillAttack: added missing MAGICAL_ACCURACY +3000 (reserved11=3000)
30. **Correções realizadas:** e1 OneTimeBoostSkillAttack: added missing MAGICAL_ACCURACY +3000 (reserved11=3000)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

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

### [9252] Frost Orb Bonus Effect (`WI_HydroImpact_AD_Proc`)

1. **Skill ID:** `9252`
2. **Nome original:** `WI_HydroImpact_AD_Proc`
3. **Nome apresentado no cliente:** Frost Orb Bonus Effect
4. **Descrição original:** Frost Orb Bonus Effect
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SkillCooltimeReset.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4248 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9252`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SkillCooltimeReset(r1=Delay_ID, r2=554, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=0, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9252"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillCooltimeReset conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Provoca até 6 inimigos a 7m do espírito, aumentando assim sua ira. Se o alvo for um jogador, sua raiva provavelmente será direcionada a você. -> Frost Orb Bonus Effect; delay_ids: None -> 554 556 564 926 601 747
30. **Correções realizadas:** name_pt: Provoca até 6 inimigos a 7m do espírito, aumentando assim sua ira. Se o alvo for um jogador, sua raiva provavelmente será direcionada a você. -> Frost Orb Bonus Effect; delay_ids: None -> 554 556 564 926 601 747
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)
