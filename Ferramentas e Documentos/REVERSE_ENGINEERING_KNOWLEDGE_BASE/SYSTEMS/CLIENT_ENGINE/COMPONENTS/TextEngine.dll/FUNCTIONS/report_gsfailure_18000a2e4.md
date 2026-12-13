# __report_gsfailure

- Endereço: `18000a2e4`
- Assinatura decompilada: `void __report_gsfailure(uintptr_t _StackCookie)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Caller: `__report_gsfailure`
- Callee: `capture_previous_context`
- Callee: `IsProcessorFeaturePresent`
- Callee: `__raise_securityfailure`

## Pseudocódigo do Ghidra

```c

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    __report_gsfailure
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __cdecl __report_gsfailure(uintptr_t _StackCookie)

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
    (*pcVar1)(2);
    puVar3 = auStack_30;
  }
  *(undefined8 *)(puVar3 + -8) = 0x18000a30e;
  capture_previous_context((PCONTEXT)&DAT_1800122d0);
  _DAT_180012240 = *(undefined8 *)(puVar3 + 0x38);
  _DAT_180012368 = puVar3 + 0x40;
  _DAT_180012350 = *(undefined8 *)(puVar3 + 0x40);
  _DAT_180012230 = 0xc0000409;
  _DAT_180012234 = 1;
  _DAT_180012248 = 1;
  DAT_180012250 = 2;
  *(undefined8 *)(puVar3 + 0x20) = DAT_180012078;
  *(undefined8 *)(puVar3 + 0x28) = DAT_180012070;
  *(undefined8 *)(puVar3 + -8) = 0x18000a3b0;
  DAT_1800123c8 = _DAT_180012240;
  __raise_securityfailure((_EXCEPTION_POINTERS *)&PTR_DAT_180010280);
  return;
}


```
