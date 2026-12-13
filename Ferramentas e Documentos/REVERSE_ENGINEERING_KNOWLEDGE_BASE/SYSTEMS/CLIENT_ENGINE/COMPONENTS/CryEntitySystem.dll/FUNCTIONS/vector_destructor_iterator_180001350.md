# `vector_destructor_iterator'

- Endereço: `180001350`
- Assinatura decompilada: `void `vector_destructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_void_ptr * param_4)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Nenhum caller listado.
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* Library Function - Single Match
    void __cdecl `vector destructor iterator'(void * __ptr64,unsigned __int64,unsigned __int64,void
   (__cdecl*)(void * __ptr64))
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

void __cdecl
_vector_destructor_iterator_
          (void *param_1,__uint64 param_2,__uint64 param_3,_func_void_void_ptr *param_4)

{
  void *pvVar1;
  
  if (param_3 != 0) {
    pvVar1 = (void *)(param_2 * param_3 + (longlong)param_1);
    do {
      pvVar1 = (void *)((longlong)pvVar1 - param_2);
      (*param_4)(pvVar1);
      param_3 = param_3 - 1;
    } while (param_3 != 0);
  }
  return;
}


```
