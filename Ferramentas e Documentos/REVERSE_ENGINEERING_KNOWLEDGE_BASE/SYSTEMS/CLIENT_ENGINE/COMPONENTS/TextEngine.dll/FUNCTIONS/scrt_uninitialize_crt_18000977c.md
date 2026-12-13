# __scrt_uninitialize_crt

- Endereço: `18000977c`
- Assinatura decompilada: `undefined1 __scrt_uninitialize_crt(undefined8 param_1, char param_2)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `thunk_FUN_18000aad0`
- Callee: `thunk_FUN_18000aad0`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined8 param_1,char param_2)

{
  if ((DAT_1800121d0 == '\0') || (param_2 == '\0')) {
    thunk_FUN_18000aad0();
    thunk_FUN_18000aad0();
  }
  return 1;
}


```
