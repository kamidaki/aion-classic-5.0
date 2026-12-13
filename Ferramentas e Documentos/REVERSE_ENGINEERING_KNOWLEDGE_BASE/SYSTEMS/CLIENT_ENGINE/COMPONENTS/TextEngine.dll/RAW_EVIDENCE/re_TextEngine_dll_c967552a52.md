# Relatório de Engenharia Reversa — TextEngine.dll

- **Sessão:** `re-f94f99e004264dd18583d9179e9c5b89`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\TextEngine.dll`
- **SHA-256:** `c967552a52992dc6a44e51bf1ce79365add151b7e237e5ddc8ca1fb43858abf8`
- **Tamanho:** 78848 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `4.2119`
- **Protegido/Empacotado:** `false`
- **Ghidra Executado:** `true` (versão `12.1.4`)
- **Totais Extraídos:** funções=240, símbolos=1462, strings=78, xrefs=0, structs=40, call_edges=75, decompiled_fns=30, packet_flows=0, opcodes=0

## Funções Descompiladas (Ghidra DecompInterface)
### `vsnprintf` (`180009120`) — `int vsnprintf(char * _DstBuf, size_t _MaxCount, char * _Format, va_list _ArgList)`
- Callers (0): `` | Callees (2): `__stdio_common_vsprintf, thunk_FUN_180009110`
```c

/* Library Function - Single Match
    vsnprintf
   
   Library: Visual Studio 2019 Release */

int __cdecl vsnprintf(char *_DstBuf,size_t _MaxCount,char *_Format,va_list _ArgList)

{
  int iVar1;
  ulonglong *puVar2;
  
  puVar2 = (ulonglong *)thunk_FUN_180009110();
  iVar1 = __stdio_common_vsprintf(*puVar2 | 1,_DstBuf,_MaxCount,_Format,0,_ArgList);
  if (iVar1 < 0) {
    iVar1 = -1;
  }
  return iVar1;
}


```

### `vsnprintf` (`1800091b0`) — `int vsnprintf(char * _DstBuf, size_t _MaxCount, char * _Format, va_list _ArgList)`
- Callers (0): `` | Callees (2): `thunk_FUN_180009110, __stdio_common_vswprintf`
```c

/* Library Function - Single Match
    vsnprintf
   
   Library: Visual Studio 2019 Release */

int __cdecl vsnprintf(char *_DstBuf,size_t _MaxCount,char *_Format,va_list _ArgList)

{
  int iVar1;
  ulonglong *puVar2;
  
  puVar2 = (ulonglong *)thunk_FUN_180009110();
  iVar1 = __stdio_common_vswprintf(*puVar2 | 1,_DstBuf,_MaxCount,_Format,0,_ArgList);
  if (iVar1 < 0) {
    iVar1 = -1;
  }
  return iVar1;
}


```

### `__scrt_acquire_startup_lock` (`180009358`) — `undefined8 __scrt_acquire_startup_lock(void)`
- Callers (0): `` | Callees (1): `__scrt_is_ucrt_dll_in_use`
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
LAB_180009386:
    uVar3 = uVar3 & 0xffffffffffffff00;
  }
  else {
    do {
      uVar3 = 0;
      LOCK();
      bVar2 = DAT_1800121c8 == 0;
      uVar1 = *(ulonglong *)((longlong)Self + 8);
      if (!bVar2) {
        uVar3 = DAT_1800121c8;
        uVar1 = DAT_1800121c8;
      }
      DAT_1800121c8 = uVar1;
      UNLOCK();
      if (bVar2) goto LAB_180009386;
    } while (*(ulonglong *)((longlong)Self + 8) != uVar3);
    uVar3 = CONCAT71((int7)(uVar3 >> 8),1);
  }
  return uVar3;
}


```

### `__scrt_dllmain_after_initialize_c` (`1800093a0`) — `undefined8 __scrt_dllmain_after_initialize_c(void)`
- Callers (0): `` | Callees (5): `_configure_narrow_argv, __isa_available_init, thunk_FUN_180009f98, _initialize_narrow_environment, __scrt_is_ucrt_dll_in_use`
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
    uVar3 = thunk_FUN_180009f98();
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

### `__scrt_dllmain_exception_filter` (`180009450`) — `undefined __scrt_dllmain_exception_filter(undefined8 param_1, int param_2, undefined8 param_3, undefined * param_4, undefined4 param_5, undefined8 param_6)`
- Callers (0): `` | Callees (3): `_guard_dispatch_icall, __scrt_is_ucrt_dll_in_use, _seh_filter_dll`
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
    (*(code *)PTR__guard_dispatch_icall_180015010)(param_1,0,param_3);
  }
  _seh_filter_dll(param_5,param_6);
  return;
}


```

### `__scrt_dllmain_uninitialize_c` (`1800094c8`) — `undefined __scrt_dllmain_uninitialize_c(void)`
- Callers (0): `` | Callees (4): `thunk_FUN_18000aad8, _cexit, _execute_onexit_table, __scrt_is_ucrt_dll_in_use`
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
    _execute_onexit_table(&DAT_1800121d8);
    return;
  }
  uVar2 = thunk_FUN_18000aad8();
  if ((int)uVar2 == 0) {
    _cexit();
  }
  return;
}


```

### `__scrt_initialize_crt` (`180009520`) — `undefined8 __scrt_initialize_crt(int param_1)`
- Callers (0): `` | Callees (4): `thunk_FUN_18000aac4, thunk_FUN_18000aad0, __isa_available_init, thunk_FUN_18000aac4`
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
    DAT_1800121d0 = 1;
  }
  __isa_available_init();
  cVar1 = thunk_FUN_18000aac4();
  uVar2 = extraout_var;
  if (cVar1 != '\0') {
    cVar1 = thunk_FUN_18000aac4();
    if (cVar1 != '\0') {
      return CONCAT71(extraout_var_00,1);
    }
    thunk_FUN_18000aad0();
    uVar2 = extraout_var_01;
  }
  return (ulonglong)uVar2 << 8;
}


```

### `__scrt_is_nonwritable_in_current_image` (`18000968c`) — `ulonglong __scrt_is_nonwritable_in_current_image(longlong param_1)`
- Callers (0): `` | Callees (0): ``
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
         param_1 - 0x180000000U < uVar3)) goto LAB_180009703;
    }
    lVar5 = 0;
LAB_180009703:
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

### `__scrt_release_startup_lock` (`18000974c`) — `undefined __scrt_release_startup_lock(char param_1)`
- Callers (0): `` | Callees (1): `__scrt_is_ucrt_dll_in_use`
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
    DAT_1800121c8 = 0;
    UNLOCK();
  }
  return;
}


```

### `__scrt_uninitialize_crt` (`18000977c`) — `undefined1 __scrt_uninitialize_crt(undefined8 param_1, char param_2)`
- Callers (0): `` | Callees (2): `thunk_FUN_18000aad0, thunk_FUN_18000aad0`
```c

/* Library Function - Single Match
    __scrt_uninitialize_crt
   
   Libraries: Visual Studio 2015 Release, Visual Studio 2017 Release */

undefined1 __scrt_uninitialize_crt(undefined8 param_1,char param_2)

{
  if ((DAT_1800121d0 == '\0') || (param_2 == '\0')) {
    thunk_FUN_18000aad0();
    thunk_FUN_18000aad0();
  }
  return 1;
}


```

### `_onexit` (`1800097b4`) — `_onexit_t _onexit(_onexit_t _Func)`
- Callers (0): `` | Callees (2): `_register_onexit_function, _crt_atexit`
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
  
  bVar2 = (byte)DAT_180012078 & 0x3f;
  if (((DAT_180012078 ^ _DAT_1800121d8) >> bVar2 | (DAT_180012078 ^ _DAT_1800121d8) << 0x40 - bVar2)
      == 0xffffffffffffffff) {
    iVar1 = _crt_atexit();
  }
  else {
    iVar1 = _register_onexit_function(&DAT_1800121d8,_Func);
  }
  p_Var3 = (_onexit_t)0x0;
  if (iVar1 == 0) {
    p_Var3 = _Func;
  }
  return p_Var3;
}


```

### `atexit` (`18000985c`) — `int atexit(_func_5014 * param_1)`
- Callers (0): `` | Callees (1): `_onexit`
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

### `__GSHandlerCheck` (`180009878`) — `undefined8 __GSHandlerCheck(undefined8 param_1, undefined8 param_2, undefined8 param_3, longlong param_4)`
- Callers (0): `` | Callees (1): `__GSHandlerCheckCommon`
```c

/* Library Function - Single Match
    __GSHandlerCheck
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

undefined8
__GSHandlerCheck(undefined8 param_1,undefined8 param_2,undefined8 param_3,longlong param_4)

{
  __GSHandlerCheckCommon(param_2,param_4);
  return 1;
}


```

### `__GSHandlerCheckCommon` (`18000989c`) — `ulonglong __GSHandlerCheckCommon(undefined8 param_1, longlong param_2)`
- Callers (0): `` | Callees (1): `__security_check_cookie`
```c

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* Library Function - Single Match
    __GSHandlerCheckCommon
   
   Libraries: Visual Studio 2017 Release, Visual Studio 2019 Release */

ulonglong __GSHandlerCheckCommon(undefined8 param_1,longlong param_2)

{
  ulonglong uVar1;
  ulonglong uVar2;
  
  uVar2 = (ulonglong)*(uint *)(*(longlong *)(param_2 + 0x10) + 8);
  uVar1 = *(ulonglong *)(param_2 + 8);
  if ((*(byte *)(uVar2 + 3 + uVar1) & 0xf) != 0) {
    uVar1 = (ulonglong)(*(byte *)(uVar2 + 3 + uVar1) & 0xfffffff0);
  }
  return uVar1;
}


```

### `__security_check_cookie` (`180009920`) — `void __security_check_cookie(uintptr_t _StackCookie)`
- Callers (0): `` | Callees (1): `__report_gsfailure`
```c

/* WARNING: This is an inlined function */
/* Library Function - Single Match
    __security_check_cookie
   
   Libraries: Visual Studio 2015, Visual Studio 2017, Visual Studio 2019 */

void __cdecl __security_check_cookie(uintptr_t _StackCookie)

{
  if ((_StackCookie == DAT_180012078) && ((short)(_StackCookie >> 0x30) == 0)) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __report_gsfailure(_StackCookie);
}


```

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `.text` | `0x1000` | 56832 | 4.0515 |
| `.rdata` | `0xF000` | 11264 | 2.3371 |
| `.data` | `0x12000` | 512 | 1.7266 |
| `.pdata` | `0x13000` | 2560 | 3.9808 |
| `.idata` | `0x14000` | 4096 | 2.8798 |
| `.00cfg` | `0x15000` | 512 | 0.1552 |
| `.rsrc` | `0x16000` | 1536 | 2.1397 |
| `.reloc` | `0x17000` | 512 | 0.4146 |
