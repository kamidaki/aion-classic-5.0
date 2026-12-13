# _Init_thread_abort

- Endereço: `180129050`
- Assinatura decompilada: `undefined _Init_thread_abort()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `EnterCriticalSection`
- Callee: `LeaveCriticalSection`
- Callee: `_Init_thread_notify`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_abort
   
   Library: Visual Studio 2017 Release */

void _Init_thread_abort(undefined4 *param_1)

{
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  *param_1 = 0;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  _Init_thread_notify();
  return;
}


```
