# _guard_dispatch_icall

- Endereço: `18012b4b0`
- Assinatura decompilada: `undefined _guard_dispatch_icall()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_180129a08`
- Caller: `dllmain_dispatch`
- Caller: `FUN_180128eec`
- Caller: `FUN_18012b2ec`
- Caller: `FUN_180128d10`
- Caller: `__scrt_dllmain_exception_filter`
- Caller: `FUN_18012b2b0`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: This is an inlined function */

void _guard_dispatch_icall(void)

{
  code *UNRECOVERED_JUMPTABLE;
  
                    /* WARNING: Could not recover jumptable at 0x00018012b4b0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*UNRECOVERED_JUMPTABLE)();
  return;
}


```
