# _alloca_probe

- Endereço: `180056390`
- Assinatura decompilada: `undefined _alloca_probe(void)`
- Binário SHA-256: `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22.json`

## Caller/callee observados

- Caller: `FUN_180018e70`
- Caller: `FUN_18003a820`
- Caller: `FUN_180019010`
- Caller: `FUN_180054400`
- Nenhum callee listado.

## Pseudocódigo do Ghidra

```c

/* WARNING: This is an inlined function */
/* Library Function - Single Match
    _alloca_probe
   
   Libraries: Visual Studio 2015, Visual Studio 2017, Visual Studio 2019 */

void _alloca_probe(void)

{
  undefined1 *in_RAX;
  undefined1 *puVar1;
  undefined1 *puVar2;
  undefined1 local_res8 [32];
  
  puVar1 = local_res8 + -(longlong)in_RAX;
  if (local_res8 < in_RAX) {
    puVar1 = (undefined1 *)0x0;
  }
  if (puVar1 < StackLimit) {
    puVar2 = StackLimit;
    do {
      puVar2 = puVar2 + -0x1000;
      *puVar2 = 0;
    } while ((undefined1 *)((ulonglong)puVar1 & 0xfffffffffffff000) != puVar2);
  }
  return;
}


```
