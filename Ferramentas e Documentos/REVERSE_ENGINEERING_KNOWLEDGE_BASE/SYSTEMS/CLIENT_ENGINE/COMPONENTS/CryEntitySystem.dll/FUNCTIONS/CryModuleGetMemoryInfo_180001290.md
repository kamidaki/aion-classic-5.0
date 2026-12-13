# CryModuleGetMemoryInfo

- Endereço: `180001290`
- Assinatura decompilada: `undefined CryModuleGetMemoryInfo(undefined8 * param_1)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Nenhum caller listado.
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

void CryModuleGetMemoryInfo(undefined8 *param_1)

{
                    /* 0x1290  2  CryModuleGetMemoryInfo */
  *param_1 = DAT_18006d000;
  param_1[1] = DAT_18006d008;
  *(undefined4 *)(param_1 + 2) = DAT_18006d010;
  return;
}


```
