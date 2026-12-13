# _guard_dispatch_icall

- Endereço: `1800a0410`
- Assinatura decompilada: `undefined _guard_dispatch_icall(void)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `FUN_18009f884`
- Caller: `FUN_1800a0114`
- Caller: `FUN_1800a0150`
- Caller: `dllmain_dispatch`
- Caller: `__scrt_dllmain_exception_filter`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: This is an inlined function */

void _guard_dispatch_icall(void)

{
  code *UNRECOVERED_JUMPTABLE;
  
                    /* WARNING: Could not recover jumptable at 0x0001800a0410. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*UNRECOVERED_JUMPTABLE)();
  return;
}


```
