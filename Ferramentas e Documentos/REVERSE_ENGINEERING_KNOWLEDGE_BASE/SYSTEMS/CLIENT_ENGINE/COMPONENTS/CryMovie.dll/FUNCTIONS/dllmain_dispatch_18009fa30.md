# dllmain_dispatch

- Endereço: `18009fa30`
- Assinatura decompilada: `int dllmain_dispatch(HINSTANCE__ * param_1, ulong param_2, void * param_3)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `entry`
- Callee: `FUN_18006df00`
- Callee: `_guard_dispatch_icall`
- Callee: `FUN_18009f834`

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
  
  if ((param_2 == 0) && (DAT_1800c2280 < 1)) {
    iVar3 = 0;
  }
  else {
    if (param_2 - 1 < 2) {
      if ((PTR_1800ae8e0 != (undefined *)0x0) &&
         (iVar3 = (*(code *)PTR__guard_dispatch_icall_1800a33f0)(), iVar3 == 0)) {
        return 0;
      }
      uVar1 = FUN_18009f834(param_1,param_2,(longlong)param_3);
      if ((int)uVar1 == 0) {
        return 0;
      }
    }
    uVar2 = FUN_18006df00();
    iVar3 = (int)uVar2;
    if ((param_2 == 1) && (iVar3 == 0)) {
      FUN_18006df00();
      FUN_18009f834(param_1,0,(longlong)param_3);
      if (PTR_1800ae8e0 != (undefined *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_1800a33f0)(param_1,0,param_3);
      }
    }
    if ((param_2 == 0) || (param_2 == 3)) {
      uVar1 = FUN_18009f834(param_1,param_2,(longlong)param_3);
      iVar3 = 0;
      if ((int)uVar1 != 0) {
        if (PTR_1800ae8e0 == (undefined *)0x0) {
          iVar3 = 1;
        }
        else {
          iVar3 = (*(code *)PTR__guard_dispatch_icall_1800a33f0)(param_1,param_2,param_3);
        }
      }
    }
  }
  return iVar3;
}


```
