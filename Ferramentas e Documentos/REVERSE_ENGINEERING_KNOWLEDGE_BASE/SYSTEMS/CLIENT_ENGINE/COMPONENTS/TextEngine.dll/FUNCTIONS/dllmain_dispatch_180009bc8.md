# dllmain_dispatch

- Endereço: `180009bc8`
- Assinatura decompilada: `int dllmain_dispatch(HINSTANCE__ * param_1, ulong param_2, void * param_3)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Caller: `_DllMainCRTStartup`
- Callee: `FUN_180009950`
- Callee: `thunk_FUN_180002ae0`
- Callee: `_guard_dispatch_icall`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    int __cdecl dllmain_dispatch(struct HINSTANCE__ * __ptr64 const,unsigned long,void * __ptr64
   const)
   
   Library: Visual Studio 2017 Release */

int __cdecl dllmain_dispatch(HINSTANCE__ *param_1,ulong param_2,void *param_3)

{
  ulonglong uVar1;
  undefined8 uVar2;
  int iVar3;
  
  if ((param_2 == 0) && (DAT_180012218 < 1)) {
    iVar3 = 0;
  }
  else {
    if (param_2 - 1 < 2) {
      if ((DAT_180010270 != 0) &&
         (iVar3 = (*(code *)PTR__guard_dispatch_icall_180015010)(), iVar3 == 0)) {
        return 0;
      }
      uVar1 = FUN_180009950(param_1,param_2,(longlong)param_3);
      if ((int)uVar1 == 0) {
        return 0;
      }
    }
    uVar2 = thunk_FUN_180002ae0();
    iVar3 = (int)uVar2;
    if ((param_2 == 1) && (iVar3 == 0)) {
      thunk_FUN_180002ae0();
      FUN_180009950(param_1,0,(longlong)param_3);
      if (DAT_180010270 != 0) {
        (*(code *)PTR__guard_dispatch_icall_180015010)(param_1,0,param_3);
      }
    }
    if ((param_2 == 0) || (param_2 == 3)) {
      uVar1 = FUN_180009950(param_1,param_2,(longlong)param_3);
      iVar3 = 0;
      if ((int)uVar1 != 0) {
        if (DAT_180010270 == 0) {
          iVar3 = 1;
        }
        else {
          iVar3 = (*(code *)PTR__guard_dispatch_icall_180015010)(param_1,param_2,param_3);
        }
      }
    }
  }
  return iVar3;
}


```
