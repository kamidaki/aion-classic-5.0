# _alloca_probe

- Endereço: `180129240`
- Assinatura decompilada: `undefined _alloca_probe()`
- Binário SHA-256: `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0.json`

## Caller/callee observados

- Caller: `FUN_1800aa750`
- Caller: `FUN_180088710`
- Caller: `FUN_18003d070`
- Caller: `FUN_1800518c0`
- Caller: `FUN_18007be20`
- Caller: `FUN_1800b39e0`
- Caller: `FUN_180116c90`
- Caller: `FUN_1800942c0`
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
