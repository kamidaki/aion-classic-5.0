# __scrt_initialize_crt

- Endereço: `180021d78`
- Assinatura decompilada: `undefined8 __scrt_initialize_crt(int param_1)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180022638`
- Callee: `__isa_available_init`
- Callee: `FUN_180023234`
- Callee: `FUN_180023240`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_initialize_crt
   
   Library: Visual Studio 2017 Release */

longlong __scrt_initialize_crt(int param_1)

{
  char cVar1;
  uint7 extraout_var;
  uint7 uVar2;
  undefined7 extraout_var_00;
  uint7 extraout_var_01;
  
  if (param_1 == 0) {
    DAT_18002d348 = 1;
  }
  __isa_available_init();
  cVar1 = FUN_180023234();
  uVar2 = extraout_var;
  if (cVar1 != '\0') {
    cVar1 = FUN_180023234();
    if (cVar1 != '\0') {
      return CONCAT71(extraout_var_00,1);
    }
    FUN_180023240();
    uVar2 = extraout_var_01;
  }
  return (ulonglong)uVar2 << 8;
}


```
