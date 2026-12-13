# _snwprintf_s

- Endereço: `18009b1e0`
- Assinatura decompilada: `int _snwprintf_s(wchar_t * _DstBuf, size_t _SizeInWords, size_t _MaxCount, wchar_t * _Format, ...)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Caller: `FUN_18009a650`
- Caller: `FUN_18009aaf0`
- Caller: `FUN_18009a970`
- Caller: `FUN_18009a2d0`
- Callee: `__stdio_common_vsnprintf_s`
- Callee: `FUN_180064200`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _snwprintf_s
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

int __cdecl _snwprintf_s(wchar_t *_DstBuf,size_t _SizeInWords,size_t _MaxCount,wchar_t *_Format,...)

{
  int iVar1;
  undefined8 *puVar2;
  
  puVar2 = (undefined8 *)FUN_180064200();
  iVar1 = __stdio_common_vsnprintf_s
                    (*puVar2,_DstBuf,_SizeInWords,_MaxCount,_Format,0,&stack0x00000028);
  if (iVar1 < 0) {
    iVar1 = -1;
  }
  return iVar1;
}


```
