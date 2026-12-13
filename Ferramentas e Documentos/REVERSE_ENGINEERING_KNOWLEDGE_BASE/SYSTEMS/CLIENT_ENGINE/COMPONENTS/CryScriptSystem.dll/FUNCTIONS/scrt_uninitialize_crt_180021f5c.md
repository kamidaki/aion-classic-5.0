# __scrt_uninitialize_crt

- Endereço: `180021f5c`
- Assinatura decompilada: `undefined1 __scrt_uninitialize_crt(undefined8 param_1, char param_2)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180022754`
- Callee: `FUN_180023240`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined8 param_1,char param_2)

{
  if ((DAT_18002d348 == '\0') || (param_2 == '\0')) {
    FUN_180023240();
    FUN_180023240();
  }
  return 1;
}


```
