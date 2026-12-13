# __scrt_is_ucrt_dll_in_use

- Endereço: `180022b00`
- Assinatura decompilada: `bool __scrt_is_ucrt_dll_in_use(void)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180021dc4`
- Caller: `__scrt_dllmain_after_initialize_c`
- Caller: `__scrt_release_startup_lock`
- Caller: `__scrt_dllmain_uninitialize_c`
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
  return DAT_18002d0b0 != 0;
}


```
