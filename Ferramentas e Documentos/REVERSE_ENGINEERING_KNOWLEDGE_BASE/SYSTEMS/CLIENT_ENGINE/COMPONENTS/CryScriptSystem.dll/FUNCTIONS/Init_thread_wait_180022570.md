# _Init_thread_wait

- Endereço: `180022570`
- Assinatura decompilada: `undefined _Init_thread_wait(DWORD param_1)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `_Init_thread_header`
- Callee: `WaitForSingleObjectEx`
- Callee: `LeaveCriticalSection`

## Pseudocódigo do Ghidra

```c

/* WARNING: Switch with 1 destination removed at 0x0001800225ae */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    _Init_thread_wait
   
   Library: Visual Studio 2017 Release */

void _Init_thread_wait(DWORD param_1)

{
  byte bVar1;
  
  if (DAT_18002d3b0 != (HANDLE)0x0) {
    LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
    WaitForSingleObjectEx(DAT_18002d3b0,param_1,0);
                    /* WARNING: Could not recover jumptable at 0x0001800225e0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
    return;
  }
  bVar1 = (byte)DAT_18002d0a0 & 0x3f;
                    /* WARNING: Could not recover jumptable at 0x000180023260. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*(code *)((DAT_18002d0a0 ^ _DAT_18002d3b8) >> bVar1 |
            (DAT_18002d0a0 ^ _DAT_18002d3b8) << 0x40 - bVar1))
            (&DAT_18002d3a8,&DAT_18002d380,param_1);
  return;
}


```
