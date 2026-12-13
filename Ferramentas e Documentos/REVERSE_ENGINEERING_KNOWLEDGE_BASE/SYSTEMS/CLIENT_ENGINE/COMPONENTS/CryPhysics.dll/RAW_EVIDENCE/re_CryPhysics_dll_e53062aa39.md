# Relatório de Engenharia Reversa — CryPhysics.dll

- **Sessão:** `re-3da977f054bd43929517626859c316df`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\CryPhysics.dll`
- **SHA-256:** `e53062aa39caedf01297dfb67f87980288186f8601ac65aee4a6a513d8f934d0`
- **Tamanho:** 1321984 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `6.2055`
- **Protegido/Empacotado:** `false`
- **Ghidra Executado:** `true` (versão `12.1.4`)
- **Totais Extraídos:** funções=1036, símbolos=15768, strings=245, xrefs=0, structs=50, call_edges=149, decompiled_fns=30, packet_flows=0, opcodes=0

## Funções Descompiladas (Ghidra DecompInterface)
### ``vector_constructor_iterator'` (`18001f0b0`) — `void `vector_constructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_ptr_void_ptr * param_4)`
- Callers (0): `` | Callees (0): ``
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

### ``vector_destructor_iterator'` (`18001f100`) — `void `vector_destructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_void_ptr * param_4)`
- Callers (0): `` | Callees (0): ``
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

### `CryModuleGetMemoryInfo` (`180128b10`) — `undefined CryModuleGetMemoryInfo()`
- Callers (0): `` | Callees (0): ``
```c

void CryModuleGetMemoryInfo(undefined8 *param_1)

{
                    /* 0x128b10  2  CryModuleGetMemoryInfo */
  *param_1 = DAT_18013e750;
  param_1[1] = DAT_18013e758;
  *(undefined4 *)(param_1 + 2) = DAT_18013e760;
  return;
}


```

### `CreatePhysicalWorld` (`180128b40`) — `undefined CreatePhysicalWorld()`
- Callers (0): `` | Callees (3): `thunk_FUN_18012a890, thunk_FUN_180129fd0, FUN_18003e5d0`
```c

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void CreatePhysicalWorld(longlong *param_1)

{
  longlong lVar1;
  int iVar2;
  undefined8 uVar3;
  
                    /* 0x128b40  1  CreatePhysicalWorld */
  DAT_18034d620 = param_1;
  _DAT_180317804 = (**(code **)(*param_1 + 0x78))();
  _DAT_180317804 = _DAT_180317804 & 1;
  iVar2 = 0;
  lVar1 = 0;
  do {
    uVar3 = thunk_FUN_180129fd0();
    *(undefined8 *)((longlong)&DAT_18034b620 + lVar1) = uVar3;
    uVar3 = thunk_FUN_18012a890();
    iVar2 = iVar2 + 2;
    *(undefined8 *)((longlong)&DAT_18034c620 + lVar1) = uVar3;
    lVar1 = lVar1 + 8;
  } while (iVar2 < 0x400);
  DAT_18013e750 = DAT_18013e750 + 0x85c0;
  DAT_18013e760 = DAT_18013e760 + 1;
  lVar1 = (*DAT_18013e770)(0x85c0);
  if (lVar1 != 0) {
    uVar3 = (**(code **)(*param_1 + 0x1c0))(param_1);
    FUN_18003e5d0(lVar1,uVar3);
  }
  return;
}


```

### `_Init_thread_abort` (`180129050`) — `undefined _Init_thread_abort()`
- Callers (0): `` | Callees (3): `EnterCriticalSection, LeaveCriticalSection, _Init_thread_notify`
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

### `_Init_thread_footer` (`180129080`) — `undefined _Init_thread_footer()`
- Callers (20): `FUN_180023b90, FUN_18007f740, FUN_180088710, FUN_1800d28f0, FUN_180047b20` | Callees (3): `EnterCriticalSection, LeaveCriticalSection, _Init_thread_notify`
```c

/* Library Function - Single Match
    _Init_thread_footer
   
   Library: Visual Studio 2017 Release */

void _Init_thread_footer(int *param_1)

{
  ulonglong uVar1;
  
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  uVar1 = (ulonglong)_tls_index;
  DAT_18013e7b0 = DAT_18013e7b0 + 1;
  *param_1 = DAT_18013e7b0;
  *(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + uVar1 * 8) + 4) = DAT_18013e7b0;
  LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  _Init_thread_notify();
  return;
}


```

### `_Init_thread_header` (`1801290e0`) — `undefined _Init_thread_header()`
- Callers (20): `FUN_180023b90, FUN_18007f740, FUN_180088710, FUN_1800d28f0, FUN_180047b20` | Callees (2): `EnterCriticalSection, _Init_thread_wait`
```c

/* Library Function - Single Match
    _Init_thread_header
   
   Library: Visual Studio 2017 Release */

void _Init_thread_header(int *param_1)

{
  EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
  do {
    if (*param_1 == 0) {
      *param_1 = -1;
LAB_180129134:
                    /* WARNING: Could not recover jumptable at 0x000180129140. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
      return;
    }
    if (*param_1 != -1) {
      *(undefined4 *)
       (*(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)_tls_index * 8) + 4) =
           DAT_18013e7b0;
      goto LAB_180129134;
    }
    _Init_thread_wait(100);
  } while( true );
}


```

### `_Init_thread_notify` (`180129158`) — `undefined _Init_thread_notify()`
- Callers (2): `_Init_thread_abort, _Init_thread_footer` | Callees (1): `SetEvent`
```c

/* WARNING: Switch with 1 destination removed at 0x000180129189 */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    _Init_thread_notify
   
   Library: Visual Studio 2017 Release */

void _Init_thread_notify(void)

{
  byte bVar1;
  
  if (DAT_18034d660 != (HANDLE)0x0) {
    SetEvent(DAT_18034d660);
                    /* WARNING: Could not recover jumptable at 0x0001801291a1. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    ResetEvent(DAT_18034d660);
    return;
  }
  bVar1 = (byte)DAT_18013e7e8 & 0x3f;
                    /* WARNING: Could not recover jumptable at 0x00018012b4b0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*(code *)((DAT_18013e7e8 ^ _DAT_18034d670) >> bVar1 |
            (DAT_18013e7e8 ^ _DAT_18034d670) << 0x40 - bVar1))(&DAT_18034d658);
  return;
}


```

### `_Init_thread_wait` (`1801291b8`) — `undefined _Init_thread_wait()`
- Callers (1): `_Init_thread_header` | Callees (2): `WaitForSingleObjectEx, LeaveCriticalSection`
```c

/* WARNING: Switch with 1 destination removed at 0x0001801291f6 */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    _Init_thread_wait
   
   Library: Visual Studio 2017 Release */

void _Init_thread_wait(DWORD param_1)

{
  byte bVar1;
  
  if (DAT_18034d660 != (HANDLE)0x0) {
    LeaveCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
    WaitForSingleObjectEx(DAT_18034d660,param_1,0);
                    /* WARNING: Could not recover jumptable at 0x000180129228. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    EnterCriticalSection((LPCRITICAL_SECTION)&DAT_18034d630);
    return;
  }
  bVar1 = (byte)DAT_18013e7e8 & 0x3f;
                    /* WARNING: Could not recover jumptable at 0x00018012b4b0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*(code *)((DAT_18013e7e8 ^ _DAT_18034d668) >> bVar1 |
            (DAT_18013e7e8 ^ _DAT_18034d668) << 0x40 - bVar1))
            (&DAT_18034d658,&DAT_18034d630,param_1);
  return;
}


```

### `_alloca_probe` (`180129240`) — `undefined _alloca_probe()`
- Callers (8): `FUN_1800aa750, FUN_180088710, FUN_18003d070, FUN_1800518c0, FUN_18007be20` | Callees (0): ``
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

### `__scrt_acquire_startup_lock` (`1801293a8`) — `undefined __scrt_acquire_startup_lock()`
- Callers (2): `FUN_180129a08, FUN_180129b24` | Callees (1): `__scrt_is_ucrt_dll_in_use`
```c

/* Library Function - Single Match
    __scrt_acquire_startup_lock
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

undefined8 __scrt_acquire_startup_lock(void)

{
  longlong lVar1;
  int iVar2;
  longlong lVar3;
  undefined8 uVar4;
  bool bVar5;
  
  iVar2 = __scrt_is_ucrt_dll_in_use();
  if (iVar2 == 0) {
LAB_1801293d6:
    uVar4 = 0;
  }
  else {
    do {
      lVar3 = 0;
      LOCK();
      bVar5 = DAT_18034d688 == 0;
      lVar1 = *(longlong *)((longlong)Self + 8);
      if (!bVar5) {
        lVar3 = DAT_18034d688;
        lVar1 = DAT_18034d688;
      }
      DAT_18034d688 = lVar1;
      UNLOCK();
      if (bVar5) goto LAB_1801293d6;
    } while (*(longlong *)((longlong)Self + 8) != lVar3);
    uVar4 = 1;
  }
  return uVar4;
}


```

### `__scrt_dllmain_after_initialize_c` (`1801293e4`) — `undefined __scrt_dllmain_after_initialize_c()`
- Callers (1): `FUN_180129a08` | Callees (5): `_configure_narrow_argv, __scrt_is_ucrt_dll_in_use, _initialize_narrow_environment, __isa_available_init, FUN_180129fb0`
```c

/* Library Function - Single Match
    __scrt_dllmain_after_initialize_c
   
   Library: Visual Studio 2017 Release */

undefined4 __scrt_dllmain_after_initialize_c(void)

{
  int iVar1;
  undefined4 uVar2;
  
  iVar1 = __scrt_is_ucrt_dll_in_use();
  if (iVar1 == 0) {
    uVar2 = FUN_180129fb0();
    iVar1 = _configure_narrow_argv(uVar2);
    if (iVar1 != 0) {
      return 0;
    }
    _initialize_narrow_environment();
  }
  else {
    __isa_available_init();
  }
  return 1;
}


```

### `__scrt_dllmain_exception_filter` (`180129470`) — `undefined __scrt_dllmain_exception_filter()`
- Callers (1): `FUN_18012b4fd` | Callees (3): `_guard_dispatch_icall, __scrt_is_ucrt_dll_in_use, _seh_filter_dll`
```c

/* Library Function - Single Match
    __scrt_dllmain_exception_filter
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_exception_filter
               (undefined8 param_1,int param_2,undefined8 param_3,undefined8 param_4,
               undefined4 param_5,undefined8 param_6)

{
  int iVar1;
  
  iVar1 = __scrt_is_ucrt_dll_in_use();
  if ((iVar1 == 0) && (param_2 == 1)) {
    (*(code *)PTR__guard_dispatch_icall_18012d270)(param_1,0,param_3);
  }
  _seh_filter_dll(param_5,param_6);
  return;
}


```

### `__scrt_dllmain_uninitialize_c` (`1801294d0`) — `undefined __scrt_dllmain_uninitialize_c()`
- Callers (1): `FUN_180129b24` | Callees (4): `__scrt_is_ucrt_dll_in_use, FUN_18012b49c, _execute_onexit_table, _cexit`
```c

/* Library Function - Single Match
    __scrt_dllmain_uninitialize_c
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_uninitialize_c(void)

{
  int iVar1;
  
  iVar1 = __scrt_is_ucrt_dll_in_use();
  if (iVar1 != 0) {
    _execute_onexit_table(&DAT_18034d698);
    return;
  }
  iVar1 = FUN_18012b49c();
  if (iVar1 == 0) {
    _cexit();
  }
  return;
}


```

### `__scrt_initialize_crt` (`180129514`) — `undefined __scrt_initialize_crt()`
- Callers (1): `FUN_180129a08` | Callees (3): `FUN_18012b494, FUN_18012b488, __isa_available_init`
```c

/* Library Function - Single Match
    __scrt_initialize_crt
   
   Library: Visual Studio 2017 Release */

undefined8 __scrt_initialize_crt(int param_1)

{
  char cVar1;
  
  if (param_1 == 0) {
    DAT_18034d690 = 1;
  }
  __isa_available_init();
  cVar1 = FUN_18012b488();
  if (cVar1 != '\0') {
    cVar1 = FUN_18012b488();
    if (cVar1 != '\0') {
      return 1;
    }
    FUN_18012b494(0);
  }
  return 0;
}


```

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `.text` | `0x1000` | 1222144 | 6.1311 |
| `TEXT` | `0x12C000` | 1536 | 5.3734 |
| `.rdata` | `0x12D000` | 66560 | 5.5781 |
| `.data` | `0x13E000` | 3584 | 2.7487 |
| `.pdata` | `0x34E000` | 20480 | 6.0238 |
| `_RDATA` | `0x353000` | 3584 | 7.1344 |
| `.rsrc` | `0x354000` | 512 | 4.7247 |
| `.reloc` | `0x355000` | 2560 | 5.3617 |
