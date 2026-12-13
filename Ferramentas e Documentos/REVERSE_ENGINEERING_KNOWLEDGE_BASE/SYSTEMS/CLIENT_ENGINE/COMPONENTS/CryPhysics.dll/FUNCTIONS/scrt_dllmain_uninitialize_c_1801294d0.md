# __scrt_dllmain_uninitialize_c

- Endereço: `1801294d0`
- Assinatura decompilada: `undefined __scrt_dllmain_uninitialize_c()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_180129b24`
- Callee: `__scrt_is_ucrt_dll_in_use`
- Callee: `FUN_18012b49c`
- Callee: `_execute_onexit_table`
- Callee: `_cexit`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_dllmain_uninitialize_c
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_uninitialize_c(void)

{
  int iVar1;
  
  iVar1 = __scrt_is_ucrt_dll_in_use();
  if (iVar1 != 0) {
    _execute_onexit_table(&DAT_18034d698);
    return;
  }
  iVar1 = FUN_18012b49c();
  if (iVar1 == 0) {
    _cexit();
  }
  return;
}


```
