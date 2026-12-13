# CreateMovieSystem

- Endereço: `18006de80`
- Assinatura decompilada: `undefined CreateMovieSystem(longlong * param_1)`
- Binário SHA-256: `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- Evidência: `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/GHIDRA/EXPORTS/696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2.json`

## Caller/callee observados

- Nenhum caller listado.
- Callee: `FUN_180088490`

## Pseudocódigo do Ghidra

```c

void CreateMovieSystem(longlong *param_1)

{
  undefined8 *puVar1;
  
                    /* 0x6de80  1  CreateMovieSystem */
  DAT_1800be000 = DAT_1800be000 + 0xd8;
  DAT_1800be010 = DAT_1800be010 + 1;
  puVar1 = (undefined8 *)(*DAT_1800be020)(0xd8);
  if (puVar1 != (undefined8 *)0x0) {
    FUN_180088490(puVar1,param_1);
    return;
  }
  return;
}


```
