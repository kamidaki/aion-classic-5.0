# __report_securityfailure

- Endereço: `18000a404`
- Assinatura decompilada: `undefined __report_securityfailure(undefined4 param_1)`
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
    __report_securityfailure
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __report_securityfailure(undefined4 param_1)

{
  code *pcVar1;
  BOOL BVar2;
  undefined1 *puVar3;
  undefined1 auStack_28 [8];
  undefined1 auStack_20 [32];
  
  puVar3 = auStack_28;
  BVar2 = IsProcessorFeaturePresent(0x17);
  if (BVar2 != 0) {
    pcVar1 = (code *)swi(0x29);
    (*pcVar1)(param_1);
    puVar3 = auStack_20;
  }
  *(undefined8 *)(puVar3 + -8) = 0x18000a42e;
  capture_current_context((PCONTEXT)&DAT_1800122d0);
  _DAT_180012240 = *(undefined8 *)(puVar3 + 0x28);
  _DAT_180012368 = puVar3 + 0x30;
  _DAT_180012230 = 0xc0000409;
  _DAT_180012234 = 1;
  _DAT_180012248 = 1;
  DAT_180012250 = (ulonglong)*(uint *)(puVar3 + 0x30);
  *(undefined8 *)(puVar3 + -8) = 0x18000a49a;
  DAT_1800123c8 = _DAT_180012240;
  __raise_securityfailure((_EXCEPTION_POINTERS *)&PTR_DAT_180010280);
  return;
}


```
