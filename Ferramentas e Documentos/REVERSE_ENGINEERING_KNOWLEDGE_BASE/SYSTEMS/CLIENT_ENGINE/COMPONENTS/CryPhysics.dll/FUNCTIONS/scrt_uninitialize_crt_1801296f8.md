# __scrt_uninitialize_crt

- Endereço: `1801296f8`
- Assinatura decompilada: `undefined __scrt_uninitialize_crt()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_180129b24`
- Callee: `FUN_18012b494`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined1 param_1,char param_2)

{
  if ((DAT_18034d690 == '\0') || (param_2 == '\0')) {
    FUN_18012b494(param_1);
    FUN_18012b494(param_1);
  }
  return 1;
}


```
