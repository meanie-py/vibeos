//! thunks.c's and ndr_stubless.c's `__ASM_GLOBAL_FUNC` blocks, hand-ported as `global_asm!`.
//!
//! These were never translatable bodies: each is a per-arch register/stack shuffle that
//! no C or Rust calling convention can express (a `...` entry that spills its register
//! arguments so the worker sees one contiguous argument array, the 1021 proxy-method entry
//! stubs that carry their method index in a scratch register, and `call_server_func`,
//! which calls a server routine whose calling convention it does not know). The text is
//! the C's, arch by arch, with three mechanical changes:
//!
//! * callees are `sym` operands, so the toolchain applies the decoration (i386 stdcall's
//!   `_NdrpClientCall2@16`) instead of a hand-spelled name;
//! * `__ASM_DEFINE_FUNC`'s PE expansion is written out (`.def`/`.scl 2`/`.type 32`, plus
//!   `.seh_proc`/`.seh_endproc` where the target has SEH: x86_64 and aarch64, not i386);
//! * the T(n) lists are `.irp` loops over 3..=1023 rather than 1021 pasted copies.
//!
//! ENTRY SIZE IS ABI: cproxy.rs computes `ObjectStublessClient3 + i * entry_size`, so every
//! `ObjectStublessClient<n>` must encode to the same length. That is why the x86 entries
//! spell the jump as `.byte 0xe9; .long target-1f` (a fixed rel32) exactly as the C does;
//! an assembler-chosen `jmp` could relax to rel8 for the first few and break the stride.
//!
//! Not ported: the arm32 and arm64ec variants (not targets of this tree).

#![allow(unused_imports)]
use core::arch::global_asm;

use crate::rpcrt4::ndr_stubless::{
    ndr64_async_client_call, ndr64_client_call, ndr_async_client_call, NdrpClientCall2,
};
#[cfg(not(target_arch = "x86"))]
use crate::rpcrt4::ndr_stubless::ndr_stubless_client_call;
#[cfg(target_arch = "aarch64")]
use crate::rpcrt4::thunks::args_stack_to_regs;

/// The ALL_THUNK_ENTRIES list: method indices 3..=1023 (0-2 are IUnknown's).
macro_rules! thunk_numbers {
    () => {
        "3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,260,261,262,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,279,280,281,282,283,284,285,286,287,288,289,290,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,308,309,310,311,312,313,314,315,316,317,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,336,337,338,339,340,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,368,369,370,371,372,373,374,375,376,377,378,379,380,381,382,383,384,385,386,387,388,389,390,391,392,393,394,395,396,397,398,399,400,401,402,403,404,405,406,407,408,409,410,411,412,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,443,444,445,446,447,448,449,450,451,452,453,454,455,456,457,458,459,460,461,462,463,464,465,466,467,468,469,470,471,472,473,474,475,476,477,478,479,480,481,482,483,484,485,486,487,488,489,490,491,492,493,494,495,496,497,498,499,500,501,502,503,504,505,506,507,508,509,510,511,512,513,514,515,516,517,518,519,520,521,522,523,524,525,526,527,528,529,530,531,532,533,534,535,536,537,538,539,540,541,542,543,544,545,546,547,548,549,550,551,552,553,554,555,556,557,558,559,560,561,562,563,564,565,566,567,568,569,570,571,572,573,574,575,576,577,578,579,580,581,582,583,584,585,586,587,588,589,590,591,592,593,594,595,596,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,616,617,618,619,620,621,622,623,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639,640,641,642,643,644,645,646,647,648,649,650,651,652,653,654,655,656,657,658,659,660,661,662,663,664,665,666,667,668,669,670,671,672,673,674,675,676,677,678,679,680,681,682,683,684,685,686,687,688,689,690,691,692,693,694,695,696,697,698,699,700,701,702,703,704,705,706,707,708,709,710,711,712,713,714,715,716,717,718,719,720,721,722,723,724,725,726,727,728,729,730,731,732,733,734,735,736,737,738,739,740,741,742,743,744,745,746,747,748,749,750,751,752,753,754,755,756,757,758,759,760,761,762,763,764,765,766,767,768,769,770,771,772,773,774,775,776,777,778,779,780,781,782,783,784,785,786,787,788,789,790,791,792,793,794,795,796,797,798,799,800,801,802,803,804,805,806,807,808,809,810,811,812,813,814,815,816,817,818,819,820,821,822,823,824,825,826,827,828,829,830,831,832,833,834,835,836,837,838,839,840,841,842,843,844,845,846,847,848,849,850,851,852,853,854,855,856,857,858,859,860,861,862,863,864,865,866,867,868,869,870,871,872,873,874,875,876,877,878,879,880,881,882,883,884,885,886,887,888,889,890,891,892,893,894,895,896,897,898,899,900,901,902,903,904,905,906,907,908,909,910,911,912,913,914,915,916,917,918,919,920,921,922,923,924,925,926,927,928,929,930,931,932,933,934,935,936,937,938,939,940,941,942,943,944,945,946,947,948,949,950,951,952,953,954,955,956,957,958,959,960,961,962,963,964,965,966,967,968,969,970,971,972,973,974,975,976,977,978,979,980,981,982,983,984,985,986,987,988,989,990,991,992,993,994,995,996,997,998,999,1000,1001,1002,1003,1004,1005,1006,1007,1008,1009,1010,1011,1012,1013,1014,1015,1016,1017,1018,1019,1020,1021,1022,1023"
    };
}

/// `__ASM_DEFINE_FUNC`'s PE header for a global function `$name` (already decorated).
#[cfg(target_arch = "x86")]
macro_rules! func_begin {
    ($name:literal) => {
        concat!(".text\n\t.align 4\n\t.globl ", $name, "\n\t.def ", $name, "; .scl 2; .type 32; .endef\n", $name, ":\n\t")
    };
}
#[cfg(target_arch = "x86")]
macro_rules! func_end {
    () => {
        "\n"
    };
}
#[cfg(not(target_arch = "x86"))]
macro_rules! func_begin {
    ($name:literal) => {
        concat!(".text\n\t.align 4\n\t.globl ", $name, "\n\t.def ", $name, "; .scl 2; .type 32; .endef\n\t.seh_proc ", $name, "\n", $name, ":\n\t")
    };
}
#[cfg(not(target_arch = "x86"))]
macro_rules! func_end {
    () => {
        "\n\t.seh_endproc\n"
    };
}

// ============================================================================ i386
#[cfg(target_arch = "x86")]
global_asm!(
    func_begin!("_call_stubless_func"),
    "movl 4(%esp),%ecx\n\t",         // This pointer
    "movl (%ecx),%ecx\n\t",          // This->lpVtbl
    "movl -8(%ecx),%ecx\n\t",        // MIDL_STUBLESS_PROXY_INFO
    "movl 8(%ecx),%edx\n\t",         // info->FormatStringOffset
    "movzwl (%edx,%eax,2),%edx\n\t", // FormatStringOffset[index]
    "addl 4(%ecx),%edx\n\t",         // info->ProcFormatString + offset
    "movzbl 1(%edx),%eax\n\t",       // Oi_flags
    "andl $0x08,%eax\n\t",           // Oi_HAS_RPCFLAGS
    "shrl $1,%eax\n\t",
    "movzwl 4(%edx,%eax),%eax\n\t",  // arguments size
    "pushl %eax\n\t",
    "pushl $0\n\t",                  // fpu_stack
    "leal 12(%esp),%eax\n\t",        // &This
    "pushl %eax\n\t",
    "pushl %edx\n\t",                // format string
    "pushl (%ecx)\n\t",              // info->pStubDesc
    "call {ndrp}\n\t",
    "popl %edx\n\t",                 // arguments size
    "movl (%esp),%ecx\n\t",          // return address
    "addl %edx,%esp\n\t",
    "jmp *%ecx",
    func_end!(),
    func_begin!("_stubless_thunks"),
    concat!(".irp num,", thunk_numbers!()),
    ".balign 4\n\t",
    ".globl _ObjectStublessClient\\num\n",
    "_ObjectStublessClient\\num:\n\t",
    "movl $\\num,%eax\n\t",
    ".byte 0xe9\n\t", // jmp rel32, fixed size (see the module note)
    ".long _call_stubless_func-1f\n",
    "1:\n\t",
    ".endr",
    func_end!(),
    func_begin!("_vtbl_thunks"),
    concat!(".irp num,", thunk_numbers!()),
    ".balign 4\n\t",
    ".globl _NdrProxyForwardingFunction\\num\n",
    "_NdrProxyForwardingFunction\\num:\n\t",
    "mov 4(%esp),%eax\n\t",
    "mov 0x10(%eax),%eax\n\t",
    "mov %eax,4(%esp)\n\t",
    "mov (%eax),%eax\n\t",
    ".byte 0xff,0xa0\n\t", // jmp *offset(%eax)
    ".long 4*\\num\n\t",
    ".endr",
    func_end!(),
    // ReactOS keeps the GNU form; the _MSC_VER __declspec(naked) copy is the same code.
    func_begin!("_call_server_func"),
    "pushl %ebp\n\t",
    "movl %esp,%ebp\n\t",
    "pushl %edi\n\t",           // Save registers
    "pushl %esi\n\t",
    "movl 16(%ebp), %eax\n\t",  // Get stack size
    "subl %eax, %esp\n\t",      // Make room in stack for arguments
    "andl $~15, %esp\n\t",
    "movl %esp, %edi\n\t",
    "movl %eax, %ecx\n\t",
    "movl 12(%ebp), %esi\n\t",
    "shrl $2, %ecx\n\t",        // divide by 4
    "cld\n\t",
    "rep; movsl\n\t",           // Copy dword blocks
    "call *8(%ebp)\n\t",        // Call function
    "leal -8(%ebp), %esp\n\t",  // Restore stack
    "popl %esi\n\t",            // Restore registers
    "popl %edi\n\t",
    "popl %ebp\n\t",
    "ret",
    func_end!(),
    func_begin!("_NdrClientCall2"),
    "pushl %ebp\n\t",
    "movl %esp,%ebp\n\t",
    "push $0\n\t",              // fpu_stack
    "push 16(%ebp)\n\t",        // stack
    "push 12(%ebp)\n\t",        // format
    "push 8(%ebp)\n\t",         // desc
    "call {ndrp}\n\t",
    "leave\n\t",
    "ret",
    func_end!(),
    func_begin!("_NdrAsyncClientCall"),
    "pushl %ebp\n\t",
    "movl %esp,%ebp\n\t",
    "push $0\n\t",              // fpu_stack
    "push 16(%ebp)\n\t",        // stack
    "push 12(%ebp)\n\t",        // format
    "push 8(%ebp)\n\t",         // desc
    "call {async_call}\n\t",
    "leave\n\t",
    "ret",
    func_end!(),
    ndrp = sym NdrpClientCall2,
    async_call = sym ndr_async_client_call,
    options(att_syntax)
);

// ============================================================================ x86_64
#[cfg(target_arch = "x86_64")]
global_asm!(
    func_begin!("call_stubless_func"),
    "subq $0x38,%rsp\n\t",
    ".seh_stackalloc 0x38\n\t",
    ".seh_endprologue\n\t",
    "movq %rcx,0x40(%rsp)\n\t",
    "movq %rdx,0x48(%rsp)\n\t",
    "movq %r8,0x50(%rsp)\n\t",
    "movq %r9,0x58(%rsp)\n\t",
    "leaq 0x40(%rsp),%rdx\n\t",   // args
    "movq %xmm1,0x20(%rsp)\n\t",
    "movq %xmm2,0x28(%rsp)\n\t",
    "movq %xmm3,0x30(%rsp)\n\t",
    "leaq 0x18(%rsp),%r8\n\t",    // fpu_regs
    "movl %r10d,%ecx\n\t",        // index
    "call {client}\n\t",
    "addq $0x38,%rsp\n\t",
    "ret",
    func_end!(),
    func_begin!("stubless_thunks"),
    concat!(".irp num,", thunk_numbers!()),
    ".balign 4\n\t",
    ".globl ObjectStublessClient\\num\n",
    "ObjectStublessClient\\num:\n\t",
    "movl $\\num,%r10d\n\t",
    ".byte 0xe9\n\t", // jmp rel32, fixed size (see the module note)
    ".long call_stubless_func-1f\n",
    "1:\n\t",
    ".endr",
    func_end!(),
    func_begin!("vtbl_thunks"),
    concat!(".irp num,", thunk_numbers!()),
    ".balign 4\n\t",
    ".globl NdrProxyForwardingFunction\\num\n",
    "NdrProxyForwardingFunction\\num:\n\t",
    "movq 0x20(%rcx),%rcx\n\t",
    "movq (%rcx),%rax\n\t",
    ".byte 0xff,0xa0\n\t", // jmp *offset(%rax)
    ".long 8*\\num\n\t",
    ".endr",
    func_end!(),
    func_begin!("call_server_func"),
    "pushq %rbp\n\t",
    ".seh_pushreg %rbp\n\t",
    "movq %rsp,%rbp\n\t",
    ".seh_setframe %rbp,0\n\t",
    "pushq %rsi\n\t",
    ".seh_pushreg %rsi\n\t",
    "pushq %rdi\n\t",
    ".seh_pushreg %rdi\n\t",
    ".seh_endprologue\n\t",
    "movq %rcx,%rax\n\t",   // function to call
    "movq $32,%rcx\n\t",    // allocate max(32,stack_size) bytes of stack space
    "cmpq %rcx,%r8\n\t",
    "cmovgq %r8,%rcx\n\t",
    "subq %rcx,%rsp\n\t",
    "andq $~15,%rsp\n\t",
    "movq %r8,%rcx\n\t",
    "shrq $3,%rcx\n\t",
    "movq %rsp,%rdi\n\t",
    "movq %rdx,%rsi\n\t",
    "rep; movsq\n\t",       // copy arguments
    "movq 0(%rsp),%rcx\n\t",
    "movq 8(%rsp),%rdx\n\t",
    "movq 16(%rsp),%r8\n\t",
    "movq 24(%rsp),%r9\n\t",
    "movq 0(%rsp),%xmm0\n\t",
    "movq 8(%rsp),%xmm1\n\t",
    "movq 16(%rsp),%xmm2\n\t",
    "movq 24(%rsp),%xmm3\n\t",
    "callq *%rax\n\t",
    "leaq -16(%rbp),%rsp\n\t", // restore stack
    "popq %rdi\n\t",
    "popq %rsi\n\t",
    "popq %rbp\n\t",
    "ret",
    func_end!(),
    func_begin!("NdrClientCall2"),
    "subq $0x28,%rsp\n\t",
    ".seh_stackalloc 0x28\n\t",
    ".seh_endprologue\n\t",
    "movq %r8,0x40(%rsp)\n\t",
    "movq %r9,0x48(%rsp)\n\t",
    "leaq 0x40(%rsp),%r8\n\t", // stack
    "xorq %r9,%r9\n\t",        // fpu_stack
    "call {ndrp}\n\t",
    "addq $0x28,%rsp\n\t",
    "ret",
    func_end!(),
    func_begin!("NdrAsyncClientCall"),
    "subq $0x28,%rsp\n\t",
    ".seh_stackalloc 0x28\n\t",
    ".seh_endprologue\n\t",
    "movq %r8,0x40(%rsp)\n\t",
    "movq %r9,0x48(%rsp)\n\t",
    "leaq 0x40(%rsp),%r8\n\t", // stack
    "xorq %r9,%r9\n\t",        // fpu_stack
    "call {async_call}\n\t",
    "addq $0x28,%rsp\n\t",
    "ret",
    func_end!(),
    func_begin!("NdrClientCall3"),
    "subq $0x28,%rsp\n\t",
    ".seh_stackalloc 0x28\n\t",
    ".seh_endprologue\n\t",
    "movq %r9,0x48(%rsp)\n\t",
    "leaq 0x48(%rsp),%r9\n\t", // stack
    "call {ndr64}\n\t",
    "addq $0x28,%rsp\n\t",
    "ret",
    func_end!(),
    func_begin!("Ndr64AsyncClientCall"),
    "subq $0x28,%rsp\n\t",
    ".seh_stackalloc 0x28\n\t",
    ".seh_endprologue\n\t",
    "movq %r9,0x48(%rsp)\n\t",
    "leaq 0x48(%rsp),%r9\n\t", // stack
    "movq $0,0x20(%rsp)\n\t",  // fpu_stack
    "call {ndr64_async}\n\t",
    "addq $0x28,%rsp\n\t",
    "ret",
    func_end!(),
    client = sym ndr_stubless_client_call,
    ndrp = sym NdrpClientCall2,
    async_call = sym ndr_async_client_call,
    ndr64 = sym ndr64_client_call,
    ndr64_async = sym ndr64_async_client_call,
    options(att_syntax)
);

// ============================================================================ aarch64
#[cfg(target_arch = "aarch64")]
global_asm!(
    func_begin!("call_stubless_func"),
    "stp x29, x30, [sp, #-0x90]!\n\t",
    ".seh_save_fplr_x 0x90\n\t",
    "mov x29, sp\n\t",
    ".seh_set_fp\n\t",
    ".seh_endprologue\n\t",
    "stp d0, d1, [sp, #0x10]\n\t",
    "stp d2, d3, [sp, #0x20]\n\t",
    "stp d4, d5, [sp, #0x30]\n\t",
    "stp d6, d7, [sp, #0x40]\n\t",
    "stp x0, x1, [sp, #0x50]\n\t",
    "stp x2, x3, [sp, #0x60]\n\t",
    "stp x4, x5, [sp, #0x70]\n\t",
    "stp x6, x7, [sp, #0x80]\n\t",
    "mov w0, w16\n\t",       // index
    "add x1, sp, #0x50\n\t", // args
    "add x2, sp, #0x10\n\t", // fpu_regs
    "bl {client}\n\t",
    "ldp x29, x30, [sp], #0x90\n\t",
    "ret",
    func_end!(),
    func_begin!("stubless_thunks"),
    concat!(".irp num,", thunk_numbers!()),
    ".globl ObjectStublessClient\\num\n",
    "ObjectStublessClient\\num:\n\t",
    "mov w16,#\\num\n\t",
    "b call_stubless_func\n\t",
    ".endr",
    func_end!(),
    func_begin!("vtbl_thunks"),
    concat!(".irp num,", thunk_numbers!()),
    ".globl NdrProxyForwardingFunction\\num\n",
    "NdrProxyForwardingFunction\\num:\n\t",
    "ldr x0, [x0, #0x20]\n\t",
    "ldr x16, [x0]\n\t",
    "mov x17, #\\num\n\t",
    "ldr x16, [x16, x17, lsl #3]\n\t",
    "br x16\n\t",
    ".endr",
    func_end!(),
    func_begin!("call_server_func"),
    "stp x29, x30, [sp, #-0x20]!\n\t",
    ".seh_save_fplr_x 0x20\n\t",
    "stp x19, x20, [sp, #0x10]\n\t",
    ".seh_save_regp x19, 0x10\n\t",
    "mov x29, sp\n\t",
    ".seh_set_fp\n\t",
    ".seh_endprologue\n\t",
    "add x9, x2, #16*8+15\n\t",
    "lsr x9, x9, #4\n\t",
    "sub sp, sp, x9, lsl #4\n\t",
    "mov x19, x0\n\t",       // func
    "mov x0, x1\n\t",        // args
    "mov x1, sp\n\t",        // regs
    "add x2, sp, #16*8\n\t", // stack
    "bl {stack_to_regs}\n\t",
    "ldp x2, x3, [sp, #0x10]\n\t",
    "ldp x4, x5, [sp, #0x20]\n\t",
    "ldp x6, x7, [sp, #0x30]\n\t",
    "ldp d0, d1, [sp, #0x40]\n\t",
    "ldp d2, d3, [sp, #0x50]\n\t",
    "ldp d4, d5, [sp, #0x60]\n\t",
    "ldp d6, d7, [sp, #0x70]\n\t",
    "ldp x0, x1, [sp], #0x80\n\t",
    "blr x19\n\t",
    "mov sp, x29\n\t",
    "ldp x19, x20, [sp, #0x10]\n\t",
    "ldp x29, x30, [sp], #0x20\n\t",
    "ret",
    func_end!(),
    func_begin!("NdrClientCall2"),
    "stp x29, x30, [sp, #-0x40]!\n\t",
    ".seh_save_fplr_x 0x40\n\t",
    ".seh_endprologue\n\t",
    "stp x2, x3, [sp, #0x10]\n\t",
    "stp x4, x5, [sp, #0x20]\n\t",
    "stp x6, x7, [sp, #0x30]\n\t",
    "add x2, sp, #0x10\n\t", // stack
    "mov x3, #0\n\t",        // fpu_stack
    "bl {ndrp}\n\t",
    "ldp x29, x30, [sp], #0x40\n\t",
    "ret",
    func_end!(),
    func_begin!("NdrAsyncClientCall"),
    "stp x29, x30, [sp, #-0x40]!\n\t",
    ".seh_save_fplr_x 0x40\n\t",
    ".seh_endprologue\n\t",
    "stp x2, x3, [sp, #0x10]\n\t",
    "stp x4, x5, [sp, #0x20]\n\t",
    "stp x6, x7, [sp, #0x30]\n\t",
    "add x2, sp, #0x10\n\t", // stack
    "mov x3, #0\n\t",        // fpu_stack
    "bl {async_call}\n\t",
    "ldp x29, x30, [sp], #0x40\n\t",
    "ret",
    func_end!(),
    func_begin!("NdrClientCall3"),
    "stp x29, x30, [sp, #-0x40]!\n\t",
    ".seh_save_fplr_x 0x40\n\t",
    ".seh_endprologue\n\t",
    "str x3, [sp, #0x18]\n\t",
    "stp x4, x5, [sp, #0x20]\n\t",
    "stp x6, x7, [sp, #0x30]\n\t",
    "add x3, sp, #0x18\n\t", // stack
    "bl {ndr64}\n\t",
    "ldp x29, x30, [sp], #0x40\n\t",
    "ret",
    func_end!(),
    func_begin!("Ndr64AsyncClientCall"),
    "stp x29, x30, [sp, #-0x40]!\n\t",
    ".seh_save_fplr_x 0x40\n\t",
    ".seh_endprologue\n\t",
    "str x3, [sp, #0x18]\n\t",
    "stp x4, x5, [sp, #0x20]\n\t",
    "stp x6, x7, [sp, #0x30]\n\t",
    "add x3, sp, #0x18\n\t", // stack
    "mov x4, #0\n\t",        // fpu_stack
    "bl {ndr64_async}\n\t",
    "ldp x29, x30, [sp], #0x40\n\t",
    "ret",
    func_end!(),
    client = sym ndr_stubless_client_call,
    ndrp = sym NdrpClientCall2,
    async_call = sym ndr_async_client_call,
    ndr64 = sym ndr64_client_call,
    ndr64_async = sym ndr64_async_client_call,
    stack_to_regs = sym args_stack_to_regs,
);
