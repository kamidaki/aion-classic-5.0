# CryModuleGetMemoryInfo

- Endereço: `180128b10`
- Assinatura decompilada: `undefined CryModuleGetMemoryInfo()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Nenhum caller listado.
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

void CryModuleGetMemoryInfo(undefined8 *param_1)

{
                    /* 0x128b10  2  CryModuleGetMemoryInfo */
  *param_1 = DAT_18013e750;
  param_1[1] = DAT_18013e758;
  *(undefined4 *)(param_1 + 2) = DAT_18013e760;
  return;
}


```
