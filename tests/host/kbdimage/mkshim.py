#!/usr/bin/env python3
"""Emit win32k_sys/ntkrnl_sys host shims for kbdimage.rs: the kbd/PE items are copied verbatim
from the shipping island (transitively), only the LLP64 base widths are restated."""
import re, sys
isl = open(sys.argv[1]).read(); ptr64 = sys.argv[2] == '64'
BASE = {
 'BYTE':'u8','UCHAR':'u8','CHAR':'i8','WORD':'u16','USHORT':'u16','WCHAR':'u16','SHORT':'i16',
 'ULONG':'u32','DWORD':'u32','UINT':'u32','LONG':'i32','INT':'i32','BOOL':'i32','NTSTATUS':'i32',
 'ULONGLONG':'u64','LONGLONG':'i64','DWORDLONG':'u64','ULONG_PTR':'usize','LONG_PTR':'isize','SIZE_T':'usize',
 'PVOID':'*mut ::core::ffi::c_void','HANDLE':'*mut ::core::ffi::c_void','LPWSTR':'*mut u16','PWSTR':'*mut u16',
 'PULONG':'*mut u32','PUSHORT':'*mut u16','PBYTE':'*mut u8','BOOLEAN':'u8',
}
items = {}
for m in re.finditer(r'^(?:#\[[^\n]*\]\n)*pub (struct|union) (\w+)(?:<[^>]*>)? \{.*?^\}\n(?:impl[^\n]*\n(?:.*?\n)*?^\}\n)*', isl, re.M|re.S):
    items.setdefault(m.group(2), m.group(0))
for m in re.finditer(r'^pub type (\w+)(?:<[^>]*>)? = [^;]+;\n', isl, re.M):
    items.setdefault(m.group(1), m.group(0))
for m in re.finditer(r'^pub const (\w+): [^=]+= [^;]+;\n', isl, re.M):
    items.setdefault(m.group(1), m.group(0))
want = sys.argv[3].split(',')
out, seen = [], set(BASE)
def need(n):
    if n in seen or n not in items: return
    seen.add(n); body = items[n]
    for t in set(re.findall(r'\b[A-Za-z_]\w*\b', body)) - {n}:
        if t in items and t not in seen and not t.startswith(('c_','u','i')): need(t)
    out.append(body)
for w in want: need(w)
missing = [w for w in want if w not in items and w not in BASE]
if missing: sys.exit(f'missing in island: {missing}')
print('#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_imports)]\n#![no_std]\npub mod win32k {')
print('use core::ffi::*;')
for k, v in BASE.items(): print(f'pub type {k} = {v};')
# bindgen's incomplete-array/union helpers come from the island prologue
pro = isl[:isl.find('\npub const ')]
print('\n'.join(l for l in pro.split('\n') if not l.startswith(('#![', '//!', 'use super::'))))
print(''.join(out))
print('pub const PagedPool: i32 = 1;\n}')
