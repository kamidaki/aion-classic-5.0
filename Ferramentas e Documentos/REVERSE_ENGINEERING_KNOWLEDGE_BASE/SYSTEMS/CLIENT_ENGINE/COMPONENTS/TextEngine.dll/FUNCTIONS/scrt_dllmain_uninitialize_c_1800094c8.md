# __scrt_dllmain_uninitialize_c

- Endereço: `1800094c8`
- Assinatura decompilada: `undefined __scrt_dllmain_uninitialize_c(void)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `thunk_FUN_18000aad8`
- Callee: `_cexit`
- Callee: `_execute_onexit_table`
- Callee: `__scrt_is_ucrt_dll_in_use`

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
    _execute_onexit_table(&DAT_1800121d8);
    return;
  }
  uVar2 = thunk_FUN_18000aad8();
  if ((int)uVar2 == 0) {
    _cexit();
  }
  return;
}


```
