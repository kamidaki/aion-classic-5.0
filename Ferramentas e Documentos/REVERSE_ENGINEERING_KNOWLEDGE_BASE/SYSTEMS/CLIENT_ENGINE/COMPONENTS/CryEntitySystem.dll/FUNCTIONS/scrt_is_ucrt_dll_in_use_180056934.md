# __scrt_is_ucrt_dll_in_use

- Endereço: `180056934`
- Assinatura decompilada: `bool __scrt_is_ucrt_dll_in_use(void)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `__scrt_acquire_startup_lock`
- Caller: `__scrt_dllmain_after_initialize_c`
- Caller: `__scrt_dllmain_uninitialize_c`
- Caller: `__scrt_release_startup_lock`
- Caller: `__scrt_dllmain_exception_filter`
- Caller: `FUN_180055bf8`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_is_ucrt_dll_in_use
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

bool __scrt_is_ucrt_dll_in_use(void)

{
  return DAT_18006dcc0 != 0;
}


```
