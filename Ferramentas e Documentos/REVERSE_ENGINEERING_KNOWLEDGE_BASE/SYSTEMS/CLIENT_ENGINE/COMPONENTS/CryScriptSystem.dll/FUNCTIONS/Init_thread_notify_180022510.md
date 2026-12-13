# _Init_thread_notify

- Endereço: `180022510`
- Assinatura decompilada: `undefined _Init_thread_notify(void)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `_Init_thread_abort`
- Caller: `_Init_thread_footer`
- Callee: `SetEvent`

## Pseudocódigo do Ghidra

```c

/* WARNING: Switch with 1 destination removed at 0x000180022541 */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    _Init_thread_notify
   
   Library: Visual Studio 2017 Release */

void _Init_thread_notify(void)

{
  byte bVar1;
  
  if (DAT_18002d3b0 != (HANDLE)0x0) {
    SetEvent(DAT_18002d3b0);
                    /* WARNING: Could not recover jumptable at 0x000180022559. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    ResetEvent(DAT_18002d3b0);
    return;
  }
  bVar1 = (byte)DAT_18002d0a0 & 0x3f;
                    /* WARNING: Could not recover jumptable at 0x000180023260. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*(code *)((DAT_18002d0a0 ^ _DAT_18002d3c0) >> bVar1 |
            (DAT_18002d0a0 ^ _DAT_18002d3c0) << 0x40 - bVar1))(&DAT_18002d3a8);
  return;
}


```
