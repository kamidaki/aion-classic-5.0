# deallocate

- Endereço: `18008e970`
- Assinatura decompilada: `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `Catch@1800a10c0`
- Caller: `Catch@1800a1150`
- Callee: `_invalid_parameter_noinfo_noreturn`
- Callee: `FUN_18009f280`

## Pseudocódigo do Ghidra

```c

/* Library Function - Multiple Matches With Same Base Name
    public: void __cdecl std::allocator<struct `protected: int __cdecl GSI1::readHash(unsigned
   short,long,long) __ptr64'::`2'::FileSymbolInfo>::deallocate(struct `protected: int __cdecl
   GSI1::readHash(unsigned short,long,long) __ptr64'::`2'::FileSymbolInfo * __ptr64 const,unsigned
   __int64) __ptr64
    public: void __cdecl std::allocator<struct GSISymbolEntry>::deallocate(struct GSISymbolEntry *
   __ptr64 const,unsigned __int64) __ptr64
   
   Library: Visual Studio 2019 Release */

void deallocate(undefined8 param_1,longlong param_2,longlong param_3)

{
  if ((0xfff < (ulonglong)(param_3 * 0x30)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_18009f280();
  return;
}


```
