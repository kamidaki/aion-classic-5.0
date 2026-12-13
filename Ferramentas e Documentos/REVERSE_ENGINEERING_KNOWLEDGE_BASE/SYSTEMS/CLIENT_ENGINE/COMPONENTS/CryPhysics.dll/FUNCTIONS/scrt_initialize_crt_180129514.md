# __scrt_initialize_crt

- Endereço: `180129514`
- Assinatura decompilada: `undefined __scrt_initialize_crt()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_180129a08`
- Callee: `FUN_18012b494`
- Callee: `FUN_18012b488`
- Callee: `__isa_available_init`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_initialize_crt
   
   Library: Visual Studio 2017 Release */

undefined8 __scrt_initialize_crt(int param_1)

{
  char cVar1;
  
  if (param_1 == 0) {
    DAT_18034d690 = 1;
  }
  __isa_available_init();
  cVar1 = FUN_18012b488();
  if (cVar1 != '\0') {
    cVar1 = FUN_18012b488();
    if (cVar1 != '\0') {
      return 1;
    }
    FUN_18012b494(0);
  }
  return 0;
}


```
