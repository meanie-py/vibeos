use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const DEFAULT_DEBUG_CHANNEL: &str = "dbghelp";

#[repr(C)]
pub struct pool_arena {
    pub entry: list,
    pub current: *mut i8,
    pub end: *mut i8,
}

pub type Ppool_arena = *mut pool_arena;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct key2index {
    pub key: usize,
    pub index: u32,
}

pub type Pkey2index = *mut key2index;
#[no_mangle]
pub unsafe extern "C" fn pool_init(a: *mut pool, arena_size: size_t) {
    list_init(core::ptr::addr_of_mut!((*a).arena_list));
    list_init(core::ptr::addr_of_mut!((*a).arena_full));
    (*a).arena_size = arena_size;
}
#[no_mangle]
pub unsafe extern "C" fn pool_destroy(pool: *mut pool) {
    let mut arena: *mut pool_arena;
    let mut next: *mut pool_arena;
    #[allow(unused_assignments, unused_variables, unused_mut)]
    {
        let mut alloc: usize;
        let mut used: usize;
        let mut num: usize;

        alloc = 0 as usize;
        used = 0 as usize;
        num = 0 as usize;
        arena = ((*pool).arena_list.next as *mut u8)
            .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
        while (&raw mut (*arena).entry) != (&raw mut (*pool).arena_list) {
            alloc += (*arena).end as usize - arena as usize;
            used += (*arena).current as usize - arena as usize;
            num += 1;
            arena = ((*arena).entry.next as *mut u8)
                .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
        }
        arena = ((*pool).arena_full.next as *mut u8)
            .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
        while (&raw mut (*arena).entry) != (&raw mut (*pool).arena_full) {
            alloc += (*arena).end as usize - arena as usize;
            used += (*arena).current as usize - arena as usize;
            num += 1;
            arena = ((*arena).entry.next as *mut u8)
                .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
        }
        if alloc == 0 as usize {
            alloc = 1 as usize;
        }
        let _ = (alloc, used, num);
    }

    arena = ((*pool).arena_list.next as *mut u8)
        .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
    next = ((*arena).entry.next as *mut u8)
        .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
    while (&raw mut (*arena).entry) != (&raw mut (*pool).arena_list) {
        list_remove(&raw mut (*arena).entry);
        HeapFree(GetProcessHeap(), 0 as DWORD, arena as PVOID);
        arena = next;
        next = ((*arena).entry.next as *mut u8)
            .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
    }
    arena = ((*pool).arena_full.next as *mut u8)
        .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
    next = ((*arena).entry.next as *mut u8)
        .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
    while (&raw mut (*arena).entry) != (&raw mut (*pool).arena_full) {
        list_remove(&raw mut (*arena).entry);
        HeapFree(GetProcessHeap(), 0 as DWORD, arena as PVOID);
        arena = next;
        next = ((*arena).entry.next as *mut u8)
            .sub(core::mem::offset_of!(pool_arena, entry)) as *mut pool_arena;
    }
}
#[no_mangle]
pub unsafe extern "C" fn pool_alloc(mut pool: *mut pool, mut len: size_t) -> *mut ::core::ffi::c_void {
    let mut arena: *mut pool_arena = ::core::ptr::null_mut::<pool_arena>();
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut size: size_t = 0;
    len = len.wrapping_add(3 as size_t) & !(3 as ::core::ffi::c_int) as size_t;
    arena = ((*pool).arena_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(pool_arena, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut pool_arena;
    while &raw mut (*arena).entry != &raw mut (*pool).arena_list {
        if (*arena).end.offset_from((*arena).current) as ::core::ffi::c_longlong as size_t >= len {
            ret = (*arena).current as *mut ::core::ffi::c_void;
            (*arena).current = (*arena).current.offset(len as isize);
            if (*arena).current.offset(16 as ::core::ffi::c_int as isize) >= (*arena).end {
                list_remove(&raw mut (*arena).entry);
                list_add_tail(&raw mut (*pool).arena_full, &raw mut (*arena).entry);
            }
            return ret;
        }
        arena = ((*arena).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(pool_arena, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut pool_arena;
    }
    size = if (*pool).arena_size > len {
        (*pool).arena_size
    } else {
        len
    };
    arena = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (size as SIZE_T).wrapping_add(::core::mem::size_of::<pool_arena>() as SIZE_T),
    ) as *mut pool_arena;
    if arena.is_null() {
        return core::ptr::null_mut();
    }
    ret = arena.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void;
    (*arena).current = (ret as *mut ::core::ffi::c_char).offset(len as isize);
    (*arena).end = (ret as *mut ::core::ffi::c_char).offset(size as isize);
    if (*arena).current.offset(16 as ::core::ffi::c_int as isize) >= (*arena).end {
        list_add_tail(&raw mut (*pool).arena_full, &raw mut (*arena).entry);
    } else {
        list_add_head(&raw mut (*pool).arena_list, &raw mut (*arena).entry);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn pool_strdup(mut pool: *mut pool, mut str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut ret: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    ret = pool_alloc(pool, strlen(str) + 1) as *mut core::ffi::c_char;
    if !ret.is_null() {
        strcpy(ret, str);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn vector_init(v: *mut vector, esz: ::core::ffi::c_uint, bucket_sz: ::core::ffi::c_uint) {
    (*v).buckets = ::core::ptr::null_mut();
    /* align size on DWORD boundaries */
    (*v).elt_size = (esz + 3) & !3;
    match bucket_sz {
        2 => { (*v).shift = 1; }
        4 => { (*v).shift = 2; }
        8 => { (*v).shift = 3; }
        16 => { (*v).shift = 4; }
        32 => { (*v).shift = 5; }
        64 => { (*v).shift = 6; }
        128 => { (*v).shift = 7; }
        256 => { (*v).shift = 8; }
        512 => { (*v).shift = 9; }
        1024 => { (*v).shift = 10; }
        _ => {
            assert!(false);
        }
    }
    (*v).num_buckets = 0;
    (*v).buckets_allocated = 0;
    (*v).num_elts = 0;
}

#[no_mangle]
pub unsafe extern "C" fn vector_length(v: *const vector) -> ::core::ffi::c_uint {
    (*v).num_elts
}
#[no_mangle]
pub unsafe extern "C" fn vector_at(v: *const vector, pos: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void {
    let mut o: ::core::ffi::c_uint;
    if pos >= (*v).num_elts {
        return core::ptr::null_mut();
    }
    o = pos & ((1 << (*v).shift) - 1);
    return (*(*v).buckets.offset((pos >> (*v).shift) as isize) as *mut ::core::ffi::c_char)
        .offset(o.wrapping_mul((*v).elt_size) as isize) as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn vector_add(v: *mut vector, pool: *mut pool) -> *mut ::core::ffi::c_void {
    let mut ncurr: ::core::ffi::c_uint = (*v).num_elts;
    (*v).num_elts = (*v).num_elts.wrapping_add(1);

    /* check that we don't wrap around */
    assert!((*v).num_elts > ncurr);
    if ncurr == (*v).num_buckets << (*v).shift {
        if (*v).num_buckets == (*v).buckets_allocated {
            /* Double the bucket cache, so it scales well with big vectors.*/
            let mut new_reserved: ::core::ffi::c_uint = 0;
            let mut new: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

            new_reserved = (*v).buckets_allocated.wrapping_mul(2);
            if new_reserved == 0 {
                new_reserved = 1;
            }

            /* Don't even try to resize memory.
               Pool datastructure is very inefficient with reallocs. */
            new = pool_alloc(
                pool,
                (new_reserved as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
            );
            memcpy(
                new,
                (*v).buckets as *const ::core::ffi::c_void,
                ((*v).buckets_allocated as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
            );
            (*v).buckets = new as *mut *mut ::core::ffi::c_void;
            (*v).buckets_allocated = new_reserved;
        }
        *(*v).buckets.offset((*v).num_buckets as isize) =
            pool_alloc(pool, ((*v).elt_size << (*v).shift) as size_t);
        let idx: ::core::ffi::c_uint = (*v).num_buckets;
        (*v).num_buckets = (*v).num_buckets.wrapping_add(1);
        return *(*v).buckets.offset(idx as isize);
    }
    return vector_at(v, ncurr);
}
#[no_mangle]
pub unsafe extern "C" fn sparse_array_init(sa: *mut sparse_array, elt_sz: ::core::ffi::c_uint, bucket_sz: ::core::ffi::c_uint) {
    vector_init(core::ptr::addr_of_mut!((*sa).key2index), core::mem::size_of::<key2index>() as ::core::ffi::c_uint, bucket_sz);
    vector_init(core::ptr::addr_of_mut!((*sa).elements), elt_sz, bucket_sz);
}

unsafe extern "C" fn sparse_array_lookup(sa: *const sparse_array, key: ULONG_PTR, idx: *mut ::core::ffi::c_uint) -> *mut key2index {
    let mut pk2i: *mut key2index;
    let mut low: ::core::ffi::c_uint;
    let mut high: ::core::ffi::c_uint;

    if (*sa).elements.num_elts == 0 {
        *idx = 0;
        return core::ptr::null_mut();
    }
    high = (*sa).elements.num_elts;
    pk2i = vector_at(core::ptr::addr_of!((*sa).key2index), high - 1) as *mut key2index;
    if ((*pk2i).key as ULONG_PTR) < key {
        *idx = high;
        return core::ptr::null_mut();
    }
    if (*pk2i).key as ULONG_PTR == key {
        *idx = high - 1;
        return pk2i;
    }
    low = 0;
    pk2i = vector_at(core::ptr::addr_of!((*sa).key2index), low) as *mut key2index;
    if (*pk2i).key as ULONG_PTR >= key {
        *idx = 0;
        return pk2i;
    }
    /* now we have: sa(lowest key) < key < sa(highest key) */
    while low < high {
        *idx = (low + high) / 2;
        pk2i = vector_at(core::ptr::addr_of!((*sa).key2index), *idx) as *mut key2index;
        if (*pk2i).key as ULONG_PTR > key {
            high = *idx;
        } else if ((*pk2i).key as ULONG_PTR) < key {
            low = *idx + 1;
        } else {
            return pk2i;
        }
    }
    /* binary search could return exact item, we search for highest one
     * below the key
     */
    if ((*pk2i).key as ULONG_PTR) < key {
        *idx += 1;
        pk2i = vector_at(core::ptr::addr_of!((*sa).key2index), *idx) as *mut key2index;
    }
    return pk2i;
}
#[no_mangle]
pub unsafe extern "C" fn sparse_array_find(sa: *const sparse_array, key: ULONG_PTR) -> *mut core::ffi::c_void {
    let mut idx: core::ffi::c_uint = 0;
    let mut pk2i: *mut key2index = core::ptr::null_mut::<key2index>();
    pk2i = sparse_array_lookup(sa, key, core::ptr::addr_of_mut!(idx));
    if !pk2i.is_null() && (*pk2i).key as ULONG_PTR == key {
        return vector_at(core::ptr::addr_of!((*sa).elements), (*pk2i).index);
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn sparse_array_add(sa: *mut sparse_array, key: ULONG_PTR, pool: *mut pool) -> *mut core::ffi::c_void {
    let mut idx: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut pk2i: *mut key2index;
    let mut to: *mut key2index;

    pk2i = sparse_array_lookup(sa, key, core::ptr::addr_of_mut!(idx));
    if !pk2i.is_null() && (*pk2i).key as ULONG_PTR == key {
        return core::ptr::null_mut();
    }
    to = vector_add(core::ptr::addr_of_mut!((*sa).key2index), pool) as *mut key2index;
    if !pk2i.is_null() {
        assert!((*sa).key2index.num_elts >= 2);
        i = (*sa).key2index.num_elts.wrapping_sub(1);
        while i > idx {
            pk2i = vector_at(core::ptr::addr_of_mut!((*sa).key2index), i.wrapping_sub(1)) as *mut key2index;
            *to = *pk2i;
            to = pk2i;
            i = i.wrapping_sub(1);
        }
    }

    (*to).key = key as usize;
    (*to).index = (*sa).elements.num_elts;

    return vector_add(core::ptr::addr_of_mut!((*sa).elements), pool);
}
#[no_mangle]
pub unsafe extern "C" fn sparse_array_length(sa: *const sparse_array) -> core::ffi::c_uint {
    return (*sa).elements.num_elts;
}

unsafe extern "C" fn hash_table_hash(mut name: *const ::core::ffi::c_char, mut num_buckets: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut hash: ::core::ffi::c_uint = 0;
    while *name != 0 {
        let fresh21 = name;
        name = name.add(1);
        hash = hash.wrapping_add(*fresh21 as ::core::ffi::c_uint);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash = hash.wrapping_add(hash << 15);
    return hash % num_buckets;
}
#[no_mangle]
pub unsafe extern "C" fn hash_table_init(pool: *mut pool, ht: *mut hash_table, num_buckets: ::core::ffi::c_uint) {
    (*ht).num_elts = 0;
    (*ht).num_buckets = num_buckets;
    (*ht).pool = pool;
    (*ht).buckets = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn hash_table_destroy(ht: *mut hash_table) {
    // storage.c:344: the whole body is `#if defined(USE_STATS)` (a bucket-statistics FIXME
    // dump), which no build defines, so the function does nothing.
    let _ = ht;
}
#[no_mangle]
pub unsafe extern "C" fn hash_table_add(ht: *mut hash_table, elt: *mut hash_table_elt) {
    let mut hash: core::ffi::c_uint = hash_table_hash((*elt).name, (*ht).num_buckets);

    if (*ht).buckets.is_null() {
        (*ht).buckets = pool_alloc(
            (*ht).pool,
            ((*ht).num_buckets as usize).wrapping_mul(core::mem::size_of::<hash_table_bucket>() as usize),
        ) as *mut hash_table_bucket;
        assert!(!(*ht).buckets.is_null());
        memset(
            (*ht).buckets as *mut core::ffi::c_void,
            0,
            ((*ht).num_buckets as usize).wrapping_mul(core::mem::size_of::<hash_table_bucket>() as usize),
        );
    }

    /* in some cases, we need to get back the symbols of same name in the order
     * in which they've been inserted. So insert new elements at the end of the list.
     */
    if (*(*ht).buckets.offset(hash as isize)).first.is_null() {
        (*(*ht).buckets.offset(hash as isize)).first = elt;
    } else {
        (*(*(*ht).buckets.offset(hash as isize)).last).next = elt;
    }
    (*(*ht).buckets.offset(hash as isize)).last = elt;
    (*elt).next = core::ptr::null_mut::<hash_table_elt>();
    (*ht).num_elts = (*ht).num_elts.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn hash_table_iter_init(ht: *const hash_table, hti: *mut hash_table_iter, name: *const ::core::ffi::c_char) {
    (*hti).ht = ht;
    if !name.is_null() {
        (*hti).last = hash_table_hash(name, (*ht).num_buckets) as ::core::ffi::c_int;
        (*hti).index = (*hti).last - 1 as ::core::ffi::c_int;
    } else {
        (*hti).last = (*ht)
            .num_buckets
            .wrapping_sub(1 as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
        (*hti).index = -(1 as ::core::ffi::c_int);
    }
    (*hti).element = ::core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn hash_table_iter_up(hti: *mut hash_table_iter) -> *mut ::core::ffi::c_void {
    if (*(*hti).ht).buckets.is_null() {
        return core::ptr::null_mut();
    }
    if !(*hti).element.is_null() {
        (*hti).element = (*(*hti).element).next;
    }
    while (*hti).element.is_null() && (*hti).index < (*hti).last {
        (*hti).index += 1;
        (*hti).element = (*(*(*hti).ht).buckets.offset((*hti).index as isize)).first;
    }
    return (*hti).element as *mut core::ffi::c_void;
}
