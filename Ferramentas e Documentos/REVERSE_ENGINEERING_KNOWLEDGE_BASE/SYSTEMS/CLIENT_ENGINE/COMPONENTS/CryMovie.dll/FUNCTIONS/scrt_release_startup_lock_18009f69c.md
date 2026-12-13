# __scrt_release_startup_lock

- Endereço: `18009f69c`
- Assinatura decompilada: `undefined __scrt_release_startup_lock(char param_1)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `FUN_18009f884`
- Caller: `FUN_18009f9a0`
- Caller: `FUN_1800a1382`
- Caller: `FUN_1800a1399`
- Callee: `__scrt_is_ucrt_dll_in_use`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_release_startup_lock
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_release_startup_lock(char param_1)

{
  bool bVar1;
  undefined3 extraout_var;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if ((CONCAT31(extraout_var,bVar1) != 0) && (param_1 == '\0')) {
    LOCK();
    DAT_1800c2240 = 0;
    UNLOCK();
  }
  return;
}


```
