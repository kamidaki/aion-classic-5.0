# dllmain_dispatch

- Endereço: `1800227e4`
- Assinatura decompilada: `int dllmain_dispatch(HINSTANCE__ * param_1, ulong param_2, void * param_3)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `entry`
- Callee: `FUN_180001220`
- Callee: `FUN_1800225e8`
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
  
  if ((param_2 == 0) && (DAT_18002d3cc < 1)) {
    iVar3 = 0;
  }
  else {
    if (param_2 - 1 < 2) {
      if ((DAT_180027d68 != 0) &&
         (iVar3 = (*(code *)PTR__guard_dispatch_icall_180024498)(), iVar3 == 0)) {
        return 0;
      }
      uVar1 = FUN_1800225e8(param_1,param_2,(longlong)param_3);
      if ((int)uVar1 == 0) {
        return 0;
      }
    }
    uVar2 = FUN_180001220();
    iVar3 = (int)uVar2;
    if ((param_2 == 1) && (iVar3 == 0)) {
      FUN_180001220();
      FUN_1800225e8(param_1,0,(longlong)param_3);
      if (DAT_180027d68 != 0) {
        (*(code *)PTR__guard_dispatch_icall_180024498)(param_1,0,param_3);
      }
    }
    if ((param_2 == 0) || (param_2 == 3)) {
      uVar1 = FUN_1800225e8(param_1,param_2,(longlong)param_3);
      iVar3 = 0;
      if ((int)uVar1 != 0) {
        if (DAT_180027d68 == 0) {
          iVar3 = 1;
        }
        else {
          iVar3 = (*(code *)PTR__guard_dispatch_icall_180024498)(param_1,param_2,param_3);
        }
      }
    }
  }
  return iVar3;
}


```
