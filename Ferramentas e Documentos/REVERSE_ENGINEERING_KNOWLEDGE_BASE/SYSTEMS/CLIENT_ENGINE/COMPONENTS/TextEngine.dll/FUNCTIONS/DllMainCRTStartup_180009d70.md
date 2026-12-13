# _DllMainCRTStartup

- Endereço: `180009d70`
- Assinatura decompilada: `undefined _DllMainCRTStartup(HINSTANCE__ * param_1, ulong param_2, void * param_3)`
- Binário SHA-256: `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `__security_init_cookie`
- Callee: `dllmain_dispatch`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _DllMainCRTStartup
   
   Library: Visual Studio 2017 Release */

void _DllMainCRTStartup(HINSTANCE__ *param_1,ulong param_2,void *param_3)

{
  if (param_2 == 1) {
    __security_init_cookie();
  }
  dllmain_dispatch(param_1,param_2,param_3);
  return;
}


```
