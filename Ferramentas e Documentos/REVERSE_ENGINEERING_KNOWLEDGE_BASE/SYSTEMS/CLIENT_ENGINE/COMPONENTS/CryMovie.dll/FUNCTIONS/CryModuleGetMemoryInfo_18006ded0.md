# CryModuleGetMemoryInfo

- Endereço: `18006ded0`
- Assinatura decompilada: `undefined CryModuleGetMemoryInfo(undefined8 * param_1)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Nenhum caller listado.
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

void CryModuleGetMemoryInfo(undefined8 *param_1)

{
                    /* 0x6ded0  2  CryModuleGetMemoryInfo */
  *param_1 = DAT_1800be000;
  param_1[1] = DAT_1800be008;
  *(undefined4 *)(param_1 + 2) = DAT_1800be010;
  return;
}


```
