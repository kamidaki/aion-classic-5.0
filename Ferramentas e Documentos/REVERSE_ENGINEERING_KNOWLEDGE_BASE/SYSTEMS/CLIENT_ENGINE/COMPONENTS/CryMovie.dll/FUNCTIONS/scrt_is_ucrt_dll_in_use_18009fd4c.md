# __scrt_is_ucrt_dll_in_use

- Endereço: `18009fd4c`
- Assinatura decompilada: `bool __scrt_is_ucrt_dll_in_use(void)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `__scrt_release_startup_lock`
- Caller: `__scrt_dllmain_uninitialize_c`
- Caller: `FUN_18009f528`
- Caller: `__scrt_dllmain_after_initialize_c`
- Caller: `__scrt_acquire_startup_lock`
- Caller: `__scrt_dllmain_exception_filter`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_is_ucrt_dll_in_use
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

bool __scrt_is_ucrt_dll_in_use(void)

{
  return DAT_1800c0d90 != 0;
}


```
