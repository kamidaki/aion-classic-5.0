# __isa_available_init

- Endereço: `18009fbc8`
- Assinatura decompilada: `undefined8 __isa_available_init(void)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `__scrt_dllmain_after_initialize_c`
- Caller: `__scrt_initialize_crt`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: Removing unreachable block (ram,0x00018009fc96) */
/* WARNING: Removing unreachable block (ram,0x00018009fc14) */
/* WARNING: Removing unreachable block (ram,0x00018009fbef) */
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
  
  DAT_1800c0d74 = 2;
  _DAT_1800c0d70 = 1;
  piVar1 = (int *)cpuid_basic_info(0);
  uVar7 = 0;
  puVar2 = (uint *)cpuid_Version_info(1);
  uVar4 = puVar2[3];
  if ((piVar1[1] == 0x756e6547 && piVar1[3] == 0x6c65746e) && piVar1[2] == 0x49656e69) {
    _DAT_1800c0d78 = 0xffffffffffffffff;
    uVar6 = *puVar2 & 0xfff3ff0;
    if ((((uVar6 == 0x106c0) || (uVar6 == 0x20660)) || (uVar6 == 0x20670)) ||
       ((uVar6 - 0x30650 < 0x21 &&
        ((0x100010001U >> ((ulonglong)(uVar6 - 0x30650) & 0x3f) & 1) != 0)))) {
      DAT_1800c2284 = DAT_1800c2284 | 1;
    }
  }
  if (6 < *piVar1) {
    lVar3 = cpuid_Extended_Feature_Enumeration_info(7);
    uVar7 = *(uint *)(lVar3 + 4);
    if ((uVar7 >> 9 & 1) != 0) {
      DAT_1800c2284 = DAT_1800c2284 | 2;
    }
  }
  if ((uVar4 >> 0x14 & 1) != 0) {
    _DAT_1800c0d70 = 2;
    DAT_1800c0d74 = 6;
    if ((((uVar4 >> 0x1b & 1) != 0) && ((uVar4 >> 0x1c & 1) != 0)) &&
       (uVar5 = xinuse(0), (in_XCR0 & (byte)uVar5 & 6) == 6)) {
      DAT_1800c0d74 = 0xe;
      _DAT_1800c0d70 = 3;
      if ((uVar7 & 0x20) != 0) {
        _DAT_1800c0d70 = 5;
        DAT_1800c0d74 = 0x2e;
      }
    }
  }
  return 0;
}


```
