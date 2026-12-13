# __report_securityfailureEx

- Endereço: `18000a4c8`
- Assinatura decompilada: `undefined __report_securityfailureEx(undefined4 param_1)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `capture_current_context`
- Callee: `IsProcessorFeaturePresent`
- Callee: `__raise_securityfailure`

## Pseudocódigo do Ghidra

```c

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    __report_securityfailureEx
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __report_securityfailureEx(undefined4 param_1)

{
  code *pcVar1;
  BOOL BVar2;
  undefined1 *puVar3;
  undefined1 auStack_38 [8];
  undefined1 auStack_30 [48];
  
  puVar3 = auStack_38;
  BVar2 = IsProcessorFeaturePresent(0x17);
  if (BVar2 != 0) {
    pcVar1 = (code *)swi(0x29);
    (*pcVar1)(param_1);
    puVar3 = auStack_30;
  }
  *(undefined8 *)(puVar3 + -8) = 0x18000a4fb;
  capture_current_context((PCONTEXT)&DAT_1800122d0);
  _DAT_180012240 = *(undefined8 *)(puVar3 + 0x38);
  _DAT_180012368 = puVar3 + 0x40;
  _DAT_180012230 = 0xc0000409;
  _DAT_180012234 = 1;
  if ((*(int *)(puVar3 + 0x48) != 0) && (*(longlong *)(puVar3 + 0x50) == 0)) {
    *(undefined4 *)(puVar3 + 0x48) = 0;
  }
  if (0xe < *(uint *)(puVar3 + 0x48)) {
    *(int *)(puVar3 + 0x48) = *(int *)(puVar3 + 0x48) + -1;
  }
  _DAT_180012248 = *(int *)(puVar3 + 0x48) + 1;
  DAT_180012250 = (ulonglong)*(uint *)(puVar3 + 0x40);
  *(undefined4 *)(puVar3 + 0x20) = 0;
  DAT_1800123c8 = _DAT_180012240;
  while (*(uint *)(puVar3 + 0x20) < *(uint *)(puVar3 + 0x48)) {
    (&DAT_180012250)[*(int *)(puVar3 + 0x20) + 1] =
         *(undefined8 *)(*(longlong *)(puVar3 + 0x50) + (ulonglong)*(uint *)(puVar3 + 0x20) * 8);
    *(int *)(puVar3 + 0x20) = *(int *)(puVar3 + 0x20) + 1;
  }
  *(undefined8 *)(puVar3 + -8) = 0x18000a5d1;
  __raise_securityfailure((_EXCEPTION_POINTERS *)&PTR_DAT_180010280);
  return;
}


```
