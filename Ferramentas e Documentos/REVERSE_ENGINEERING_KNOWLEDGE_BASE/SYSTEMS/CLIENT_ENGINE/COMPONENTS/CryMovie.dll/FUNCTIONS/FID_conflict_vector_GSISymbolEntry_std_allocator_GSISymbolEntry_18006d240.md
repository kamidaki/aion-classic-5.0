# FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>

- Endereço: `18006d240`
- Assinatura decompilada: `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `FUN_18006d190`
- Caller: `FUN_18006d4d0`
- Caller: `FUN_18006bea0`
- Caller: `FUN_18006b870`
- Caller: `FUN_18006ced0`
- Caller: `FUN_18006d330`
- Callee: `_invalid_parameter_noinfo_noreturn`
- Callee: `FUN_18009f280`

## Pseudocódigo do Ghidra

```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x60) * 0x60)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```
