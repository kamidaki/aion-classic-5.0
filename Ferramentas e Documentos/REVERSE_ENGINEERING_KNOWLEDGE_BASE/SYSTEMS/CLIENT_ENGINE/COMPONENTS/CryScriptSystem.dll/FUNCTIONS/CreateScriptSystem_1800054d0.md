# CreateScriptSystem

- Endereço: `1800054d0`
- Assinatura: `longlong * CreateScriptSystem(undefined8 param_1, longlong param_2, longlong param_3, undefined8 param_4)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Projeto Ghidra: `45cffb70e2733c01`
- Estado: `COMPLETE`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/REA/EVIDENCE/ghidra_45cffb70e2733c01_1800054d0_7166104f2fdf_a28f90ad.json`

## Cobertura

- Campos coletados agora: outgoing_references
- Campos reutilizados: incoming_references, pseudocode

## Assembly

Assembly não foi coletado nesta evidência.

## Pseudocódigo

```c

longlong *
CreateScriptSystem(undefined8 param_1,longlong param_2,longlong param_3,undefined8 param_4)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  code *pcVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  char cVar8;
  undefined7 uVar9;
  
                    /* 0x54d0  1  CreateScriptSystem */
  uVar9 = (undefined7)((ulonglong)param_4 >> 8);
  lVar6 = param_3;
  cVar8 = (char)param_4;
  DAT_18002d1e0 = param_1;
  plVar2 = (longlong *)FUN_180001160(0x100);
  plVar5 = (longlong *)0x0;
  if (plVar2 != (longlong *)0x0) {
    *plVar2 = (longlong)CScriptSystem::vftable;
    plVar2[8] = 0;
    plVar2[9] = 0xf;
    *(undefined1 *)(plVar2 + 6) = 0;
    FUN_180001230(plVar2 + 10);
    plVar2[0xc] = 0;
    plVar2[0xd] = 0;
    lVar3 = FUN_180009d60();
    plVar2[0xc] = lVar3;
    plVar2[0xf] = 0;
    plVar2[0x10] = 0;
    plVar2[0x11] = 0;
    plVar2[0x12] = 0;
    plVar2[0x13] = 0;
    lVar3 = FUN_180009d20();
    plVar2[0x12] = lVar3;
    plVar2[0x17] = 0;
    plVar2[0x18] = 0xf;
    *(undefined1 *)(plVar2 + 0x15) = 0;
    plVar2[0x1b] = 0;
    plVar2[0x1c] = 0xf;
    *(undefined1 *)(plVar2 + 0x19) = 0;
    *(undefined4 *)(plVar2 + 0x1f) = 1;
    plVar2[1] = 0;
    *(undefined1 *)(plVar2 + 2) = 0;
    plVar2[0x1e] = 0;
    *(undefined4 *)(plVar2 + 5) = 0;
    *(undefined4 *)((longlong)plVar2 + 0xec) = 3;
    *(undefined4 *)(plVar2 + 0x14) = 0;
    plVar5 = plVar2;
  }
  pcVar4 = (code *)0x0;
  plVar5[0xe] = param_2;
  lVar3 = FUN_18001aed0((ulonglong *)0x0,0);
  plVar5[1] = lVar3;
  *(bool *)(plVar5 + 2) = param_3 != 0;
  plVar5[0x1e] = param_3;
  if (((ulonglong *)plVar5[1] != (ulonglong *)0x0) && (param_3 != 0)) {
    FUN_180010f70((ulonglong *)plVar5[1]);
    FUN_180011c40(plVar5[1],FUN_180008ed0);
    pcVar4 = FUN_180008e30;
    FUN_180011c30(plVar5[1],FUN_180008e30);
  }
  if ((char)param_4 != '\0') {
    FUN_18000d130((ulonglong *)plVar5[1],pcVar4,lVar6,(uint *)CONCAT71(uVar9,cVar8));
    FUN_18001b580((ulonglong *)plVar5[1]);
    FUN_180017070((ulonglong *)plVar5[1],pcVar4,lVar6,(uint *)CONCAT71(uVar9,cVar8));
    FUN_180013c80((ulonglong *)plVar5[1],pcVar4,lVar6,(uint *)CONCAT71(uVar9,cVar8));
    FUN_18000f250((ulonglong *)plVar5[1]);
  }
  FUN_180021980((ulonglong *)plVar5[1],pcVar4,lVar6,CONCAT71(uVar9,cVar8));
  plVar2 = plVar5;
  FUN_18000c520(plVar5[1],plVar5);
  FUN_180013c80((ulonglong *)plVar5[1],plVar2,lVar6,(uint *)CONCAT71(uVar9,cVar8));
  FUN_180005bb0((longlong)plVar5,(char)plVar5[2],lVar6,(uint *)CONCAT71(uVar9,cVar8));
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)((longlong)plVar5 + 0x1c) = iVar1;
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)(plVar5 + 4) = iVar1;
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)((longlong)plVar5 + 0x24) = iVar1;
  uVar7 = 0xffffffff;
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)(plVar5 + 5) = iVar1;
  FUN_18000c460((ulonglong *)plVar5[1],plVar5,uVar7,(uint *)CONCAT71(uVar9,cVar8));
  thunk_FUN_180020910((ulonglong *)plVar5[1],FUN_180008d90,1);
  FUN_18001da50((longlong *)plVar5[1],*(uint *)(plVar5 + 5),0x180025470,CONCAT71(uVar9,cVar8));
  if (plVar5[1] == 0) {
    (**(code **)(*plVar5 + 0x188))(plVar5);
  }
  return plVar5;
}


```

## Referências cruzadas

- `18002bcd8` → `1800054d0` (DATA)
- `18002e5d0` → `1800054d0` (DATA)
- `180028f08` → `1800054d0` (DATA)
- `180028f40` → `1800054d0` (DATA)
- `180028f50` → `1800054d0` (DATA)
- `Entry Point` → `1800054d0` (EXTERNAL)
- `1800054d6` → `Stack[0x10]` (WRITE)
- `1800054de` → `Stack[0x18]` (WRITE)
- `1800054e3` → `Stack[-0x10]` (WRITE)
- `1800054ec` → `18002d1e0` (WRITE)
- `1800054f8` → `Stack[-0x18]` (WRITE)
- `180005500` → `180001160` (UNCONDITIONAL_CALL)
- `18000550d` → `1800055e8` (CONDITIONAL_JUMP)
- `180005513` → `180025140` (DATA)
- `18000551a` → `Stack[0x8]` (WRITE)
- `18000551f` → `180025140` (DATA)
- `180005536` → `180001230` (UNCONDITIONAL_CALL)
- `180005547` → `180009d60` (UNCONDITIONAL_CALL)
- `180005577` → `180009d20` (UNCONDITIONAL_CALL)
- `18000557c` → `Stack[0x8]` (READ)
- `1800055e6` → `1800055eb` (UNCONDITIONAL_JUMP)
- `1800055f3` → `18001aed0` (UNCONDITIONAL_CALL)
- `180005610` → `Stack[-0x18]` (READ)
- `180005615` → `Stack[0x18]` (READ)
- `18000561a` → `Stack[0x10]` (READ)
- `180005622` → `18000564d` (CONDITIONAL_JUMP)
- `180005626` → `18000564d` (CONDITIONAL_JUMP)
- `180005628` → `180010f70` (UNCONDITIONAL_CALL)
- `180005631` → `180008ed0` (DATA)
- `180005638` → `180011c40` (UNCONDITIONAL_CALL)
- `180005641` → `180008e30` (DATA)
- `180005648` → `180011c30` (UNCONDITIONAL_CALL)
- `180005650` → `Stack[-0x10]` (READ)
- `180005655` → `180005684` (CONDITIONAL_JUMP)
- `18000565b` → `18000d130` (UNCONDITIONAL_CALL)
- `180005664` → `18001b580` (UNCONDITIONAL_CALL)
- `18000566d` → `180017070` (UNCONDITIONAL_CALL)
- `180005676` → `180013c80` (UNCONDITIONAL_CALL)
- `18000567f` → `18000f250` (UNCONDITIONAL_CALL)
- `180005688` → `180021980` (UNCONDITIONAL_CALL)
- `180005694` → `18000c520` (UNCONDITIONAL_CALL)
- `18000569d` → `180013c80` (UNCONDITIONAL_CALL)
- `1800056a9` → `180005bb0` (UNCONDITIONAL_CALL)
- `1800056b8` → `18000bed0` (UNCONDITIONAL_CALL)
- `1800056ca` → `18000bed0` (UNCONDITIONAL_CALL)
- `1800056dc` → `18000bed0` (UNCONDITIONAL_CALL)
- `1800056ee` → `18000bed0` (UNCONDITIONAL_CALL)
- `1800056fd` → `18000c460` (UNCONDITIONAL_CALL)
- `180005706` → `180008d90` (DATA)
- `180005713` → `18000b300` (UNCONDITIONAL_CALL)
- `18000571b` → `180025470` (DATA)
- `180005726` → `18001da50` (UNCONDITIONAL_CALL)
- `180005730` → `18000573e` (CONDITIONAL_JUMP)
- `180005732` → `180025140` (PARAM)
- `180005738` → `1800252c8` (READ)
- `180005738` → `1800081b0` (COMPUTED_CALL)
