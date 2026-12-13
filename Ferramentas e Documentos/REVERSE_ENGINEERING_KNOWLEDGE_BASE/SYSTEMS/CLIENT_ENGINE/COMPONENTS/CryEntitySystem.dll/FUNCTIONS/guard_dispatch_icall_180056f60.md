# _guard_dispatch_icall

- Endereço: `180056f60`
- Assinatura decompilada: `undefined _guard_dispatch_icall(void)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `FUN_180056cfc`
- Caller: `FUN_180056d38`
- Caller: `FUN_180056034`
- Caller: `FUN_18005646c`
- Caller: `dllmain_dispatch`
- Caller: `FUN_180055e64`
- Caller: `__scrt_dllmain_exception_filter`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: This is an inlined function */

void _guard_dispatch_icall(void)

{
  code *UNRECOVERED_JUMPTABLE;
  
                    /* WARNING: Could not recover jumptable at 0x000180056f60. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*UNRECOVERED_JUMPTABLE)();
  return;
}


```
