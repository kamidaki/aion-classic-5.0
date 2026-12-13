# __scrt_dllmain_uninitialize_c

- Endereço: `180021d34`
- Assinatura decompilada: `undefined __scrt_dllmain_uninitialize_c(void)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_180022754`
- Callee: `__scrt_is_ucrt_dll_in_use`
- Callee: `FUN_180023248`
- Callee: `_execute_onexit_table`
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
    _execute_onexit_table(&DAT_18002d350);
    return;
  }
  uVar2 = FUN_180023248();
  if ((int)uVar2 == 0) {
    _cexit();
  }
  return;
}


```
