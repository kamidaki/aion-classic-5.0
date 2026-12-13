# CreatePhysicalWorld

- Endereço: `180128b40`
- Assinatura decompilada: `undefined CreatePhysicalWorld()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `thunk_FUN_18012a890`
- Callee: `thunk_FUN_180129fd0`
- Callee: `FUN_18003e5d0`

## Pseudocódigo do Ghidra

```c

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void CreatePhysicalWorld(longlong *param_1)

{
  longlong lVar1;
  int iVar2;
  undefined8 uVar3;
  
                    /* 0x128b40  1  CreatePhysicalWorld */
  DAT_18034d620 = param_1;
  _DAT_180317804 = (**(code **)(*param_1 + 0x78))();
  _DAT_180317804 = _DAT_180317804 & 1;
  iVar2 = 0;
  lVar1 = 0;
  do {
    uVar3 = thunk_FUN_180129fd0();
    *(undefined8 *)((longlong)&DAT_18034b620 + lVar1) = uVar3;
    uVar3 = thunk_FUN_18012a890();
    iVar2 = iVar2 + 2;
    *(undefined8 *)((longlong)&DAT_18034c620 + lVar1) = uVar3;
    lVar1 = lVar1 + 8;
  } while (iVar2 < 0x400);
  DAT_18013e750 = DAT_18013e750 + 0x85c0;
  DAT_18013e760 = DAT_18013e760 + 1;
  lVar1 = (*DAT_18013e770)(0x85c0);
  if (lVar1 != 0) {
    uVar3 = (**(code **)(*param_1 + 0x1c0))(param_1);
    FUN_18003e5d0(lVar1,uVar3);
  }
  return;
}


```
