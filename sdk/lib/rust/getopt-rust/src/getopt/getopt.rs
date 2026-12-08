use crate::prelude::*;
use core::ffi::c_void;

// Hand-ported (`port macros` refuses object-like macros over a caller's local): getopt.c's
// option-string macros all read the CALLER's `options` parameter, so each takes it as an
// argument -- macro_rules! hygiene would not see the local otherwise.
// getopt.c:34  #define IGNORE_FIRST (*options == '-' || *options == '+')
macro_rules! IGNORE_FIRST {
    ($o:expr) => {
        (*$o == b'-' as ::core::ffi::c_char || *$o == b'+' as ::core::ffi::c_char)
    };
}
// getopt.c:35  #define PRINT_ERROR ((opterr) && ((*options != ':') || (IGNORE_FIRST && options[1] != ':')))
macro_rules! PRINT_ERROR {
    ($o:expr) => {
        (opterr != 0
            && (*$o != b':' as ::core::ffi::c_char
                || (IGNORE_FIRST!($o) && *$o.offset(1) != b':' as ::core::ffi::c_char)))
    };
}
// getopt.c:38  #define IS_POSIXLY_CORRECT (getenv("POSIXLY_CORRECT") != NULL)
macro_rules! IS_POSIXLY_CORRECT {
    () => {
        !getenv(b"POSIXLY_CORRECT\0".as_ptr() as *const ::core::ffi::c_char).is_null()
    };
}
// getopt.c:41  #define PERMUTE (!IS_POSIXLY_CORRECT && !IGNORE_FIRST)
macro_rules! PERMUTE {
    ($o:expr) => {
        (!IS_POSIXLY_CORRECT!() && !IGNORE_FIRST!($o))
    };
}
// getopt.c:43  #define IN_ORDER (!IS_POSIXLY_CORRECT && *options == '-')
macro_rules! IN_ORDER {
    ($o:expr) => {
        (!IS_POSIXLY_CORRECT!() && *$o == b'-' as ::core::ffi::c_char)
    };
}
// getopt.c:46  #define BADARG ((IGNORE_FIRST && options[1] == ':') || (*options == ':') ? (int)':' : (int)'?')
// C precedence: `A || B ? x : y` is `(A || B) ? x : y`.
macro_rules! BADARG {
    ($o:expr) => {
        (if (IGNORE_FIRST!($o) && *$o.offset(1) == b':' as ::core::ffi::c_char)
            || *$o == b':' as ::core::ffi::c_char
        {
            b':' as ::core::ffi::c_int
        } else {
            b'?' as ::core::ffi::c_int
        })
    };
}

/// `va_list` is `char *` in the CRT's headers on all three targets.
type va_list = *mut ::core::ffi::c_char;
unsafe extern "C" {
    fn vfprintf(stream: *mut FILE, format: *const ::core::ffi::c_char, ap: va_list) -> ::core::ffi::c_int;
    fn getenv(name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut opterr: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

#[no_mangle]
pub static mut optind: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

#[no_mangle]
pub static mut optopt: ::core::ffi::c_int = '?' as i32;

#[no_mangle]
pub static mut optreset: ::core::ffi::c_int = 0;

#[no_mangle]
pub static mut optarg: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;

static mut EMSG: [::core::ffi::c_char; 1] = [0; 1];

static mut place: *mut ::core::ffi::c_char = unsafe { &raw const EMSG as *mut ::core::ffi::c_char };

static mut nonopt_start: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);

static mut nonopt_end: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);

static mut recargchar: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_char; 34]>(
        *b"option requires an argument -- %c\0",
    )
};

static mut recargstring: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_char; 34]>(
        *b"option requires an argument -- %s\0",
    )
};

static mut ambig: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(*b"ambiguous option -- %.*s\0")
};

static mut noarg: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_char; 40]>(
        *b"option doesn't take an argument -- %.*s\0",
    )
};

static mut illoptchar: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"unknown option -- %c\0")
};

static mut illoptstring: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"unknown option -- %s\0")
};

unsafe extern "C" fn _vwarnx(fmt: *const i8, ap: va_list) {
    fprintf(
        (__iob_func() as *mut FILE).offset(2) as *mut FILE,
        b"%s: \0".as_ptr() as *const i8,
        *(*__p___argv()).offset(0),
    );
    if !fmt.is_null() {
        vfprintf(
            (__iob_func() as *mut FILE).offset(2) as *mut FILE,
            fmt,
            ap,
        );
    }
    fprintf(
        (__iob_func() as *mut FILE).offset(2) as *mut FILE,
        b"\n\0".as_ptr() as *const i8,
    );
}

#[no_mangle]
unsafe extern "C" fn warnx_v(fmt: *const i8, ap_list: *mut ::core::ffi::c_void) {
    let mut ap: va_list = *(ap_list as *mut va_list);
    _vwarnx(fmt, ap);
}



unsafe extern "C" fn gcd(mut a: ::core::ffi::c_int, mut b: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_int = 0;
    c = a % b;
    while c != 0 {
        a = b;
        b = c;
        c = a % b;
    }
    return b;
}

unsafe extern "C" fn permute_args(
    panonopt_start: i32,
    panonopt_end: i32,
    opt_end: i32,
    nargv: *const *mut i8,
) {
    let mut cstart: i32;
    let mut cyclelen: i32;
    let mut i: i32;
    let mut j: i32;
    let mut ncycle: i32;
    let mut nnonopts: i32;
    let mut nopts: i32;
    let mut pos: i32;
    let mut swap: *mut i8;

    _DIAGASSERT!(!nargv.is_null());

    nnonopts = panonopt_end - panonopt_start;
    nopts = opt_end - panonopt_end;
    ncycle = gcd(nnonopts, nopts);
    cyclelen = (opt_end - panonopt_start) / ncycle;

    i = 0;
    while i < ncycle {
        cstart = panonopt_end + i;
        pos = cstart;
        j = 0;
        while j < cyclelen {
            if pos >= panonopt_end {
                pos -= nnonopts;
            } else {
                pos += nopts;
            }
            swap = *nargv.offset(pos as isize);

            *(nargv as *mut *mut i8).offset(pos as isize) = *nargv.offset(cstart as isize);

            *(nargv as *mut *mut i8).offset(cstart as isize) = swap;
            j += 1;
        }
        i += 1;
    }
}

unsafe extern "C" fn getopt_internal(
    mut nargc: ::core::ffi::c_int,
    mut nargv: *const *mut ::core::ffi::c_char,
    mut options: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut oli: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut optchar: ::core::ffi::c_int = 0;

    _DIAGASSERT!(!nargv.is_null());
    _DIAGASSERT!(!options.is_null());

    optarg = ::core::ptr::null_mut::<::core::ffi::c_char>();

    if optind == 0 {
        optind = 1;
    }

    if optreset != 0 {
        nonopt_end = -1;
        nonopt_start = nonopt_end;
    }

    'start: loop {
        if optreset != 0 || *place == 0 {
            optreset = 0;
            if optind >= nargc {
                place = EMSG.as_ptr() as *mut ::core::ffi::c_char;
                if nonopt_end != -1 {
                    permute_args(nonopt_start, nonopt_end, optind, nargv);
                    optind -= nonopt_end - nonopt_start;
                } else if nonopt_start != -1 {
                    optind = nonopt_start;
                }
                nonopt_end = -1;
                nonopt_start = nonopt_end;
                return -1;
            }
            place = *nargv.offset(optind as isize);
            if (*place as ::core::ffi::c_int != '-' as i32)
                || (*place.offset(1 as isize) as ::core::ffi::c_int
                    == '\0' as i32)
            {
                place = EMSG.as_ptr() as *mut ::core::ffi::c_char;
                if IN_ORDER!(options) {
                    let fresh2 = optind;
                    optind += 1;
                    optarg = *nargv.offset(fresh2 as isize);
                    return INORDER;
                }
                if !(PERMUTE!(options)) {
                    return -1;
                }

                if nonopt_start == -1 {
                    nonopt_start = optind;
                } else if nonopt_end != -1 {
                    permute_args(nonopt_start, nonopt_end, optind, nargv);
                    nonopt_start = optind - (nonopt_end - nonopt_start);
                    nonopt_end = -1;
                }
                optind += 1;

                continue 'start;
            }
            if nonopt_start != -1 && nonopt_end == -1 {
                nonopt_end = optind;
            }
            if *place.offset(1 as isize) != 0 && {
                place = place.offset(1);
                *place == '-' as i8
            } {
                place = place.offset(1);
                return -2;
            }
        }
        break 'start;
    }

    let fresh3 = place;
    place = place.offset(1);
    optchar = *fresh3 as ::core::ffi::c_int;
    if optchar == ':' as i32 || {
        oli = strchr(
            options.offset(
                (if IGNORE_FIRST!(options) { 1 } else { 0 }) as isize,
            ),
            optchar,
        );
        oli.is_null()
    } {
        if *place == 0 {
            optind += 1;
        }
        if PRINT_ERROR!(options) {
            warnx(illoptchar.as_ptr(), optchar);
        }
        optopt = optchar;
        return BADCH;
    }
    if optchar == 'W' as i32 && *oli.offset(1 as isize) == ';' as i8 {
        if *place != 0 {
            return -2;
        }

        optind += 1;
        if optind >= nargc {
            place = EMSG.as_ptr() as *mut ::core::ffi::c_char;
            if PRINT_ERROR!(options) {
                warnx(recargchar.as_ptr(), optchar);
            }
            optopt = optchar;
            return BADARG!(options);
        } else {
            place = *nargv.offset(optind as isize);
        }

        return -2;
    }
    oli = oli.offset(1);
    if *oli != ':' as i8 {
        if *place == 0 {
            optind += 1;
        }
    } else {
        optarg = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if *place != 0 {
            optarg = place;
        } else if *oli.offset(1 as isize) != ':' as i8 {
            optind += 1;
            if optind >= nargc {
                place = EMSG.as_ptr() as *mut ::core::ffi::c_char;
                if PRINT_ERROR!(options) {
                    warnx(recargchar.as_ptr(), optchar);
                }
                optopt = optchar;
                return BADARG!(options);
            } else {
                optarg = *nargv.offset(optind as isize);
            }
        }
        place = EMSG.as_ptr() as *mut ::core::ffi::c_char;
        optind += 1;
    }

    optchar
}
#[no_mangle]
pub unsafe extern "C" fn getopt(
    nargc: ::core::ffi::c_int,
    nargv: *const *mut ::core::ffi::c_char,
    options: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int;

    _DIAGASSERT!(!nargv.is_null());
    _DIAGASSERT!(!options.is_null());

    retval = getopt_internal(nargc, nargv, options);
    if retval == -2 {
        optind += 1;

        if nonopt_end != -1 {
            permute_args(nonopt_start, nonopt_end, optind, nargv);
            optind -= nonopt_end - nonopt_start;
        }
        nonopt_start = -1;
        nonopt_end = -1;
        retval = -1;
    }
    return retval;
}

#[no_mangle]
pub unsafe extern "C" fn getopt_long(
    mut nargc: ::core::ffi::c_int,
    mut nargv: *const *mut ::core::ffi::c_char,
    mut options: *const ::core::ffi::c_char,
    mut long_options: *const option,
    mut idx: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0;

    _DIAGASSERT!(nargv != core::ptr::null());
    _DIAGASSERT!(options != core::ptr::null());
    _DIAGASSERT!(long_options != core::ptr::null());

    retval = getopt_internal(nargc, nargv, options);
    if retval == -(2 as ::core::ffi::c_int) {
        let mut current_argv: *mut ::core::ffi::c_char = core::ptr::null_mut();
        let mut has_equal: *mut ::core::ffi::c_char = core::ptr::null_mut();
        let mut current_argv_len: size_t = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut match_0: ::core::ffi::c_int = 0;

        current_argv = place;
        match_0 = -(1 as ::core::ffi::c_int);

        optind += 1;
        place = EMSG.as_ptr() as *mut ::core::ffi::c_char;

        if *current_argv as ::core::ffi::c_int == '\0' as i32 {
            if nonopt_end != -(1 as ::core::ffi::c_int) {
                permute_args(nonopt_start, nonopt_end, optind, nargv);
                optind -= nonopt_end - nonopt_start;
            }
            nonopt_start = -(1 as ::core::ffi::c_int);
            nonopt_end = nonopt_start;
            return -(1 as ::core::ffi::c_int);
        }
        has_equal = strchr(current_argv, '=' as i32);
        if !has_equal.is_null() {
            current_argv_len =
                has_equal.offset_from(current_argv) as ::core::ffi::c_longlong as size_t;
            has_equal = has_equal.offset(1);
        } else {
            current_argv_len = strlen(current_argv);
        }

        i = 0 as ::core::ffi::c_int;
        while !(*long_options.offset(i as isize)).name.is_null() {
            if strncmp(
                current_argv,
                (*long_options.offset(i as isize)).name,
                current_argv_len,
            ) != 0
            {
                i += 1;
                continue;
            }

            if strlen((*long_options.offset(i as isize)).name)
                == current_argv_len as ::core::ffi::c_uint as size_t
            {
                match_0 = i;
                break;
            }
            if match_0 == -(1 as ::core::ffi::c_int) {
                match_0 = i;
            } else {
                if opterr != 0
                    && (*options as ::core::ffi::c_int != ':' as i32
                        || (*options as ::core::ffi::c_int == '-' as i32
                            || *options as ::core::ffi::c_int == '+' as i32)
                            && *options.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                != ':' as i32)
                {
                    warnx(
                        ambig.as_ptr() as *const ::core::ffi::c_char,
                        current_argv_len as ::core::ffi::c_int,
                        current_argv,
                    );
                }
                optopt = 0 as ::core::ffi::c_int;
                return BADCH as ::core::ffi::c_int;
            }
            i += 1;
        }
        if match_0 != -(1 as ::core::ffi::c_int) {
            if (*long_options.offset(match_0 as isize)).has_arg
                == no_argument as ::core::ffi::c_int
                && !has_equal.is_null()
            {
                if opterr != 0
                    && (*options as ::core::ffi::c_int != ':' as i32
                        || (*options as ::core::ffi::c_int == '-' as i32
                            || *options as ::core::ffi::c_int == '+' as i32)
                            && *options.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                != ':' as i32)
                {
                    warnx(
                        noarg.as_ptr() as *const ::core::ffi::c_char,
                        current_argv_len as ::core::ffi::c_int,
                        current_argv,
                    );
                }

                if (*long_options.offset(match_0 as isize)).flag.is_null() {
                    optopt = (*long_options.offset(match_0 as isize)).val;
                } else {
                    optopt = 0 as ::core::ffi::c_int;
                }
                return BADARG!(options) as ::core::ffi::c_int;
            }
            if (*long_options.offset(match_0 as isize)).has_arg
                == required_argument as ::core::ffi::c_int
                || (*long_options.offset(match_0 as isize)).has_arg
                    == optional_argument as ::core::ffi::c_int
            {
                if !has_equal.is_null() {
                    optarg = has_equal;
                } else if (*long_options.offset(match_0 as isize)).has_arg
                    == required_argument as ::core::ffi::c_int
                {
                    let fresh4 = optind;
                    optind += 1;
                    optarg = *nargv.offset(fresh4 as isize);
                }
            }
            if (*long_options.offset(match_0 as isize)).has_arg
                == required_argument as ::core::ffi::c_int
                && optarg.is_null()
            {
                if opterr != 0
                    && (*options as ::core::ffi::c_int != ':' as i32
                        || (*options as ::core::ffi::c_int == '-' as i32
                            || *options as ::core::ffi::c_int == '+' as i32)
                            && *options.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                != ':' as i32)
                {
                    warnx(
                        recargstring.as_ptr() as *const ::core::ffi::c_char,
                        current_argv,
                    );
                }

                if (*long_options.offset(match_0 as isize)).flag.is_null() {
                    optopt = (*long_options.offset(match_0 as isize)).val;
                } else {
                    optopt = 0 as ::core::ffi::c_int;
                }
                optind -= 1;
                return BADARG!(options) as ::core::ffi::c_int;
            }
        } else {
            if opterr != 0
                && (*options as ::core::ffi::c_int != ':' as i32
                    || (*options as ::core::ffi::c_int == '-' as i32
                        || *options as ::core::ffi::c_int == '+' as i32)
                        && *options.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                            != ':' as i32)
            {
                warnx(
                    illoptstring.as_ptr() as *const ::core::ffi::c_char,
                    current_argv,
                );
            }
            optopt = 0 as ::core::ffi::c_int;
            return BADCH as ::core::ffi::c_int;
        }
        if !(*long_options.offset(match_0 as isize)).flag.is_null() {
            *(*long_options.offset(match_0 as isize)).flag =
                (*long_options.offset(match_0 as isize)).val;
            retval = 0 as ::core::ffi::c_int;
        } else {
            retval = (*long_options.offset(match_0 as isize)).val;
        }
        if !idx.is_null() {
            *idx = match_0;
        }
    }
    return retval;
}
