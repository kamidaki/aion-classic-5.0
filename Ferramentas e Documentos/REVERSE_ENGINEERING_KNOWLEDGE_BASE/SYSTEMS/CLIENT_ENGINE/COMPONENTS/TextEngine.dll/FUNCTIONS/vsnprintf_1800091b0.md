# vsnprintf

- Endereço: `1800091b0`
- Assinatura decompilada: `int vsnprintf(char * _DstBuf, size_t _MaxCount, char * _Format, va_list _ArgList)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `thunk_FUN_180009110`
- Callee: `__stdio_common_vswprintf`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    vsnprintf
   
   Library: Visual Studio 2019 Release */

int __cdecl vsnprintf(char *_DstBuf,size_t _MaxCount,char *_Format,va_list _ArgList)

{
  int iVar1;
  ulonglong *puVar2;
  
  puVar2 = (ulonglong *)thunk_FUN_180009110();
  iVar1 = __stdio_common_vswprintf(*puVar2 | 1,_DstBuf,_MaxCount,_Format,0,_ArgList);
  if (iVar1 < 0) {
    iVar1 = -1;
  }
  return iVar1;
}


```
