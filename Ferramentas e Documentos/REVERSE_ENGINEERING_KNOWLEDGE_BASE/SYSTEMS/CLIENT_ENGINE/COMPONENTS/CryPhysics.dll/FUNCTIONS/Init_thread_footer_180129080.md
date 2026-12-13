# _Init_thread_footer

- Endereço: `180129080`
- Assinatura decompilada: `undefined _Init_thread_footer()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_180023b90`
- Caller: `FUN_18007f740`
- Caller: `FUN_180088710`
- Caller: `FUN_1800d28f0`
- Caller: `FUN_180047b20`
- Caller: `FUN_180042740`
- Caller: `FUN_1800439f0`
- Caller: `FUN_1800d50d0`
- Caller: `FUN_180071a00`
- Caller: `FUN_18006de60`
- Caller: `FUN_180041ba0`
- Caller: `FUN_180076680`
- Caller: `FUN_180033aa0`
- Caller: `FUN_18006a010`
- Caller: `FUN_180048b70`
- Caller: `FUN_1800405e0`
- Caller: `FUN_18011f560`
- Caller: `FUN_18000b420`
- Caller: `FUN_180023d40`
- Caller: `FUN_1800518c0`
- Callee: `EnterCriticalSection`
- Callee: `LeaveCriticalSection`
- Callee: `_Init_thread_notify`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_footer
   
   Library: Visual Studio 2017 Release */

void _Init_thread_footer(int *param_1)

{
  ulonglong uVar1;
  
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  uVar1 = (ulonglong)_tls_index;
  DAT_18013e7b0 = DAT_18013e7b0 + 1;
  *param_1 = DAT_18013e7b0;
  *(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + uVar1 * 8) + 4) = DAT_18013e7b0;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  _Init_thread_notify();
  return;
}


```
