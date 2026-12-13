# FID_conflict:_Change_array

- Endereço: `18006d410`
- Assinatura decompilada: `undefined FID_conflict:_Change_array(longlong * param_1, longlong param_2, longlong param_3, longlong param_4)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `FUN_18006cd40`
- Caller: `FUN_18006d5c0`
- Callee: `_invalid_parameter_noinfo_noreturn`
- Callee: `FUN_18009f280`

## Pseudocódigo do Ghidra

```c

/* Library Function - Multiple Matches With Different Base Names
    private: void __cdecl std::vector<struct `protected: int __cdecl GSI1::readHash(unsigned
   short,long,long) __ptr64'::`2'::FileSymbolInfo,class std::allocator<struct `protected: int
   __cdecl GSI1::readHash(unsigned short,long,long) __ptr64'::`2'::FileSymbolInfo>
   >::_Change_array(struct `protected: int __cdecl GSI1::readHash(unsigned short,long,long)
   __ptr64'::`2'::FileSymbolInfo * __ptr64 const,unsigned __int64,unsigned __int64) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Change_array(struct GSISymbolEntry * __ptr64 const,unsigned __int64,unsigned
   __int64) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__Change_array
               (longlong *param_1,longlong param_2,longlong param_3,longlong param_4)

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
  }
  *param_1 = param_2;
  param_1[1] = param_3 * 0x60 + param_2;
  param_1[2] = param_4 * 0x60 + param_2;
  return;
}


```
