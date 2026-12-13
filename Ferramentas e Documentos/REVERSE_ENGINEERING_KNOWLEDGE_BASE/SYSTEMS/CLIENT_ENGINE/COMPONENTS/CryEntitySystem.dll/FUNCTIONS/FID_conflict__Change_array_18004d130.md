# FID_conflict:_Change_array

- Endereço: `18004d130`
- Assinatura decompilada: `undefined FID_conflict:_Change_array(longlong * param_1, longlong param_2, longlong param_3, longlong param_4)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `FUN_18004bd70`
- Caller: `FUN_18004ec80`
- Caller: `FUN_18004a310`
- Callee: `_invalid_parameter_noinfo_noreturn`
- Callee: `FUN_180055e5c`

## Pseudocódigo do Ghidra

```c

/* Library Function - Multiple Matches With Different Base Names
    private: void __cdecl std::vector<struct CHN * __ptr64,class std::allocator<struct CHN *
   __ptr64> >::_Change_array(struct CHN * __ptr64 * __ptr64 const,unsigned __int64,unsigned __int64)
   __ptr64
    private: void __cdecl std::vector<unsigned __int64,struct std::_Parallelism_allocator<unsigned
   __int64> >::_Change_array(unsigned __int64 * __ptr64 const,unsigned __int64,unsigned __int64)
   __ptr64
    private: void __cdecl std::vector<unsigned __int64,class std::allocator<unsigned __int64>
   >::_Change_array(unsigned __int64 * __ptr64 const,unsigned __int64,unsigned __int64) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__Change_array
               (longlong *param_1,longlong param_2,longlong param_3,longlong param_4)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (param_1[2] - lVar1 & 0xfffffffffffffff8U)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_180055e5c();
  }
  *param_1 = param_2;
  param_1[1] = param_2 + param_3 * 8;
  param_1[2] = param_2 + param_4 * 8;
  return;
}


```
