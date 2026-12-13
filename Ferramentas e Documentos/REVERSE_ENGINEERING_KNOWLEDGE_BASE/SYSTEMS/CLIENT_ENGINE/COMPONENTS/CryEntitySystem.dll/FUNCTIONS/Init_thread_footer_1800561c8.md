# _Init_thread_footer

- Endereço: `1800561c8`
- Assinatura decompilada: `undefined _Init_thread_footer(int * param_1)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `FUN_180034360`
- Caller: `FUN_180046a00`
- Caller: `FUN_180014370`
- Caller: `FUN_180036a00`
- Caller: `FUN_180052ad0`
- Caller: `FUN_180032200`
- Caller: `FUN_180008720`
- Caller: `FUN_18000f7b0`
- Caller: `FUN_18000f190`
- Caller: `FUN_180012fe0`
- Caller: `FUN_180002c20`
- Caller: `FUN_18000b3a0`
- Caller: `FUN_18001d6c0`
- Caller: `FUN_180043a80`
- Caller: `FUN_180045890`
- Caller: `FUN_180036720`
- Caller: `FUN_18002f070`
- Caller: `FUN_180008510`
- Caller: `FUN_180051720`
- Caller: `FUN_1800043c0`
- Callee: `LeaveCriticalSection`
- Callee: `EnterCriticalSection`
- Callee: `_Init_thread_notify`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_footer
   
   Library: Visual Studio 2017 Release */

void _Init_thread_footer(int *param_1)

{
  ulonglong uVar1;
  
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_180075080);
  uVar1 = (ulonglong)_tls_index;
  DAT_18006dc84 = DAT_18006dc84 + 1;
  *param_1 = DAT_18006dc84;
  *(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + uVar1 * 8) + 4) = DAT_18006dc84;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_180075080);
  _Init_thread_notify();
  return;
}


```
