# dllmain_dispatch

- Endereço: `180129bb4`
- Assinatura decompilada: `int dllmain_dispatch(HINSTANCE__ * param_1, ulong param_2, void * param_3)`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `entry`
- Callee: `FUN_180128c60`
- Callee: `_guard_dispatch_icall`
- Callee: `FUN_1801299b8`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    int __cdecl dllmain_dispatch(struct HINSTANCE__ * __ptr64 const,unsigned long,void * __ptr64
   const)
   
   Library: Visual Studio 2017 Release */

int __cdecl dllmain_dispatch(HINSTANCE__ *param_1,ulong param_2,void *param_3)

{
  int iVar1;
  int iVar2;
  
  if ((param_2 == 0) && (DAT_18034d6cc < 1)) {
    iVar1 = 0;
  }
  else {
    if (param_2 - 1 < 2) {
      if ((DAT_1801310a0 != 0) &&
         (iVar1 = (*(code *)PTR__guard_dispatch_icall_18012d270)(), iVar1 == 0)) {
        return 0;
      }
      iVar1 = FUN_1801299b8(param_1,param_2,param_3);
      if (iVar1 == 0) {
        return 0;
      }
    }
    iVar1 = FUN_180128c60(param_1,param_2,param_3);
    if ((param_2 == 1) && (iVar1 == 0)) {
      FUN_180128c60(param_1,0,param_3);
      FUN_1801299b8(param_1,0,param_3);
      if (DAT_1801310a0 != 0) {
        (*(code *)PTR__guard_dispatch_icall_18012d270)(param_1,0,param_3);
      }
    }
    if ((param_2 == 0) || (param_2 == 3)) {
      iVar2 = FUN_1801299b8(param_1,param_2,param_3);
      iVar1 = 0;
      if (iVar2 != 0) {
        if (DAT_1801310a0 == 0) {
          iVar1 = 1;
        }
        else {
          iVar1 = (*(code *)PTR__guard_dispatch_icall_18012d270)(param_1,param_2,param_3);
        }
      }
    }
  }
  return iVar1;
}


```
