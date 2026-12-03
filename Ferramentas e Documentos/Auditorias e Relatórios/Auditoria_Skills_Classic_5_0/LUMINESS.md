# Inventário Técnico de Skills — LUMINESS (incl. base ORCHESTRATOR) (Aion Classic 5.0)

## A. Identificação da Classe

- **Nome:** LUMINESS (incl. base ORCHESTRATOR)
- **Class ID:** `19`
- **Classes de referência no cliente oficial:** `LUMINES`
- **Quantidade total de magias (diretas + subskills/procs/penalties):** `270` (`259` diretas + `11` relacionadas)
- **Quantidade de magias passivas:** `62`
- **Quantidade de magias ativas (Active/Toggle/Maintain/Charge/Provoked):** `208`
- **Quantidade de chains:** `25`
- **Quantidade de magias com comportamento Java próprio:** `66`
- **Quantidade de magias corrigidas:** `206`
- **Quantidade de magias que já estavam corretas:** `64`
- **Quantidade de magias que necessitaram de novos comportamentos Java:** `130`

> **Referências relativas:** Fonte oficial extraída em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data/skills/client_skills.xml` (confirmado via engenharia reversa do binário oficial como perfil `BASE` / `g_ServerType=1`); servidor de referência em `Código Fonte - Emulador/game-server-gameforge/`.

- Java/XML: NOVO `BlinkAtkEffect` (`LU_BackAttack_G1..G6`); `dimensionsword` motions; `9023`/`9024` `BoostSkillCastingTime` sinal corrigido; 194 motions + 196 `DIMENSIONSWORD`; Sweep: `3239..3244/3751` e `9009..9022` `MAGIC_SKILL_BOOST_RESIST` sinal corrigido para negativo.

---

## B. Inventário Individual das Magias

### [4] Basic Garment (`P_EQUIP_EnhancedCloth_G1`)

1. **Skill ID:** `4`
2. **Nome original:** `P_EQUIP_EnhancedCloth_G1`
3. **Nome apresentado no cliente:** Basic Garment
4. **Descrição original:** Allows you to wear clothing. A skill to be proud of.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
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

### [67] Basic Clothing Proficiency (`P_EQUIP_EnhancedRobe_G1`)

1. **Skill ID:** `67`
2. **Nome original:** `P_EQUIP_EnhancedRobe_G1`
3. **Nome apresentado no cliente:** Basic Clothing Proficiency
4. **Descrição original:** Allows you to wear cloth armour.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Amr_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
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

### [1968] Remove Shock I (`ALL_ShockReflect_G1`)

1. **Skill ID:** `1968`
2. **Nome original:** `ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock I
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (LUMINES, race=ALL, auto=False, stigma=False)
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

### [3213] Le-La-Fa Luminance I (`LU_tele_G1`)

1. **Skill ID:** `3213`
2. **Nome original:** `LU_tele_G1`
3. **Nome apresentado no cliente:** Le-La-Fa Luminance I
4. **Descrição original:** Teleport to a target within [%First_Target_Valid_Distance]m, deal [%e2.SpellATK_Instant.FixDamage] water damage and stun them for [%e3.Stun.RemainTime]. Erects a shield that blocks up to 486 damage. Multicast 3 times. After using you can use another individual skill.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=MoveLocation, e2=SpellATK_Instant, e3=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=30; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=919`)
13. **Motion time:** motion=Nenhum (instant=True, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** MP 5 (+0/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=157 delta=3 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Stun(:)
18. **Efeitos secundários:** e1 MoveLocation(r1=0, r2=25, r17=)
19. **Duração dos efeitos:** e3: 1000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Water, accMod=0, critMod=100; e3: noresist=False, elem=water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** cat=LU_ChainD_1th (time=10000ms, prob=100%, alter=True, self=3); penalty=LU_teleshield_G1
23. **Efeitos visuais:** fire_fx=FC_ST_tele.G1.fire; hit_fx=FC_ST_tele.G1.hit
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3213"`); `skill_tree.xml` (`skillId="3213"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveLocationEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveLocation, e2=SpellATK_Instant, e3=Stun conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 5 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 30; chain_skill_prob: 100 -> removed; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; value: None -> 5
30. **Correções realizadas:** cancel_rate: None -> 30; chain_skill_prob: 100 -> removed; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; value: None -> 5
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3214] Le-La-Fa Blessing I (`LU_teleshield_G1`)

1. **Skill ID:** `3214`
2. **Nome original:** `LU_teleshield_G1`
3. **Nome apresentado no cliente:** Le-La-Fa Blessing I
4. **Descrição original:** Le-La-Fa Blessing I
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Shield.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3213 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=0`)
13. **Motion time:** motion=alterfire (instant=True, speed=50); min=0.7s / max=0.7s / anim=1.6666667s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Shield(:486)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 180000ms
20. **Probabilidades de ativação:** e1: pre=- (100%) cond=EveryHit prob=1000
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_cast_alterfire.cast_alterfire.cast; fire_fx=FC_fire_alterfire.fire_alterfire.fire_speed50; hit_fx=skill_dmgshield.dmgshield.hit_shield_a; interval_hit_fx=skill_dmgshield.dmgshield.hit_absorb_b
24. **Animações e efeitos sonoros:** motion=alterfire; voice=b_buff_b; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3214"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ShieldEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Shield conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** instant_skill: None -> true
30. **Correções realizadas:** instant_skill: None -> true
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3215] Winged Magic I (`LU_SeraphicEnergy_G1`)

1. **Skill ID:** `3215`
2. **Nome original:** `LU_SeraphicEnergy_G1`
3. **Nome apresentado no cliente:** Winged Magic I
4. **Descrição original:** Boosts magic attack by [%e1.BoostSpellAttackEffect.EffectBonus1]%% while flying.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=BoostSpellAttackEffect.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 10 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3215`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3215"`); `skill_tree.xml` (`skillId="3215"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSpellAttackEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostSpellAttackEffect conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3216] Flight: Luminess’ Blessing (`LU_LuminesGift_G1`)

1. **Skill ID:** `3216`
2. **Nome original:** `LU_LuminesGift_G1`
3. **Nome apresentado no cliente:** Flight: Luminess’ Blessing
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by [%e1.StatBoost.FixValue], [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue] and [%e3.StatBoost.StatName] by [%e3.StatBoost.RateValue]%% while flying.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost, e3=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 25 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3216`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3216"`); `skill_tree.xml` (`skillId="3216"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost, e3=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3217] Transcendence I (`LU_P_Exceed_G1`)

1. **Skill ID:** `3217`
2. **Nome original:** `LU_P_Exceed_G1`
3. **Nome apresentado no cliente:** Transcendence I
4. **Descrição original:** If [%e1.CondSkillLauncher.ConditionStat] falls below [%e1.CondSkillLauncher.Condition]%%, damage taken is reduced and movement and flight speed are increased. Also boosts resistance to all Altered States.
5. **Descrição técnica do comportamento:** `Magical/None` (`Passive`), efeitos: e1=CondSkillLauncher.
6. **Tipo de habilidade:** `Passive` / `Magical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=880`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 CondSkillLauncher(HP:0)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3217"`); `skill_tree.xml` (`skillId="3217"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/CondSkillLauncherEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=CondSkillLauncher conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3218] Transcendence I Effect (`LU_P_Exceed_Proc`)

1. **Skill ID:** `3218`
2. **Nome original:** `LU_P_Exceed_Proc`
3. **Nome apresentado no cliente:** Transcendence I Effect
4. **Descrição original:** Transcendence I Effect
5. **Descrição técnica do comportamento:** `Physical/None` (`Provoked`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Provoked` / `Physical` / `None` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3217 (effect1_reserved3)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=0m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3218`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:320)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3218"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3219] Mortal Storm (`ALL_GlideATK_LU`)

1. **Skill ID:** `3219`
2. **Nome original:** `ALL_GlideATK_LU`
3. **Nome apresentado no cliente:** Mortal Storm
4. **Descrição original:** Charges at a target within [%First_Target_Valid_Distance]m, inflicts [%e2.SpellATK_Instant.FixDamage] fire damage to the target and enemies within 3m and paralyses them for 2 seconds.
5. **Descrição técnica do comportamento:** `Physical/Attack` (`Active`), efeitos: e1=MoveLocation, e2=SpellATK_Instant, e3=Paralyze.
6. **Tipo de habilidade:** `Active` / `Physical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD; Requer planando (gliding)
9. **Restrições:** TargetFly=ground; CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=25m (awr=False), Range=Area, Opt1=3m, MaxCount=4, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=756`)
13. **Motion time:** motion=AirDash (instant=False, speed=100); min=0.1s / max=0.1s / anim=0.3333333s (64 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=958 delta=11 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e3 Paralyze(:)
18. **Efeitos secundários:** e1 MoveLocation(r1=0, r2=35, r17=)
19. **Duração dos efeitos:** e3: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e2 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=Fire, accMod=0, critMod=100; e3: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_AirDash.A.Fire; hit_fx=FC_AirDash.A.Hit
24. **Animações e efeitos sonoros:** motion=AirDash; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3219"`); `skill_tree.xml` (`skillId="3219"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MoveLocationEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/ParalyzeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=MoveLocation, e2=SpellATK_Instant, e3=Paralyze conforme cliente 5.0 (cast=0ms, cd=60000ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; glide_only: None -> true; name: None -> AirDash; weapon: None -> DIMENSIONSWORD; Java Core: restrição glide_only em PlayerRestrictions + correção MoveLocationEffect AoE
30. **Correções realizadas:** cancel_rate: None -> 10; glide_only: None -> true; name: None -> AirDash; weapon: None -> DIMENSIONSWORD; Java Core: restrição glide_only em PlayerRestrictions + correção MoveLocationEffect AoE
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3220] Basic Rapier Training (`P_EQUIP_2H_DimensionSword_G1`)

1. **Skill ID:** `3220`
2. **Nome original:** `P_EQUIP_2H_DimensionSword_G1`
3. **Nome apresentado no cliente:** Basic Rapier Training
4. **Descrição original:** Allows you to use rapiers.
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=Wpn_Mastery.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3220`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3220"`); `skill_tree.xml` (`skillId="3220"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponMasteryEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Wpn_Mastery conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3221] Le I (`LU_BlendA_G1`)

1. **Skill ID:** `3221`
2. **Nome original:** `LU_BlendA_G1`
3. **Nome apresentado no cliente:** Le I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 2 (LUMINES, race=ALL, auto=False, stigma=False), Lv 3 (LUMINES, race=ALL, auto=False, stigma=False), Lv 4 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 22 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=37 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3221"`); `skill_tree.xml` (`skillId="3221"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 22 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3222] Le II (`LU_BlendA_G2`)

1. **Skill ID:** `3222`
2. **Nome original:** `LU_BlendA_G2`
3. **Nome apresentado no cliente:** Le II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 5 (LUMINES, race=ALL, auto=False, stigma=False), Lv 6 (LUMINES, race=ALL, auto=False, stigma=False), Lv 7 (LUMINES, race=ALL, auto=False, stigma=False), Lv 8 (LUMINES, race=ALL, auto=False, stigma=False), Lv 9 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 28 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=51 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3222"`); `skill_tree.xml` (`skillId="3222"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 28 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3223] Le III (`LU_BlendA_G3`)

1. **Skill ID:** `3223`
2. **Nome original:** `LU_BlendA_G3`
3. **Nome apresentado no cliente:** Le III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 34 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=23 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3223"`); `skill_tree.xml` (`skillId="3223"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 34 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3224] Le IV (`LU_BlendA_G4`)

1. **Skill ID:** `3224`
2. **Nome original:** `LU_BlendA_G4`
3. **Nome apresentado no cliente:** Le IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 69 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=102 delta=18 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3224"`); `skill_tree.xml` (`skillId="3224"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 69 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3225] Le V (`LU_BlendA_G5`)

1. **Skill ID:** `3225`
2. **Nome original:** `LU_BlendA_G5`
3. **Nome apresentado no cliente:** Le V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 115 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=141 delta=20 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3225"`); `skill_tree.xml` (`skillId="3225"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 115 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3226] Le VI (`LU_BlendA_G6`)

1. **Skill ID:** `3226`
2. **Nome original:** `LU_BlendA_G6`
3. **Nome apresentado no cliente:** Le VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 147 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=198 delta=22 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3226"`); `skill_tree.xml` (`skillId="3226"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 147 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3227] La I (`LU_BlendB_G1`)

1. **Skill ID:** `3227`
2. **Nome original:** `LU_BlendB_G1`
3. **Nome apresentado no cliente:** La I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 2 (LUMINES, race=ALL, auto=False, stigma=False), Lv 3 (LUMINES, race=ALL, auto=False, stigma=False), Lv 4 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 24 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=41 delta=10 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3227"`); `skill_tree.xml` (`skillId="3227"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 24 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3228] La II (`LU_BlendB_G2`)

1. **Skill ID:** `3228`
2. **Nome original:** `LU_BlendB_G2`
3. **Nome apresentado no cliente:** La II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 5 (LUMINES, race=ALL, auto=False, stigma=False), Lv 6 (LUMINES, race=ALL, auto=False, stigma=False), Lv 7 (LUMINES, race=ALL, auto=False, stigma=False), Lv 8 (LUMINES, race=ALL, auto=False, stigma=False), Lv 9 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 31 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=56 delta=12 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3228"`); `skill_tree.xml` (`skillId="3228"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 31 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3229] La III (`LU_BlendB_G3`)

1. **Skill ID:** `3229`
2. **Nome original:** `LU_BlendB_G3`
3. **Nome apresentado no cliente:** La III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 42 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=79 delta=15 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3229"`); `skill_tree.xml` (`skillId="3229"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 42 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3230] La IV (`LU_BlendB_G4`)

1. **Skill ID:** `3230`
2. **Nome original:** `LU_BlendB_G4`
3. **Nome apresentado no cliente:** La IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 75 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=110 delta=18 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3230"`); `skill_tree.xml` (`skillId="3230"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 75 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3231] La V (`LU_BlendB_G5`)

1. **Skill ID:** `3231`
2. **Nome original:** `LU_BlendB_G5`
3. **Nome apresentado no cliente:** La V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 96 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=155 delta=20 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3231"`); `skill_tree.xml` (`skillId="3231"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 96 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3232] La VI (`LU_BlendB_G6`)

1. **Skill ID:** `3232`
2. **Nome original:** `LU_BlendB_G6`
3. **Nome apresentado no cliente:** La VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 126 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=217 delta=22 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3232"`); `skill_tree.xml` (`skillId="3232"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 126 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3233] Fa I (`LU_BlendC_G1`)

1. **Skill ID:** `3233`
2. **Nome original:** `LU_BlendC_G1`
3. **Nome apresentado no cliente:** Fa I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 2 (LUMINES, race=ALL, auto=False, stigma=False), Lv 3 (LUMINES, race=ALL, auto=False, stigma=False), Lv 4 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 24 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=44 delta=11 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3233"`); `skill_tree.xml` (`skillId="3233"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 24 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3234] Fa II (`LU_BlendC_G2`)

1. **Skill ID:** `3234`
2. **Nome original:** `LU_BlendC_G2`
3. **Nome apresentado no cliente:** Fa II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 5 (LUMINES, race=ALL, auto=False, stigma=False), Lv 6 (LUMINES, race=ALL, auto=False, stigma=False), Lv 7 (LUMINES, race=ALL, auto=False, stigma=False), Lv 8 (LUMINES, race=ALL, auto=False, stigma=False), Lv 9 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 33 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=63 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3234"`); `skill_tree.xml` (`skillId="3234"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 33 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3235] Fa III (`LU_BlendC_G3`)

1. **Skill ID:** `3235`
2. **Nome original:** `LU_BlendC_G3`
3. **Nome apresentado no cliente:** Fa III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 43 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=87 delta=16 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3235"`); `skill_tree.xml` (`skillId="3235"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 43 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3236] Fa IV (`LU_BlendC_G4`)

1. **Skill ID:** `3236`
2. **Nome original:** `LU_BlendC_G4`
3. **Nome apresentado no cliente:** Fa IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 84 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=121 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3236"`); `skill_tree.xml` (`skillId="3236"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 84 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3237] Fa V (`LU_BlendC_G5`)

1. **Skill ID:** `3237`
2. **Nome original:** `LU_BlendC_G5`
3. **Nome apresentado no cliente:** Fa V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 108 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=171 delta=21 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3237"`); `skill_tree.xml` (`skillId="3237"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 108 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3238] Fa VI (`LU_BlendC_G6`)

1. **Skill ID:** `3238`
2. **Nome original:** `LU_BlendC_G6`
3. **Nome apresentado no cliente:** Fa VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 141 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=240 delta=23 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3238"`); `skill_tree.xml` (`skillId="3238"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 141 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3239] Li I (`LU_BlendE_G1`)

1. **Skill ID:** `3239`
2. **Nome original:** `LU_BlendE_G1`
3. **Nome apresentado no cliente:** Li I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 4 (LUMINES, race=ALL, auto=False, stigma=False), Lv 5 (LUMINES, race=ALL, auto=False, stigma=False), Lv 6 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 26 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=43 delta=12 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3239"`); `skill_tree.xml` (`skillId="3239"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 26 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3240] Li II (`LU_BlendE_G2`)

1. **Skill ID:** `3240`
2. **Nome original:** `LU_BlendE_G2`
3. **Nome apresentado no cliente:** Li II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 7 (LUMINES, race=ALL, auto=False, stigma=False), Lv 8 (LUMINES, race=ALL, auto=False, stigma=False), Lv 9 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 29 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=61 delta=14 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3240"`); `skill_tree.xml` (`skillId="3240"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 29 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3241] Li III (`LU_BlendE_G3`)

1. **Skill ID:** `3241`
2. **Nome original:** `LU_BlendE_G3`
3. **Nome apresentado no cliente:** Li III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 35 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=85 delta=17 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3241"`); `skill_tree.xml` (`skillId="3241"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 35 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3242] Li IV (`LU_BlendE_G4`)

1. **Skill ID:** `3242`
2. **Nome original:** `LU_BlendE_G4`
3. **Nome apresentado no cliente:** Li IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 54 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=118 delta=20 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3242"`); `skill_tree.xml` (`skillId="3242"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 54 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3243] Li V (`LU_BlendE_G5`)

1. **Skill ID:** `3243`
2. **Nome original:** `LU_BlendE_G5`
3. **Nome apresentado no cliente:** Li V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 58 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=165 delta=22 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3243"`); `skill_tree.xml` (`skillId="3243"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 58 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3244] Li VI (`LU_BlendE_G6`)

1. **Skill ID:** `3244`
2. **Nome original:** `LU_BlendE_G6`
3. **Nome apresentado no cliente:** Li VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 64 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=231 delta=25 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3244"`); `skill_tree.xml` (`skillId="3244"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 64 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3245] Seal I (`LU_BurstE_G1`)

1. **Skill ID:** `3245`
2. **Nome original:** `LU_BurstE_G1`
3. **Nome apresentado no cliente:** Seal I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 4 (LUMINES, race=ALL, auto=False, stigma=False), Lv 5 (LUMINES, race=ALL, auto=False, stigma=False), Lv 6 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 42 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=250 delta=11 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BurstE.G1.fire; hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3245"`); `skill_tree.xml` (`skillId="3245"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 42 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3246] Seal II (`LU_BurstE_G2`)

1. **Skill ID:** `3246`
2. **Nome original:** `LU_BurstE_G2`
3. **Nome apresentado no cliente:** Seal II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 10 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 7 (LUMINES, race=ALL, auto=False, stigma=False), Lv 8 (LUMINES, race=ALL, auto=False, stigma=False), Lv 9 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 56 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=325 delta=13 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3246"`); `skill_tree.xml` (`skillId="3246"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 56 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3247] Seal III (`LU_BurstE_G3`)

1. **Skill ID:** `3247`
2. **Nome original:** `LU_BurstE_G3`
3. **Nome apresentado no cliente:** Seal III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 72 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=425 delta=16 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3247"`); `skill_tree.xml` (`skillId="3247"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 72 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3248] Seal IV (`LU_BurstE_G4`)

1. **Skill ID:** `3248`
2. **Nome original:** `LU_BurstE_G4`
3. **Nome apresentado no cliente:** Seal IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 94 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=553 delta=19 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3248"`); `skill_tree.xml` (`skillId="3248"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 94 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3249] Seal V (`LU_BurstE_G5`)

1. **Skill ID:** `3249`
2. **Nome original:** `LU_BurstE_G5`
3. **Nome apresentado no cliente:** Seal V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 124 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=719 delta=21 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3249"`); `skill_tree.xml` (`skillId="3249"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 124 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3250] Seal VI (`LU_BurstE_G6`)

1. **Skill ID:** `3250`
2. **Nome original:** `LU_BurstE_G6`
3. **Nome apresentado no cliente:** Seal VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 160 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=935 delta=23 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3250"`); `skill_tree.xml` (`skillId="3250"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 160 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3251] Attack Speed Boost I (`LU_P_ATKSpeed_G1`)

1. **Skill ID:** `3251`
2. **Nome original:** `LU_P_ATKSpeed_G1`
3. **Nome apresentado no cliente:** Attack Speed Boost I
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 1%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3251`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3251"`); `skill_tree.xml` (`skillId="3251"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3252] Attack Speed Boost II (`LU_P_ATKSpeed_G2`)

1. **Skill ID:** `3252`
2. **Nome original:** `LU_P_ATKSpeed_G2`
3. **Nome apresentado no cliente:** Attack Speed Boost II
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 2%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3252`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3252"`); `skill_tree.xml` (`skillId="3252"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3253] Attack Speed Boost III (`LU_P_ATKSpeed_G3`)

1. **Skill ID:** `3253`
2. **Nome original:** `LU_P_ATKSpeed_G3`
3. **Nome apresentado no cliente:** Attack Speed Boost III
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 3%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3253`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3253"`); `skill_tree.xml` (`skillId="3253"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3254] Attack Speed Boost IV (`LU_P_ATKSpeed_G4`)

1. **Skill ID:** `3254`
2. **Nome original:** `LU_P_ATKSpeed_G4`
3. **Nome apresentado no cliente:** Attack Speed Boost IV
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 4%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3254`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3254"`); `skill_tree.xml` (`skillId="3254"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3255] Attack Speed Boost V (`LU_P_ATKSpeed_G5`)

1. **Skill ID:** `3255`
2. **Nome original:** `LU_P_ATKSpeed_G5`
3. **Nome apresentado no cliente:** Attack Speed Boost V
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 5%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3255`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3255"`); `skill_tree.xml` (`skillId="3255"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3256] Attack Speed Boost VI (`LU_P_ATKSpeed_G6`)

1. **Skill ID:** `3256`
2. **Nome original:** `LU_P_ATKSpeed_G6`
3. **Nome apresentado no cliente:** Attack Speed Boost VI
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 6%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3256`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3256"`); `skill_tree.xml` (`skillId="3256"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3257] Additional Attack Boost I (`LU_P_PvePvPAttack_G1`)

1. **Skill ID:** `3257`
2. **Nome original:** `LU_P_PvePvPAttack_G1`
3. **Nome apresentado no cliente:** Additional Attack Boost I
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3257`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3257"`); `skill_tree.xml` (`skillId="3257"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3258] Additional Attack Boost II (`LU_P_PvePvPAttack_G2`)

1. **Skill ID:** `3258`
2. **Nome original:** `LU_P_PvePvPAttack_G2`
3. **Nome apresentado no cliente:** Additional Attack Boost II
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3258`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:7)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3258"`); `skill_tree.xml` (`skillId="3258"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3259] Additional Attack Boost III (`LU_P_PvePvPAttack_G3`)

1. **Skill ID:** `3259`
2. **Nome original:** `LU_P_PvePvPAttack_G3`
3. **Nome apresentado no cliente:** Additional Attack Boost III
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3259`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3259"`); `skill_tree.xml` (`skillId="3259"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3260] Additional Attack Boost IV (`LU_P_PvePvPAttack_G4`)

1. **Skill ID:** `3260`
2. **Nome original:** `LU_P_PvePvPAttack_G4`
3. **Nome apresentado no cliente:** Additional Attack Boost IV
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3260`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:13)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3260"`); `skill_tree.xml` (`skillId="3260"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3261] Additional Attack Boost V (`LU_P_PvePvPAttack_G5`)

1. **Skill ID:** `3261`
2. **Nome original:** `LU_P_PvePvPAttack_G5`
3. **Nome apresentado no cliente:** Additional Attack Boost V
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3261`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllAttackRatio:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3261"`); `skill_tree.xml` (`skillId="3261"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3262] Additional Attack Boost VI (`LU_P_PvePvPAttack_G6`)

1. **Skill ID:** `3262`
2. **Nome original:** `LU_P_PvePvPAttack_G6`
3. **Nome apresentado no cliente:** Additional Attack Boost VI
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3262`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3262"`); `skill_tree.xml` (`skillId="3262"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3263] Additional Defence Boost I (`LU_P_PvePvPDefence_G1`)

1. **Skill ID:** `3263`
2. **Nome original:** `LU_P_PvePvPDefence_G1`
3. **Nome apresentado no cliente:** Additional Defence Boost I
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3263`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3263"`); `skill_tree.xml` (`skillId="3263"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3264] Additional Defence Boost II (`LU_P_PvePvPDefence_G2`)

1. **Skill ID:** `3264`
2. **Nome original:** `LU_P_PvePvPDefence_G2`
3. **Nome apresentado no cliente:** Additional Defence Boost II
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3264`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:7)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3264"`); `skill_tree.xml` (`skillId="3264"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3265] Additional Defence Boost III (`LU_P_PvePvPDefence_G3`)

1. **Skill ID:** `3265`
2. **Nome original:** `LU_P_PvePvPDefence_G3`
3. **Nome apresentado no cliente:** Additional Defence Boost III
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3265`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3265"`); `skill_tree.xml` (`skillId="3265"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3266] Additional Defence Boost IV (`LU_P_PvePvPDefence_G4`)

1. **Skill ID:** `3266`
2. **Nome original:** `LU_P_PvePvPDefence_G4`
3. **Nome apresentado no cliente:** Additional Defence Boost IV
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3266`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:13)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3266"`); `skill_tree.xml` (`skillId="3266"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3267] Additional Defence Boost V (`LU_P_PvePvPDefence_G5`)

1. **Skill ID:** `3267`
2. **Nome original:** `LU_P_PvePvPDefence_G5`
3. **Nome apresentado no cliente:** Additional Defence Boost V
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3267`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AllDefendRatio:20)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3267"`); `skill_tree.xml` (`skillId="3267"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3268] Additional Defence Boost VI (`LU_P_PvePvPDefence_G6`)

1. **Skill ID:** `3268`
2. **Nome original:** `LU_P_PvePvPDefence_G6`
3. **Nome apresentado no cliente:** Additional Defence Boost VI
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3268`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3268"`); `skill_tree.xml` (`skillId="3268"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3269] Magic Boost/Stun Resistance Boost I (`LU_P_BoostStunResist_G1`)

1. **Skill ID:** `3269`
2. **Nome original:** `LU_P_BoostStunResist_G1`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost I
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3269`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:50); e2 StatBoost(arStun:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3269"`); `skill_tree.xml` (`skillId="3269"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3270] Magic Boost/Stun Resistance Boost II (`LU_P_BoostStunResist_G2`)

1. **Skill ID:** `3270`
2. **Nome original:** `LU_P_BoostStunResist_G2`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost II
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3270`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:60); e2 StatBoost(arStun:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3270"`); `skill_tree.xml` (`skillId="3270"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3271] Magic Boost/Stun Resistance Boost III (`LU_P_BoostStunResist_G3`)

1. **Skill ID:** `3271`
2. **Nome original:** `LU_P_BoostStunResist_G3`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost III
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3271`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:80); e2 StatBoost(arStun:70)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3271"`); `skill_tree.xml` (`skillId="3271"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Aumento de Amplificação Mágica/Resistência a Atordoamento III -> Magic Boost/Stun Resistance Boost III
30. **Correções realizadas:** name_pt: Aumento de Amplificação Mágica/Resistência a Atordoamento III -> Magic Boost/Stun Resistance Boost III
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3272] Magic Boost/Stun Resistance Boost IV (`LU_P_BoostStunResist_G4`)

1. **Skill ID:** `3272`
2. **Nome original:** `LU_P_BoostStunResist_G4`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost IV
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3272`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:100); e2 StatBoost(arStun:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3272"`); `skill_tree.xml` (`skillId="3272"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3273] Magic Boost/Stun Resistance Boost V (`LU_P_BoostStunResist_G5`)

1. **Skill ID:** `3273`
2. **Nome original:** `LU_P_BoostStunResist_G5`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost V
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3273`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:120); e2 StatBoost(arStun:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3273"`); `skill_tree.xml` (`skillId="3273"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3274] Magic Boost/Stun Resistance Boost VI (`LU_P_BoostStunResist_G6`)

1. **Skill ID:** `3274`
2. **Nome original:** `LU_P_BoostStunResist_G6`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost VI
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3274`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:150); e2 StatBoost(arStun:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3274"`); `skill_tree.xml` (`skillId="3274"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3275] Magical Accuracy/Max HP Boost I (`LU_P_AccuracyHP_G1`)

1. **Skill ID:** `3275`
2. **Nome original:** `LU_P_AccuracyHP_G1`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost I
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3275`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:30); e2 StatBoost(MaxHP:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3275"`); `skill_tree.xml` (`skillId="3275"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3276] Magical Accuracy/Max HP Boost II (`LU_P_AccuracyHP_G2`)

1. **Skill ID:** `3276`
2. **Nome original:** `LU_P_AccuracyHP_G2`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost II
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3276`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:40); e2 StatBoost(MaxHP:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3276"`); `skill_tree.xml` (`skillId="3276"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3277] Magical Accuracy/Max HP Boost III (`LU_P_AccuracyHP_G3`)

1. **Skill ID:** `3277`
2. **Nome original:** `LU_P_AccuracyHP_G3`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost III
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3277`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:50); e2 StatBoost(MaxHP:300)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3277"`); `skill_tree.xml` (`skillId="3277"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3278] Magical Accuracy/Max HP Boost IV (`LU_P_AccuracyHP_G4`)

1. **Skill ID:** `3278`
2. **Nome original:** `LU_P_AccuracyHP_G4`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost IV
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3278`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:70); e2 StatBoost(MaxHP:400)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3278"`); `skill_tree.xml` (`skillId="3278"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3279] Magical Accuracy/Max HP Boost V (`LU_P_AccuracyHP_G5`)

1. **Skill ID:** `3279`
2. **Nome original:** `LU_P_AccuracyHP_G5`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost V
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3279`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:85); e2 StatBoost(MaxHP:500)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3279"`); `skill_tree.xml` (`skillId="3279"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3280] Magical Accuracy/Max HP Boost VI (`LU_P_AccuracyHP_G6`)

1. **Skill ID:** `3280`
2. **Nome original:** `LU_P_AccuracyHP_G6`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost VI
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3280`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:100); e2 StatBoost(MaxHP:600)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3280"`); `skill_tree.xml` (`skillId="3280"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3281] Silence/Paralyse Resistance Boost I (`LU_P_SilenceParalyze_G1`)

1. **Skill ID:** `3281`
2. **Nome original:** `LU_P_SilenceParalyze_G1`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost I
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3281`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:50); e2 StatBoost(arParalyze:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3281"`); `skill_tree.xml` (`skillId="3281"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3282] Silence/Paralyse Resistance Boost II (`LU_P_SilenceParalyze_G2`)

1. **Skill ID:** `3282`
2. **Nome original:** `LU_P_SilenceParalyze_G2`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost II
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3282`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:60); e2 StatBoost(arParalyze:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3282"`); `skill_tree.xml` (`skillId="3282"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3283] Silence/Paralyse Resistance Boost III (`LU_P_SilenceParalyze_G3`)

1. **Skill ID:** `3283`
2. **Nome original:** `LU_P_SilenceParalyze_G3`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost III
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3283`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:70); e2 StatBoost(arParalyze:70)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3283"`); `skill_tree.xml` (`skillId="3283"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3284] Silence/Paralyse Resistance Boost IV (`LU_P_SilenceParalyze_G4`)

1. **Skill ID:** `3284`
2. **Nome original:** `LU_P_SilenceParalyze_G4`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost IV
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3284`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:100); e2 StatBoost(arParalyze:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3284"`); `skill_tree.xml` (`skillId="3284"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3285] Silence/Paralyse Resistance Boost V (`LU_P_SilenceParalyze_G5`)

1. **Skill ID:** `3285`
2. **Nome original:** `LU_P_SilenceParalyze_G5`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost V
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3285`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:150); e2 StatBoost(arParalyze:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3285"`); `skill_tree.xml` (`skillId="3285"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3286] Silence/Paralyse Resistance Boost VI (`LU_P_SilenceParalyze_G6`)

1. **Skill ID:** `3286`
2. **Nome original:** `LU_P_SilenceParalyze_G6`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost VI
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3286`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:200); e2 StatBoost(arParalyze:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3286"`); `skill_tree.xml` (`skillId="3286"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3287] Fear/Sleep Resistance Boost I (`LU_P_FearSleep_G1`)

1. **Skill ID:** `3287`
2. **Nome original:** `LU_P_FearSleep_G1`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost I
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3287`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:50); e2 StatBoost(arSleep:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3287"`); `skill_tree.xml` (`skillId="3287"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3288] Fear/Sleep Resistance Boost II (`LU_P_FearSleep_G2`)

1. **Skill ID:** `3288`
2. **Nome original:** `LU_P_FearSleep_G2`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost II
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3288`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:60); e2 StatBoost(arSleep:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3288"`); `skill_tree.xml` (`skillId="3288"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3289] Fear/Sleep Resistance Boost III (`LU_P_FearSleep_G3`)

1. **Skill ID:** `3289`
2. **Nome original:** `LU_P_FearSleep_G3`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost III
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3289`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:70); e2 StatBoost(arSleep:70)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3289"`); `skill_tree.xml` (`skillId="3289"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3290] Fear/Sleep Resistance Boost IV (`LU_P_FearSleep_G4`)

1. **Skill ID:** `3290`
2. **Nome original:** `LU_P_FearSleep_G4`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost IV
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3290`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:100); e2 StatBoost(arSleep:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3290"`); `skill_tree.xml` (`skillId="3290"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3291] Fear/Sleep Resistance Boost V (`LU_P_FearSleep_G5`)

1. **Skill ID:** `3291`
2. **Nome original:** `LU_P_FearSleep_G5`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost V
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3291`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:150); e2 StatBoost(arSleep:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3291"`); `skill_tree.xml` (`skillId="3291"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3292] Fear/Sleep Resistance Boost VI (`LU_P_FearSleep_G6`)

1. **Skill ID:** `3292`
2. **Nome original:** `LU_P_FearSleep_G6`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost VI
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3292`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:200); e2 StatBoost(arSleep:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3292"`); `skill_tree.xml` (`skillId="3292"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3293] Stumble/Knockback Resistance Boost I (`LU_P_StumbleStagger_G1`)

1. **Skill ID:** `3293`
2. **Nome original:** `LU_P_StumbleStagger_G1`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost I
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3293`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:50); e2 StatBoost(arStagger:50)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3293"`); `skill_tree.xml` (`skillId="3293"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3294] Stumble/Knockback Resistance Boost II (`LU_P_StumbleStagger_G2`)

1. **Skill ID:** `3294`
2. **Nome original:** `LU_P_StumbleStagger_G2`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost II
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3294`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:60); e2 StatBoost(arStagger:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3294"`); `skill_tree.xml` (`skillId="3294"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3295] Stumble/Knockback Resistance Boost III (`LU_P_StumbleStagger_G3`)

1. **Skill ID:** `3295`
2. **Nome original:** `LU_P_StumbleStagger_G3`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost III
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3295`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:70); e2 StatBoost(arStagger:70)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3295"`); `skill_tree.xml` (`skillId="3295"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3296] Stumble/Knockback Resistance Boost IV (`LU_P_StumbleStagger_G4`)

1. **Skill ID:** `3296`
2. **Nome original:** `LU_P_StumbleStagger_G4`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost IV
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3296`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:100); e2 StatBoost(arStagger:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3296"`); `skill_tree.xml` (`skillId="3296"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3297] Stumble/Knockback Resistance Boost V (`LU_P_StumbleStagger_G5`)

1. **Skill ID:** `3297`
2. **Nome original:** `LU_P_StumbleStagger_G5`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost V
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3297`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:150); e2 StatBoost(arStagger:150)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3297"`); `skill_tree.xml` (`skillId="3297"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3298] Stumble/Knockback Resistance Boost VI (`LU_P_StumbleStagger_G6`)

1. **Skill ID:** `3298`
2. **Nome original:** `LU_P_StumbleStagger_G6`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost VI
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3298`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:200); e2 StatBoost(arStagger:200)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3298"`); `skill_tree.xml` (`skillId="3298"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3299] Heart Grip I (`LU_DrainEnergy_G1`)

1. **Skill ID:** `3299`
2. **Nome original:** `LU_DrainEnergy_G1`
3. **Nome apresentado no cliente:** Heart Grip I
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 119 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=412 delta=14 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3299"`); `skill_tree.xml` (`skillId="3299"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 119 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3300] Heart Grip II (`LU_DrainEnergy_G2`)

1. **Skill ID:** `3300`
2. **Nome original:** `LU_DrainEnergy_G2`
3. **Nome apresentado no cliente:** Heart Grip II
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 135 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=473 delta=16 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3300"`); `skill_tree.xml` (`skillId="3300"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 135 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3301] Heart Grip III (`LU_DrainEnergy_G3`)

1. **Skill ID:** `3301`
2. **Nome original:** `LU_DrainEnergy_G3`
3. **Nome apresentado no cliente:** Heart Grip III
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=544 delta=18 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3301"`); `skill_tree.xml` (`skillId="3301"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 151 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3302] Heart Grip IV (`LU_DrainEnergy_G4`)

1. **Skill ID:** `3302`
2. **Nome original:** `LU_DrainEnergy_G4`
3. **Nome apresentado no cliente:** Heart Grip IV
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 167 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=626 delta=21 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3302"`); `skill_tree.xml` (`skillId="3302"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 167 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3303] Heart Grip V (`LU_DrainEnergy_G5`)

1. **Skill ID:** `3303`
2. **Nome original:** `LU_DrainEnergy_G5`
3. **Nome apresentado no cliente:** Heart Grip V
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 54 (LUMINES, race=ALL, auto=False, stigma=False), Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 183 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=720 delta=23 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3303"`); `skill_tree.xml` (`skillId="3303"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 183 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3304] Heart Grip VI (`LU_DrainEnergy_G6`)

1. **Skill ID:** `3304`
2. **Nome original:** `LU_DrainEnergy_G6`
3. **Nome apresentado no cliente:** Heart Grip VI
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 199 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=828 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3304"`); `skill_tree.xml` (`skillId="3304"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 199 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3305] Heart Grip I (Forte) (`LU_DrainEnergy_high_G1`)

1. **Skill ID:** `3305`
2. **Nome original:** `LU_DrainEnergy_high_G1`
3. **Nome apresentado no cliente:** Heart Grip I (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 11 (LUMINES, race=ALL, auto=False, stigma=False), Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 119 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=700 delta=14 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3305"`); `skill_tree.xml` (`skillId="3305"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 119 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3306] Heart Grip II (Forte) (`LU_DrainEnergy_high_G2`)

1. **Skill ID:** `3306`
2. **Nome original:** `LU_DrainEnergy_high_G2`
3. **Nome apresentado no cliente:** Heart Grip II (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 135 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=805 delta=16 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3306"`); `skill_tree.xml` (`skillId="3306"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 135 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3307] Heart Grip III (Forte) (`LU_DrainEnergy_high_G3`)

1. **Skill ID:** `3307`
2. **Nome original:** `LU_DrainEnergy_high_G3`
3. **Nome apresentado no cliente:** Heart Grip III (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=925 delta=18 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3307"`); `skill_tree.xml` (`skillId="3307"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 151 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3308] Heart Grip IV (Forte) (`LU_DrainEnergy_high_G4`)

1. **Skill ID:** `3308`
2. **Nome original:** `LU_DrainEnergy_high_G4`
3. **Nome apresentado no cliente:** Heart Grip IV (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 167 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=1064 delta=21 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3308"`); `skill_tree.xml` (`skillId="3308"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 167 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3309] Heart Grip V (Forte) (`LU_DrainEnergy_high_G5`)

1. **Skill ID:** `3309`
2. **Nome original:** `LU_DrainEnergy_high_G5`
3. **Nome apresentado no cliente:** Heart Grip V (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 54 (LUMINES, race=ALL, auto=False, stigma=False), Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 183 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=1224 delta=23 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3309"`); `skill_tree.xml` (`skillId="3309"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 183 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3310] Heart Grip VI (Forte) (`LU_DrainEnergy_high_G6`)

1. **Skill ID:** `3310`
2. **Nome original:** `LU_DrainEnergy_high_G6`
3. **Nome apresentado no cliente:** Heart Grip VI (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 199 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=1408 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3310"`); `skill_tree.xml` (`skillId="3310"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 199 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3311] Stardust Whirlwind I (`LU_SlashLength_G1`)

1. **Skill ID:** `3311`
2. **Nome original:** `LU_SlashLength_G1`
3. **Nome apresentado no cliente:** Stardust Whirlwind I
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=848`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 322 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=605 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3311"`); `skill_tree.xml` (`skillId="3311"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 322 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3312] Stardust Whirlwind II (`LU_SlashLength_G2`)

1. **Skill ID:** `3312`
2. **Nome original:** `LU_SlashLength_G2`
3. **Nome apresentado no cliente:** Stardust Whirlwind II
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=848`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 364 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=678 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3312"`); `skill_tree.xml` (`skillId="3312"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 364 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3313] Stardust Whirlwind III (`LU_SlashLength_G3`)

1. **Skill ID:** `3313`
2. **Nome original:** `LU_SlashLength_G3`
3. **Nome apresentado no cliente:** Stardust Whirlwind III
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=848`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 406 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=759 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3313"`); `skill_tree.xml` (`skillId="3313"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 406 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3314] Stardust Whirlwind IV (`LU_SlashLength_G4`)

1. **Skill ID:** `3314`
2. **Nome original:** `LU_SlashLength_G4`
3. **Nome apresentado no cliente:** Stardust Whirlwind IV
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=848`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 448 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=850 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3314"`); `skill_tree.xml` (`skillId="3314"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 448 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3315] Stardust Whirlwind V (`LU_SlashLength_G5`)

1. **Skill ID:** `3315`
2. **Nome original:** `LU_SlashLength_G5`
3. **Nome apresentado no cliente:** Stardust Whirlwind V
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 54 (LUMINES, race=ALL, auto=False, stigma=False), Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=848`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 490 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=952 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3315"`); `skill_tree.xml` (`skillId="3315"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 490 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3316] Stardust Whirlwind VI (`LU_SlashLength_G6`)

1. **Skill ID:** `3316`
2. **Nome original:** `LU_SlashLength_G6`
3. **Nome apresentado no cliente:** Stardust Whirlwind VI
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=848`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 532 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1067 delta=50 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3316"`); `skill_tree.xml` (`skillId="3316"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 532 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3317] Stardust Whirlwind I (Forte) (`LU_SlashLength_high_G1`)

1. **Skill ID:** `3317`
2. **Nome original:** `LU_SlashLength_high_G1`
3. **Nome apresentado no cliente:** Stardust Whirlwind I (Forte)
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=849`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 322 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=696 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3317"`); `skill_tree.xml` (`skillId="3317"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 322 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3318] Stardust Whirlwind II (Forte) (`LU_SlashLength_high_G2`)

1. **Skill ID:** `3318`
2. **Nome original:** `LU_SlashLength_high_G2`
3. **Nome apresentado no cliente:** Stardust Whirlwind II (Forte)
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=849`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 364 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=779 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3318"`); `skill_tree.xml` (`skillId="3318"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 364 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3319] Stardust Whirlwind III (Forte) (`LU_SlashLength_high_G3`)

1. **Skill ID:** `3319`
2. **Nome original:** `LU_SlashLength_high_G3`
3. **Nome apresentado no cliente:** Stardust Whirlwind III (Forte)
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=849`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 406 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=873 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3319"`); `skill_tree.xml` (`skillId="3319"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 406 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3320] Stardust Whirlwind IV (Forte) (`LU_SlashLength_high_G4`)

1. **Skill ID:** `3320`
2. **Nome original:** `LU_SlashLength_high_G4`
3. **Nome apresentado no cliente:** Stardust Whirlwind IV (Forte)
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=849`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 448 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=978 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3320"`); `skill_tree.xml` (`skillId="3320"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 448 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3321] Stardust Whirlwind V (Forte) (`LU_SlashLength_high_G5`)

1. **Skill ID:** `3321`
2. **Nome original:** `LU_SlashLength_high_G5`
3. **Nome apresentado no cliente:** Stardust Whirlwind V (Forte)
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 54 (LUMINES, race=ALL, auto=False, stigma=False), Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=849`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 490 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1095 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3321"`); `skill_tree.xml` (`skillId="3321"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 490 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3322] Stardust Whirlwind VI (Forte) (`LU_SlashLength_high_G6`)

1. **Skill ID:** `3322`
2. **Nome original:** `LU_SlashLength_high_G6`
3. **Nome apresentado no cliente:** Stardust Whirlwind VI (Forte)
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and reduces their movement speed for [%e2.Snare.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Snare.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `15000 ms` (`delay_id=849`)
13. **Motion time:** motion=LUSlashL (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 532 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1227 delta=50 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Snare(:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashLength.G1.fire; hit_fx=FC_LU_SlashLength.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashL; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3322"`); `skill_tree.xml` (`skillId="3322"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SnareEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Snare conforme cliente 5.0 (cast=0ms, cd=15000ms, MP 532 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUSlashL; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3323] Lightning Spiral I (`LU_SlashX_G1`)

1. **Skill ID:** `3323`
2. **Nome original:** `LU_SlashX_G1`
3. **Nome apresentado no cliente:** Lightning Spiral I
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 207 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=344 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo; pre_fx=FC_LU_SlashX.G1.pre
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3323"`); `skill_tree.xml` (`skillId="3323"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 207 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3324] Lightning Spiral II (`LU_SlashX_G2`)

1. **Skill ID:** `3324`
2. **Nome original:** `LU_SlashX_G2`
3. **Nome apresentado no cliente:** Lightning Spiral II
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 220 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=361 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo; pre_fx=FC_LU_SlashX.G1.pre
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3324"`); `skill_tree.xml` (`skillId="3324"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 220 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3325] Lightning Spiral III (`LU_SlashX_G3`)

1. **Skill ID:** `3325`
2. **Nome original:** `LU_SlashX_G3`
3. **Nome apresentado no cliente:** Lightning Spiral III
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 234 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=378 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo; pre_fx=FC_LU_SlashX.G1.pre
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3325"`); `skill_tree.xml` (`skillId="3325"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 234 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3326] Lightning Spiral IV (`LU_SlashX_G4`)

1. **Skill ID:** `3326`
2. **Nome original:** `LU_SlashX_G4`
3. **Nome apresentado no cliente:** Lightning Spiral IV
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 247 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=397 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo; pre_fx=FC_LU_SlashX.G1.pre
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3326"`); `skill_tree.xml` (`skillId="3326"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 247 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3327] Lightning Spiral V (`LU_SlashX_G5`)

1. **Skill ID:** `3327`
2. **Nome original:** `LU_SlashX_G5`
3. **Nome apresentado no cliente:** Lightning Spiral V
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 260 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=417 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo; pre_fx=FC_LU_SlashX.G1.pre
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3327"`); `skill_tree.xml` (`skillId="3327"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 260 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3328] Lightning Spiral VI (`LU_SlashX_G6`)

1. **Skill ID:** `3328`
2. **Nome original:** `LU_SlashX_G6`
3. **Nome apresentado no cliente:** Lightning Spiral VI
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 274 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=438 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo; pre_fx=FC_LU_SlashX.G1.pre
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3328"`); `skill_tree.xml` (`skillId="3328"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 274 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3329] Ray of Binding I (`LU_SlashCross_G1`)

1. **Skill ID:** `3329`
2. **Nome original:** `LU_SlashCross_G1`
3. **Nome apresentado no cliente:** Ray of Binding I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=851`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 172 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=437 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3329"`); `skill_tree.xml` (`skillId="3329"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 172 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3330] Ray of Binding II (`LU_SlashCross_G2`)

1. **Skill ID:** `3330`
2. **Nome original:** `LU_SlashCross_G2`
3. **Nome apresentado no cliente:** Ray of Binding II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=851`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 189 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=459 delta=9 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3330"`); `skill_tree.xml` (`skillId="3330"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 189 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3331] Ray of Binding III (`LU_SlashCross_G3`)

1. **Skill ID:** `3331`
2. **Nome original:** `LU_SlashCross_G3`
3. **Nome apresentado no cliente:** Ray of Binding III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=851`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 207 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=481 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3331"`); `skill_tree.xml` (`skillId="3331"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 207 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3332] Ray of Binding IV (`LU_SlashCross_G4`)

1. **Skill ID:** `3332`
2. **Nome original:** `LU_SlashCross_G4`
3. **Nome apresentado no cliente:** Ray of Binding IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=851`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 224 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=505 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3332"`); `skill_tree.xml` (`skillId="3332"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 224 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3333] Ray of Binding V (`LU_SlashCross_G5`)

1. **Skill ID:** `3333`
2. **Nome original:** `LU_SlashCross_G5`
3. **Nome apresentado no cliente:** Ray of Binding V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=851`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 242 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=531 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3333"`); `skill_tree.xml` (`skillId="3333"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 242 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3334] Ray of Binding VI (`LU_SlashCross_G6`)

1. **Skill ID:** `3334`
2. **Nome original:** `LU_SlashCross_G6`
3. **Nome apresentado no cliente:** Ray of Binding VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=851`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 260 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=558 delta=20 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3334"`); `skill_tree.xml` (`skillId="3334"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 260 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3335] Ray of Binding I (Forte) (`LU_SlashCross_high_G1`)

1. **Skill ID:** `3335`
2. **Nome original:** `LU_SlashCross_high_G1`
3. **Nome apresentado no cliente:** Ray of Binding I (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 12 (LUMINES, race=ALL, auto=False, stigma=False), Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 14 (LUMINES, race=ALL, auto=False, stigma=False), Lv 15 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=852`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 172 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=489 delta=7 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3335"`); `skill_tree.xml` (`skillId="3335"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 172 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3336] Ray of Binding II (Forte) (`LU_SlashCross_high_G2`)

1. **Skill ID:** `3336`
2. **Nome original:** `LU_SlashCross_high_G2`
3. **Nome apresentado no cliente:** Ray of Binding II (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=852`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 189 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=514 delta=9 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3336"`); `skill_tree.xml` (`skillId="3336"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 189 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3337] Ray of Binding III (Forte) (`LU_SlashCross_high_G3`)

1. **Skill ID:** `3337`
2. **Nome original:** `LU_SlashCross_high_G3`
3. **Nome apresentado no cliente:** Ray of Binding III (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False), Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=852`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 207 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=538 delta=10 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3337"`); `skill_tree.xml` (`skillId="3337"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 207 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3338] Ray of Binding IV (Forte) (`LU_SlashCross_high_G4`)

1. **Skill ID:** `3338`
2. **Nome original:** `LU_SlashCross_high_G4`
3. **Nome apresentado no cliente:** Ray of Binding IV (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=852`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 224 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=566 delta=12 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3338"`); `skill_tree.xml` (`skillId="3338"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 224 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3339] Ray of Binding V (Forte) (`LU_SlashCross_high_G5`)

1. **Skill ID:** `3339`
2. **Nome original:** `LU_SlashCross_high_G5`
3. **Nome apresentado no cliente:** Ray of Binding V (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=852`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 242 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=594 delta=15 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3339"`); `skill_tree.xml` (`skillId="3339"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 242 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3340] Ray of Binding VI (Forte) (`LU_SlashCross_high_G6`)

1. **Skill ID:** `3340`
2. **Nome original:** `LU_SlashCross_high_G6`
3. **Nome apresentado no cliente:** Ray of Binding VI (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage to up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and immobilises them for [%e2.Root.RemainTime], even if they are attacked.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Root.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=852`)
13. **Motion time:** motion=LUSlashC (instant=False, speed=100); min=0.6s / max=0.6s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 260 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=612 delta=20 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e2 Root(:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashCross.G1.fire; hit_fx=FC_LU_SlashCross.G1.hit; status_fx=sts_root.root.status
24. **Animações e efeitos sonoros:** motion=LUSlashC; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3340"`); `skill_tree.xml` (`skillId="3340"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RootEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Root conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 260 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashC; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3341] Crescent Slash I (`LU_SlashPush_G1`)

1. **Skill ID:** `3341`
2. **Nome original:** `LU_SlashPush_G1`
3. **Nome apresentado no cliente:** Crescent Slash I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=853`)
13. **Motion time:** motion=LUSlashP (instant=False, speed=100); min=0.8s / max=0.8s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 169 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=677 delta=16 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashPush.G1.fire; hit_fx=FC_LU_SlashPush.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashP; voice=N/A; sounds=Sounds/motion/m_LU_slashpush_vox_01.ogg, Sounds/motion/m_LU_slashpush_vox_02.ogg, Sounds/motion/m_LU_slashpush_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3341"`); `skill_tree.xml` (`skillId="3341"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 169 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3342] Crescent Slash II (`LU_SlashPush_G2`)

1. **Skill ID:** `3342`
2. **Nome original:** `LU_SlashPush_G2`
3. **Nome apresentado no cliente:** Crescent Slash II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=853`)
13. **Motion time:** motion=LUSlashP (instant=False, speed=100); min=0.8s / max=0.8s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 187 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=778 delta=18 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashPush.G1.fire; hit_fx=FC_LU_SlashPush.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashP; voice=N/A; sounds=Sounds/motion/m_LU_slashpush_vox_01.ogg, Sounds/motion/m_LU_slashpush_vox_02.ogg, Sounds/motion/m_LU_slashpush_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3342"`); `skill_tree.xml` (`skillId="3342"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 187 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3343] Crescent Slash III (`LU_SlashPush_G3`)

1. **Skill ID:** `3343`
2. **Nome original:** `LU_SlashPush_G3`
3. **Nome apresentado no cliente:** Crescent Slash III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=853`)
13. **Motion time:** motion=LUSlashP (instant=False, speed=100); min=0.8s / max=0.8s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 204 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=855 delta=20 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashPush.G1.fire; hit_fx=FC_LU_SlashPush.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashP; voice=N/A; sounds=Sounds/motion/m_LU_slashpush_vox_01.ogg, Sounds/motion/m_LU_slashpush_vox_02.ogg, Sounds/motion/m_LU_slashpush_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3343"`); `skill_tree.xml` (`skillId="3343"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 204 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3344] Crescent Slash IV (`LU_SlashPush_G4`)

1. **Skill ID:** `3344`
2. **Nome original:** `LU_SlashPush_G4`
3. **Nome apresentado no cliente:** Crescent Slash IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=853`)
13. **Motion time:** motion=LUSlashP (instant=False, speed=100); min=0.8s / max=0.8s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 222 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=941 delta=22 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashPush.G1.fire; hit_fx=FC_LU_SlashPush.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashP; voice=N/A; sounds=Sounds/motion/m_LU_slashpush_vox_01.ogg, Sounds/motion/m_LU_slashpush_vox_02.ogg, Sounds/motion/m_LU_slashpush_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3344"`); `skill_tree.xml` (`skillId="3344"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 222 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3345] Crescent Slash V (`LU_SlashPush_G5`)

1. **Skill ID:** `3345`
2. **Nome original:** `LU_SlashPush_G5`
3. **Nome apresentado no cliente:** Crescent Slash V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=853`)
13. **Motion time:** motion=LUSlashP (instant=False, speed=100); min=0.8s / max=0.8s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 240 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1035 delta=24 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashPush.G1.fire; hit_fx=FC_LU_SlashPush.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashP; voice=N/A; sounds=Sounds/motion/m_LU_slashpush_vox_01.ogg, Sounds/motion/m_LU_slashpush_vox_02.ogg, Sounds/motion/m_LU_slashpush_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3345"`); `skill_tree.xml` (`skillId="3345"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 240 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3346] Crescent Slash VI (`LU_SlashPush_G6`)

1. **Skill ID:** `3346`
2. **Nome original:** `LU_SlashPush_G6`
3. **Nome apresentado no cliente:** Crescent Slash VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] fire damage on up to 6 enemies up to [%First_Target_Valid_Distance]m in front of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=15m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=853`)
13. **Motion time:** motion=LUSlashP (instant=False, speed=100); min=0.8s / max=0.8s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 257 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1138 delta=26 elem=Fire
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashPush.G1.fire; hit_fx=FC_LU_SlashPush.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashP; voice=N/A; sounds=Sounds/motion/m_LU_slashpush_vox_01.ogg, Sounds/motion/m_LU_slashpush_vox_02.ogg, Sounds/motion/m_LU_slashpush_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3346"`); `skill_tree.xml` (`skillId="3346"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 257 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashP; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3347] Prismatic Chain I (`LU_SlashOpen_G1`)

1. **Skill ID:** `3347`
2. **Nome original:** `LU_SlashOpen_G1`
3. **Nome apresentado no cliente:** Prismatic Chain I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=855`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 628 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=259 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3347"`); `skill_tree.xml` (`skillId="3347"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 628 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3348] Prismatic Chain II (`LU_SlashOpen_G2`)

1. **Skill ID:** `3348`
2. **Nome original:** `LU_SlashOpen_G2`
3. **Nome apresentado no cliente:** Prismatic Chain II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=855`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 676 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=284 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3348"`); `skill_tree.xml` (`skillId="3348"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 676 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3349] Prismatic Chain III (`LU_SlashOpen_G3`)

1. **Skill ID:** `3349`
2. **Nome original:** `LU_SlashOpen_G3`
3. **Nome apresentado no cliente:** Prismatic Chain III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=855`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 724 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=312 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3349"`); `skill_tree.xml` (`skillId="3349"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 724 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3350] Prismatic Chain IV (`LU_SlashOpen_G4`)

1. **Skill ID:** `3350`
2. **Nome original:** `LU_SlashOpen_G4`
3. **Nome apresentado no cliente:** Prismatic Chain IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=855`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 772 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=343 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3350"`); `skill_tree.xml` (`skillId="3350"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 772 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3351] Prismatic Chain V (`LU_SlashOpen_G5`)

1. **Skill ID:** `3351`
2. **Nome original:** `LU_SlashOpen_G5`
3. **Nome apresentado no cliente:** Prismatic Chain V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=855`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 820 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=377 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3351"`); `skill_tree.xml` (`skillId="3351"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 820 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3352] Prismatic Chain VI (`LU_SlashOpen_G6`)

1. **Skill ID:** `3352`
2. **Nome original:** `LU_SlashOpen_G6`
3. **Nome apresentado no cliente:** Prismatic Chain VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=855`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 868 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=415 delta=24 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3352"`); `skill_tree.xml` (`skillId="3352"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 868 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3353] Prismatic Chain I (Forte) (`LU_SlashOpen_high_G1`)

1. **Skill ID:** `3353`
2. **Nome original:** `LU_SlashOpen_high_G1`
3. **Nome apresentado no cliente:** Prismatic Chain I (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=856`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 628 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=336 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3353"`); `skill_tree.xml` (`skillId="3353"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 628 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3354] Prismatic Chain II (Forte) (`LU_SlashOpen_high_G2`)

1. **Skill ID:** `3354`
2. **Nome original:** `LU_SlashOpen_high_G2`
3. **Nome apresentado no cliente:** Prismatic Chain II (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False), Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=856`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 676 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=369 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3354"`); `skill_tree.xml` (`skillId="3354"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 676 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3355] Prismatic Chain III (Forte) (`LU_SlashOpen_high_G3`)

1. **Skill ID:** `3355`
2. **Nome original:** `LU_SlashOpen_high_G3`
3. **Nome apresentado no cliente:** Prismatic Chain III (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False), Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=856`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 724 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=405 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3355"`); `skill_tree.xml` (`skillId="3355"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 724 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3356] Prismatic Chain IV (Forte) (`LU_SlashOpen_high_G4`)

1. **Skill ID:** `3356`
2. **Nome original:** `LU_SlashOpen_high_G4`
3. **Nome apresentado no cliente:** Prismatic Chain IV (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=856`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 772 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=445 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3356"`); `skill_tree.xml` (`skillId="3356"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 772 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3357] Prismatic Chain V (Forte) (`LU_SlashOpen_high_G5`)

1. **Skill ID:** `3357`
2. **Nome original:** `LU_SlashOpen_high_G5`
3. **Nome apresentado no cliente:** Prismatic Chain V (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=856`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 820 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=490 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3357"`); `skill_tree.xml` (`skillId="3357"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 820 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3358] Prismatic Chain VI (Forte) (`LU_SlashOpen_high_G6`)

1. **Skill ID:** `3358`
2. **Nome original:** `LU_SlashOpen_high_G6`
3. **Nome apresentado no cliente:** Prismatic Chain VI (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on up to 6 enemies within a 7m radius of you and puts them in the [%e1.SpellATK_Instant.AddEffect] state.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=856`)
13. **Motion time:** motion=LUSlashO (instant=False, speed=100); min=1.29s / max=1.29s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 868 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=539 delta=24 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_SlashOpen.G1.fire; hit_fx=FC_LU_SlashOpen.G1.hit
24. **Animações e efeitos sonoros:** motion=LUSlashO; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3358"`); `skill_tree.xml` (`skillId="3358"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 868 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUSlashO; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3359] Time Lapse I (`LU_Reset_G1`)

1. **Skill ID:** `3359`
2. **Nome original:** `LU_Reset_G1`
3. **Nome apresentado no cliente:** Time Lapse I
4. **Descrição original:** Removes Altered States from you and restores [%e3.Heal_Instant.Heal]%% HP and MP. Resets all skill cooldowns.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=SkillCooltimeReset, e2=DispelDebuff, e3=Heal_Instant, e4=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1800000 ms` (`delay_id=2200`)
13. **Motion time:** motion=LUBuff1 (instant=False, speed=100); min=1s / max=1s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** DP 4000
15. **Valores de dano ou cura:** e3 Heal_Instant: base=100 delta=0 elem=None; e4 MPHeal_Instant: base=100 delta=0 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SkillCooltimeReset(r1=Delay_ID_Range, r2=1, r17=); e2 DispelDebuff(r1=0, r2=255, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-; e4: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=0, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100; e4: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Reset.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff1; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3359"`); `skill_tree.xml` (`skillId="3359"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillCooltimeReset, e2=DispelDebuff, e3=Heal_Instant, e4=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=1800000ms, DP 4000)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff1; weapon: None -> DIMENSIONSWORD; first_cd: None -> 1; last_cd: None -> 2199
30. **Correções realizadas:** name: None -> LUBuff1; weapon: None -> DIMENSIONSWORD; first_cd: None -> 1; last_cd: None -> 2199
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3360] Cosmic Acceleration I (`LU_BuffSpeed_G1`)

1. **Skill ID:** `3360`
2. **Nome original:** `LU_BuffSpeed_G1`
3. **Nome apresentado no cliente:** Cosmic Acceleration I
4. **Descrição original:** Increases [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] by 3%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=858`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 395 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AttackDelay:3, Speed:3)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BuffSpeed.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3360"`); `skill_tree.xml` (`skillId="3360"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 395 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3361] Cosmic Acceleration II (`LU_BuffSpeed_G2`)

1. **Skill ID:** `3361`
2. **Nome original:** `LU_BuffSpeed_G2`
3. **Nome apresentado no cliente:** Cosmic Acceleration II
4. **Descrição original:** Increases [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] by 4%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=858`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 406 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AttackDelay:4, Speed:4)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BuffSpeed.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3361"`); `skill_tree.xml` (`skillId="3361"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 406 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3362] Cosmic Acceleration III (`LU_BuffSpeed_G3`)

1. **Skill ID:** `3362`
2. **Nome original:** `LU_BuffSpeed_G3`
3. **Nome apresentado no cliente:** Cosmic Acceleration III
4. **Descrição original:** Increases [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] by 5%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=858`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 417 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AttackDelay:5, Speed:5)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BuffSpeed.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3362"`); `skill_tree.xml` (`skillId="3362"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 417 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3363] Cosmic Acceleration IV (`LU_BuffSpeed_G4`)

1. **Skill ID:** `3363`
2. **Nome original:** `LU_BuffSpeed_G4`
3. **Nome apresentado no cliente:** Cosmic Acceleration IV
4. **Descrição original:** Increases [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] by 6%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=858`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 428 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AttackDelay:6, Speed:6)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BuffSpeed.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3363"`); `skill_tree.xml` (`skillId="3363"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 428 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3364] Proof of Knowledge I (`LU_ResetAttack_G1`)

1. **Skill ID:** `3364`
2. **Nome original:** `LU_ResetAttack_G1`
3. **Nome apresentado no cliente:** Proof of Knowledge I
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=859`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 412 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:70, MagicalHitAccuracy:30)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_ResetAttack.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3364"`); `skill_tree.xml` (`skillId="3364"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 412 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3365] Proof of Knowledge II (`LU_ResetAttack_G2`)

1. **Skill ID:** `3365`
2. **Nome original:** `LU_ResetAttack_G2`
3. **Nome apresentado no cliente:** Proof of Knowledge II
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=859`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 421 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:100, MagicalHitAccuracy:40)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_ResetAttack.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3365"`); `skill_tree.xml` (`skillId="3365"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 421 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3366] Proof of Knowledge III (`LU_ResetAttack_G3`)

1. **Skill ID:** `3366`
2. **Nome original:** `LU_ResetAttack_G3`
3. **Nome apresentado no cliente:** Proof of Knowledge III
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=859`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 430 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:150, MagicalHitAccuracy:60)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_ResetAttack.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3366"`); `skill_tree.xml` (`skillId="3366"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 430 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3367] Proof of Knowledge IV (`LU_ResetAttack_G4`)

1. **Skill ID:** `3367`
2. **Nome original:** `LU_ResetAttack_G4`
3. **Nome apresentado no cliente:** Proof of Knowledge IV
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=859`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 439 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:170, MagicalHitAccuracy:80)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_ResetAttack.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3367"`); `skill_tree.xml` (`skillId="3367"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 439 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3368] Celestial Image I (`LU_Cure_G1`)

1. **Skill ID:** `3368`
2. **Nome original:** `LU_Cure_G1`
3. **Nome apresentado no cliente:** Celestial Image I
4. **Descrição original:** Removes all magic altered states from a target within [%First_Target_Valid_Distance]m. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DispelDebuff.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=TargetorMe, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `7000 ms` (`delay_id=860`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 358 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelDebuff(r1=0, r2=100, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Cure.G1.fire; hit_fx=FC_LU_Cure.G1.hit
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3368"`); `skill_tree.xml` (`skillId="3368"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuff conforme cliente 5.0 (cast=0ms, cd=7000ms, MP 358 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3369] Advancing Light I (`LU_FrontDash_G1`)

1. **Skill ID:** `3369`
2. **Nome original:** `LU_FrontDash_G1`
3. **Nome apresentado no cliente:** Advancing Light I
4. **Descrição original:** You advance 10m.
5. **Descrição técnica do comportamento:** `Magical/none` (`Active`), efeitos: e1=RandomMoveLoc.
6. **Tipo de habilidade:** `Active` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=861`)
13. **Motion time:** motion=LUFrontDash (instant=False, speed=100); min=0.2333333s / max=0.2333333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 48 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_FrontDash.G1.fire
24. **Animações e efeitos sonoros:** motion=LUFrontDash; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3369"`); `skill_tree.xml` (`skillId="3369"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 48 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUFrontDash; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUFrontDash; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3370] Returning Light I (`LU_BackDash_G1`)

1. **Skill ID:** `3370`
2. **Nome original:** `LU_BackDash_G1`
3. **Nome apresentado no cliente:** Returning Light I
4. **Descrição original:** You retreat 10m.
5. **Descrição técnica do comportamento:** `Magical/none` (`Active`), efeitos: e1=RandomMoveLoc.
6. **Tipo de habilidade:** `Active` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `5000 ms` (`delay_id=862`)
13. **Motion time:** motion=LUBackDash (instant=False, speed=100); min=0.03s / max=0.03s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 52 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=10, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BackDash.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBackDash; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3370"`); `skill_tree.xml` (`skillId="3370"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc conforme cliente 5.0 (cast=0ms, cd=5000ms, MP 52 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBackDash; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBackDash; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3371] Instant Leap I (`LU_BackAttack_G1`)

1. **Skill ID:** `3371`
2. **Nome original:** `LU_BackAttack_G1`
3. **Nome apresentado no cliente:** Instant Leap I
4. **Descrição original:** You move 15m back from a target within [%First_Target_Valid_Distance]m and deal [%e2.SpellATK_Instant.FixDamage] water damage. Resets the cooldown of Advancing Light and Returning Light. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=BlinkAtk, e2=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=863`)
13. **Motion time:** motion=LUBackATK (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 95 (+1/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=548 delta=10 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BlinkAtk(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** fire_fx=FC_LU_BackAttack.G1.fire; hit_fx=FC_LU_BackAttack.G1.hit; ammo_fx=FC_LU_BackAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUBackATK; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3371"`); `skill_tree.xml` (`skillId="3371"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlinkAtkEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BlinkAtk, e2=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 95 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 95; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
30. **Correções realizadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 95; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3372] Instant Leap II (`LU_BackAttack_G2`)

1. **Skill ID:** `3372`
2. **Nome original:** `LU_BackAttack_G2`
3. **Nome apresentado no cliente:** Instant Leap II
4. **Descrição original:** You move 15m back from a target within [%First_Target_Valid_Distance]m and deal [%e2.SpellATK_Instant.FixDamage] water damage. Resets the cooldown of Advancing Light and Returning Light. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=BlinkAtk, e2=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=863`)
13. **Motion time:** motion=LUBackATK (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 101 (+1/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=613 delta=13 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BlinkAtk(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** fire_fx=FC_LU_BackAttack.G1.fire; hit_fx=FC_LU_BackAttack.G1.hit; ammo_fx=FC_LU_BackAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUBackATK; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3372"`); `skill_tree.xml` (`skillId="3372"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlinkAtkEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BlinkAtk, e2=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 101 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 101; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
30. **Correções realizadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 101; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3373] Instant Leap III (`LU_BackAttack_G3`)

1. **Skill ID:** `3373`
2. **Nome original:** `LU_BackAttack_G3`
3. **Nome apresentado no cliente:** Instant Leap III
4. **Descrição original:** You move 15m back from a target within [%First_Target_Valid_Distance]m and deal [%e2.SpellATK_Instant.FixDamage] water damage. Resets the cooldown of Advancing Light and Returning Light. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=BlinkAtk, e2=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=863`)
13. **Motion time:** motion=LUBackATK (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 107 (+1/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=687 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BlinkAtk(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** fire_fx=FC_LU_BackAttack.G1.fire; hit_fx=FC_LU_BackAttack.G1.hit; ammo_fx=FC_LU_BackAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUBackATK; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3373"`); `skill_tree.xml` (`skillId="3373"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlinkAtkEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BlinkAtk, e2=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 107 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 107; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
30. **Correções realizadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 107; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3374] Instant Leap IV (`LU_BackAttack_G4`)

1. **Skill ID:** `3374`
2. **Nome original:** `LU_BackAttack_G4`
3. **Nome apresentado no cliente:** Instant Leap IV
4. **Descrição original:** You move 15m back from a target within [%First_Target_Valid_Distance]m and deal [%e2.SpellATK_Instant.FixDamage] water damage. Resets the cooldown of Advancing Light and Returning Light. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=BlinkAtk, e2=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=863`)
13. **Motion time:** motion=LUBackATK (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 113 (+1/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=769 delta=16 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BlinkAtk(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** fire_fx=FC_LU_BackAttack.G1.fire; hit_fx=FC_LU_BackAttack.G1.hit; ammo_fx=FC_LU_BackAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUBackATK; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3374"`); `skill_tree.xml` (`skillId="3374"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlinkAtkEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BlinkAtk, e2=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 113 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 113; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
30. **Correções realizadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 113; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3375] Instant Leap V (`LU_BackAttack_G5`)

1. **Skill ID:** `3375`
2. **Nome original:** `LU_BackAttack_G5`
3. **Nome apresentado no cliente:** Instant Leap V
4. **Descrição original:** You move 15m back from a target within [%First_Target_Valid_Distance]m and deal [%e2.SpellATK_Instant.FixDamage] water damage. Resets the cooldown of Advancing Light and Returning Light. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=BlinkAtk, e2=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=863`)
13. **Motion time:** motion=LUBackATK (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 119 (+1/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=862 delta=18 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BlinkAtk(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** fire_fx=FC_LU_BackAttack.G1.fire; hit_fx=FC_LU_BackAttack.G1.hit; ammo_fx=FC_LU_BackAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUBackATK; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3375"`); `skill_tree.xml` (`skillId="3375"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlinkAtkEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BlinkAtk, e2=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 119 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 119; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
30. **Correções realizadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 119; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3376] Instant Leap VI (`LU_BackAttack_G6`)

1. **Skill ID:** `3376`
2. **Nome original:** `LU_BackAttack_G6`
3. **Nome apresentado no cliente:** Instant Leap VI
4. **Descrição original:** You move 15m back from a target within [%First_Target_Valid_Distance]m and deal [%e2.SpellATK_Instant.FixDamage] water damage. Resets the cooldown of Advancing Light and Returning Light. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=BlinkAtk, e2=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `30000 ms` (`delay_id=863`)
13. **Motion time:** motion=LUBackATK (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 125 (+1/lv)
15. **Valores de dano ou cura:** e2 SpellATK_Instant: base=965 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BlinkAtk(r1=0, r2=0, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** fire_fx=FC_LU_BackAttack.G1.fire; hit_fx=FC_LU_BackAttack.G1.hit; ammo_fx=FC_LU_BackAttack.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUBackATK; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3376"`); `skill_tree.xml` (`skillId="3376"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlinkAtkEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BlinkAtk, e2=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=30000ms, MP 125 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 125; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
30. **Correções realizadas:** cancel_rate: None -> 10; penalty_skill_id: None -> 9025; name: None -> LUBackATK; weapon: None -> DIMENSIONSWORD; value: None -> 125; delta: None -> 1; e1: replaced movebehind with BlinkAtk (distance=15m, no spurious melee strike); Java Core: novo handler BlinkAtkEffect (recuo sem golpe físico espúrio)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3377] Time Portal I (`LU_OpenPortal_G1`)

1. **Skill ID:** `3377`
2. **Nome original:** `LU_OpenPortal_G1`
3. **Nome apresentado no cliente:** Time Portal I
4. **Descrição original:** You open a gate in time and immediately teleport 15m forwards. Immobilisation and speed reduction effects are removed. Resets the cooldown of Advancing Light and Returning Light.
5. **Descrição técnica do comportamento:** `Magical/none` (`Active`), efeitos: e1=RandomMoveLoc, e2=Dispel.
6. **Tipo de habilidade:** `Active` / `Magical` / `none` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `500 ms`
12. **Cooldown:** `20000 ms` (`delay_id=864`)
13. **Motion time:** motion=LUOpenPortal (instant=False, speed=100); min=0s / max=0s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 125 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 RandomMoveLoc(r1=0, r2=15, r17=); e2 Dispel(r1=Effect_Type, r2=Root, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=Fire, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_Dash_skillreset
23. **Efeitos visuais:** cast_fx=FC_LU_OpenPortal.G1.cast; fire_fx=FC_LU_OpenPortal.G1.fire
24. **Animações e efeitos sonoros:** motion=LUOpenPortal; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3377"`); `skill_tree.xml` (`skillId="3377"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/RandomMoveLocEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=RandomMoveLoc, e2=Dispel conforme cliente 5.0 (cast=500ms, cd=20000ms, MP 125 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenPortal; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenPortal; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3378] Curse of Song I (`LU_HalfCircle_G1`)

1. **Skill ID:** `3378`
2. **Nome original:** `LU_HalfCircle_G1`
3. **Nome apresentado no cliente:** Curse of Song I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1532 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3378"`); `skill_tree.xml` (`skillId="3378"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 151 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3379] Curse of Song II (`LU_HalfCircle_G2`)

1. **Skill ID:** `3379`
2. **Nome original:** `LU_HalfCircle_G2`
3. **Nome apresentado no cliente:** Curse of Song II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 157 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1623 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3379"`); `skill_tree.xml` (`skillId="3379"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 157 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3380] Curse of Song III (`LU_HalfCircle_G3`)

1. **Skill ID:** `3380`
2. **Nome original:** `LU_HalfCircle_G3`
3. **Nome apresentado no cliente:** Curse of Song III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 165 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1721 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3380"`); `skill_tree.xml` (`skillId="3380"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 165 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3381] Curse of Song IV (`LU_HalfCircle_G4`)

1. **Skill ID:** `3381`
2. **Nome original:** `LU_HalfCircle_G4`
3. **Nome apresentado no cliente:** Curse of Song IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 172 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1825 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3381"`); `skill_tree.xml` (`skillId="3381"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 172 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3382] Curse of Song V (`LU_HalfCircle_G5`)

1. **Skill ID:** `3382`
2. **Nome original:** `LU_HalfCircle_G5`
3. **Nome apresentado no cliente:** Curse of Song V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 180 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1934 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3382"`); `skill_tree.xml` (`skillId="3382"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 180 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3383] Curse of Song VI (`LU_HalfCircle_G6`)

1. **Skill ID:** `3383`
2. **Nome original:** `LU_HalfCircle_G6`
3. **Nome apresentado no cliente:** Curse of Song VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 188 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2050 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3383"`); `skill_tree.xml` (`skillId="3383"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 188 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3384] Curse of Song I (Forte) (`LU_HalfCircle_high_G1`)

1. **Skill ID:** `3384`
2. **Nome original:** `LU_HalfCircle_high_G1`
3. **Nome apresentado no cliente:** Curse of Song I (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1608 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3384"`); `skill_tree.xml` (`skillId="3384"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 151 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3385] Curse of Song II (Forte) (`LU_HalfCircle_high_G2`)

1. **Skill ID:** `3385`
2. **Nome original:** `LU_HalfCircle_high_G2`
3. **Nome apresentado no cliente:** Curse of Song II (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 157 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1704 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3385"`); `skill_tree.xml` (`skillId="3385"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 157 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3386] Curse of Song III (Forte) (`LU_HalfCircle_high_G3`)

1. **Skill ID:** `3386`
2. **Nome original:** `LU_HalfCircle_high_G3`
3. **Nome apresentado no cliente:** Curse of Song III (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 165 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1807 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3386"`); `skill_tree.xml` (`skillId="3386"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 165 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3387] Curse of Song IV (Forte) (`LU_HalfCircle_high_G4`)

1. **Skill ID:** `3387`
2. **Nome original:** `LU_HalfCircle_high_G4`
3. **Nome apresentado no cliente:** Curse of Song IV (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 172 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1916 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3387"`); `skill_tree.xml` (`skillId="3387"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 172 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3388] Curse of Song V (Forte) (`LU_HalfCircle_high_G5`)

1. **Skill ID:** `3388`
2. **Nome original:** `LU_HalfCircle_high_G5`
3. **Nome apresentado no cliente:** Curse of Song V (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 180 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2030 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3388"`); `skill_tree.xml` (`skillId="3388"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 180 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3389] Curse of Song VI (Forte) (`LU_HalfCircle_high_G6`)

1. **Skill ID:** `3389`
2. **Nome original:** `LU_HalfCircle_high_G6`
3. **Nome apresentado no cliente:** Curse of Song VI (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 188 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2152 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3389"`); `skill_tree.xml` (`skillId="3389"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 188 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3390] Deathly Prophecy I (`LU_OpenSpace_G1`)

1. **Skill ID:** `3390`
2. **Nome original:** `LU_OpenSpace_G1`
3. **Nome apresentado no cliente:** Deathly Prophecy I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=867`)
13. **Motion time:** motion=LUOpenSpace (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 275 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1562 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_OpenSpace.G1.cast; fire_fx=FC_LU_OpenSpace.G1.fire; hit_fx=FC_LU_OpenSpace.G1.hit; pre_fx=FC_LU_OpenSpace.G1.pre
24. **Animações e efeitos sonoros:** motion=LUOpenSpace; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3390"`); `skill_tree.xml` (`skillId="3390"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 275 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3391] Deathly Prophecy II (`LU_OpenSpace_G2`)

1. **Skill ID:** `3391`
2. **Nome original:** `LU_OpenSpace_G2`
3. **Nome apresentado no cliente:** Deathly Prophecy II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=867`)
13. **Motion time:** motion=LUOpenSpace (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 288 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1655 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_OpenSpace.G1.cast; fire_fx=FC_LU_OpenSpace.G1.fire; hit_fx=FC_LU_OpenSpace.G1.hit; pre_fx=FC_LU_OpenSpace.G1.pre
24. **Animações e efeitos sonoros:** motion=LUOpenSpace; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3391"`); `skill_tree.xml` (`skillId="3391"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 288 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3392] Deathly Prophecy III (`LU_OpenSpace_G3`)

1. **Skill ID:** `3392`
2. **Nome original:** `LU_OpenSpace_G3`
3. **Nome apresentado no cliente:** Deathly Prophecy III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=867`)
13. **Motion time:** motion=LUOpenSpace (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 302 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1755 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_OpenSpace.G1.cast; fire_fx=FC_LU_OpenSpace.G1.fire; hit_fx=FC_LU_OpenSpace.G1.hit; pre_fx=FC_LU_OpenSpace.G1.pre
24. **Animações e efeitos sonoros:** motion=LUOpenSpace; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3392"`); `skill_tree.xml` (`skillId="3392"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 302 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3393] Deathly Prophecy IV (`LU_OpenSpace_G4`)

1. **Skill ID:** `3393`
2. **Nome original:** `LU_OpenSpace_G4`
3. **Nome apresentado no cliente:** Deathly Prophecy IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=867`)
13. **Motion time:** motion=LUOpenSpace (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 315 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1861 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_OpenSpace.G1.cast; fire_fx=FC_LU_OpenSpace.G1.fire; hit_fx=FC_LU_OpenSpace.G1.hit; pre_fx=FC_LU_OpenSpace.G1.pre
24. **Animações e efeitos sonoros:** motion=LUOpenSpace; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3393"`); `skill_tree.xml` (`skillId="3393"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 315 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3394] Deathly Prophecy V (`LU_OpenSpace_G5`)

1. **Skill ID:** `3394`
2. **Nome original:** `LU_OpenSpace_G5`
3. **Nome apresentado no cliente:** Deathly Prophecy V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=867`)
13. **Motion time:** motion=LUOpenSpace (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 332 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1972 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_OpenSpace.G1.cast; fire_fx=FC_LU_OpenSpace.G1.fire; hit_fx=FC_LU_OpenSpace.G1.hit; pre_fx=FC_LU_OpenSpace.G1.pre
24. **Animações e efeitos sonoros:** motion=LUOpenSpace; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3394"`); `skill_tree.xml` (`skillId="3394"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 332 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3395] Deathly Prophecy VI (`LU_OpenSpace_G6`)

1. **Skill ID:** `3395`
2. **Nome original:** `LU_OpenSpace_G6`
3. **Nome apresentado no cliente:** Deathly Prophecy VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1000 ms`
12. **Cooldown:** `120000 ms` (`delay_id=867`)
13. **Motion time:** motion=LUOpenSpace (instant=False, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 341 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2091 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_OpenSpace.G1.cast; fire_fx=FC_LU_OpenSpace.G1.fire; hit_fx=FC_LU_OpenSpace.G1.hit; pre_fx=FC_LU_OpenSpace.G1.pre
24. **Animações e efeitos sonoros:** motion=LUOpenSpace; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3395"`); `skill_tree.xml` (`skillId="3395"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1000ms, cd=120000ms, MP 341 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUOpenSpace; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3396] Lumina Blade I (`LU_GiantSword_G1`)

1. **Skill ID:** `3396`
2. **Nome original:** `LU_GiantSword_G1`
3. **Nome apresentado no cliente:** Lumina Blade I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 93 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1072 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3396"`); `skill_tree.xml` (`skillId="3396"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 93 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3397] Lumina Blade II (`LU_GiantSword_G2`)

1. **Skill ID:** `3397`
2. **Nome original:** `LU_GiantSword_G2`
3. **Nome apresentado no cliente:** Lumina Blade II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 100 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1136 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3397"`); `skill_tree.xml` (`skillId="3397"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 100 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3398] Lumina Blade III (`LU_GiantSword_G3`)

1. **Skill ID:** `3398`
2. **Nome original:** `LU_GiantSword_G3`
3. **Nome apresentado no cliente:** Lumina Blade III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 108 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1205 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3398"`); `skill_tree.xml` (`skillId="3398"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 108 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3399] Lumina Blade IV (`LU_GiantSword_G4`)

1. **Skill ID:** `3399`
2. **Nome original:** `LU_GiantSword_G4`
3. **Nome apresentado no cliente:** Lumina Blade IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 115 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1277 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3399"`); `skill_tree.xml` (`skillId="3399"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 115 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3400] Lumina Blade V (`LU_GiantSword_G5`)

1. **Skill ID:** `3400`
2. **Nome original:** `LU_GiantSword_G5`
3. **Nome apresentado no cliente:** Lumina Blade V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 123 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1353 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3400"`); `skill_tree.xml` (`skillId="3400"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 123 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3401] Lumina Blade VI (`LU_GiantSword_G6`)

1. **Skill ID:** `3401`
2. **Nome original:** `LU_GiantSword_G6`
3. **Nome apresentado no cliente:** Lumina Blade VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 133 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1434 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3401"`); `skill_tree.xml` (`skillId="3401"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 133 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3402] Lumina Blade I (Forte) (`LU_GiantSword_high_G1`)

1. **Skill ID:** `3402`
2. **Nome original:** `LU_GiantSword_high_G1`
3. **Nome apresentado no cliente:** Lumina Blade I (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 13 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 93 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1126 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3402"`); `skill_tree.xml` (`skillId="3402"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 93 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3403] Lumina Blade II (Forte) (`LU_GiantSword_high_G2`)

1. **Skill ID:** `3403`
2. **Nome original:** `LU_GiantSword_high_G2`
3. **Nome apresentado no cliente:** Lumina Blade II (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 100 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1192 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3403"`); `skill_tree.xml` (`skillId="3403"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 100 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3404] Lumina Blade III (Forte) (`LU_GiantSword_high_G3`)

1. **Skill ID:** `3404`
2. **Nome original:** `LU_GiantSword_high_G3`
3. **Nome apresentado no cliente:** Lumina Blade III (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 108 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1265 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3404"`); `skill_tree.xml` (`skillId="3404"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 108 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3405] Lumina Blade IV (Forte) (`LU_GiantSword_high_G4`)

1. **Skill ID:** `3405`
2. **Nome original:** `LU_GiantSword_high_G4`
3. **Nome apresentado no cliente:** Lumina Blade IV (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 115 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1340 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3405"`); `skill_tree.xml` (`skillId="3405"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 115 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3406] Lumina Blade V (Forte) (`LU_GiantSword_high_G5`)

1. **Skill ID:** `3406`
2. **Nome original:** `LU_GiantSword_high_G5`
3. **Nome apresentado no cliente:** Lumina Blade V (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 123 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1420 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3406"`); `skill_tree.xml` (`skillId="3406"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 123 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3407] Lumina Blade VI (Forte) (`LU_GiantSword_high_G6`)

1. **Skill ID:** `3407`
2. **Nome original:** `LU_GiantSword_high_G6`
3. **Nome apresentado no cliente:** Lumina Blade VI (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 133 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1505 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3407"`); `skill_tree.xml` (`skillId="3407"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 133 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3408] Lume’s Gift I (`LU_RainSword_G1`)

1. **Skill ID:** `3408`
2. **Nome original:** `LU_RainSword_G1`
3. **Nome apresentado no cliente:** Lume’s Gift I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 215 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=919 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3408"`); `skill_tree.xml` (`skillId="3408"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 215 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3409] Lume’s Gift II (`LU_RainSword_G2`)

1. **Skill ID:** `3409`
2. **Nome original:** `LU_RainSword_G2`
3. **Nome apresentado no cliente:** Lume’s Gift II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 226 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=973 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3409"`); `skill_tree.xml` (`skillId="3409"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 226 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3410] Lume’s Gift III (`LU_RainSword_G3`)

1. **Skill ID:** `3410`
2. **Nome original:** `LU_RainSword_G3`
3. **Nome apresentado no cliente:** Lume’s Gift III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 236 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1033 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3410"`); `skill_tree.xml` (`skillId="3410"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 236 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3411] Lume’s Gift IV (`LU_RainSword_G4`)

1. **Skill ID:** `3411`
2. **Nome original:** `LU_RainSword_G4`
3. **Nome apresentado no cliente:** Lume’s Gift IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 247 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1094 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3411"`); `skill_tree.xml` (`skillId="3411"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 247 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3412] Lume’s Gift V (`LU_RainSword_G5`)

1. **Skill ID:** `3412`
2. **Nome original:** `LU_RainSword_G5`
3. **Nome apresentado no cliente:** Lume’s Gift V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 258 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1160 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3412"`); `skill_tree.xml` (`skillId="3412"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 258 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3413] Lume’s Gift VI (`LU_RainSword_G6`)

1. **Skill ID:** `3413`
2. **Nome original:** `LU_RainSword_G6`
3. **Nome apresentado no cliente:** Lume’s Gift VI
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 268 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1229 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3413"`); `skill_tree.xml` (`skillId="3413"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 268 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3414] Lume’s Gift I (Forte) (`LU_RainSword_high_G1`)

1. **Skill ID:** `3414`
2. **Nome original:** `LU_RainSword_high_G1`
3. **Nome apresentado no cliente:** Lume’s Gift I (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False), Lv 16 (LUMINES, race=ALL, auto=False, stigma=False), Lv 17 (LUMINES, race=ALL, auto=False, stigma=False), Lv 18 (LUMINES, race=ALL, auto=False, stigma=False), Lv 19 (LUMINES, race=ALL, auto=False, stigma=False), Lv 20 (LUMINES, race=ALL, auto=False, stigma=False), Lv 21 (LUMINES, race=ALL, auto=False, stigma=False), Lv 22 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 215 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=964 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3414"`); `skill_tree.xml` (`skillId="3414"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 215 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3415] Lume’s Gift II (Forte) (`LU_RainSword_high_G2`)

1. **Skill ID:** `3415`
2. **Nome original:** `LU_RainSword_high_G2`
3. **Nome apresentado no cliente:** Lume’s Gift II (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 23 (LUMINES, race=ALL, auto=False, stigma=False), Lv 24 (LUMINES, race=ALL, auto=False, stigma=False), Lv 25 (LUMINES, race=ALL, auto=False, stigma=False), Lv 26 (LUMINES, race=ALL, auto=False, stigma=False), Lv 27 (LUMINES, race=ALL, auto=False, stigma=False), Lv 28 (LUMINES, race=ALL, auto=False, stigma=False), Lv 29 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 226 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1021 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3415"`); `skill_tree.xml` (`skillId="3415"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 226 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3416] Lume’s Gift III (Forte) (`LU_RainSword_high_G3`)

1. **Skill ID:** `3416`
2. **Nome original:** `LU_RainSword_high_G3`
3. **Nome apresentado no cliente:** Lume’s Gift III (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 30 (LUMINES, race=ALL, auto=False, stigma=False), Lv 31 (LUMINES, race=ALL, auto=False, stigma=False), Lv 32 (LUMINES, race=ALL, auto=False, stigma=False), Lv 33 (LUMINES, race=ALL, auto=False, stigma=False), Lv 34 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 236 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1084 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3416"`); `skill_tree.xml` (`skillId="3416"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 236 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3417] Lume’s Gift IV (Forte) (`LU_RainSword_high_G4`)

1. **Skill ID:** `3417`
2. **Nome original:** `LU_RainSword_high_G4`
3. **Nome apresentado no cliente:** Lume’s Gift IV (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 35 (LUMINES, race=ALL, auto=False, stigma=False), Lv 36 (LUMINES, race=ALL, auto=False, stigma=False), Lv 37 (LUMINES, race=ALL, auto=False, stigma=False), Lv 38 (LUMINES, race=ALL, auto=False, stigma=False), Lv 39 (LUMINES, race=ALL, auto=False, stigma=False), Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 41 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 247 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1148 delta=19 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3417"`); `skill_tree.xml` (`skillId="3417"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 247 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3418] Lume’s Gift V (Forte) (`LU_RainSword_high_G5`)

1. **Skill ID:** `3418`
2. **Nome original:** `LU_RainSword_high_G5`
3. **Nome apresentado no cliente:** Lume’s Gift V (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 42 (LUMINES, race=ALL, auto=False, stigma=False), Lv 43 (LUMINES, race=ALL, auto=False, stigma=False), Lv 44 (LUMINES, race=ALL, auto=False, stigma=False), Lv 45 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 258 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1218 delta=22 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3418"`); `skill_tree.xml` (`skillId="3418"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 258 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3419] Lume’s Gift VI (Forte) (`LU_RainSword_high_G6`)

1. **Skill ID:** `3419`
2. **Nome original:** `LU_RainSword_high_G6`
3. **Nome apresentado no cliente:** Lume’s Gift VI (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 268 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1290 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3419"`); `skill_tree.xml` (`skillId="3419"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 268 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3420] Holy Deluge I (`LU_RainThunder_G1`)

1. **Skill ID:** `3420`
2. **Nome original:** `LU_RainThunder_G1`
3. **Nome apresentado no cliente:** Holy Deluge I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC. Multicast 3 times. After using you can use another individual skill. Stigma Skill  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=873`)
13. **Motion time:** motion=LURainThunder (instant=False, speed=100); min=0.33333s / max=0.33333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 130 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=514 delta=12 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainB_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_RainThunder.G1.fire; hit_fx=FC_LU_RainThunder.G1.hit; status_fx=sts_stun.stun.status; pre_fx=FC_LU_RainThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainThunder; voice=N/A; sounds=Sounds/motion/m_LU_rainthunder_vox_01.ogg, Sounds/motion/m_LU_rainthunder_vox_02.ogg, Sounds/motion/m_LU_rainthunder_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3420"`); `skill_tree.xml` (`skillId="3420"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 130 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3421] Holy Deluge II (`LU_RainThunder_G2`)

1. **Skill ID:** `3421`
2. **Nome original:** `LU_RainThunder_G2`
3. **Nome apresentado no cliente:** Holy Deluge II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC. Multicast 3 times. After using you can use another individual skill. Stigma Skill  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=873`)
13. **Motion time:** motion=LURainThunder (instant=False, speed=100); min=0.33333s / max=0.33333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 141 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=592 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainB_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_RainThunder.G1.fire; hit_fx=FC_LU_RainThunder.G1.hit; status_fx=sts_stun.stun.status; pre_fx=FC_LU_RainThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainThunder; voice=N/A; sounds=Sounds/motion/m_LU_rainthunder_vox_01.ogg, Sounds/motion/m_LU_rainthunder_vox_02.ogg, Sounds/motion/m_LU_rainthunder_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3421"`); `skill_tree.xml` (`skillId="3421"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 141 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3422] Holy Deluge III (`LU_RainThunder_G3`)

1. **Skill ID:** `3422`
2. **Nome original:** `LU_RainThunder_G3`
3. **Nome apresentado no cliente:** Holy Deluge III
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC. Multicast 3 times. After using you can use another individual skill. Stigma Skill  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=873`)
13. **Motion time:** motion=LURainThunder (instant=False, speed=100); min=0.33333s / max=0.33333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=680 delta=17 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainB_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_RainThunder.G1.fire; hit_fx=FC_LU_RainThunder.G1.hit; status_fx=sts_stun.stun.status; pre_fx=FC_LU_RainThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainThunder; voice=N/A; sounds=Sounds/motion/m_LU_rainthunder_vox_01.ogg, Sounds/motion/m_LU_rainthunder_vox_02.ogg, Sounds/motion/m_LU_rainthunder_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3422"`); `skill_tree.xml` (`skillId="3422"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 151 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3423] Holy Deluge IV (`LU_RainThunder_G4`)

1. **Skill ID:** `3423`
2. **Nome original:** `LU_RainThunder_G4`
3. **Nome apresentado no cliente:** Holy Deluge IV
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC. Multicast 3 times. After using you can use another individual skill. Stigma Skill  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=873`)
13. **Motion time:** motion=LURainThunder (instant=False, speed=100); min=0.33333s / max=0.33333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 162 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=781 delta=20 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainB_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_RainThunder.G1.fire; hit_fx=FC_LU_RainThunder.G1.hit; status_fx=sts_stun.stun.status; pre_fx=FC_LU_RainThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainThunder; voice=N/A; sounds=Sounds/motion/m_LU_rainthunder_vox_01.ogg, Sounds/motion/m_LU_rainthunder_vox_02.ogg, Sounds/motion/m_LU_rainthunder_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3423"`); `skill_tree.xml` (`skillId="3423"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 162 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3424] Astral Blessing I (`LU_TransPower_G1`)

1. **Skill ID:** `3424`
2. **Nome original:** `LU_TransPower_G1`
3. **Nome apresentado no cliente:** Astral Blessing I
4. **Descrição original:** For [%e2.AlwaysDodge.RemainTime], can dodges [%e2.AlwaysDodge.Count] physical attack(s) or resist [%e3.AlwaysResist.Count] magic attack(s). Shares a cooldown with Mezzo Forte. After using you can use another individual skill. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=AlwaysDodge, e3=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=874`)
13. **Motion time:** motion=LUBuff3 (instant=False, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 309 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(concentration:1); e2 AlwaysDodge(3:); e3 AlwaysResist(3:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 3000ms; e2: 3000ms; e3: 3000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=LU_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_LU_TransPower.G1.fire; hit_fx=FC_LU_TransPower.G1.hit; status_fx=FC_LU_TransPower.G1.sts
24. **Animações e efeitos sonoros:** motion=LUBuff3; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3424"`); `skill_tree.xml` (`skillId="3424"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=AlwaysDodge, e3=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 309 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff3; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff3; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3425] Astral Wrath I (`LU_TransPowerShock_G1`)

1. **Skill ID:** `3425`
2. **Nome original:** `LU_TransPowerShock_G1`
3. **Nome apresentado no cliente:** Astral Wrath I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to enemies within 7m. Deals additional damage when the target is an NPC. Resets the cooldown of Advancing Light and Returning Light.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD; Prechain: LU_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=875`)
13. **Motion time:** motion=LUTransPower (instant=False, speed=100); min=0.3333s / max=0.3333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 328 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3239 delta=30 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=LU_ChainA_1th (precount=1); penalty=LU_Dash_skillreset
23. **Efeitos visuais:** cast_fx=FC_LU_TransPowerShock.G1.cast; fire_fx=FC_LU_TransPowerShock.G1.fire; hit_fx=FC_LU_TransPowerShock.G1.hit
24. **Animações e efeitos sonoros:** motion=LUTransPower; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3425"`); `skill_tree.xml` (`skillId="3425"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 328 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUTransPower; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUTransPower; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3426] Forte I (`LU_ForteS_G1`)

1. **Skill ID:** `3426`
2. **Nome original:** `LU_ForteS_G1`
3. **Nome apresentado no cliente:** Forte I
4. **Descrição original:** Boosts the effectiveness of a skill once. You also have a high probability of evading 2 physical attacks or resisting 2 magic attacks.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostContextSkill.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=876`)
13. **Motion time:** motion=LUForte (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 252 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostContextSkill(r1=0, r2=1, r17=)
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_ForteS_proc
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts
24. **Animações e efeitos sonoros:** motion=LUForte; voice=N/A; sounds=Sounds/motion/m_LU_forte_vox_01.ogg, Sounds/motion/m_LU_forte_vox_02.ogg, Sounds/motion/m_LU_forte_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3426"`); `skill_tree.xml` (`skillId="3426"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostContextSkillEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostContextSkill conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 252 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 252; delta: None -> 1
30. **Correções realizadas:** cancel_rate: None -> 10; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 252; delta: None -> 1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3427] Mezzo Forte I (`LU_ForteP_G1`)

1. **Skill ID:** `3427`
2. **Nome original:** `LU_ForteP_G1`
3. **Nome apresentado no cliente:** Mezzo Forte I
4. **Descrição original:** Increases you and your party’s attack speed by 10%% and reduces casting time of all skills by 10%% for 2 minutes. Boosts the effectiveness of your party members’ skills once for 20 seconds. Shares a cooldown with Astral Blessing. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostContextSkill.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=20m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=874`)
13. **Motion time:** motion=LUForte (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 433 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostContextSkill(r1=0, r2=1, r17=)
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_ForteP_Proc_G1
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts
24. **Animações e efeitos sonoros:** motion=LUForte; voice=N/A; sounds=Sounds/motion/m_LU_forte_vox_01.ogg, Sounds/motion/m_LU_forte_vox_02.ogg, Sounds/motion/m_LU_forte_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3427"`); `skill_tree.xml` (`skillId="3427"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostContextSkillEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostContextSkill conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 433 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 433; delta: None -> 1
30. **Correções realizadas:** cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 433; delta: None -> 1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3428] Salvation I (`LU_HolyRecover_G1`)

1. **Skill ID:** `3428`
2. **Nome original:** `LU_HolyRecover_G1`
3. **Nome apresentado no cliente:** Salvation I
4. **Descrição original:** Restores 40%% of your HP and MP. Chain Skill Level 2 Remove Shock – Salvation
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=Heal_Instant, e2=MPHeal_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=20
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=True), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=877`)
13. **Motion time:** motion=LUBuff3 (instant=False, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 125 (+1/lv)
15. **Valores de dano ou cura:** e1 Heal_Instant: base=40 delta=0 elem=Water; e2 MPHeal_Instant: base=40 delta=0 elem=None
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Water, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=LU_ChainD_2th_1 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=FC_LU_HolyRecover.G1.Fire
24. **Animações e efeitos sonoros:** motion=LUBuff3; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3428"`); `skill_tree.xml` (`skillId="3428"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/HealInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/MPHealInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Heal_Instant, e2=MPHeal_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 125 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff3; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff3; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3429] Lume’s Small Gift I (`LU_RainSword_mini_G1`)

1. **Skill ID:** `3429`
2. **Nome original:** `LU_RainSword_mini_G1`
3. **Nome apresentado no cliente:** Lume’s Small Gift I
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 3m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Chain Skill Level 2 Remove Shock – Lume’s Small Gift
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 40 (LUMINES, race=ALL, auto=False, stigma=False), Lv 46 (LUMINES, race=ALL, auto=False, stigma=False), Lv 47 (LUMINES, race=ALL, auto=False, stigma=False), Lv 48 (LUMINES, race=ALL, auto=False, stigma=False), Lv 49 (LUMINES, race=ALL, auto=False, stigma=False), Lv 50 (LUMINES, race=ALL, auto=False, stigma=False), Lv 51 (LUMINES, race=ALL, auto=False, stigma=False), Lv 52 (LUMINES, race=ALL, auto=False, stigma=False), Lv 53 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=878`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 132 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=918 delta=15 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainD_2th_1 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword_mini.G1.fire; hit_fx=FC_LU_RainSword_mini.G1.hit; pre_fx=FC_LU_RainSword_mini.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3429"`); `skill_tree.xml` (`skillId="3429"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 132 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LURainSword; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LURainSword; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3430] Lume’s Small Gift II (`LU_RainSword_mini_G2`)

1. **Skill ID:** `3430`
2. **Nome original:** `LU_RainSword_mini_G2`
3. **Nome apresentado no cliente:** Lume’s Small Gift II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 3m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Chain Skill Level 2 Remove Shock – Lume’s Small Gift
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 55 (LUMINES, race=ALL, auto=False, stigma=False), Lv 56 (LUMINES, race=ALL, auto=False, stigma=False), Lv 57 (LUMINES, race=ALL, auto=False, stigma=False), Lv 58 (LUMINES, race=ALL, auto=False, stigma=False), Lv 59 (LUMINES, race=ALL, auto=False, stigma=False), Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD; Prechain: ALL_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=878`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 155 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=973 delta=18 elem=Water
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainD_2th_1 (time=1500ms, prob=100%, alter=False, self=1); pre=ALL_ChainA_1th (precount=1); penalty=ALL_StunLike_G1_Dispel
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword_mini.G1.fire; hit_fx=FC_LU_RainSword_mini.G1.hit; pre_fx=FC_LU_RainSword_mini.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3430"`); `skill_tree.xml` (`skillId="3430"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 155 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LURainSword; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LURainSword; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3748] Le VII (`LU_BlendA_G7`)

1. **Skill ID:** `3748`
2. **Nome original:** `LU_BlendA_G7`
3. **Nome apresentado no cliente:** Le VII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 207 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=237 delta=25 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3748"`); `skill_tree.xml` (`skillId="3748"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 207 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3749] La VII (`LU_BlendB_G7`)

1. **Skill ID:** `3749`
2. **Nome original:** `LU_BlendB_G7`
3. **Nome apresentado no cliente:** La VII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=243 delta=25 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3749"`); `skill_tree.xml` (`skillId="3749"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 151 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3750] Fa VII (`LU_BlendC_G7`)

1. **Skill ID:** `3750`
2. **Nome original:** `LU_BlendC_G7`
3. **Nome apresentado no cliente:** Fa VII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and decreases their PvP Defence by 5%% for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Fa-Fa-Fa 2. Fa-Fa-Le / Fa-Le-Fa 3. Fa-Fa-La / Fa-La-Fa (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `700 ms` (`delay_id=843`)
13. **Motion time:** motion=LUblendC (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 180 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=269 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(PVPDefendRatio:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAC, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendC.G1.fire; hit_fx=FC_LU_BlendC.G1.hit; status_fx=FC_LU_BlendC.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendC; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3750"`); `skill_tree.xml` (`skillId="3750"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=700ms, MP 180 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendC; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3751] Li VII (`LU_BlendE_G7`)

1. **Skill ID:** `3751`
2. **Nome original:** `LU_BlendE_G7`
3. **Nome apresentado no cliente:** Li VII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 70 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `1200 ms` (`delay_id=844`)
13. **Motion time:** motion=LUblendE (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 79 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=232 delta=54 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalSkillBoostResist:100); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 10000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendE.G1.fire; hit_fx=FC_LU_BlendE.G1.hit; status_fx=FC_LU_BlendE.G1.sts; ammo_fx=FC_LU_BlendE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUblendE; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3751"`); `skill_tree.xml` (`skillId="3751"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=1200ms, MP 79 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendE; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; e2 statdown: fixed inverted MAGIC_SKILL_BOOST_RESIST sign (+100 -> -100); Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [3752] Seal VII (`LU_BurstE_G7`)

1. **Skill ID:** `3752`
2. **Nome original:** `LU_BurstE_G7`
3. **Nome apresentado no cliente:** Seal VII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] wind damage to a target within [%First_Target_Valid_Distance]m and reduces [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill Do II – Do II
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 70 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `10000 ms` (`delay_id=845`)
13. **Motion time:** motion=LUburstE (instant=False, speed=100); min=0.3s / max=0.3s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 189 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1047 delta=50 elem=Air
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(ElementalDefendall:50); e3 Blending(LU_4EF:LU_15EF, LU_3EF:LU_13EF)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 7000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Air, accMod=0, critMod=80; e2: noresist=False, elem=Air, accMod=200, critMod=100; e3: noresist=True, elem=LU_7EF, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=FC_LU_BurstE.G1.hit; status_fx=FC_LU_BurstE.G1.sts; ammo_fx=FC_LU_BurstE.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUburstE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3752"`); `skill_tree.xml` (`skillId="3752"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=10000ms, MP 189 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUburstE; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3753] Attack Speed Boost VII (`LU_P_ATKSpeed_G7`)

1. **Skill ID:** `3753`
2. **Nome original:** `LU_P_ATKSpeed_G7`
3. **Nome apresentado no cliente:** Attack Speed Boost VII
4. **Descrição original:** Increases [%e1.StatBoost.StatName] by 7%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3753`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(attackDelay:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3753"`); `skill_tree.xml` (`skillId="3753"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3754] Additional Attack Boost VII (`LU_P_PvePvPAttack_G7`)

1. **Skill ID:** `3754`
2. **Nome original:** `LU_P_PvePvPAttack_G7`
3. **Nome apresentado no cliente:** Additional Attack Boost VII
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3754`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3754"`); `skill_tree.xml` (`skillId="3754"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3755] Additional Defence Boost VII (`LU_P_PvePvPDefence_G7`)

1. **Skill ID:** `3755`
2. **Nome original:** `LU_P_PvePvPDefence_G7`
3. **Nome apresentado no cliente:** Additional Defence Boost VII
4. **Descrição original:** Boosts [%e1.StatUp.StatName] by [%e1.StatUp.Value_type2]%%. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3755`)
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
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3755"`); `skill_tree.xml` (`skillId="3755"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3756] Magic Boost/Stun Resistance Boost VII (`LU_P_BoostStunResist_G7`)

1. **Skill ID:** `3756`
2. **Nome original:** `LU_P_BoostStunResist_G7`
3. **Nome apresentado no cliente:** Magic Boost/Stun Resistance Boost VII
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3756`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalSkillBoost:170); e2 StatBoost(arStun:230)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3756"`); `skill_tree.xml` (`skillId="3756"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Aumento de Amplificação Mágica/Resistência a Atordoamento VII -> Magic Boost/Stun Resistance Boost VII
30. **Correções realizadas:** name_pt: Aumento de Amplificação Mágica/Resistência a Atordoamento VII -> Magic Boost/Stun Resistance Boost VII
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3757] Magical Accuracy/Max HP Boost VII (`LU_P_AccuracyHP_G7`)

1. **Skill ID:** `3757`
2. **Nome original:** `LU_P_AccuracyHP_G7`
3. **Nome apresentado no cliente:** Magical Accuracy/Max HP Boost VII
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3757`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(MagicalHitAccuracy:120); e2 StatBoost(MaxHP:700)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3757"`); `skill_tree.xml` (`skillId="3757"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3758] Silence/Paralyse Resistance Boost VII (`LU_P_SilenceParalyze_G7`)

1. **Skill ID:** `3758`
2. **Nome original:** `LU_P_SilenceParalyze_G7`
3. **Nome apresentado no cliente:** Silence/Paralyse Resistance Boost VII
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3758`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arSilence:230); e2 StatBoost(arParalyze:230)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3758"`); `skill_tree.xml` (`skillId="3758"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3759] Fear/Sleep Resistance Boost VII (`LU_P_FearSleep_G7`)

1. **Skill ID:** `3759`
2. **Nome original:** `LU_P_FearSleep_G7`
3. **Nome apresentado no cliente:** Fear/Sleep Resistance Boost VII
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3759`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arFear:230); e2 StatBoost(arSleep:230)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3759"`); `skill_tree.xml` (`skillId="3759"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3760] Stumble/Knockback Resistance Boost VII (`LU_P_StumbleStagger_G7`)

1. **Skill ID:** `3760`
2. **Nome original:** `LU_P_StumbleStagger_G7`
3. **Nome apresentado no cliente:** Stumble/Knockback Resistance Boost VII
4. **Descrição original:** [%e1.StatBoost.StatName] is increased by [%e1.StatBoost.FixValue] and [%e2.StatBoost.StatName] by [%e2.StatBoost.FixValue]. Stigma Skill
5. **Descrição técnica do comportamento:** `Physical/None` (`Passive`), efeitos: e1=StatBoost, e2=StatBoost.
6. **Tipo de habilidade:** `Passive` / `Physical` / `None` (slot=`NoShow`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=True)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Me, Dist=0m (awr=False), Range=None, Opt1=0m, MaxCount=1, Relation=None, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=3760`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatBoost(arStumble:230); e2 StatBoost(arStagger:230)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3760"`); `skill_tree.xml` (`skillId="3760"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatboostEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatBoost, e2=StatBoost conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3761] Heart Grip VII (`LU_DrainEnergy_G7`)

1. **Skill ID:** `3761`
2. **Nome original:** `LU_DrainEnergy_G7`
3. **Nome apresentado no cliente:** Heart Grip VII
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=846`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 209 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=928 delta=27 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3761"`); `skill_tree.xml` (`skillId="3761"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 209 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3762] Heart Grip VII (Forte) (`LU_DrainEnergy_high_G7`)

1. **Skill ID:** `3762`
2. **Nome original:** `LU_DrainEnergy_high_G7`
3. **Nome apresentado no cliente:** Heart Grip VII (Forte)
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m. Also absorbs [%e1.SpellATKDrain_Instant.HPHeal]%% of the damage as HP and [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage as MP.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `24000 ms` (`delay_id=847`)
13. **Motion time:** motion=LUDrainE (instant=False, speed=100); min=1.2s / max=1.2s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 215 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=1577 delta=27 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_DrainEnergy.G1.fire; hit_fx=FC_LU_DrainEnergy.G1.hit
24. **Animações e efeitos sonoros:** motion=LUDrainE; voice=N/A; sounds=vattack3
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3762"`); `skill_tree.xml` (`skillId="3762"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=24000ms, MP 215 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** name: None -> LUDrainE; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3763] Lightning Spiral VII (`LU_SlashX_G7`)

1. **Skill ID:** `3763`
2. **Nome original:** `LU_SlashX_G7`
3. **Nome apresentado no cliente:** Lightning Spiral VII
4. **Descrição original:** Inflicts [%e1.SpellATKDrain_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and absorbs [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage dealt as MP. Multicast 3 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 295 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=491 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire; hit_fx=FC_LU_SlashX.G1.hit; ammo_fx=FC_LU_SlashX.G1.ammo
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3763"`); `skill_tree.xml` (`skillId="3763"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 295 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3764] Cosmic Acceleration V (`LU_BuffSpeed_G5`)

1. **Skill ID:** `3764`
2. **Nome original:** `LU_BuffSpeed_G5`
3. **Nome apresentado no cliente:** Cosmic Acceleration V
4. **Descrição original:** Increases [%e1.StatUp.StatName] and [%e1.StatUp.StatName2] by 7%% for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=858`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 529 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(AttackDelay:7, Speed:7)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BuffSpeed.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3764"`); `skill_tree.xml` (`skillId="3764"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 529 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3765] Proof of Knowledge V (`LU_ResetAttack_G5`)

1. **Skill ID:** `3765`
2. **Nome original:** `LU_ResetAttack_G5`
3. **Nome apresentado no cliente:** Proof of Knowledge V
4. **Descrição original:** Increases [%e1.StatUp.StatName] by [%e1.StatUp.Value] and [%e1.StatUp.StatName2] by [%e1.StatUp.Value2] for [%e1.StatUp.RemainTime]. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `90000 ms` (`delay_id=859`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 498 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(MagicalSkillBoost:200, MagicalHitAccuracy:100)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 30000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_ResetAttack.G1.fire
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3765"`); `skill_tree.xml` (`skillId="3765"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp conforme cliente 5.0 (cast=0ms, cd=90000ms, MP 498 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3766] Curse of Song VII (`LU_HalfCircle_G7`)

1. **Skill ID:** `3766`
2. **Nome original:** `LU_HalfCircle_G7`
3. **Nome apresentado no cliente:** Curse of Song VII
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=865`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 387 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2214 delta=75 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3766"`); `skill_tree.xml` (`skillId="3766"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 387 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3767] Curse of Song VII (Forte) (`LU_HalfCircle_high_G7`)

1. **Skill ID:** `3767`
2. **Nome original:** `LU_HalfCircle_high_G7`
3. **Nome apresentado no cliente:** Curse of Song VII (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `90000 ms` (`delay_id=866`)
13. **Motion time:** motion=LUCircle (instant=False, speed=100); min=0.82s / max=0.82s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 216 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=2324 delta=75 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_HalfCircle.G1.cast; fire_fx=FC_LU_HalfCircle.G1.fire; hit_fx=FC_LU_HalfCircle.G1.hit; pre_fx=FC_LU_HalfCircle.G1.pre
24. **Animações e efeitos sonoros:** motion=LUCircle; voice=N/A; sounds=Sounds/motion/m_LU_halfcircle_vox_01.ogg, Sounds/motion/m_LU_halfcircle_vox_02.ogg, Sounds/motion/m_LU_halfcircle_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3767"`); `skill_tree.xml` (`skillId="3767"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=700ms, cd=90000ms, MP 216 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUCircle; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3768] Lumina Blade VII (`LU_GiantSword_G7`)

1. **Skill ID:** `3768`
2. **Nome original:** `LU_GiantSword_G7`
3. **Nome apresentado no cliente:** Lumina Blade VII
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=869`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 145 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1477 delta=75 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3768"`); `skill_tree.xml` (`skillId="3768"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 145 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3769] Lumina Blade VII (Forte) (`LU_GiantSword_high_G7`)

1. **Skill ID:** `3769`
2. **Nome original:** `LU_GiantSword_high_G7`
3. **Nome apresentado no cliente:** Lumina Blade VII (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to up to 6 enemies within [%First_Target_Valid_Distance]m and stun them for [%e2.Stun.RemainTime]. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=Stun.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=3m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `700 ms`
12. **Cooldown:** `60000 ms` (`delay_id=870`)
13. **Motion time:** motion=LUGiantSword (instant=False, speed=100); min=0.49s / max=0.49s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 145 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1550 delta=75 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** e2 Stun(:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e2: 2000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80; e2: noresist=False, elem=Water, accMod=200, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** cast_fx=FC_LU_GiantSword.G1.cast; fire_fx=FC_LU_GiantSword.G1.fire; hit_fx=FC_LU_GiantSword.G1.hit; status_fx=sts_stun.stun.status
24. **Animações e efeitos sonoros:** motion=LUGiantSword; voice=N/A; sounds=vattack4
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3769"`); `skill_tree.xml` (`skillId="3769"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StunEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=Stun conforme cliente 5.0 (cast=700ms, cd=60000ms, MP 145 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUGiantSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3770] Lume’s Gift VII (`LU_RainSword_G7`)

1. **Skill ID:** `3770`
2. **Nome original:** `LU_RainSword_G7`
3. **Nome apresentado no cliente:** Lume’s Gift VII
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=871`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 287 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1265 delta=75 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3770"`); `skill_tree.xml` (`skillId="3770"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 287 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3771] Lume’s Gift VII (Forte) (`LU_RainSword_high_G7`)

1. **Skill ID:** `3771`
2. **Nome original:** `LU_RainSword_high_G7`
3. **Nome apresentado no cliente:** Lume’s Gift VII (Forte)
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target and puts them in the [%e1.SpellATK_Instant.AddEffect] state. Deals additional damage when the target is an NPC.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=872`)
13. **Motion time:** motion=LURainSword (instant=False, speed=100); min=0.73s / max=0.73s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 287 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=1328 delta=75 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_RainSword.G1.fire; hit_fx=FC_LU_RainSword.G1.hit; pre_fx=FC_LU_RainSword.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainSword; voice=N/A; sounds=Sounds/motion/m_LU_rainsword_vox_01.ogg, Sounds/motion/m_LU_rainsword_vox_02.ogg, Sounds/motion/m_LU_rainsword_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3771"`); `skill_tree.xml` (`skillId="3771"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 287 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LURainSword; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3772] Holy Deluge V (`LU_RainThunder_G5`)

1. **Skill ID:** `3772`
2. **Nome original:** `LU_RainThunder_G5`
3. **Nome apresentado no cliente:** Holy Deluge V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC. Multicast 3 times. After using you can use another individual skill. Stigma Skill  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=873`)
13. **Motion time:** motion=LURainThunder (instant=False, speed=100); min=0.33333s / max=0.33333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 176 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=875 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainB_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_RainThunder.G1.fire; hit_fx=FC_LU_RainThunder.G1.hit; status_fx=sts_stun.stun.status; pre_fx=FC_LU_RainThunder.G1.pre
24. **Animações e efeitos sonoros:** motion=LURainThunder; voice=N/A; sounds=Sounds/motion/m_LU_rainthunder_vox_01.ogg, Sounds/motion/m_LU_rainthunder_vox_02.ogg, Sounds/motion/m_LU_rainthunder_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3772"`); `skill_tree.xml` (`skillId="3772"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 176 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3773] Astral Blessing II (`LU_TransPower_G2`)

1. **Skill ID:** `3773`
2. **Nome original:** `LU_TransPower_G2`
3. **Nome apresentado no cliente:** Astral Blessing II
4. **Descrição original:** For [%e2.AlwaysDodge.RemainTime], can dodges [%e2.AlwaysDodge.Count] physical attack(s) or resist [%e3.AlwaysResist.Count] magic attack(s). Shares a cooldown with Mezzo Forte. After using you can use another individual skill. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=StatUp, e2=AlwaysDodge, e3=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=874`)
13. **Motion time:** motion=LUBuff3 (instant=False, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 319 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 StatUp(concentration:1); e2 AlwaysDodge(3:); e3 AlwaysResist(3:)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 4000ms; e2: 4000ms; e3: 4000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=None, accMod=0, critMod=100; e2: noresist=True, elem=None, accMod=0, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** cat=LU_ChainA_1th (time=5000ms, prob=100%, alter=True, self=1)
23. **Efeitos visuais:** fire_fx=FC_LU_TransPower.G1.fire; hit_fx=FC_LU_TransPower.G1.hit; status_fx=FC_LU_TransPower.G1.sts
24. **Animações e efeitos sonoros:** motion=LUBuff3; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3773"`); `skill_tree.xml` (`skillId="3773"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=StatUp, e2=AlwaysDodge, e3=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 319 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff3; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff3; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3774] Astral Wrath II (`LU_TransPowerShock_G2`)

1. **Skill ID:** `3774`
2. **Nome original:** `LU_TransPowerShock_G2`
3. **Nome apresentado no cliente:** Astral Wrath II
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage to enemies within 7m. Deals additional damage when the target is an NPC. Resets the cooldown of Advancing Light and Returning Light.
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD; Prechain: LU_ChainA_1th (count=1)
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Area, Opt1=7m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `1500 ms`
12. **Cooldown:** `60000 ms` (`delay_id=875`)
13. **Motion time:** motion=LUTransPower (instant=False, speed=100); min=0.3333s / max=0.3333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 338 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=3627 delta=48 elem=Water
16. **Multiplicadores e atributos envolvidos:** PvE=120%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainA_2th (time=5000ms, prob=100%, alter=True, self=1); pre=LU_ChainA_1th (precount=1); penalty=LU_Dash_skillreset
23. **Efeitos visuais:** cast_fx=FC_LU_TransPowerShock.G1.cast; fire_fx=FC_LU_TransPowerShock.G1.fire; hit_fx=FC_LU_TransPowerShock.G1.hit
24. **Animações e efeitos sonoros:** motion=LUTransPower; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3774"`); `skill_tree.xml` (`skillId="3774"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=1500ms, cd=60000ms, MP 338 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUTransPower; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUTransPower; weapon: None -> DIMENSIONSWORD; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3775] Mezzo Forte II (`LU_ForteP_G2`)

1. **Skill ID:** `3775`
2. **Nome original:** `LU_ForteP_G2`
3. **Nome apresentado no cliente:** Mezzo Forte II
4. **Descrição original:** Increases you and your party’s attack speed by 12%% and reduces casting time of all skills by 12%% for 2 minutes. Boosts the effectiveness of your party members’ skills once for 20 seconds. Shares a cooldown with Astral Blessing. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostContextSkill.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=20m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=874`)
13. **Motion time:** motion=LUForte (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 459 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostContextSkill(r1=0, r2=1, r17=)
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_ForteP_Proc_G2
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts
24. **Animações e efeitos sonoros:** motion=LUForte; voice=N/A; sounds=Sounds/motion/m_LU_forte_vox_01.ogg, Sounds/motion/m_LU_forte_vox_02.ogg, Sounds/motion/m_LU_forte_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3775"`); `skill_tree.xml` (`skillId="3775"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostContextSkillEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostContextSkill conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 459 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 459; delta: None -> 1
30. **Correções realizadas:** cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 459; delta: None -> 1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3842] Lover’s Le VII (`SkillSkin_LU_BlendA_G7`)

1. **Skill ID:** `3842`
2. **Nome original:** `SkillSkin_LU_BlendA_G7`
3. **Nome apresentado no cliente:** Lover’s Le VII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 60 (LUMINES, race=ALL, auto=False, stigma=False), Lv 61 (LUMINES, race=ALL, auto=False, stigma=False), Lv 62 (LUMINES, race=ALL, auto=False, stigma=False), Lv 63 (LUMINES, race=ALL, auto=False, stigma=False), Lv 64 (LUMINES, race=ALL, auto=False, stigma=False), Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 207 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=237 delta=25 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.skin.fire; hit_fx=FC_LU_BlendA.skin.hit; status_fx=FC_LU_BlendA.skin.sts; ammo_fx=FC_LU_BlendA.skin.ammo
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3842"`); `skill_tree.xml` (`skillId="3842"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 207 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3843] Death’s Judgement V (`SkillSkin_LU_RainThunder_G5`)

1. **Skill ID:** `3843`
2. **Nome original:** `SkillSkin_LU_RainThunder_G5`
3. **Nome apresentado no cliente:** Death’s Judgement V
4. **Descrição original:** Inflicts [%e1.SpellATK_Instant.FixDamage] water damage on a target within a [%First_Target_Valid_Distance]m radius and up to 6 enemies within 5m of the target. Deals additional damage when the target is an NPC. Multicast 3 times. After using you can use another individual skill. Stigma Skill  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Stun (reqLv=1)
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=873`)
13. **Motion time:** motion=LURainThunder (instant=False, speed=100); min=0.33333s / max=0.33333s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 176 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=875 delta=25 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x1; PvE=120%; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainB_1th (time=5000ms, prob=100%, alter=True, self=3)
23. **Efeitos visuais:** fire_fx=FC_LU_RainThunder.Skin.fire; hit_fx=FC_LU_RainThunder.Skin.hit; status_fx=sts_stun.stun.status; pre_fx=FC_LU_RainThunder.Skin.pre
24. **Animações e efeitos sonoros:** motion=LURainThunder; voice=N/A; sounds=Sounds/motion/m_LU_rainthunder_vox_01.ogg, Sounds/motion/m_LU_rainthunder_vox_02.ogg, Sounds/motion/m_LU_rainthunder_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3843"`); `skill_tree.xml` (`skillId="3843"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 176 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; chain_skill_prob: 100 -> removed; name: None -> LURainThunder; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 1; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3850] Illustrious Blessing (`LU_Cure_AD_G1`)

1. **Skill ID:** `3850`
2. **Nome original:** `LU_Cure_AD_G1`
3. **Nome apresentado no cliente:** Illustrious Blessing
4. **Descrição original:** Removes all debuffs from you and group members within a 20m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DispelDebuff.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=20m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `7000 ms` (`delay_id=860`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 360 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelDebuff(r1=0, r2=100, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Cure.G1.fire_N; hit_fx=FC_LU_Cure.G1.hit_N
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3850"`); `skill_tree.xml` (`skillId="3850"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuff conforme cliente 5.0 (cast=0ms, cd=7000ms, MP 360 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [3993] Fortissimo (`LU_ForteS_AD_G1`)

1. **Skill ID:** `3993`
2. **Nome original:** `LU_ForteS_AD_G1`
3. **Nome apresentado no cliente:** Fortissimo
4. **Descrição original:** Boosts the effectiveness of a skill once. You also have a high probability of evading 2 physical attacks or resisting 2 magic attacks.
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostContextSkill.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 69 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `60000 ms` (`delay_id=876`)
13. **Motion time:** motion=LUForte (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 252 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostContextSkill(r1=0, r2=1, r17=)
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_ForteS_AD_proc
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts
24. **Animações e efeitos sonoros:** motion=LUForte; voice=N/A; sounds=Sounds/motion/m_LU_forte_vox_01.ogg, Sounds/motion/m_LU_forte_vox_02.ogg, Sounds/motion/m_LU_forte_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="3993"`); `skill_tree.xml` (`skillId="3993"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostContextSkillEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostContextSkill conforme cliente 5.0 (cast=0ms, cd=60000ms, MP 252 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** cancel_rate: None -> 10; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 252; delta: None -> 1
30. **Correções realizadas:** cancel_rate: None -> 10; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 252; delta: None -> 1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4237] Remove Shock – Tornado (`SkillSkin_ALL_ShockReflect_G1`)

1. **Skill ID:** `4237`
2. **Nome original:** `SkillSkin_ALL_ShockReflect_G1`
3. **Nome apresentado no cliente:** Remove Shock – Tornado
4. **Descrição original:** Removes all Stun, Knockback, Stumble, Spin, and Aether's Hold conditions and increases [%e2.StatUp.StatName] by [%e2.StatUp.Value] for [%e2.StatUp.RemainTime]. Chain Skill Level 1
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Evade, e2=StatUp.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Lv 40 (LUMINES, race=ALL, auto=False, stigma=False)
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

### [4241] Blinding Vortex (`LU_SlashX_AD_G1`)

1. **Skill ID:** `4241`
2. **Nome original:** `LU_SlashX_AD_G1`
3. **Nome apresentado no cliente:** Blinding Vortex
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within 5m of them, and absorbs MP equal to [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage caused by this hit. Reduces the cooldown of Cosmic Acceleration and Proof of Knowledge by 5%%. (total 25%%) Multicast 5 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 1 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 295 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=841 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=5); penalty=LU_SlashX_AD_proc
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire_N; hit_fx=FC_LU_SlashX.G1.hit_N; ammo_fx=FC_LU_SlashX.G1.ammo_N; pre_fx=FC_LU_SlashX.G1.pre_N
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4241"`); `skill_tree.xml` (`skillId="4241"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 295 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4242] Molto Forte (`LU_ForteP_AD_G1`)

1. **Skill ID:** `4242`
2. **Nome original:** `LU_ForteP_AD_G1`
3. **Nome apresentado no cliente:** Molto Forte
4. **Descrição original:** Increases your [%e0.LU_ForteP_AD_proc.e1.StatUp.StatName] and that of nearby allies by [%e0.LU_ForteP_AD_proc.e1.StatUp.Value]%% and shortens the casting time of all skills by [%e0.LU_ForteP_AD_proc.e2.BoostSkillCastingTime.CastingBonus]%% for [%e0.LU_ForteP_AD_proc.e1.StatUp.RemainTime]. Boosts the effectiveness of your party members’ skills once for 20 seconds. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostContextSkill.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 45 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=20m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=879`)
13. **Motion time:** motion=LUForte (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 459 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostContextSkill(r1=0, r2=1, r17=)
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_ForteP_AD_proc
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts_N
24. **Animações e efeitos sonoros:** motion=LUForte; voice=N/A; sounds=Sounds/motion/m_LU_forte_vox_01.ogg, Sounds/motion/m_LU_forte_vox_02.ogg, Sounds/motion/m_LU_forte_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4242"`); `skill_tree.xml` (`skillId="4242"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostContextSkillEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostContextSkill conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 459 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Você está atordoado. Você não pode usar habilidades ou itens físicos. Você também não pode se mover ou atacar. -> Molto Forte; cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; delta: 0 -> 1
30. **Correções realizadas:** name_pt: Você está atordoado. Você não pode usar habilidades ou itens físicos. Você também não pode se mover ou atacar. -> Molto Forte; cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; delta: 0 -> 1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4266] La VIII (`LU_BlendB_G8`)

1. **Skill ID:** `4266`
2. **Nome original:** `LU_BlendB_G8`
3. **Nome apresentado no cliente:** La VIII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] earth damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName], [%e2.StatDown.StatName2], [%e2.StatDown.StatName3] and [%e2.StatDown.StatName4] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. La-La-La 2. La-La-Le / La-Le-La 3. La-La-Fa / La-Fa-La (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 70 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `500 ms` (`delay_id=842`)
13. **Motion time:** motion=LUblendB (instant=True, speed=100); min=0.26666s / max=0.26666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 151 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=290 delta=29 elem=Earth
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x2; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(Dodge:50, MagicalResist:50)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAB, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Earth, accMod=0, critMod=80; e2: noresist=False, elem=Earth, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendB.G1.fire; hit_fx=FC_LU_BlendB.G1.hit; status_fx=FC_LU_BlendB.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendB; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4266"`); `skill_tree.xml` (`skillId="4266"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=500ms, MP 151 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendB; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 2; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4267] Le VIII (`LU_BlendA_G8`)

1. **Skill ID:** `4267`
2. **Nome original:** `LU_BlendA_G8`
3. **Nome apresentado no cliente:** Le VIII
4. **Descrição original:** Deals [%e1.SpellATK_Instant.FixDamage] fire damage to a target within [%First_Target_Valid_Distance]m, and decreases [%e2.StatDown.StatName] by [%e2.StatDown.Value] for [%e2.StatDown.RemainTime]. This debuff cannot be removed. Deals additional damage when the target is an NPC.  Combo Skill 1. Le-Le-Le 2. Le-Le-La / Le-La-Le 3. Le-Le-Fa / Le-Fa-Le (Cooldown: 7 sec.)  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATK_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATK_Instant, e2=StatDown, e3=Blending.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`Debuff`)
7. **Nível e requisitos:** Lv 65 (LUMINES, race=ALL, auto=False, stigma=False), Lv 66 (LUMINES, race=ALL, auto=False, stigma=False), Lv 67 (LUMINES, race=ALL, auto=False, stigma=False), Lv 68 (LUMINES, race=ALL, auto=False, stigma=False), Lv 69 (LUMINES, race=ALL, auto=False, stigma=False), Lv 70 (LUMINES, race=ALL, auto=False, stigma=False), Lv 71 (LUMINES, race=ALL, auto=False, stigma=False), Lv 72 (LUMINES, race=ALL, auto=False, stigma=False), Lv 73 (LUMINES, race=ALL, auto=False, stigma=False), Lv 74 (LUMINES, race=ALL, auto=False, stigma=False), Lv 75 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10; DispelCat=DebuffPhy (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Target, Dist=5m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `300 ms` (`delay_id=841`)
13. **Motion time:** motion=LUblendA (instant=True, speed=100); min=0.4s / max=0.4s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 207 (+0/lv)
15. **Valores de dano ou cura:** e1 SpellATK_Instant: base=295 delta=30 elem=Fire
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvE=120%
17. **Buffs e debuffs aplicados:** e2 StatDown(MagicalHItAccuracy:70)
18. **Efeitos secundários:** e3 Blending(r1=1, r2=LU_AAA, r17=)
19. **Duração dos efeitos:** e2: 12000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-; e3: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Fire, accMod=0, critMod=80; e2: noresist=False, elem=Fire, accMod=200, critMod=100; e3: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_BlendA.G1.fire; hit_fx=FC_LU_BlendA.G1.hit; status_fx=FC_LU_BlendA.G1.sts
24. **Animações e efeitos sonoros:** motion=LUblendA; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4267"`); `skill_tree.xml` (`skillId="4267"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BlendingEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAttackInstantEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatdownEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATK_Instant, e2=StatDown, e3=Blending conforme cliente 5.0 (cast=0ms, cd=300ms, MP 207 (+0/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** pve_damage: None -> 120; name: None -> LUblendA; instant_skill: None -> true; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: suporte a pve_damage=120% em SkillTemplate/Effect/AttackUtil/StatFunctions; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4512] Illustrious Blessing (`LU_Cure_AD_G1_EVT`)

1. **Skill ID:** `4512`
2. **Nome original:** `LU_Cure_AD_G1_EVT`
3. **Nome apresentado no cliente:** Illustrious Blessing
4. **Descrição original:** Removes all debuffs from you and group members within a 20m radius. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=DispelDebuff.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`None`)
7. **Nível e requisitos:** Lv 66 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=20m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `7000 ms` (`delay_id=860`)
13. **Motion time:** motion=LUBuff2 (instant=False, speed=100); min=0.36s / max=0.36s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 360 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 DispelDebuff(r1=0, r2=100, r17=0)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Cure.G1.fire_N; hit_fx=FC_LU_Cure.G1.hit_N
24. **Animações e efeitos sonoros:** motion=LUBuff2; voice=N/A; sounds=vattack1
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4512"`); `skill_tree.xml` (`skillId="4512"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/DispelDebuffEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=DispelDebuff conforme cliente 5.0 (cast=0ms, cd=7000ms, MP 360 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
30. **Correções realizadas:** name: None -> LUBuff2; weapon: None -> DIMENSIONSWORD
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4522] Blinding Vortex (`LU_SlashX_AD_G1_EVT`)

1. **Skill ID:** `4522`
2. **Nome original:** `LU_SlashX_AD_G1_EVT`
3. **Nome apresentado no cliente:** Blinding Vortex
4. **Descrição original:** Deals [%e1.SpellATKDrain_Instant.FixDamage] water damage to a target within [%First_Target_Valid_Distance]m and up to 6 enemies within 5m of them, and absorbs MP equal to [%e1.SpellATKDrain_Instant.MPHeal]%% of the damage caused by this hit. Reduces the cooldown of Cosmic Acceleration and Proof of Knowledge by 5%%. (total 25%%) Multicast 5 times. After using you can use another individual skill.  Higher total enchantment levels also increase magic damage. (Fabled or higher equipment only, from level 50) Current magic damage: +[%e1.SpellATKDrain_Instant.EnchantAddDmg]
5. **Descrição técnica do comportamento:** `Magical/Attack` (`Active`), efeitos: e1=SpellATKDrain_Instant.
6. **Tipo de habilidade:** `Active` / `Magical` / `Attack` (slot=`None`)
7. **Nível e requisitos:** Lv 66 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=10
10. **Alvo e alcance:** FirstTarget=Target, Dist=15m (awr=False), Range=Area, Opt1=5m, MaxCount=6, Relation=Enemy, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `40000 ms` (`delay_id=850`)
13. **Motion time:** motion=LUSlashX (instant=False, speed=100); min=0.3s / max=0.5s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 295 (+1/lv)
15. **Valores de dano ou cura:** e1 SpellATKDrain_Instant: base=841 delta=0 elem=Water
16. **Multiplicadores e atributos envolvidos:** e1 EnchantAddDmg x4; PvP=80%
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=False, elem=Water, accMod=0, critMod=80
22. **Chains e habilidades relacionadas:** cat=LU_ChainC_1th (time=5000ms, prob=100%, alter=True, self=5); penalty=LU_SlashX_AD_proc
23. **Efeitos visuais:** fire_fx=FC_LU_SlashX.G1.fire_N; hit_fx=FC_LU_SlashX.G1.hit_N; ammo_fx=FC_LU_SlashX.G1.ammo_N; pre_fx=FC_LU_SlashX.G1.pre_N
24. **Animações e efeitos sonoros:** motion=LUSlashX; voice=N/A; sounds=vattack2
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4522"`); `skill_tree.xml` (`skillId="4522"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SpellAtkDrainInstantEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SpellATKDrain_Instant conforme cliente 5.0 (cast=0ms, cd=40000ms, MP 295 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
30. **Correções realizadas:** chain_skill_prob: 100 -> removed; name: None -> LUSlashX; weapon: None -> DIMENSIONSWORD; enchant_add_dmg: None -> 4; Java Core: fórmula oficial EnchantAddDmg (sinergia * multiplicador) em EnchantSynergyService/AttackUtil
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [4523] Molto Forte (`LU_ForteP_AD_G1_EVT`)

1. **Skill ID:** `4523`
2. **Nome original:** `LU_ForteP_AD_G1_EVT`
3. **Nome apresentado no cliente:** Molto Forte
4. **Descrição original:** Increases your [%e0.LU_ForteP_AD_proc.e1.StatUp.StatName] and that of nearby allies by [%e0.LU_ForteP_AD_proc.e1.StatUp.Value]%% and shortens the casting time of all skills by [%e0.LU_ForteP_AD_proc.e2.BoostSkillCastingTime.CastingBonus]%% for [%e0.LU_ForteP_AD_proc.e1.StatUp.RemainTime]. Boosts the effectiveness of your party members’ skills once for 20 seconds. Stigma Skill
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=BoostContextSkill.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`Buff`)
7. **Nível e requisitos:** Lv 66 (LUMINES, race=ALL, auto=False, stigma=False)
8. **Condições de utilização:** Armas: DIMENSIONSWORD
9. **Restrições:** CancelRate=20; DispelCat=Buff (reqLv=5)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=20m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `180000 ms` (`delay_id=879`)
13. **Motion time:** motion=LUForte (instant=False, speed=100); min=0.46666s / max=0.46666s / anim=2s (4 entradas arma/raça)
14. **Custo de MP, HP ou outros recursos:** MP 459 (+1/lv)
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 BoostContextSkill(r1=0, r2=1, r17=)
19. **Duração dos efeitos:** e1: 20000ms
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=Air, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** penalty=LU_ForteP_AD_proc
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts_N
24. **Animações e efeitos sonoros:** motion=LUForte; voice=N/A; sounds=Sounds/motion/m_LU_forte_vox_01.ogg, Sounds/motion/m_LU_forte_vox_02.ogg, Sounds/motion/m_LU_forte_vox_03.ogg
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="4523"`); `skill_tree.xml` (`skillId="4523"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostContextSkillEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=BoostContextSkill conforme cliente 5.0 (cast=0ms, cd=180000ms, MP 459 (+1/lv))
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Você está atordoado. Você não pode usar habilidades ou itens físicos. Você também não pode se mover ou atacar. -> Molto Forte; cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 459; delta: None -> 1
30. **Correções realizadas:** name_pt: Você está atordoado. Você não pode usar habilidades ou itens físicos. Você também não pode se mover ou atacar. -> Molto Forte; cancel_rate: None -> 20; name: None -> LUForte; weapon: None -> DIMENSIONSWORD; value: None -> 459; delta: None -> 1
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [8224] Aether's Hold (`OpenAerial`)

1. **Skill ID:** `8224`
2. **Nome original:** `OpenAerial`
3. **Nome apresentado no cliente:** Aether's Hold
4. **Descrição original:** Test
5. **Descrição técnica do comportamento:** `Physical/None` (`Active`), efeitos: e1=OpenAerial.
6. **Tipo de habilidade:** `Active` / `Physical` / `None` (slot=`debuff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3347 (effect1_reserved14)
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
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3428 (penalty_skill_succ)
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

### [9023] Forte Effect (`LU_ForteP_proc_G1`)

1. **Skill ID:** `9023`
2. **Nome original:** `LU_ForteP_proc_G1`
3. **Nome apresentado no cliente:** Forte Effect
4. **Descrição original:** Forte Effect
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup, e2=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3427 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=25m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9023`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(AttackDelay:10); e2 BoostSkillCastingTime(:10)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 120000ms; e2: 120000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9023"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup, e2=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 BoostSkillCastingTime: inverted sign fixed (-10 -> 10, now speeds casting!)
30. **Correções realizadas:** e2 BoostSkillCastingTime: inverted sign fixed (-10 -> 10, now speeds casting!)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9024] Forte Effect (`LU_ForteP_proc_G2`)

1. **Skill ID:** `9024`
2. **Nome original:** `LU_ForteP_proc_G2`
3. **Nome apresentado no cliente:** Forte Effect
4. **Descrição original:** Forte Effect
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup, e2=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3775 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=25m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9024`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(AttackDelay:12); e2 BoostSkillCastingTime(:12)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 120000ms; e2: 120000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9024"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup, e2=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** e2 BoostSkillCastingTime: inverted sign fixed (-12 -> 12, now speeds casting!)
30. **Correções realizadas:** e2 BoostSkillCastingTime: inverted sign fixed (-12 -> 12, now speeds casting!)
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9025] Reset Effect (`LU_Dash_skillreset`)

1. **Skill ID:** `9025`
2. **Nome original:** `LU_Dash_skillreset`
3. **Nome apresentado no cliente:** Reset Effect
4. **Descrição original:** Reset Effect
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SkillCooltimeReset.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3371 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9025`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SkillCooltimeReset(r1=Delay_ID, r2=861, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=0, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9025"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillCooltimeReset conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** delay_ids: None -> 861 862
30. **Correções realizadas:** delay_ids: None -> 861 862
31. **Resultado da validação:** VALIDADO (XSD + JUnit automatizado; validação runtime ao vivo no cliente pendente)

### [9097] Forte Additional Effect (`LU_ForteS_proc`)

1. **Skill ID:** `9097`
2. **Nome original:** `LU_ForteS_proc`
3. **Nome apresentado no cliente:** Forte Additional Effect
4. **Descrição original:** Forte Additional Effect
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysDodge, e2=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3426 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9097`)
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
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9097"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge, e2=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9178] Fortissimo Extra Effect (`LU_ForteS_AD_proc`)

1. **Skill ID:** `9178`
2. **Nome original:** `LU_ForteS_AD_proc`
3. **Nome apresentado no cliente:** Fortissimo Extra Effect
4. **Descrição original:** Fortissimo Extra Effect
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=AlwaysDodge, e2=AlwaysResist.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=3993 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9178`)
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
23. **Efeitos visuais:** Sem FX dedicado
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9178"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysDodgeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/AlwaysResistEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=AlwaysDodge, e2=AlwaysResist conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Definição XML e handlers Java compatíveis com os parâmetros auditados do cliente 5.0.
29. **Divergências identificadas:** Nenhuma divergência detectada nos parâmetros auditados.
30. **Correções realizadas:** Nenhuma alteração necessária.
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9250] Molto Forte Effect (`LU_ForteP_AD_proc`)

1. **Skill ID:** `9250`
2. **Nome original:** `LU_ForteP_AD_proc`
3. **Nome apresentado no cliente:** Molto Forte Effect
4. **Descrição original:** Molto Forte Effect
5. **Descrição técnica do comportamento:** `Magical/Buff` (`Active`), efeitos: e1=Statup, e2=BoostSkillCastingTime.
6. **Tipo de habilidade:** `Active` / `Magical` / `Buff` (slot=`buff`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4242 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** DispelCat=Buff (reqLv=0)
10. **Alvo e alcance:** FirstTarget=Me, Dist=1m (awr=False), Range=Party, Opt1=25m, MaxCount=6, Relation=MyParty, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9250`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** e1 Statup(AttackDelay:15); e2 BoostSkillCastingTime(:15)
18. **Efeitos secundários:** Nenhum
19. **Duração dos efeitos:** e1: 120000ms; e2: 120000ms
20. **Probabilidades de ativação:** e2: pre=e1 (100%) cond=- prob=-
21. **Resistências e condições de resistência:** e1: noresist=True, elem=None, accMod=0, critMod=100; e2: noresist=False, elem=None, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** fire_fx=FC_LU_Forte.G1.fire; hit_fx=FC_LU_Forte.G1.hit; status_fx=FC_LU_Forte.G1.sts_N
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9250"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/BoostSkillCastingTimeEffect.java`, `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/StatupEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=Statup, e2=BoostSkillCastingTime conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** name_pt: Seu Tempo de conjuração de habilidade é aumentado e sua velocidade de ataque diminuiu. -> Molto Forte Effect
30. **Correções realizadas:** name_pt: Seu Tempo de conjuração de habilidade é aumentado e sua velocidade de ataque diminuiu. -> Molto Forte Effect
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)

### [9253] Blinding Vortex Bonus Effect (`LU_SlashX_AD_proc`)

1. **Skill ID:** `9253`
2. **Nome original:** `LU_SlashX_AD_proc`
3. **Nome apresentado no cliente:** Blinding Vortex Bonus Effect
4. **Descrição original:** Blinding Vortex Bonus Effect
5. **Descrição técnica do comportamento:** `Magical/Heal` (`Active`), efeitos: e1=SkillCooltimeReset.
6. **Tipo de habilidade:** `Active` / `Magical` / `Heal` (slot=`None`)
7. **Nível e requisitos:** Subskill/Proc referenciada por skill_id=4241 (penalty_skill_succ)
8. **Condições de utilização:** Nenhuma condição especial além de alcance/alvo
9. **Restrições:** Padrão de combate
10. **Alvo e alcance:** FirstTarget=Target, Dist=1m (awr=False), Range=OnlyOne, Opt1=0m, MaxCount=1, Relation=Friend, Species=All
11. **Cast time:** `0 ms`
12. **Cooldown:** `0 ms` (`delay_id=9253`)
13. **Motion time:** motion=Nenhum (instant=False, speed=100); instantâneo
14. **Custo de MP, HP ou outros recursos:** Sem custo
15. **Valores de dano ou cura:** N/A
16. **Multiplicadores e atributos envolvidos:** Padrão físico/mágico (AttackUtil/StatFunctions)
17. **Buffs e debuffs aplicados:** Nenhum
18. **Efeitos secundários:** e1 SkillCooltimeReset(r1=Delay_ID, r2=858, r17=)
19. **Duração dos efeitos:** Instantâneo / Passivo
20. **Probabilidades de ativação:** 100% (padrão)
21. **Resistências e condições de resistência:** e1: noresist=True, elem=0, accMod=0, critMod=100
22. **Chains e habilidades relacionadas:** Nenhuma
23. **Efeitos visuais:** hit_fx=skill_healing.healing.hit_ranger; interval_hit_fx=skill_healing.healing.hit_ranger
24. **Animações e efeitos sonoros:** motion=Nenhum; voice=N/A; sounds=N/A
25. **Implementação XML correspondente:** `Código Fonte - Emulador/game-server-gameforge/data/static_data/skills/skill_templates.xml` (`skill_id="9253"`)
26. **Implementação Java correspondente:** `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/SkillCooltimeResetEffect.java`
27. **Comportamento esperado no cliente oficial:** Executar e1=SkillCooltimeReset conforme cliente 5.0 (cast=0ms, cd=0ms, Sem custo)
28. **Comportamento encontrado no Gameforge:** Divergências encontradas na auditoria antes da correção (ver item 29).
29. **Divergências identificadas:** delay_ids: None -> 858 859
30. **Correções realizadas:** delay_ids: None -> 858 859
31. **Resultado da validação:** VALIDADO ESTÁTICO (XSD + auditoria campo-a-campo; runtime ao vivo pendente)
