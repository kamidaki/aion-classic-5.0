# Relatório de Engenharia Reversa — CryEntitySystem.dll

- **Sessão:** `re-4e788051beb04d2e82db7a6822ed644e`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\CryEntitySystem.dll`
- **SHA-256:** `a65807f4160c029900363a84b6ca1ec600251040f5afd38ce3adea592272cf22`
- **Tamanho:** 462336 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `6.2307`
- **Protegido/Empacotado:** `false`
- **Ghidra Executado:** `true` (versão `12.1.4`)
- **Totais Extraídos:** funções=1269, símbolos=11588, strings=541, xrefs=3, structs=54, call_edges=317, decompiled_fns=80, packet_flows=0, opcodes=0

## Funções Descompiladas (Ghidra DecompInterface)
### `FUN_180052ad0` (`180052ad0`) — `undefined1 * FUN_180052ad0(longlong * param_1, char * param_2, undefined4 param_3, undefined4 param_4, float param_5, undefined8 param_6, uint param_7, longlong param_8)`
- Callers (0): `` | Callees (5): `FUN_180054170, strncpy, strstr, _Init_thread_header, _Init_thread_footer`
```c

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined1 *
FUN_180052ad0(longlong *param_1,char *param_2,undefined4 param_3,undefined4 param_4,float param_5,
             undefined8 param_6,uint param_7,longlong param_8)

{
  longlong lVar1;
  undefined4 *puVar2;
  char cVar3;
  char *pcVar4;
  longlong *plVar5;
  undefined1 *puVar6;
  undefined4 *puVar7;
  undefined8 *puVar8;
  longlong *local_res8;
  undefined1 local_298 [16];
  undefined8 *local_288;
  undefined1 local_278 [16];
  undefined8 *local_268;
  undefined4 uStack_259;
  undefined1 local_254 [255];
  undefined1 local_155;
  char local_148 [259];
  undefined1 local_45;
  
  puVar6 = (undefined1 *)register0x00000020;
  if (((param_1[5] != 0) && (param_1[4] != 0)) && (param_1[0xc] != 0)) {
    puVar8 = (undefined8 *)0x0;
    lVar1 = *(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)_tls_index * 8);
    if ((*(int *)(lVar1 + 4) < DAT_180074910) &&
       (_Init_thread_header(&DAT_180074910), DAT_180074910 == -1)) {
      DAT_180074590 = (longlong *)param_1[3];
      _DAT_1800746e8 = 0;
      _DAT_1800747f0 = 0;
      _DAT_1800748f8 = 0;
      _DAT_1800745d8 = 0;
      _DAT_180074900 = 0;
      _DAT_1800745e0 = 0;
      _DAT_180074908 = 0;
      _DAT_1800745e4 = 0xe;
      _DAT_1800745a8 = 0;
      _DAT_1800745a0 = 0;
      _DAT_1800745c0 = 0;
      _DAT_1800745b8 = 0;
      _DAT_1800745b0 = 0;
      _DAT_180074598 = "CLipSync::LoadDialog";
      plVar5 = (longlong *)(**(code **)(*DAT_180074590 + 0x1f0))();
      (**(code **)(*plVar5 + 8))(plVar5,&DAT_180074590);
      _Init_thread_footer(&DAT_180074910);
    }
    local_268 = puVar8;
    if (DAT_18006e350 != '\0') {
      local_268 = &DAT_180074590;
    }
    if (local_268 != (undefined8 *)0x0) {
      (**(code **)(*(longlong *)*local_268 + 0x358))((longlong *)*local_268,local_278);
    }
    if ((*(int *)(lVar1 + 4) < DAT_180074ca0) &&
       (_Init_thread_header(&DAT_180074ca0), DAT_180074ca0 == -1)) {
      DAT_180074920 = (longlong *)param_1[3];
      _DAT_180074a78 = 0;
      _DAT_180074b80 = 0;
      _DAT_180074c88 = 0;
      _DAT_180074968 = 0;
      _DAT_180074c90 = 0;
      _DAT_180074970 = 0;
      _DAT_180074c98 = 0;
      _DAT_180074974 = 0xe;
      _DAT_180074938 = 0;
      _DAT_180074930 = 0;
      _DAT_180074950 = 0;
      _DAT_180074948 = 0;
      _DAT_180074940 = 0;
      _DAT_180074928 = "LoadDialog: Unload previous dialog";
      plVar5 = (longlong *)(**(code **)(*DAT_180074920 + 0x1f0))();
      (**(code **)(*plVar5 + 8))(plVar5,&DAT_180074920);
      _Init_thread_footer(&DAT_180074ca0);
    }
    local_288 = puVar8;
    if (DAT_18006e350 != '\0') {
      local_288 = &DAT_180074920;
    }
    if (local_288 != (undefined8 *)0x0) {
      (**(code **)(*(longlong *)*local_288 + 0x358))((longlong *)*local_288,local_298);
    }
    (**(code **)(*param_1 + 0x28))(param_1);
    if (local_288 != (undefined8 *)0x0) {
      (**(code **)(*(longlong *)*local_288 + 0x360))((longlong *)*local_288,local_298);
    }
    param_1[0x25] = param_8;
    *(undefined1 *)((longlong)param_1 + 0x9b) = 0;
    strncpy(local_148,param_2,0x104);
    local_45 = 0;
    strncpy((char *)((longlong)&uStack_259 + 1),param_2,0x104);
    local_155 = 0;
    pcVar4 = strstr((char *)((longlong)&uStack_259 + 1),".");
    if (pcVar4 != (char *)0x0) {
      *pcVar4 = '\0';
    }
    puVar2 = &uStack_259;
    do {
      puVar7 = puVar2;
      puVar2 = (undefined4 *)((longlong)puVar7 + 1);
    } while (*(char *)((longlong)puVar7 + 1) != '\0');
    *(undefined4 *)((longlong)puVar7 + 1) = DAT_18006073c;
    *(undefined1 *)((longlong)puVar7 + 5) = DAT_180060740;
    if ((*(int *)(lVar1 + 4) < DAT_180075030) &&
       (_Init_thread_header(&DAT_180075030), DAT_180075030 == -1)) {
      DAT_180074cb0 = (longlong *)param_1[3];
      _DAT_180074e08 = 0;
      _DAT_180074f10 = 0;
      _DAT_180075018 = 0;
      _DAT_180074cf8 = 0;
      _DAT_180075020 = 0;
      _DAT_180074d00 = 0;
```

### `CreateEntitySystem` (`180001200`) — `longlong * CreateEntitySystem(longlong * param_1)`
- Callers (0): `` | Callees (2): `FUN_180043e70, FUN_180044e50`
```c

longlong * CreateEntitySystem(longlong *param_1)

{
  undefined8 *puVar1;
  longlong *plVar2;
  undefined8 uVar3;
  
                    /* 0x1200  1  CreateEntitySystem */
  DAT_18006d000 = DAT_18006d000 + 0x2d8;
  DAT_18006d010 = DAT_18006d010 + 1;
  DAT_18006e370 = param_1;
  puVar1 = (undefined8 *)(*DAT_18006d020)(0x2d8);
  if (puVar1 == (undefined8 *)0x0) {
    plVar2 = (longlong *)0x0;
  }
  else {
    plVar2 = FUN_180043e70(puVar1,param_1);
  }
  uVar3 = FUN_180044e50((longlong)plVar2,param_1);
  if ((char)uVar3 == '\0') {
    (**(code **)(*plVar2 + 0xc0))(plVar2);
    return (longlong *)0x0;
  }
  return plVar2;
}


```

### `CryModuleGetMemoryInfo` (`180001290`) — `undefined CryModuleGetMemoryInfo(undefined8 * param_1)`
- Callers (0): `` | Callees (0): ``
```c

void CryModuleGetMemoryInfo(undefined8 *param_1)

{
                    /* 0x1290  2  CryModuleGetMemoryInfo */
  *param_1 = DAT_18006d000;
  param_1[1] = DAT_18006d008;
  *(undefined4 *)(param_1 + 2) = DAT_18006d010;
  return;
}


```

### ``vector_constructor_iterator'` (`180001300`) — `void `vector_constructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_ptr_void_ptr * param_4)`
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

### ``vector_destructor_iterator'` (`180001350`) — `void `vector_destructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_void_ptr * param_4)`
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

### `FID_conflict:_Change_array` (`18001aad0`) — `undefined FID_conflict:_Change_array(longlong * param_1, longlong param_2, longlong param_3, longlong param_4)`
- Callers (2): `FUN_180016830, FUN_18001bb10` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
```c

/* Library Function - Multiple Matches With Different Base Names
    private: void __cdecl std::vector<struct CHN * __ptr64,class std::allocator<struct CHN *
   __ptr64> >::_Change_array(struct CHN * __ptr64 * __ptr64 const,unsigned __int64,unsigned __int64)
   __ptr64
    private: void __cdecl std::vector<unsigned __int64,struct std::_Parallelism_allocator<unsigned
   __int64> >::_Change_array(unsigned __int64 * __ptr64 const,unsigned __int64,unsigned __int64)
   __ptr64
    private: void __cdecl std::vector<unsigned __int64,class std::allocator<unsigned __int64>
   >::_Change_array(unsigned __int64 * __ptr64 const,unsigned __int64,unsigned __int64) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__Change_array
               (longlong *param_1,longlong param_2,longlong param_3,longlong param_4)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (param_1[2] - lVar1 & 0xfffffffffffffffcU)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_180055e5c();
  }
  *param_1 = param_2;
  param_1[1] = param_2 + param_3 * 4;
  param_1[2] = param_2 + param_4 * 4;
  return;
}


```

### `FID_conflict:~vector<CHN*___ptr64,std::allocator<CHN*___ptr64>_>` (`18001bd20`) — `undefined FID_conflict:~vector<CHN*___ptr64,std::allocator<CHN*___ptr64>_>(longlong * param_1)`
- Callers (0): `` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::priority_queue<unsigned __int64,class std::vector<unsigned __int64,struct
   std::_Parallelism_allocator<unsigned __int64> >,struct std::greater<void>
   >::~priority_queue<unsigned __int64,class std::vector<unsigned __int64,struct
   std::_Parallelism_allocator<unsigned __int64> >,struct std::greater<void> >(void) __ptr64
    public: __cdecl std::vector<struct CHN * __ptr64,class std::allocator<struct CHN * __ptr64>
   >::~vector<struct CHN * __ptr64,class std::allocator<struct CHN * __ptr64> >(void) __ptr64
    public: __cdecl std::vector<unsigned __int64,struct std::_Parallelism_allocator<unsigned
   __int64> >::~vector<unsigned __int64,struct std::_Parallelism_allocator<unsigned __int64> >(void)
   __ptr64
    public: __cdecl std::vector<unsigned __int64,class std::allocator<unsigned __int64>
   >::~vector<unsigned __int64,class std::allocator<unsigned __int64> >(void) __ptr64
     7 names - too many to list
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<CHN*___ptr64,std::allocator<CHN*___ptr64>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (param_1[2] - lVar1 & 0xfffffffffffffff8U)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_180055e5c();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `deallocate` (`18001c3e0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@180057170` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
```c

/* Library Function - Multiple Matches With Same Base Name
    public: void __cdecl std::allocator<struct `void __cdecl
   phmap::container_internal::Deallocate<4,class std::allocator<unsigned long> >(class
   std::allocator<unsigned long> * __ptr64,void * __ptr64,unsigned
   __int64)'::`2'::M>::deallocate(struct `void __cdecl phmap::container_internal::Deallocate<4,class
   std::allocator<unsigned long> >(class std::allocator<unsigned long> * __ptr64,void *
   __ptr64,unsigned __int64)'::`2'::M * __ptr64 const,unsigned __int64) __ptr64
    public: void __cdecl std::allocator<struct `void __cdecl
   phmap::container_internal::Deallocate<4,class std::allocator<struct std::pair<unsigned long const
   ,unsigned long> > >(class std::allocator<struct std::pair<unsigned long const ,unsigned long> > *
   __ptr64,void * __ptr64,unsigned __int64)'::`2'::M>::deallocate(struct `void __cdecl
   phmap::container_internal::Deallocate<4,class std::allocator<struct std::pair<unsigned long const
   ,unsigned long> > >(class std::allocator<struct std::pair<unsigned long const ,unsigned long> > *
   __ptr64,void * __ptr64,unsigned __int64)'::`2'::M * __ptr64 const,unsigned __int64) __ptr64
    public: static void __cdecl phmap::allocator_traits<class std::allocator<struct `void __cdecl
   phmap::container_internal::Deallocate<4,class std::allocator<unsigned long> >(class
   std::allocator<unsigned long> * __ptr64,void * __ptr64,unsigned __int64)'::`2'::M>
   >::deallocate(class std::allocator<struct `void __cdecl
   phmap::container_internal::Deallocate<4,class std::allocator<unsigned long> >(class
   std::allocator<unsigned long> * __ptr64,void * __ptr64,unsigned __int64)'::`2'::M> &
   __ptr64,struct `void __cdecl phmap::container_internal::Deallocate<4,class
   std::allocator<unsigned long> >(class std::allocator<unsigned long> * __ptr64,void *
   __ptr64,unsigned __int64)'::`2'::M * __ptr64,unsigned __int64)
   
   Library: Visual Studio 2019 Release */

void deallocate(undefined8 param_1,longlong param_2,longlong param_3)

{
  if ((0xfff < (ulonglong)(param_3 * 4)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18001c430`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@180057240` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18001c480`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (2): `Catch@180056ff0, Catch@180057410` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  if ((0xfff < (ulonglong)(param_3 * 0x18)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18001c4d0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (2): `Catch@180057440, Catch@1800570b0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18001c570`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@180057700` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18001c610`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (2): `Catch@180057920, Catch@180057350` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  if ((0xfff < (ulonglong)(param_3 * 0x30)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18001c6a0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (2): `Catch@1800574d0, Catch@1800573b0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  if ((0xfff < (ulonglong)(param_3 * 0x48)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_180055e5c();
  return;
}


```

### `deallocate` (`18002ed00`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@180057690` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_180055e5c`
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
  FUN_180055e5c();
  return;
}


```

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `.text` | `0x1000` | 357376 | 6.2335 |
| `TEXT` | `0x59000` | 1536 | 5.3739 |
| `.rdata` | `0x5A000` | 75264 | 5.0656 |
| `.data` | `0x6D000` | 5120 | 2.0772 |
| `.pdata` | `0x76000` | 18944 | 5.7511 |
| `.rsrc` | `0x7B000` | 512 | 4.7247 |
| `.reloc` | `0x7C000` | 2560 | 5.3982 |
