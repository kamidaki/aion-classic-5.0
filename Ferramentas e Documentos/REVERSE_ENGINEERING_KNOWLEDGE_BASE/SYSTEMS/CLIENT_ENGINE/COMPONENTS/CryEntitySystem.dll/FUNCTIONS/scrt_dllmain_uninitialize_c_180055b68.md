# __scrt_dllmain_uninitialize_c

- Endereço: `180055b68`
- Assinatura decompilada: `undefined __scrt_dllmain_uninitialize_c(void)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `FUN_180056588`
- Callee: `_execute_onexit_table`
- Callee: `__scrt_is_ucrt_dll_in_use`
- Callee: `FUN_180056f40`
- Callee: `_cexit`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_dllmain_uninitialize_c
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_uninitialize_c(void)

{
  bool bVar1;
  undefined7 extraout_var;
  undefined8 uVar2;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if ((int)CONCAT71(extraout_var,bVar1) != 0) {
    _execute_onexit_table(&DAT_180075050);
    return;
  }
  uVar2 = FUN_180056f40();
  if ((int)uVar2 == 0) {
    _cexit();
  }
  return;
}


```
