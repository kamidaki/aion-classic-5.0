# Relatório de Engenharia Reversa — CryMovie.dll

- **Sessão:** `re-a8406c7932f1443b954f05f13dbc5f3f`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\CryMovie.dll`
- **SHA-256:** `696fec26b8571e6f30aa950dc4907d703decbd8404136dc1f499259fd68f00d2`
- **Tamanho:** 817664 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `6.1722`
- **Protegido/Empacotado:** `false`
- **Ghidra Executado:** `true` (versão `12.1.4`)
- **Totais Extraídos:** funções=2145, símbolos=18262, strings=1044, xrefs=0, structs=53, call_edges=255, decompiled_fns=80, packet_flows=0, opcodes=0

## Funções Descompiladas (Ghidra DecompInterface)
### ``vector_constructor_iterator'` (`180002470`) — `void `vector_constructor_iterator'(void * param_1, __uint64 param_2, __uint64 param_3, _func_void_ptr_void_ptr * param_4)`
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

### `deallocate` (`180002b10`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@1800a0420` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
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
  FUN_18009f280();
  return;
}


```

### `_Med3_unchecked<SC*___ptr64,bool_(__cdecl*)(SC_const&___ptr64,SC_const&___ptr64)>` (`18000f1c0`) — `void _Med3_unchecked<SC*___ptr64,bool_(__cdecl*)(SC_const&___ptr64,SC_const&___ptr64)>(SC * param_1, SC * param_2, SC * param_3, _func_bool_SC_ptr_SC_ptr * param_4)`
- Callers (1): `FUN_1800275a0` | Callees (1): `FUN_180039040`
```c

/* Library Function - Single Match
    void __cdecl std::_Med3_unchecked<struct SC * __ptr64,bool (__cdecl*)(struct SC const &
   __ptr64,struct SC const & __ptr64)>(struct SC * __ptr64,struct SC * __ptr64,struct SC *
   __ptr64,bool (__cdecl*)(struct SC const & __ptr64,struct SC const & __ptr64))
   
   Library: Visual Studio 2019 Release */

void __cdecl
std::_Med3_unchecked<SC*___ptr64,bool_(__cdecl*)(SC_const&___ptr64,SC_const&___ptr64)>
          (SC *param_1,SC *param_2,SC *param_3,_func_bool_SC_ptr_SC_ptr *param_4)

{
  bool bVar1;
  
  bVar1 = (*param_4)(param_2,param_1);
  if (bVar1) {
    FUN_180039040((undefined4 *)param_2,(undefined4 *)param_1);
  }
  bVar1 = (*param_4)(param_3,param_2);
  if (bVar1) {
    FUN_180039040((undefined4 *)param_3,(undefined4 *)param_2);
    bVar1 = (*param_4)(param_2,param_1);
    if (bVar1) {
      FUN_180039040((undefined4 *)param_2,(undefined4 *)param_1);
    }
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`180039780`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003bdc0, FUN_18003b3f0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x50) * 0x50)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`180039900`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003b4e0, FUN_18003beb0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0xa0) * 0xa0)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`180039a80`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003b5d0, FUN_18003bf50` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x140) * 0x140)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`180039b00`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003b620, FUN_18003bff0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x30) * 0x30)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`180039c00`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003b6c0, FUN_18003c090` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x120) * 0x120)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`180039d80`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003c180, FUN_18003b7b0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x50) * 0x50)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>` (`18003a100`) — `undefined FID_conflict:~vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong * param_1)`
- Callers (2): `FUN_18003bc00, FUN_180005380` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
```c

/* Library Function - Multiple Matches With Different Base Names
    public: __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry>
   >::~vector<struct GSISymbolEntry,class std::allocator<struct GSISymbolEntry> >(void) __ptr64
    private: void __cdecl std::vector<struct GSISymbolEntry,class std::allocator<struct
   GSISymbolEntry> >::_Tidy(void) __ptr64
   
   Library: Visual Studio 2019 Release */

void FID_conflict__vector<GSISymbolEntry,std::allocator<GSISymbolEntry>_>(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    if ((0xfff < (ulonglong)(((param_1[2] - lVar1) / 0x30) * 0x30)) &&
       (0x1f < (lVar1 - *(longlong *)(lVar1 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
      _invalid_parameter_noinfo_noreturn();
    }
    FUN_18009f280();
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


```

### `deallocate` (`180062280`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@1800a0460` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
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
  FUN_18009f280();
  return;
}


```

### `deallocate` (`1800623c0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (0): `` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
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
  FUN_18009f280();
  return;
}


```

### `deallocate` (`180062500`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (0): `` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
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
  if ((0xfff < (ulonglong)(param_3 * 0x50)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_18009f280();
  return;
}


```

### `deallocate` (`1800625f0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@1800a08d0` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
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
  if ((0xfff < (ulonglong)(param_3 * 0xa0)) && (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)
     ) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_18009f280();
  return;
}


```

### `deallocate` (`1800626e0`) — `undefined deallocate(undefined8 param_1, longlong param_2, longlong param_3)`
- Callers (1): `Catch@1800a0510` | Callees (2): `_invalid_parameter_noinfo_noreturn, FUN_18009f280`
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
  if ((0xfff < (ulonglong)(param_3 * 0x140)) &&
     (0x1f < (param_2 - *(longlong *)(param_2 + -8)) - 8U)) {
                    /* WARNING: Subroutine does not return */
    _invalid_parameter_noinfo_noreturn();
  }
  FUN_18009f280();
  return;
}


```

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `.text` | `0x1000` | 657408 | 6.1826 |
| `TEXT` | `0xA2000` | 1536 | 5.3712 |
| `.rdata` | `0xA3000` | 109568 | 4.7998 |
| `.data` | `0xBE000` | 15872 | 2.6206 |
| `.pdata` | `0xC3000` | 25088 | 5.9116 |
| `.rsrc` | `0xCA000` | 512 | 4.7247 |
| `.reloc` | `0xCB000` | 6656 | 5.3722 |
