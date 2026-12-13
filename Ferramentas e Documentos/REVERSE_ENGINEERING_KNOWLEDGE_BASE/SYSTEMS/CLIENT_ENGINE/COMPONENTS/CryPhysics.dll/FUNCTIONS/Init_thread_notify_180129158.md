# _Init_thread_notify

- Endereço: `180129158`
- Assinatura decompilada: `undefined _Init_thread_notify()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `_Init_thread_abort`
- Caller: `_Init_thread_footer`
- Callee: `SetEvent`

## Pseudocódigo do Ghidra

```c

/* WARNING: Switch with 1 destination removed at 0x000180129189 */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    _Init_thread_notify
   
   Library: Visual Studio 2017 Release */

void _Init_thread_notify(void)

{
  byte bVar1;
  
  if (DAT_18034d660 != (HANDLE)0x0) {
    SetEvent(DAT_18034d660);
                    /* WARNING: Could not recover jumptable at 0x0001801291a1. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    ResetEvent(DAT_18034d660);
    return;
  }
  bVar1 = (byte)DAT_18013e7e8 & 0x3f;
                    /* WARNING: Could not recover jumptable at 0x00018012b4b0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*(code *)((DAT_18013e7e8 ^ _DAT_18034d670) >> bVar1 |
            (DAT_18013e7e8 ^ _DAT_18034d670) << 0x40 - bVar1))(&DAT_18034d658);
  return;
}


```
