# _Init_thread_abort

- Endereço: `180056198`
- Assinatura decompilada: `undefined _Init_thread_abort(undefined4 * param_1)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `LeaveCriticalSection`
- Callee: `EnterCriticalSection`
- Callee: `_Init_thread_notify`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_abort
   
   Library: Visual Studio 2017 Release */

void _Init_thread_abort(undefined4 *param_1)

{
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_180075080);
  *param_1 = 0;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_180075080);
  _Init_thread_notify();
  return;
}


```
