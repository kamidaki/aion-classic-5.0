# __isa_available_init

- Endereço: `1800567b0`
- Assinatura decompilada: `undefined8 __isa_available_init(void)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `__scrt_initialize_crt`
- Caller: `__scrt_dllmain_after_initialize_c`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: Removing unreachable block (ram,0x00018005687e) */
/* WARNING: Removing unreachable block (ram,0x0001800567fc) */
/* WARNING: Removing unreachable block (ram,0x0001800567d7) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    __isa_available_init
   
   Library: Visual Studio 2017 Release */

undefined8 __isa_available_init(void)

{
  int *piVar1;
  uint *puVar2;
  longlong lVar3;
  uint uVar4;
  undefined8 uVar5;
  uint uVar6;
  uint uVar7;
  byte in_XCR0;
  
  DAT_18006dc9c = 2;
  _DAT_18006dc98 = 1;
  piVar1 = (int *)cpuid_basic_info(0);
  uVar7 = 0;
  puVar2 = (uint *)cpuid_Version_info(1);
  uVar4 = puVar2[3];
  if ((piVar1[1] == 0x756e6547 && piVar1[3] == 0x6c65746e) && piVar1[2] == 0x49656e69) {
    _DAT_18006dca0 = 0xffffffffffffffff;
    uVar6 = *puVar2 & 0xfff3ff0;
    if ((((uVar6 == 0x106c0) || (uVar6 == 0x20660)) || (uVar6 == 0x20670)) ||
       ((uVar6 - 0x30650 < 0x21 &&
        ((0x100010001U >> ((ulonglong)(uVar6 - 0x30650) & 0x3f) & 1) != 0)))) {
      DAT_1800750d0 = DAT_1800750d0 | 1;
    }
  }
  if (6 < *piVar1) {
    lVar3 = cpuid_Extended_Feature_Enumeration_info(7);
    uVar7 = *(uint *)(lVar3 + 4);
    if ((uVar7 >> 9 & 1) != 0) {
      DAT_1800750d0 = DAT_1800750d0 | 2;
    }
  }
  if ((uVar4 >> 0x14 & 1) != 0) {
    _DAT_18006dc98 = 2;
    DAT_18006dc9c = 6;
    if ((((uVar4 >> 0x1b & 1) != 0) && ((uVar4 >> 0x1c & 1) != 0)) &&
       (uVar5 = xinuse(0), (in_XCR0 & (byte)uVar5 & 6) == 6)) {
      DAT_18006dc9c = 0xe;
      _DAT_18006dc98 = 3;
      if ((uVar7 & 0x20) != 0) {
        _DAT_18006dc98 = 5;
        DAT_18006dc9c = 0x2e;
      }
    }
  }
  return 0;
}


```
