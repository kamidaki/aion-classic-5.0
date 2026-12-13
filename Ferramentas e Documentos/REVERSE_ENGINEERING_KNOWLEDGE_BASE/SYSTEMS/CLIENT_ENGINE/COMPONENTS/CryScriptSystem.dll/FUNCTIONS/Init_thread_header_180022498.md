# _Init_thread_header

- Endereço: `180022498`
- Assinatura decompilada: `undefined _Init_thread_header(int * param_1)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180009010`
- Callee: `_Init_thread_wait`
- Callee: `EnterCriticalSection`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_header
   
   Library: Visual Studio 2017 Release */

void _Init_thread_header(int *param_1)

{
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
  do {
    if (*param_1 == 0) {
      *param_1 = -1;
LAB_1800224ec:
                    /* WARNING: Could not recover jumptable at 0x0001800224f8. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
      return;
    }
    if (*param_1 != -1) {
      *(undefined4 *)
       (*(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)_tls_index * 8) + 4) =
           DAT_18002d080;
      goto LAB_1800224ec;
    }
    _Init_thread_wait(100);
  } while( true );
}


```
