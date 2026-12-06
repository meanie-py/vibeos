//! jscript's substrate is com-sys (VARENUM and the OLE types). What jscript uses as a
//! `case` label that com-sys does not carry is transcribed here, or the match arm would bind
//! as a silent catch-all (profile_derive SWITCH_CONST_IN_BASE_HEADER).
#![allow(dead_code)]

// winnt.h: DllMain's fdwReason (jscript_main.c's switch).
pub const DLL_PROCESS_DETACH: u32 = 0;
pub const DLL_PROCESS_ATTACH: u32 = 1;
