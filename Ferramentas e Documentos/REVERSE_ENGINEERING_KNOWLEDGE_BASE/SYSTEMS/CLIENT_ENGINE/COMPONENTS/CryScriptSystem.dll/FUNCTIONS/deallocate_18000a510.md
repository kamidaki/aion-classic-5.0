# deallocate

- Endereço: `18000a510`
- Assinatura decompilada: `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Caller: `Catch@1800232f0`
- Callee: `FUN_180022028`
- Callee: `_invalid_parameter_noinfo_noreturn`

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
  if ((0xfff < (ulonglong)(param_3 * 0x28)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180022028();
  return;
}


```
