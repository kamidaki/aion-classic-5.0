# __scrt_dllmain_after_initialize_c

- Endereço: `1801293e4`
- Assinatura decompilada: `undefined __scrt_dllmain_after_initialize_c()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_180129a08`
- Callee: `_configure_narrow_argv`
- Callee: `__scrt_is_ucrt_dll_in_use`
- Callee: `_initialize_narrow_environment`
- Callee: `__isa_available_init`
- Callee: `FUN_180129fb0`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_dllmain_after_initialize_c
   
   Library: Visual Studio 2017 Release */

undefined4 __scrt_dllmain_after_initialize_c(void)

{
  int iVar1;
  undefined4 uVar2;
  
  iVar1 = __scrt_is_ucrt_dll_in_use();
  if (iVar1 == 0) {
    uVar2 = FUN_180129fb0();
    iVar1 = _configure_narrow_argv(uVar2);
    if (iVar1 != 0) {
      return 0;
    }
    _initialize_narrow_environment();
  }
  else {
    __isa_available_init();
  }
  return 1;
}


```
