# __scrt_is_ucrt_dll_in_use

- Endereço: `180129fb8`
- Assinatura decompilada: `undefined __scrt_is_ucrt_dll_in_use()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `__scrt_release_startup_lock`
- Caller: `__scrt_dllmain_after_initialize_c`
- Caller: `__scrt_dllmain_uninitialize_c`
- Caller: `FUN_180129560`
- Caller: `__scrt_dllmain_exception_filter`
- Caller: `__scrt_acquire_startup_lock`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_is_ucrt_dll_in_use
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

bool __scrt_is_ucrt_dll_in_use(void)

{
  return DAT_18013e7f0 != 0;
}


```
