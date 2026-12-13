# _Med3_unchecked<>

- Endereço: `180097ba0`
- Assinatura decompilada: `undefined _Med3_unchecked<>(undefined8 * param_1, undefined8 * param_2, undefined8 * param_3, undefined * param_4)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `_Partition_by_median_guess_unchecked<>`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* Library Function - Multiple Matches With Same Base Name
    void __cdecl std::_Med3_unchecked<struct REFMINIPDB2 * __ptr64 * __ptr64,bool (__cdecl*)(struct
   REFMINIPDB2 const * __ptr64,struct REFMINIPDB2 const * __ptr64)>(struct REFMINIPDB2 * __ptr64 *
   __ptr64,struct REFMINIPDB2 * __ptr64 * __ptr64,struct REFMINIPDB2 * __ptr64 * __ptr64,bool
   (__cdecl*)(struct REFMINIPDB2 const * __ptr64,struct REFMINIPDB2 const * __ptr64))
    void __cdecl std::_Med3_unchecked<struct SYMTYPE * __ptr64 * __ptr64,bool (__cdecl*)(struct
   SYMTYPE * __ptr64,struct SYMTYPE * __ptr64)>(struct SYMTYPE * __ptr64 * __ptr64,struct SYMTYPE *
   __ptr64 * __ptr64,struct SYMTYPE * __ptr64 * __ptr64,bool (__cdecl*)(struct SYMTYPE *
   __ptr64,struct SYMTYPE * __ptr64))
   
   Library: Visual Studio 2019 Release */

void _Med3_unchecked<>(undefined8 *param_1,undefined8 *param_2,undefined8 *param_3,
                      undefined *param_4)

{
  undefined8 uVar1;
  char cVar2;
  
  cVar2 = (*(code *)param_4)(*param_2,*param_1);
  if (cVar2 != '\0') {
    uVar1 = *param_2;
    *param_2 = *param_1;
    *param_1 = uVar1;
  }
  cVar2 = (*(code *)param_4)(*param_3,*param_2);
  if (cVar2 != '\0') {
    uVar1 = *param_3;
    *param_3 = *param_2;
    *param_2 = uVar1;
    cVar2 = (*(code *)param_4)(uVar1,*param_1);
    if (cVar2 != '\0') {
      uVar1 = *param_2;
      *param_2 = *param_1;
      *param_1 = uVar1;
    }
  }
  return;
}


```
