# _Init_thread_abort

- Endereço: `180022408`
- Assinatura decompilada: `undefined _Init_thread_abort(undefined4 * param_1)`
- Binário SHA-256: `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `EnterCriticalSection`
- Callee: `_Init_thread_notify`
- Callee: `LeaveCriticalSection`

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    _Init_thread_abort
   
   Library: Visual Studio 2017 Release */

void _Init_thread_abort(undefined4 *param_1)

{
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
  *param_1 = 0;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18002d380);
  _Init_thread_notify();
  return;
}


```
