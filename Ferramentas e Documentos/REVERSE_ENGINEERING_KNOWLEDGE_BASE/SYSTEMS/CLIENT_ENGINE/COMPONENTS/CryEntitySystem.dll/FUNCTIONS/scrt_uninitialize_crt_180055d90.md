# __scrt_uninitialize_crt

- Endereço: `180055d90`
- Assinatura decompilada: `undefined1 __scrt_uninitialize_crt(undefined8 param_1, char param_2)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `FUN_180056588`
- Callee: `FUN_180056f38`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined8 param_1,char param_2)

{
  if ((DAT_180075048 == '\0') || (param_2 == '\0')) {
    FUN_180056f38();
    FUN_180056f38();
  }
  return 1;
}


```
