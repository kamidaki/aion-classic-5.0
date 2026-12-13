# __scrt_dllmain_exception_filter

- Endereço: `180021cd4`
- Assinatura decompilada: `undefined __scrt_dllmain_exception_filter(undefined8 param_1, int param_2, undefined8 param_3, undefined * param_4, undefined4 param_5, undefined8 param_6)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `FUN_1800233c5`
- Callee: `__scrt_is_ucrt_dll_in_use`
- Callee: `_guard_dispatch_icall`
- Callee: `_seh_filter_dll`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_dllmain_exception_filter
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_exception_filter
               (undefined8 param_1,int param_2,undefined8 param_3,undefined *param_4,
               undefined4 param_5,undefined8 param_6)

{
  bool bVar1;
  undefined7 extraout_var;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if (((int)CONCAT71(extraout_var,bVar1) == 0) && (param_2 == 1)) {
    (*(code *)PTR__guard_dispatch_icall_180024498)(param_1,0,param_3);
  }
  _seh_filter_dll(param_5,param_6);
  return;
}


```
