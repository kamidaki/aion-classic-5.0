# Relatório de Engenharia Reversa — CryScriptSystem.dll

- **Sessão:** `re-439827419b40400dbb3260b48cbe7876`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\CryScriptSystem.dll`
- **SHA-256:** `45cffb70e2733c01c47d9d6b7c8a93fef125aaf26a42dedae2dd2d10473b8c59`
- **Tamanho:** 190464 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `6.2593`
- **Protegido/Empacotado:** `false`
- **Ghidra Executado:** `true` (versão `12.1.4`)
- **Totais Extraídos:** funções=787, símbolos=6771, strings=493, xrefs=0, structs=56, call_edges=139, decompiled_fns=36, packet_flows=0, opcodes=0

## Funções Descompiladas (Ghidra DecompInterface)
### `CreateScriptSystem` (`1800054d0`) — `longlong * CreateScriptSystem(undefined8 param_1, longlong param_2, longlong param_3, undefined8 param_4)`
- Callers (0): `` | Callees (21): `FUN_180011c30, FUN_180001160, FUN_180009d20, FUN_18001aed0, FUN_18001da50`
```c

longlong *
CreateScriptSystem(undefined8 param_1,longlong param_2,longlong param_3,undefined8 param_4)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  code *pcVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  char cVar8;
  undefined7 uVar9;
  
                    /* 0x54d0  1  CreateScriptSystem */
  uVar9 = (undefined7)((ulonglong)param_4 >> 8);
  lVar6 = param_3;
  cVar8 = (char)param_4;
  DAT_18002d1e0 = param_1;
  plVar2 = (longlong *)FUN_180001160(0x100);
  plVar5 = (longlong *)0x0;
  if (plVar2 != (longlong *)0x0) {
    *plVar2 = (longlong)CScriptSystem::vftable;
    plVar2[8] = 0;
    plVar2[9] = 0xf;
    *(undefined1 *)(plVar2 + 6) = 0;
    FUN_180001230(plVar2 + 10);
    plVar2[0xc] = 0;
    plVar2[0xd] = 0;
    lVar3 = FUN_180009d60();
    plVar2[0xc] = lVar3;
    plVar2[0xf] = 0;
    plVar2[0x10] = 0;
    plVar2[0x11] = 0;
    plVar2[0x12] = 0;
    plVar2[0x13] = 0;
    lVar3 = FUN_180009d20();
    plVar2[0x12] = lVar3;
    plVar2[0x17] = 0;
    plVar2[0x18] = 0xf;
    *(undefined1 *)(plVar2 + 0x15) = 0;
    plVar2[0x1b] = 0;
    plVar2[0x1c] = 0xf;
    *(undefined1 *)(plVar2 + 0x19) = 0;
    *(undefined4 *)(plVar2 + 0x1f) = 1;
    plVar2[1] = 0;
    *(undefined1 *)(plVar2 + 2) = 0;
    plVar2[0x1e] = 0;
    *(undefined4 *)(plVar2 + 5) = 0;
    *(undefined4 *)((longlong)plVar2 + 0xec) = 3;
    *(undefined4 *)(plVar2 + 0x14) = 0;
    plVar5 = plVar2;
  }
  pcVar4 = (code *)0x0;
  plVar5[0xe] = param_2;
  lVar3 = FUN_18001aed0((ulonglong *)0x0,0);
  plVar5[1] = lVar3;
  *(bool *)(plVar5 + 2) = param_3 != 0;
  plVar5[0x1e] = param_3;
  if (((ulonglong *)plVar5[1] != (ulonglong *)0x0) && (param_3 != 0)) {
    FUN_180010f70((ulonglong *)plVar5[1]);
    FUN_180011c40(plVar5[1],FUN_180008ed0);
    pcVar4 = FUN_180008e30;
    FUN_180011c30(plVar5[1],FUN_180008e30);
  }
  if ((char)param_4 != '\0') {
    FUN_18000d130((ulonglong *)plVar5[1],pcVar4,lVar6,(uint *)CONCAT71(uVar9,cVar8));
    FUN_18001b580((ulonglong *)plVar5[1]);
    FUN_180017070((ulonglong *)plVar5[1],pcVar4,lVar6,(uint *)CONCAT71(uVar9,cVar8));
    FUN_180013c80((ulonglong *)plVar5[1],pcVar4,lVar6,(uint *)CONCAT71(uVar9,cVar8));
    FUN_18000f250((ulonglong *)plVar5[1]);
  }
  FUN_180021980((ulonglong *)plVar5[1],pcVar4,lVar6,CONCAT71(uVar9,cVar8));
  plVar2 = plVar5;
  FUN_18000c520(plVar5[1],plVar5);
  FUN_180013c80((ulonglong *)plVar5[1],plVar2,lVar6,(uint *)CONCAT71(uVar9,cVar8));
  FUN_180005bb0((longlong)plVar5,(char)plVar5[2],lVar6,(uint *)CONCAT71(uVar9,cVar8));
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)((longlong)plVar5 + 0x1c) = iVar1;
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)(plVar5 + 4) = iVar1;
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)((longlong)plVar5 + 0x24) = iVar1;
  uVar7 = 0xffffffff;
  iVar1 = FUN_18000bed0((ulonglong *)plVar5[1],(void *)0x0,0xffffffff,CONCAT71(uVar9,cVar8));
  *(int *)(plVar5 + 5) = iVar1;
  FUN_18000c460((ulonglong *)plVar5[1],plVar5,uVar7,(uint *)CONCAT71(uVar9,cVar8));
  thunk_FUN_180020910((ulonglong *)plVar5[1],FUN_180008d90,1);
  FUN_18001da50((longlong *)plVar5[1],*(uint *)(plVar5 + 5),0x180025470,CONCAT71(uVar9,cVar8));
  if (plVar5[1] == 0) {
    (**(code **)(*plVar5 + 0x188))(plVar5);
  }
  return plVar5;
}


```

### `deallocate` (`18000a4c0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@1800232a0` | Callees (2): `FUN_180022028, _invalid_parameter_noinfo_noreturn`
```c

/* Library Function - Multiple Matches With Same Base Name
    public: void __cdecl std::_Parallelism_allocator<unsigned __int64>::deallocate(unsigned __int64
   * __ptr64 const,unsigned __int64) __ptr64
    public: void __cdecl std::allocator<struct CHN * __ptr64>::deallocate(struct CHN * __ptr64 *
   __ptr64 const,unsigned __int64) __ptr64
    public: void __cdecl std::allocator<struct `void __cdecl
   phmap::container_internal::Deallocate<8,class std::allocator<struct std::pair<unsigned long const
   ,struct TPI1::PRECEX * __ptr64> > >(class std::allocator<struct std::pair<unsigned long const
   ,struct TPI1::PRECEX * __ptr64> > * __ptr64,void * __ptr64,unsigned
   __int64)'::`2'::M>::deallocate(struct `void __cdecl phmap::container_internal::Deallocate<8,class
   std::allocator<struct std::pair<unsigned long const ,struct TPI1::PRECEX * __ptr64> > >(class
   std::allocator<struct std::pair<unsigned long const ,struct TPI1::PRECEX * __ptr64> > *
   __ptr64,void * __ptr64,unsigned __int64)'::`2'::M * __ptr64 const,unsigned __int64) __ptr64
    public: void __cdecl std::allocator<struct `void __cdecl
   phmap::container_internal::Deallocate<8,class std::allocator<struct std::pair<unsigned long const
   ,struct TYPTYPE * __ptr64> > >(class std::allocator<struct std::pair<unsigned long const ,struct
   TYPTYPE * __ptr64> > * __ptr64,void * __ptr64,unsigned __int64)'::`2'::M>::deallocate(struct
   `void __cdecl phmap::container_internal::Deallocate<8,class std::allocator<struct
   std::pair<unsigned long const ,struct TYPTYPE * __ptr64> > >(class std::allocator<struct
   std::pair<unsigned long const ,struct TYPTYPE * __ptr64> > * __ptr64,void * __ptr64,unsigned
   __int64)'::`2'::M * __ptr64 const,unsigned __int64) __ptr64
     16 names - too many to list
   
   Library: Visual Studio 2019 Release */

void deallocate(undefined8 param_1,longlong param_2,longlong param_3)

{
  if ((0xfff < (ulonglong)(param_3 * 8)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180022028();
  return;
}


```

### `deallocate` (`18000a510`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@1800232f0` | Callees (2): `FUN_180022028, _invalid_parameter_noinfo_noreturn`
```c

/* Library Function - Multiple Matches With Same Base Name
    public: void __cdecl std::allocator<struct `protected: int __cdecl GSI1::readHash(unsigned
   short,long,long) __ptr64'::`2'::FileSymbolInfo>::deallocate(struct `protected: int __cdecl
   GSI1::readHash(unsigned short,long,long) __ptr64'::`2'::FileSymbolInfo * __ptr64 const,unsigned
   __int64) __ptr64
    public: void __cdecl std::allocator<struct GSISymbolEntry>::deallocate(struct GSISymbolEntry *
   __ptr64 const,unsigned __int64) __ptr64
   
   Library: Visual Studio 2019 Release */

void deallocate(undefined8 param_1,longlong param_2,longlong param_3)

{
  if ((0xfff < (ulonglong)(param_3 * 0x28)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180022028();
  return;
}


```

### `FID_conflict:sprintf_s` (`18000a840`) — `int FID_conflict:sprintf_s(wchar_t * _Dst, size_t _SizeInWords, wchar_t * _Format, ...)`
- Callers (1): `FUN_180008560` | Callees (2): `FUN_1800054c0, __stdio_common_vsprintf_s`
```c

/* Library Function - Multiple Matches With Different Base Names
    sprintf_s
    swprintf_s
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

int __cdecl FID_conflict_sprintf_s(wchar_t *_Dst,size_t _SizeInWords,wchar_t *_Format,...)

{
  int iVar1;
  undefined8 *puVar2;
  undefined8 in_R9;
  undefined8 local_res20;
  
  local_res20 = in_R9;
  puVar2 = (undefined8 *)FUN_1800054c0();
  iVar1 = __stdio_common_vsprintf_s(*puVar2,_Dst,_SizeInWords,_Format,0,&local_res20);
  if (iVar1 < 0) {
    iVar1 = -1;
  }
  return iVar1;
}


```

### `__scrt_acquire_startup_lock` (`180021c0c`) — `undefined8 __scrt_acquire_startup_lock(void)`
- Callers (2): `FUN_180022754, FUN_180022638` | Callees (1): `__scrt_is_ucrt_dll_in_use`
```c

/* Library Function - Single Match
    __scrt_acquire_startup_lock
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

ulonglong __scrt_acquire_startup_lock(void)

{
  ulonglong uVar1;
  bool bVar2;
  undefined7 extraout_var;
  ulonglong uVar3;
  
  bVar2 = __scrt_is_ucrt_dll_in_use();
  uVar3 = CONCAT71(extraout_var,bVar2);
  if ((int)uVar3 == 0) {
LAB_180021c3a:
    uVar3 = uVar3 & 0xffffffffffffff00;
  }
  else {
    do {
      uVar3 = 0;
      LOCK();
      bVar2 = DAT_18002d340 == 0;
      uVar1 = *(ulonglong *)((longlong)Self + 8);
      if (!bVar2) {
        uVar3 = DAT_18002d340;
        uVar1 = DAT_18002d340;
      }
      DAT_18002d340 = uVar1;
      UNLOCK();
      if (bVar2) goto LAB_180021c3a;
    } while (*(ulonglong *)((longlong)Self + 8) != uVar3);
    uVar3 = CONCAT71((int7)(uVar3 >> 8),1);
  }
  return uVar3;
}


```

### `__scrt_dllmain_after_initialize_c` (`180021c48`) — `undefined8 __scrt_dllmain_after_initialize_c(void)`
- Callers (1): `FUN_180022638` | Callees (5): `_initialize_narrow_environment, __scrt_is_ucrt_dll_in_use, __isa_available_init, _configure_narrow_argv, FUN_180022af8`
```c

/* Library Function - Single Match
    __scrt_dllmain_after_initialize_c
   
   Library: Visual Studio 2017 Release */

undefined8 __scrt_dllmain_after_initialize_c(void)

{
  bool bVar1;
  undefined7 extraout_var;
  undefined8 uVar2;
  ulonglong uVar3;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if ((int)CONCAT71(extraout_var,bVar1) == 0) {
    uVar3 = FUN_180022af8();
    uVar3 = _configure_narrow_argv(uVar3 & 0xffffffff);
    if ((int)uVar3 != 0) {
      return uVar3 & 0xffffffffffffff00;
    }
    uVar2 = _initialize_narrow_environment();
  }
  else {
    uVar2 = __isa_available_init();
  }
  return CONCAT71((int7)((ulonglong)uVar2 >> 8),1);
}


```

### `__scrt_dllmain_exception_filter` (`180021cd4`) — `undefined __scrt_dllmain_exception_filter(undefined8 param_1, int param_2, undefined8 param_3, undefined * param_4, undefined4 param_5, undefined8 param_6)`
- Callers (1): `FUN_1800233c5` | Callees (3): `__scrt_is_ucrt_dll_in_use, _guard_dispatch_icall, _seh_filter_dll`
```c

/* Library Function - Single Match
    __scrt_dllmain_exception_filter
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_exception_filter
               (undefined8 param_1,int param_2,undefined8 param_3,undefined *param_4,
               undefined4 param_5,undefined8 param_6)

{
  bool bVar1;
  undefined7 extraout_var;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if (((int)CONCAT71(extraout_var,bVar1) == 0) && (param_2 == 1)) {
    (*(code *)PTR__guard_dispatch_icall_180024498)(param_1,0,param_3);
  }
  _seh_filter_dll(param_5,param_6);
  return;
}


```

### `__scrt_dllmain_uninitialize_c` (`180021d34`) — `undefined __scrt_dllmain_uninitialize_c(void)`
- Callers (1): `FUN_180022754` | Callees (4): `__scrt_is_ucrt_dll_in_use, FUN_180023248, _execute_onexit_table, _cexit`
```c

/* Library Function - Single Match
    __scrt_dllmain_uninitialize_c
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_dllmain_uninitialize_c(void)

{
  bool bVar1;
  undefined7 extraout_var;
  undefined8 uVar2;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if ((int)CONCAT71(extraout_var,bVar1) != 0) {
    _execute_onexit_table(&DAT_18002d350);
    return;
  }
  uVar2 = FUN_180023248();
  if ((int)uVar2 == 0) {
    _cexit();
  }
  return;
}


```

### `__scrt_initialize_crt` (`180021d78`) — `undefined8 __scrt_initialize_crt(int param_1)`
- Callers (1): `FUN_180022638` | Callees (3): `__isa_available_init, FUN_180023234, FUN_180023240`
```c

/* Library Function - Single Match
    __scrt_initialize_crt
   
   Library: Visual Studio 2017 Release */

longlong __scrt_initialize_crt(int param_1)

{
  char cVar1;
  uint7 extraout_var;
  uint7 uVar2;
  undefined7 extraout_var_00;
  uint7 extraout_var_01;
  
  if (param_1 == 0) {
    DAT_18002d348 = 1;
  }
  __isa_available_init();
  cVar1 = FUN_180023234();
  uVar2 = extraout_var;
  if (cVar1 != '\0') {
    cVar1 = FUN_180023234();
    if (cVar1 != '\0') {
      return CONCAT71(extraout_var_00,1);
    }
    FUN_180023240();
    uVar2 = extraout_var_01;
  }
  return (ulonglong)uVar2 << 8;
}


```

### `__scrt_is_nonwritable_in_current_image` (`180021e9c`) — `ulonglong __scrt_is_nonwritable_in_current_image(longlong param_1)`
- Callers (1): `FUN_180022638` | Callees (0): ``
```c

/* Library Function - Single Match
    __scrt_is_nonwritable_in_current_image
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

ulonglong __scrt_is_nonwritable_in_current_image(longlong param_1)

{
  longlong lVar1;
  ulonglong uVar2;
  ulonglong uVar3;
  uint7 uVar4;
  longlong lVar5;
  
  uVar3 = 0x5a4d;
  if (((IMAGE_DOS_HEADER_180000000.e_magic == (char  [2])0x5a4d) &&
      (uVar2 = (ulonglong)(int)IMAGE_DOS_HEADER_180000000.e_lfanew, uVar3 = uVar2,
      *(int *)(uVar2 + 0x180000000) == 0x4550)) &&
     (uVar3 = 0x20b,
     *(short *)((longlong)IMAGE_DOS_HEADER_180000000.e_res_4_ + (uVar2 - 4)) == 0x20b)) {
    lVar5 = uVar2 + 0x180000018 +
            (ulonglong)*(ushort *)((longlong)IMAGE_DOS_HEADER_180000000.e_res_4_ + (uVar2 - 8));
    uVar3 = (ulonglong)*(ushort *)(IMAGE_DOS_HEADER_180000000.e_magic + uVar2 + 6);
    lVar1 = lVar5 + uVar3 * 0x28;
    for (; lVar5 != lVar1; lVar5 = lVar5 + 0x28) {
      if (((ulonglong)*(uint *)(lVar5 + 0xc) <= param_1 - 0x180000000U) &&
         (uVar3 = (ulonglong)(*(int *)(lVar5 + 8) + *(uint *)(lVar5 + 0xc)),
         param_1 - 0x180000000U < uVar3)) goto LAB_180021f13;
    }
    lVar5 = 0;
LAB_180021f13:
    if (lVar5 == 0) {
      uVar3 = uVar3 & 0xffffffffffffff00;
    }
    else {
      uVar4 = (uint7)(uVar3 >> 8);
      if (*(int *)(lVar5 + 0x24) < 0) {
        uVar3 = (ulonglong)uVar4 << 8;
      }
      else {
        uVar3 = CONCAT71(uVar4,1);
      }
    }
  }
  else {
    uVar3 = uVar3 & 0xffffffffffffff00;
  }
  return uVar3;
}


```

### `__scrt_release_startup_lock` (`180021f38`) — `undefined __scrt_release_startup_lock(char param_1)`
- Callers (4): `FUN_180023392, FUN_180022754, FUN_1800233a9, FUN_180022638` | Callees (1): `__scrt_is_ucrt_dll_in_use`
```c

/* Library Function - Single Match
    __scrt_release_startup_lock
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release, Visual Studio 2019 Release */

void __scrt_release_startup_lock(char param_1)

{
  bool bVar1;
  undefined3 extraout_var;
  
  bVar1 = __scrt_is_ucrt_dll_in_use();
  if ((CONCAT31(extraout_var,bVar1) != 0) && (param_1 == '\0')) {
    LOCK();
    DAT_18002d340 = 0;
    UNLOCK();
  }
  return;
}


```

### `__scrt_uninitialize_crt` (`180021f5c`) — `undefined1 __scrt_uninitialize_crt(undefined8 param_1, char param_2)`
- Callers (1): `FUN_180022754` | Callees (1): `FUN_180023240`
```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined8 param_1,char param_2)

{
  if ((DAT_18002d348 == '\0') || (param_2 == '\0')) {
    FUN_180023240();
    FUN_180023240();
  }
  return 1;
}


```

### `_onexit` (`180021f88`) — `_onexit_t _onexit(_onexit_t _Func)`
- Callers (1): `atexit` | Callees (2): `_crt_atexit, _register_onexit_function`
```c

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Library Function - Single Match
    _onexit
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

_onexit_t __cdecl _onexit(_onexit_t _Func)

{
  int iVar1;
  byte bVar2;
  _onexit_t p_Var3;
  
  bVar2 = (byte)DAT_18002d0a0 & 0x3f;
  if (((DAT_18002d0a0 ^ _DAT_18002d350) >> bVar2 | (DAT_18002d0a0 ^ _DAT_18002d350) << 0x40 - bVar2)
      == 0xffffffffffffffff) {
    iVar1 = _crt_atexit();
  }
  else {
    iVar1 = _register_onexit_function(&DAT_18002d350,_Func);
  }
  p_Var3 = (_onexit_t)0x0;
  if (iVar1 == 0) {
    p_Var3 = _Func;
  }
  return p_Var3;
}


```

### `atexit` (`180022010`) — `int atexit(_func_5014 * param_1)`
- Callers (3): `FUN_180001000, FUN_180009010, FUN_1800220d4` | Callees (1): `_onexit`
```c

/* Library Function - Single Match
    atexit
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

int __cdecl atexit(_func_5014 *param_1)

{
  _onexit_t p_Var1;
  
  p_Var1 = _onexit((_onexit_t)param_1);
  return (p_Var1 != (_onexit_t)0x0) - 1;
}


```

### `_alloca_probe` (`180022080`) — `undefined _alloca_probe(void)`
- Callers (2): `FUN_1800053e0, FUN_180005340` | Callees (0): ``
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

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `.text` | `0x1000` | 140800 | 6.1783 |
| `.rdata` | `0x24000` | 35840 | 5.1743 |
| `.data` | `0x2D000` | 512 | 2.9860 |
| `.pdata` | `0x2E000` | 10240 | 5.3676 |
| `.rsrc` | `0x31000` | 512 | 4.7247 |
| `.reloc` | `0x32000` | 1536 | 5.1668 |
