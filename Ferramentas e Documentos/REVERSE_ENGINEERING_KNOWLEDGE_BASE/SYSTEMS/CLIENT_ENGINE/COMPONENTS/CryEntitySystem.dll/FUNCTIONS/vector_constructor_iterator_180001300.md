# `vector_constructor_iterator'

- Endereço: `180001300`
- Assinatura decompilada: `void `vector_constructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_ptr_void_ptr * param_4)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Nenhum caller listado.
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    void __cdecl `vector constructor iterator'(void * __ptr64,unsigned __int64,unsigned __int64,void
   * __ptr64 (__cdecl*)(void * __ptr64))
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

void __cdecl
_vector_constructor_iterator_
          (void *param_1,__uint64 param_2,__uint64 param_3,_func_void_ptr_void_ptr *param_4)

{
  for (; param_3 != 0; param_3 = param_3 - 1) {
    (*param_4)(param_1);
    param_1 = (void *)((longlong)param_1 + param_2);
  }
  return;
}


```
