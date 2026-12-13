# _Init_thread_footer

- Endereço: `180022438`
- Assinatura decompilada: `undefined _Init_thread_footer(int * param_1)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180009010`
- Callee: `EnterCriticalSection`
- Callee: `_Init_thread_notify`
- Callee: `LeaveCriticalSection`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_footer
   
   Library: Visual Studio 2017 Release */

void _Init_thread_footer(int *param_1)

{
  ulonglong uVar1;
  
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
  uVar1 = (ulonglong)_tls_index;
  DAT_18002d080 = DAT_18002d080 + 1;
  *param_1 = DAT_18002d080;
  *(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + uVar1 * 8) + 4) = DAT_18002d080;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
  _Init_thread_notify();
  return;
}


```
