# _guard_dispatch_icall

- Endereço: `180023260`
- Assinatura decompilada: `undefined _guard_dispatch_icall(void)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180022638`
- Caller: `FUN_1800220d4`
- Caller: `FUN_180022f04`
- Caller: `FUN_1800222a4`
- Caller: `dllmain_dispatch`
- Caller: `__scrt_dllmain_exception_filter`
- Caller: `FUN_180022ec8`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: This is an inlined function */

void _guard_dispatch_icall(void)

{
  code *UNRECOVERED_JUMPTABLE;
  
                    /* WARNING: Could not recover jumptable at 0x000180023260. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*UNRECOVERED_JUMPTABLE)();
  return;
}


```
