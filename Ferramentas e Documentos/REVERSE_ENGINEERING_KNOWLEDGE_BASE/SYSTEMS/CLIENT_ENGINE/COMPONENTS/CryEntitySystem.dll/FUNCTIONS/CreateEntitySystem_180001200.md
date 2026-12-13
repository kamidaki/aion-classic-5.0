# CreateEntitySystem

- Endereço: `180001200`
- Assinatura decompilada: `longlong * CreateEntitySystem(longlong * param_1)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `FUN_180043e70`
- Callee: `FUN_180044e50`

## Pseudocódigo do Ghidra

```c

longlong * CreateEntitySystem(longlong *param_1)

{
  undefined8 *puVar1;
  longlong *plVar2;
  undefined8 uVar3;
  
                    /* 0x1200  1  CreateEntitySystem */
  DAT_18006d000 = DAT_18006d000 + 0x2d8;
  DAT_18006d010 = DAT_18006d010 + 1;
  DAT_18006e370 = param_1;
  puVar1 = (undefined8 *)(*DAT_18006d020)(0x2d8);
  if (puVar1 == (undefined8 *)0x0) {
    plVar2 = (longlong *)0x0;
  }
  else {
    plVar2 = FUN_180043e70(puVar1,param_1);
  }
  uVar3 = FUN_180044e50((longlong)plVar2,param_1);
  if ((char)uVar3 == '\0') {
    (**(code **)(*plVar2 + 0xc0))(plVar2);
    return (longlong *)0x0;
  }
  return plVar2;
}


```
