# __scrt_uninitialize_crt

- Endereço: `18009f6c0`
- Assinatura decompilada: `undefined1 __scrt_uninitialize_crt(undefined8 param_1, char param_2)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `FUN_18009f9a0`
- Callee: `FUN_1800a03e8`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined8 param_1,char param_2)

{
  if ((DAT_1800c2248 == '\0') || (param_2 == '\0')) {
    FUN_1800a03e8();
    FUN_1800a03e8();
  }
  return 1;
}


```
