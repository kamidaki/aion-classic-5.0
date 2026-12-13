# __scrt_dllmain_exception_filter

- Endereço: `180129470`
- Assinatura decompilada: `undefined __scrt_dllmain_exception_filter()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_18012b4fd`
- Callee: `_guard_dispatch_icall`
- Callee: `__scrt_is_ucrt_dll_in_use`
- Callee: `_seh_filter_dll`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_dllmain_exception_filter
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_exception_filter
               (undefined8 param_1,int param_2,undefined8 param_3,undefined8 param_4,
               undefined4 param_5,undefined8 param_6)

{
  int iVar1;
  
  iVar1 = __scrt_is_ucrt_dll_in_use();
  if ((iVar1 == 0) && (param_2 == 1)) {
    (*(code *)PTR__guard_dispatch_icall_18012d270)(param_1,0,param_3);
  }
  _seh_filter_dll(param_5,param_6);
  return;
}


```
