# _Init_thread_header

- Endereço: `1801290e0`
- Assinatura decompilada: `undefined _Init_thread_header()`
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
- Callee: `_Init_thread_wait`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_header
   
   Library: Visual Studio 2017 Release */

void _Init_thread_header(int *param_1)

{
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  do {
    if (*param_1 == 0) {
      *param_1 = -1;
LAB_180129134:
                    /* WARNING: Could not recover jumptable at 0x000180129140. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
      return;
    }
    if (*param_1 != -1) {
      *(undefined4 *)
       (*(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)_tls_index * 8) + 4) =
           DAT_18013e7b0;
      goto LAB_180129134;
    }
    _Init_thread_wait(100);
  } while( true );
}


```
