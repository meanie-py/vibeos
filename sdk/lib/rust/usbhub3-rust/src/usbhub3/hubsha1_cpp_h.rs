use crate::prelude::*;
use crate::prelude::RtlSecureZeroMemory;
use core::ffi::c_void;
unsafe extern "system" fn HubSha1Rotate(Value: ULONG, Bits: ULONG) -> ULONG {
    (Value << Bits) | (Value >> (32 - Bits))
}
unsafe extern "system" fn HubSha1Compress(State: PULONG, Block: *const UCHAR) {
    let mut Schedule: [ULONG; 80] = [0; 80];
    let mut Work: [ULONG; 5] = [0; 5];
    let mut Mix: ULONG = 0;
    let mut Constant: ULONG = 0;
    let mut Next: ULONG = 0;
    let mut Round: ULONG = 0;

    Round = 0;
    while Round < 16 {
        Schedule[Round as usize] = ((*Block.add((Round * 4) as usize) as ULONG) << 24) |
                                   ((*Block.add((Round * 4 + 1) as usize) as ULONG) << 16) |
                                   ((*Block.add((Round * 4 + 2) as usize) as ULONG) << 8) |
                                   (*Block.add((Round * 4 + 3) as usize) as ULONG);
        Round += 1;
    }

    Round = 16;
    while Round < 80 {
        Schedule[Round as usize] = HubSha1Rotate(Schedule[(Round - 3) as usize] ^
                                        Schedule[(Round - 8) as usize] ^
                                        Schedule[(Round - 14) as usize] ^
                                        Schedule[(Round - 16) as usize], 1);
        Round += 1;
    }

    RtlCopyMemory!(Work.as_mut_ptr() as *mut _, State as *const _, core::mem::size_of::<[ULONG; 5]>());

    Round = 0;
    while Round < 80 {
        if Round < 20 {
            Mix = (Work[1 as usize] & Work[2 as usize]) | (!Work[1 as usize] & Work[3 as usize]);
            Constant = 0x5A827999;
        } else if Round < 40 {
            Mix = Work[1 as usize] ^ Work[2 as usize] ^ Work[3 as usize];
            Constant = 0x6ED9EBA1;
        } else if Round < 60 {
            Mix = (Work[1 as usize] & Work[2 as usize]) | (Work[1 as usize] & Work[3 as usize]) | (Work[2 as usize] & Work[3 as usize]);
            Constant = 0x8F1BBCDC;
        } else {
            Mix = Work[1 as usize] ^ Work[2 as usize] ^ Work[3 as usize];
            Constant = 0xCA62C1D6;
        }

        Next = HubSha1Rotate(Work[0 as usize], 5)
            .wrapping_add(Mix)
            .wrapping_add(Work[4 as usize])
            .wrapping_add(Constant)
            .wrapping_add(Schedule[Round as usize]);
        Work[4 as usize] = Work[3 as usize];
        Work[3 as usize] = Work[2 as usize];
        Work[2 as usize] = HubSha1Rotate(Work[1 as usize], 30);
        Work[1 as usize] = Work[0 as usize];
        Work[0 as usize] = Next;
        Round += 1;
    }

    Round = 0;
    while Round < 5 {
        *State.add(Round as usize) = (*State.add(Round as usize)).wrapping_add(Work[Round as usize]);
        Round += 1;
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubSha1Init(Context: *mut HubSha1) {
    RtlZeroMemory!(Context as *mut core::ffi::c_void, core::mem::size_of::<HubSha1>());
    (*Context).State[0 as usize] = 0x67452301;
    (*Context).State[1 as usize] = 0xEFCDAB89;
    (*Context).State[2 as usize] = 0x98BADCFE;
    (*Context).State[3 as usize] = 0x10325476;
    (*Context).State[4 as usize] = 0xC3D2E1F0;
}
#[no_mangle]
pub unsafe extern "system" fn HubSha1Update(this_: *mut HubSha1, Data: *const VOID, mut Length: SIZE_T) {
    let mut Bytes: *const UCHAR = Data as *const UCHAR;
    let mut Chunk: SIZE_T = 0;

    (*this_).TotalBytes += Length as ULONG64;

    while Length != 0 {
        Chunk = min(Length, (core::mem::size_of::<[UCHAR; 64]>() - (*this_).BlockUsed as usize) as _);
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*this_).Block).cast::<UCHAR>().add((*this_).BlockUsed as usize) as *mut VOID,
            Bytes as *const VOID,
            Chunk,
        );
        (*this_).BlockUsed += Chunk as ULONG;
        Bytes = Bytes.add((Chunk) as _);
        Length -= Chunk;

        if (*this_).BlockUsed == core::mem::size_of::<[UCHAR; 64]>() as ULONG {
            HubSha1Compress(
                core::ptr::addr_of_mut!((*this_).State).cast::<ULONG>(),
                core::ptr::addr_of!((*this_).Block).cast::<UCHAR>(),
            );
            (*this_).BlockUsed = 0;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubSha1Final(Context: *mut HubSha1, Digest: PUCHAR) {
    let Bits: ULONG64 = (*Context).TotalBytes * 8;
    let mut Index: ULONG;

    let BlockIdx: usize = (*Context).BlockUsed as usize;
    (*Context).BlockUsed += 1;
    (*Context).Block[BlockIdx] = 0x80 as UCHAR;

    if (*Context).BlockUsed > (core::mem::size_of::<[UCHAR; 64]>() as ULONG) - 8 {
        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*Context).Block[(*Context).BlockUsed as usize]) as PVOID,
            core::mem::size_of::<[UCHAR; 64]>() - (*Context).BlockUsed as usize,
        );
        HubSha1Compress((*Context).State.as_mut_ptr(), (*Context).Block.as_ptr());
        (*Context).BlockUsed = 0;
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*Context).Block[(*Context).BlockUsed as usize]) as PVOID,
        (core::mem::size_of::<[UCHAR; 64]>() - 8) - (*Context).BlockUsed as usize,
    );

    Index = 0;
    while Index < 8 {
        (*Context).Block[(56 + Index) as usize] =
            (Bits >> (56 - Index * 8)) as UCHAR;
        Index += 1;
    }

    HubSha1Compress((*Context).State.as_mut_ptr(), (*Context).Block.as_ptr());

    Index = 0;
    while Index < HUB_SHA1_DIGEST_BYTES {
        *Digest.add(Index as usize) =
            ((*Context).State[(Index / 4) as usize]
                >> (24 - (Index % 4) * 8))
                as UCHAR;
        Index += 1;
    }

    RtlSecureZeroMemory(Context as PVOID, (core::mem::size_of::<HubSha1>()) as SIZE_T);
}
