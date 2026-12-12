use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut pSQLAllocConnect: Option<unsafe extern "C" fn(SQLHENV, *mut SQLHDBC) -> SQLRETURN> =
    None;

static mut pSQLAllocEnv: Option<unsafe extern "C" fn(*mut SQLHENV) -> SQLRETURN> = None;

static mut pSQLAllocHandle: Option<
    unsafe extern "C" fn(SQLSMALLINT, SQLHANDLE, *mut SQLHANDLE) -> SQLRETURN,
> = None;

static mut pSQLAllocHandleStd: Option<
    unsafe extern "C" fn(SQLSMALLINT, SQLHANDLE, *mut SQLHANDLE) -> SQLRETURN,
> = None;

static mut pSQLAllocStmt: Option<unsafe extern "C" fn(SQLHDBC, *mut SQLHSTMT) -> SQLRETURN> = None;

static mut pSQLBindCol: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        SQLLEN,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLBindParam: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLULEN,
        SQLSMALLINT,
        SQLPOINTER,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLBindParameter: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLULEN,
        SQLSMALLINT,
        SQLPOINTER,
        SQLLEN,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLBrowseConnect: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLBrowseConnectW: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLBulkOperations: Option<unsafe extern "C" fn(SQLHSTMT, SQLSMALLINT) -> SQLRETURN> =
    None;

static mut pSQLCancel: Option<unsafe extern "C" fn(SQLHSTMT) -> SQLRETURN> = None;

static mut pSQLCloseCursor: Option<unsafe extern "C" fn(SQLHSTMT) -> SQLRETURN> = None;

static mut pSQLColAttribute: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLUSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLColAttributeW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLUSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLColAttributes: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLUSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLColAttributesW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLUSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLColumnPrivileges: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLColumnPrivilegesW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLColumns: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLColumnsW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLConnect: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLConnectW: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLCopyDesc: Option<unsafe extern "C" fn(SQLHDESC, SQLHDESC) -> SQLRETURN> = None;

static mut pSQLDataSources: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLUSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDataSourcesA: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLUSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDataSourcesW: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLUSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDescribeCol: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLULEN,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDescribeColW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLULEN,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDescribeParam: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLULEN,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDisconnect: Option<unsafe extern "C" fn(SQLHDBC) -> SQLRETURN> = None;

static mut pSQLDriverConnect: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        SQLHWND,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDriverConnectW: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        SQLHWND,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDrivers: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLUSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLDriversW: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLUSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLEndTran: Option<
    unsafe extern "C" fn(SQLSMALLINT, SQLHANDLE, SQLSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLError: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLHDBC,
        SQLHSTMT,
        *mut SQLCHAR,
        *mut SQLINTEGER,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLErrorW: Option<
    unsafe extern "C" fn(
        SQLHENV,
        SQLHDBC,
        SQLHSTMT,
        *mut SQLWCHAR,
        *mut SQLINTEGER,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLExecDirect: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLCHAR, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLExecDirectW: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLWCHAR, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLExecute: Option<unsafe extern "C" fn(SQLHSTMT) -> SQLRETURN> = None;

static mut pSQLExtendedFetch: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLLEN,
        *mut SQLULEN,
        *mut SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLFetch: Option<unsafe extern "C" fn(SQLHSTMT) -> SQLRETURN> = None;

static mut pSQLFetchScroll: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLSMALLINT, SQLLEN) -> SQLRETURN,
> = None;

static mut pSQLForeignKeys: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLForeignKeysW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLFreeConnect: Option<unsafe extern "C" fn(SQLHDBC) -> SQLRETURN> = None;

static mut pSQLFreeEnv: Option<unsafe extern "C" fn(SQLHENV) -> SQLRETURN> = None;

static mut pSQLFreeHandle: Option<unsafe extern "C" fn(SQLSMALLINT, SQLHANDLE) -> SQLRETURN> = None;

static mut pSQLFreeStmt: Option<unsafe extern "C" fn(SQLHSTMT, SQLUSMALLINT) -> SQLRETURN> = None;

static mut pSQLGetConnectAttr: Option<
    unsafe extern "C" fn(SQLHDBC, SQLINTEGER, SQLPOINTER, SQLINTEGER, *mut SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLGetConnectAttrW: Option<
    unsafe extern "C" fn(SQLHDBC, SQLINTEGER, SQLPOINTER, SQLINTEGER, *mut SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLGetConnectOption: Option<
    unsafe extern "C" fn(SQLHDBC, SQLUSMALLINT, SQLPOINTER) -> SQLRETURN,
> = None;

static mut pSQLGetConnectOptionW: Option<
    unsafe extern "C" fn(SQLHDBC, SQLUSMALLINT, SQLPOINTER) -> SQLRETURN,
> = None;

static mut pSQLGetCursorName: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLCHAR, SQLSMALLINT, *mut SQLSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLGetCursorNameW: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLWCHAR, SQLSMALLINT, *mut SQLSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLGetData: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        SQLLEN,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDescField: Option<
    unsafe extern "C" fn(
        SQLHDESC,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        SQLINTEGER,
        *mut SQLINTEGER,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDescFieldW: Option<
    unsafe extern "C" fn(
        SQLHDESC,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        SQLINTEGER,
        *mut SQLINTEGER,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDescRec: Option<
    unsafe extern "C" fn(
        SQLHDESC,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLLEN,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDescRecW: Option<
    unsafe extern "C" fn(
        SQLHDESC,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLLEN,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDiagField: Option<
    unsafe extern "C" fn(
        SQLSMALLINT,
        SQLHANDLE,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDiagFieldW: Option<
    unsafe extern "C" fn(
        SQLSMALLINT,
        SQLHANDLE,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDiagRec: Option<
    unsafe extern "C" fn(
        SQLSMALLINT,
        SQLHANDLE,
        SQLSMALLINT,
        *mut SQLCHAR,
        *mut SQLINTEGER,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetDiagRecW: Option<
    unsafe extern "C" fn(
        SQLSMALLINT,
        SQLHANDLE,
        SQLSMALLINT,
        *mut SQLWCHAR,
        *mut SQLINTEGER,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetEnvAttr: Option<
    unsafe extern "C" fn(SQLHENV, SQLINTEGER, SQLPOINTER, SQLINTEGER, *mut SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLGetFunctions: Option<
    unsafe extern "C" fn(SQLHDBC, SQLUSMALLINT, *mut SQLUSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLGetInfo: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        SQLUSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetInfoW: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        SQLUSMALLINT,
        SQLPOINTER,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetStmtAttr: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLINTEGER,
        SQLPOINTER,
        SQLINTEGER,
        *mut SQLINTEGER,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetStmtAttrW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLINTEGER,
        SQLPOINTER,
        SQLINTEGER,
        *mut SQLINTEGER,
    ) -> SQLRETURN,
> = None;

static mut pSQLGetStmtOption: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLUSMALLINT, SQLPOINTER) -> SQLRETURN,
> = None;

static mut pSQLGetTypeInfo: Option<unsafe extern "C" fn(SQLHSTMT, SQLSMALLINT) -> SQLRETURN> = None;

static mut pSQLGetTypeInfoW: Option<unsafe extern "C" fn(SQLHSTMT, SQLSMALLINT) -> SQLRETURN> =
    None;

static mut pSQLMoreResults: Option<unsafe extern "C" fn(SQLHSTMT) -> SQLRETURN> = None;

static mut pSQLNativeSql: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        *mut SQLCHAR,
        SQLINTEGER,
        *mut SQLCHAR,
        SQLINTEGER,
        *mut SQLINTEGER,
    ) -> SQLRETURN,
> = None;

static mut pSQLNativeSqlW: Option<
    unsafe extern "C" fn(
        SQLHDBC,
        *mut SQLWCHAR,
        SQLINTEGER,
        *mut SQLWCHAR,
        SQLINTEGER,
        *mut SQLINTEGER,
    ) -> SQLRETURN,
> = None;

static mut pSQLNumParams: Option<unsafe extern "C" fn(SQLHSTMT, *mut SQLSMALLINT) -> SQLRETURN> =
    None;

static mut pSQLNumResultCols: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLParamData: Option<unsafe extern "C" fn(SQLHSTMT, *mut SQLPOINTER) -> SQLRETURN> =
    None;

static mut pSQLParamOptions: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLULEN, *mut SQLULEN) -> SQLRETURN,
> = None;

static mut pSQLPrepare: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLCHAR, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLPrepareW: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLWCHAR, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLPrimaryKeys: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLPrimaryKeysW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLProcedureColumns: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLProcedureColumnsW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLProcedures: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLProceduresW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLPutData: Option<unsafe extern "C" fn(SQLHSTMT, SQLPOINTER, SQLLEN) -> SQLRETURN> =
    None;

static mut pSQLRowCount: Option<unsafe extern "C" fn(SQLHSTMT, *mut SQLLEN) -> SQLRETURN> = None;

static mut pSQLSetConnectAttr: Option<
    unsafe extern "C" fn(SQLHDBC, SQLINTEGER, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetConnectAttrW: Option<
    unsafe extern "C" fn(SQLHDBC, SQLINTEGER, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetConnectOption: Option<
    unsafe extern "C" fn(SQLHDBC, SQLUSMALLINT, SQLULEN) -> SQLRETURN,
> = None;

static mut pSQLSetConnectOptionW: Option<
    unsafe extern "C" fn(SQLHDBC, SQLUSMALLINT, SQLULEN) -> SQLRETURN,
> = None;

static mut pSQLSetCursorName: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLCHAR, SQLSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLSetCursorNameW: Option<
    unsafe extern "C" fn(SQLHSTMT, *mut SQLWCHAR, SQLSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLSetDescField: Option<
    unsafe extern "C" fn(SQLHDESC, SQLSMALLINT, SQLSMALLINT, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetDescFieldW: Option<
    unsafe extern "C" fn(SQLHDESC, SQLSMALLINT, SQLSMALLINT, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetDescRec: Option<
    unsafe extern "C" fn(
        SQLHDESC,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLLEN,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLPOINTER,
        *mut SQLLEN,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLSetEnvAttr: Option<
    unsafe extern "C" fn(SQLHENV, SQLINTEGER, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetParam: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        SQLSMALLINT,
        SQLSMALLINT,
        SQLULEN,
        SQLSMALLINT,
        SQLPOINTER,
        *mut SQLLEN,
    ) -> SQLRETURN,
> = None;

static mut pSQLSetPos: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLSETPOSIROW, SQLUSMALLINT, SQLUSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLSetScrollOptions: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLUSMALLINT, SQLLEN, SQLUSMALLINT) -> SQLRETURN,
> = None;

static mut pSQLSetStmtAttr: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLINTEGER, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetStmtAttrW: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLINTEGER, SQLPOINTER, SQLINTEGER) -> SQLRETURN,
> = None;

static mut pSQLSetStmtOption: Option<
    unsafe extern "C" fn(SQLHSTMT, SQLUSMALLINT, SQLULEN) -> SQLRETURN,
> = None;

static mut pSQLSpecialColumns: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        SQLUSMALLINT,
        SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLSpecialColumnsW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        SQLUSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        SQLUSMALLINT,
        SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLStatistics: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        SQLUSMALLINT,
        SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLStatisticsW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        SQLUSMALLINT,
        SQLUSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLTablePrivileges: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLTablePrivilegesW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLTables: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLTablesW: Option<
    unsafe extern "C" fn(
        SQLHSTMT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
        *mut SQLWCHAR,
        SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut pSQLTransact: Option<unsafe extern "C" fn(SQLHENV, SQLHDBC, SQLUSMALLINT) -> SQLRETURN> =
    None;

static mut pSQLGetDiagRecA: Option<
    unsafe extern "C" fn(
        SQLSMALLINT,
        SQLHANDLE,
        SQLSMALLINT,
        *mut SQLCHAR,
        *mut SQLINTEGER,
        *mut SQLCHAR,
        SQLSMALLINT,
        *mut SQLSMALLINT,
    ) -> SQLRETURN,
> = None;

static mut dmHandle: *mut ::core::ffi::c_void =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut nErrorType: ::core::ffi::c_int = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(odbc) / WINE_DECLARE_DEBUG_CHANNEL(winediag): debug-channel macros, not translated here.
// Forward prototypes (ODBC_LoadDriverManager, ODBC_LoadDMFunctions, ODBC32_SQL*): fn declarations, not emitted here.

pub const ERROR_FREE: i32 = 0;
pub const ERROR_SQLERROR: i32 = 1;
pub const ERROR_LIBRARY_NOT_FOUND: i32 = 2;

unsafe extern "C" fn ODBC_ReplicateODBCInstToRegistry(hEnv: SQLHENV) {
    let mut hODBCInst: HKEY = core::ptr::null_mut();
    let mut reg_ret: LONG = 0;
    let mut success: BOOL = 0;

    success = (FALSE) as BOOL;

    reg_ret = RegCreateKeyExA(
        HKEY_LOCAL_MACHINE,
        b"Software\\ODBC\\ODBCINST.INI\0".as_ptr() as LPCSTR,
        0,
        core::ptr::null_mut(),
        REG_OPTION_NON_VOLATILE,
        KEY_ALL_ACCESS,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hODBCInst),
        core::ptr::null_mut(),
    );
    if reg_ret == (ERROR_SUCCESS as LONG) {
        let mut hDrivers: HKEY = core::ptr::null_mut();
        reg_ret = RegCreateKeyExA(
            hODBCInst,
            b"ODBC Drivers\0".as_ptr() as LPCSTR,
            0,
            core::ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_ALL_ACCESS,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(hDrivers),
            core::ptr::null_mut(),
        );
        if reg_ret == (ERROR_SUCCESS as LONG) {
            let mut sql_ret: SQLRETURN = 0;
            let mut dirn: SQLUSMALLINT = 0;
            let mut desc: [CHAR; 256] = [0; 256];
            let mut sizedesc: SQLSMALLINT = 0;

            success = (TRUE) as BOOL;
            dirn = (SQL_FETCH_FIRST) as SQLUSMALLINT;
            loop {
                sql_ret = ODBC32_SQLDrivers(
                    hEnv,
                    dirn,
                    desc.as_mut_ptr() as *mut SQLCHAR,
                    core::mem::size_of::<[CHAR; 256]>() as SQLSMALLINT,
                    core::ptr::addr_of_mut!(sizedesc),
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                );
                if !(sql_ret == (SQL_SUCCESS as SQLRETURN) || sql_ret == (SQL_SUCCESS_WITH_INFO as SQLRETURN)) {
                    break;
                }
                /* FIXME Do some proper handling of the SUCCESS_WITH_INFO */
                dirn = (SQL_FETCH_NEXT) as SQLUSMALLINT;
                if sizedesc as i32 == lstrlenA(desc.as_ptr() as LPCSTR) {
                    let mut hThis: HKEY = core::ptr::null_mut();
                    reg_ret = RegQueryValueExA(
                        hDrivers,
                        desc.as_ptr() as LPCSTR,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    );
                    if reg_ret == (ERROR_FILE_NOT_FOUND as LONG) {
                        reg_ret = RegSetValueExA(
                            hDrivers,
                            desc.as_ptr() as LPCSTR,
                            0,
                            REG_SZ,
                            b"Installed\0".as_ptr() as *const BYTE,
                            10,
                        );
                        if reg_ret != (ERROR_SUCCESS as LONG) {
                            success = (FALSE) as BOOL;
                        }
                    } else if reg_ret != (ERROR_SUCCESS as LONG) {
                        success = (FALSE) as BOOL;
                    }
                    reg_ret = RegCreateKeyExA(
                        hODBCInst,
                        desc.as_ptr() as LPCSTR,
                        0,
                        core::ptr::null_mut(),
                        REG_OPTION_NON_VOLATILE,
                        KEY_ALL_ACCESS,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(hThis),
                        core::ptr::null_mut(),
                    );
                    if reg_ret == (ERROR_SUCCESS as LONG) {
                        /* FIXME This is where the settings go.
                         * I suggest that if the disposition says it
                         * exists then we leave it alone.  Alternatively
                         * include an extra value to flag that it is
                         * a replication of the unixODBC/iODBC/...
                         */
                        reg_ret = RegCloseKey(hThis);
                        if reg_ret != (ERROR_SUCCESS as LONG) {
                            TRACE!("Error %d closing %s key\n", reg_ret, desc.as_ptr());
                        }
                    } else {
                        success = (FALSE) as BOOL;
                    }
                } else {
                    WARN!("Unusually long driver name %s not replicated\n", desc.as_ptr());
                    success = (FALSE) as BOOL;
                }
            }
            if sql_ret != (SQL_NO_DATA as SQLRETURN) {
                success = (FALSE) as BOOL;
            }
            reg_ret = RegCloseKey(hDrivers);
            if reg_ret != (ERROR_SUCCESS as LONG) {
                TRACE!("Error %d closing hDrivers\n", reg_ret);
            }
        } else {
            TRACE!("Error %d opening HKLM\\S\\O\\OI\\Drivers\n", reg_ret);
        }
        reg_ret = RegCloseKey(hODBCInst);
        if reg_ret != (ERROR_SUCCESS as LONG) {
            TRACE!("Error %d closing HKLM\\S\\O\\ODBCINST.INI\n", reg_ret);
        }
    } else {
        TRACE!("Error %d opening HKLM\\S\\O\\ODBCINST.INI\n", reg_ret);
    }
    if success == 0 {
        WARN!("May not have replicated all ODBC drivers to the registry\n");
    }
}

unsafe extern "C" fn ODBC_ReplicateODBCToRegistry(mut is_user: BOOL, mut hEnv: SQLHENV) {
    let mut hODBC: HKEY = core::ptr::null_mut();
    let mut reg_ret: LONG = 0;
    let mut sql_ret: SQLRETURN = 0;
    let mut dirn: SQLUSMALLINT = 0;
    let mut dsn: [CHAR; (SQL_MAX_DSN_LENGTH + 1) as _] = [0; (SQL_MAX_DSN_LENGTH + 1) as _];
    let mut sizedsn: SQLSMALLINT = 0;
    let mut desc: [CHAR; 256] = [0; 256];
    let mut sizedesc: SQLSMALLINT = 0;
    let mut success: BOOL = 0;
    let which: *const core::ffi::c_char = if is_user != 0 {
        b"user\0".as_ptr() as *const core::ffi::c_char
    } else {
        b"system\0".as_ptr() as *const core::ffi::c_char
    };

    success = FALSE as BOOL;
    reg_ret = RegCreateKeyExA(
        if is_user != 0 { HKEY_CURRENT_USER } else { HKEY_LOCAL_MACHINE } as HKEY,
        b"Software\\ODBC\\ODBC.INI\0".as_ptr() as LPCSTR,
        0 as DWORD,
        core::ptr::null_mut(),
        REG_OPTION_NON_VOLATILE as DWORD,
        KEY_ALL_ACCESS as REGSAM,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hODBC),
        core::ptr::null_mut(),
    ) as LONG;
    if reg_ret == ERROR_SUCCESS as LONG {
        success = TRUE as BOOL;
        dirn = (if is_user != 0 { SQL_FETCH_FIRST_USER } else { SQL_FETCH_FIRST_SYSTEM }) as SQLUSMALLINT;
        loop {
            sql_ret = ODBC32_SQLDataSources(
                hEnv,
                dirn,
                core::ptr::addr_of_mut!(dsn) as *mut CHAR as *mut SQLCHAR,
                core::mem::size_of::<[CHAR; (SQL_MAX_DSN_LENGTH + 1) as _]>() as SQLSMALLINT,
                core::ptr::addr_of_mut!(sizedsn),
                core::ptr::addr_of_mut!(desc) as *mut CHAR as *mut SQLCHAR,
                core::mem::size_of::<[CHAR; 256]>() as SQLSMALLINT,
                core::ptr::addr_of_mut!(sizedesc),
            );
            if !(sql_ret as core::ffi::c_int == SQL_SUCCESS as core::ffi::c_int
                || sql_ret as core::ffi::c_int == SQL_SUCCESS_WITH_INFO as core::ffi::c_int)
            {
                break;
            }
            /* FIXME Do some proper handling of the SUCCESS_WITH_INFO */
            dirn = SQL_FETCH_NEXT as SQLUSMALLINT;
            if sizedsn as core::ffi::c_int == lstrlenA(core::ptr::addr_of_mut!(dsn) as *mut CHAR as LPCSTR)
                && sizedesc as core::ffi::c_int == lstrlenA(core::ptr::addr_of_mut!(desc) as *mut CHAR as LPCSTR)
            {
                let mut hDSN: HKEY = core::ptr::null_mut();
                reg_ret = RegCreateKeyExA(
                    hODBC,
                    core::ptr::addr_of_mut!(dsn) as *mut CHAR as LPCSTR,
                    0 as DWORD,
                    core::ptr::null_mut(),
                    REG_OPTION_NON_VOLATILE as DWORD,
                    KEY_ALL_ACCESS as REGSAM,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(hDSN),
                    core::ptr::null_mut(),
                ) as LONG;
                if reg_ret == ERROR_SUCCESS as LONG {
                    static DRIVERKEY: [core::ffi::c_char; 7] = unsafe {
                        core::mem::transmute::<[u8; 7], [core::ffi::c_char; 7]>(*b"Driver\0")
                    };
                    reg_ret = RegQueryValueExA(
                        hDSN,
                        (DRIVERKEY).as_ptr(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    ) as LONG;
                    if reg_ret == ERROR_FILE_NOT_FOUND as LONG {
                        reg_ret = RegSetValueExA(
                            hDSN,
                            (DRIVERKEY).as_ptr(),
                            0 as DWORD,
                            REG_SZ as DWORD,
                            core::ptr::addr_of_mut!(desc) as *mut CHAR as LPBYTE,
                            sizedesc as DWORD,
                        ) as LONG;
                        if reg_ret != ERROR_SUCCESS as LONG {
                            success = FALSE as BOOL;
                        }
                    } else if reg_ret != ERROR_SUCCESS as LONG {
                        success = FALSE as BOOL;
                    }
                    reg_ret = RegCloseKey(hDSN) as LONG;
                    if reg_ret != ERROR_SUCCESS as LONG {
                    }
                } else {
                    success = FALSE as BOOL;
                }
            } else {
                WARN!(
                    "Unusually long %s data source name %s (%s) not replicated\n",
                    which,
                    core::ptr::addr_of_mut!(dsn) as *mut CHAR,
                    core::ptr::addr_of_mut!(desc) as *mut CHAR
                );
                success = FALSE as BOOL;
            }
        }
        if sql_ret as core::ffi::c_int != SQL_NO_DATA as core::ffi::c_int {
            success = FALSE as BOOL;
        }
        reg_ret = RegCloseKey(hODBC) as LONG;
        if reg_ret != ERROR_SUCCESS as LONG {
        }
    } else {
    }
    if success == 0 {
        WARN!(
            "May not have replicated all %s ODBC DSNs to the registry\n",
            which
        );
    }
}

unsafe extern "C" fn ODBC_ReplicateToRegistry() {
    let mut sql_ret: SQLRETURN = 0;
    let mut hEnv: SQLHENV = core::ptr::null_mut();
    sql_ret = ODBC32_SQLAllocEnv(core::ptr::addr_of_mut!(hEnv));
    if sql_ret == (SQL_SUCCESS as SQLRETURN) {
        ODBC_ReplicateODBCInstToRegistry(hEnv);
        ODBC_ReplicateODBCToRegistry((FALSE) as BOOL, hEnv);
        ODBC_ReplicateODBCToRegistry((TRUE) as BOOL, hEnv);

        sql_ret = ODBC32_SQLFreeEnv(hEnv);
        if sql_ret != (SQL_SUCCESS as SQLRETURN) {
        }
    } else {
        WARN!("The external ODBC settings have not been replicated to the Wine registry\n");
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            if ODBC_LoadDriverManager() != 0 {
                ODBC_LoadDMFunctions();
                ODBC_ReplicateToRegistry();
            }
        }
        DLL_PROCESS_DETACH => {
            if reserved.is_null() {
                if !dmHandle.is_null() {
                    wine_dlclose(dmHandle, core::ptr::null_mut(), 0);
                }
            }
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn ODBC_LoadDriverManager() -> BOOL {
    let mut s: *const ::core::ffi::c_char =
        getenv(b"LIB_ODBC_DRIVER_MANAGER\0".as_ptr() as *const ::core::ffi::c_char);
    let mut error: [::core::ffi::c_char; 256] = [0; 256];
    // `#ifdef SONAME_LIBODBC` -- a Unix build's config.h name; ReactOS never defines it, so
    // the live C has no default driver manager here.
    'failed: {
        if s.is_null() || *s.offset(0 as isize) == 0 {
            break 'failed;
        }
        dmHandle = wine_dlopen(
            s,
            ((RTLD_LAZY | RTLD_GLOBAL) as i32),
            error.as_mut_ptr(),
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        );
        if !dmHandle.is_null() {
            nErrorType = ERROR_FREE;
            return (TRUE) as BOOL;
        }
    }
    WINE_ERR_!(__wine_dbch_winediag,
        "failed to open library %s: %s\n",
        debugstr_a(s),
        error.as_ptr()
    );
    nErrorType = ERROR_LIBRARY_NOT_FOUND;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn ODBC_LoadDMFunctions() -> BOOL {
    let mut error: [::core::ffi::c_char; 256] = [0; 256];

    macro_rules! LOAD_FUNC {
        ($p:ident, $name:literal) => {
            if {
                $p = ::core::mem::transmute(wine_dlsym(
                    dmHandle,
                    concat!($name, "\0").as_ptr() as *const ::core::ffi::c_char,
                    &raw mut error as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                ));
                !$p.is_none()
            } {
            } else {
                WARN!(
                    "Failed to load %s: %s\n",
                    concat!($name, "\0").as_ptr() as *const ::core::ffi::c_char,
                    &raw mut error as *mut ::core::ffi::c_char
                );
            }
        };
    }

    if dmHandle.is_null() {
        return (FALSE) as BOOL;
    }

    LOAD_FUNC!(pSQLAllocConnect, "SQLAllocConnect");
    LOAD_FUNC!(pSQLAllocEnv, "SQLAllocEnv");
    LOAD_FUNC!(pSQLAllocHandle, "SQLAllocHandle");
    LOAD_FUNC!(pSQLAllocHandleStd, "SQLAllocHandleStd");
    LOAD_FUNC!(pSQLAllocStmt, "SQLAllocStmt");
    LOAD_FUNC!(pSQLBindCol, "SQLBindCol");
    LOAD_FUNC!(pSQLBindParam, "SQLBindParam");
    LOAD_FUNC!(pSQLBindParameter, "SQLBindParameter");
    LOAD_FUNC!(pSQLBrowseConnect, "SQLBrowseConnect");
    LOAD_FUNC!(pSQLBrowseConnectW, "SQLBrowseConnectW");
    LOAD_FUNC!(pSQLBulkOperations, "SQLBulkOperations");
    LOAD_FUNC!(pSQLCancel, "SQLCancel");
    LOAD_FUNC!(pSQLCloseCursor, "SQLCloseCursor");
    LOAD_FUNC!(pSQLColAttribute, "SQLColAttribute");
    LOAD_FUNC!(pSQLColAttributeW, "SQLColAttributeW");
    LOAD_FUNC!(pSQLColAttributes, "SQLColAttributes");
    LOAD_FUNC!(pSQLColAttributesW, "SQLColAttributesW");
    LOAD_FUNC!(pSQLColumnPrivileges, "SQLColumnPrivileges");
    LOAD_FUNC!(pSQLColumnPrivilegesW, "SQLColumnPrivilegesW");
    LOAD_FUNC!(pSQLColumns, "SQLColumns");
    LOAD_FUNC!(pSQLColumnsW, "SQLColumnsW");
    LOAD_FUNC!(pSQLConnect, "SQLConnect");
    LOAD_FUNC!(pSQLConnectW, "SQLConnectW");
    LOAD_FUNC!(pSQLCopyDesc, "SQLCopyDesc");
    LOAD_FUNC!(pSQLDataSources, "SQLDataSources");
    LOAD_FUNC!(pSQLDataSourcesA, "SQLDataSourcesA");
    LOAD_FUNC!(pSQLDataSourcesW, "SQLDataSourcesW");
    LOAD_FUNC!(pSQLDescribeCol, "SQLDescribeCol");
    LOAD_FUNC!(pSQLDescribeColW, "SQLDescribeColW");
    LOAD_FUNC!(pSQLDescribeParam, "SQLDescribeParam");
    LOAD_FUNC!(pSQLDisconnect, "SQLDisconnect");
    LOAD_FUNC!(pSQLDriverConnect, "SQLDriverConnect");
    LOAD_FUNC!(pSQLDriverConnectW, "SQLDriverConnectW");
    LOAD_FUNC!(pSQLDrivers, "SQLDrivers");
    LOAD_FUNC!(pSQLDriversW, "SQLDriversW");
    LOAD_FUNC!(pSQLEndTran, "SQLEndTran");
    LOAD_FUNC!(pSQLError, "SQLError");
    LOAD_FUNC!(pSQLErrorW, "SQLErrorW");
    LOAD_FUNC!(pSQLExecDirect, "SQLExecDirect");
    LOAD_FUNC!(pSQLExecDirectW, "SQLExecDirectW");
    LOAD_FUNC!(pSQLExecute, "SQLExecute");
    LOAD_FUNC!(pSQLExtendedFetch, "SQLExtendedFetch");
    LOAD_FUNC!(pSQLFetch, "SQLFetch");
    LOAD_FUNC!(pSQLFetchScroll, "SQLFetchScroll");
    LOAD_FUNC!(pSQLForeignKeys, "SQLForeignKeys");
    LOAD_FUNC!(pSQLForeignKeysW, "SQLForeignKeysW");
    LOAD_FUNC!(pSQLFreeConnect, "SQLFreeConnect");
    LOAD_FUNC!(pSQLFreeEnv, "SQLFreeEnv");
    LOAD_FUNC!(pSQLFreeHandle, "SQLFreeHandle");
    LOAD_FUNC!(pSQLFreeStmt, "SQLFreeStmt");
    LOAD_FUNC!(pSQLGetConnectAttr, "SQLGetConnectAttr");
    LOAD_FUNC!(pSQLGetConnectAttrW, "SQLGetConnectAttrW");
    LOAD_FUNC!(pSQLGetConnectOption, "SQLGetConnectOption");
    LOAD_FUNC!(pSQLGetConnectOptionW, "SQLGetConnectOptionW");
    LOAD_FUNC!(pSQLGetCursorName, "SQLGetCursorName");
    LOAD_FUNC!(pSQLGetCursorNameW, "SQLGetCursorNameW");
    LOAD_FUNC!(pSQLGetData, "SQLGetData");
    LOAD_FUNC!(pSQLGetDescField, "SQLGetDescField");
    LOAD_FUNC!(pSQLGetDescFieldW, "SQLGetDescFieldW");
    LOAD_FUNC!(pSQLGetDescRec, "SQLGetDescRec");
    LOAD_FUNC!(pSQLGetDescRecW, "SQLGetDescRecW");
    LOAD_FUNC!(pSQLGetDiagField, "SQLGetDiagField");
    LOAD_FUNC!(pSQLGetDiagFieldW, "SQLGetDiagFieldW");
    LOAD_FUNC!(pSQLGetDiagRec, "SQLGetDiagRec");
    LOAD_FUNC!(pSQLGetDiagRecA, "SQLGetDiagRecA");
    LOAD_FUNC!(pSQLGetDiagRecW, "SQLGetDiagRecW");
    LOAD_FUNC!(pSQLGetEnvAttr, "SQLGetEnvAttr");
    LOAD_FUNC!(pSQLGetFunctions, "SQLGetFunctions");
    LOAD_FUNC!(pSQLGetInfo, "SQLGetInfo");
    LOAD_FUNC!(pSQLGetInfoW, "SQLGetInfoW");
    LOAD_FUNC!(pSQLGetStmtAttr, "SQLGetStmtAttr");
    LOAD_FUNC!(pSQLGetStmtAttrW, "SQLGetStmtAttrW");
    LOAD_FUNC!(pSQLGetStmtOption, "SQLGetStmtOption");
    LOAD_FUNC!(pSQLGetTypeInfo, "SQLGetTypeInfo");
    LOAD_FUNC!(pSQLGetTypeInfoW, "SQLGetTypeInfoW");
    LOAD_FUNC!(pSQLMoreResults, "SQLMoreResults");
    LOAD_FUNC!(pSQLNativeSql, "SQLNativeSql");
    LOAD_FUNC!(pSQLNativeSqlW, "SQLNativeSqlW");
    LOAD_FUNC!(pSQLNumParams, "SQLNumParams");
    LOAD_FUNC!(pSQLNumResultCols, "SQLNumResultCols");
    LOAD_FUNC!(pSQLParamData, "SQLParamData");
    LOAD_FUNC!(pSQLParamOptions, "SQLParamOptions");
    LOAD_FUNC!(pSQLPrepare, "SQLPrepare");
    LOAD_FUNC!(pSQLPrepareW, "SQLPrepareW");
    LOAD_FUNC!(pSQLPrimaryKeys, "SQLPrimaryKeys");
    LOAD_FUNC!(pSQLPrimaryKeysW, "SQLPrimaryKeysW");
    LOAD_FUNC!(pSQLProcedureColumns, "SQLProcedureColumns");
    LOAD_FUNC!(pSQLProcedureColumnsW, "SQLProcedureColumnsW");
    LOAD_FUNC!(pSQLProcedures, "SQLProcedures");
    LOAD_FUNC!(pSQLProceduresW, "SQLProceduresW");
    LOAD_FUNC!(pSQLPutData, "SQLPutData");
    LOAD_FUNC!(pSQLRowCount, "SQLRowCount");
    LOAD_FUNC!(pSQLSetConnectAttr, "SQLSetConnectAttr");
    LOAD_FUNC!(pSQLSetConnectAttrW, "SQLSetConnectAttrW");
    LOAD_FUNC!(pSQLSetConnectOption, "SQLSetConnectOption");
    LOAD_FUNC!(pSQLSetConnectOptionW, "SQLSetConnectOptionW");
    LOAD_FUNC!(pSQLSetCursorName, "SQLSetCursorName");
    LOAD_FUNC!(pSQLSetCursorNameW, "SQLSetCursorNameW");
    LOAD_FUNC!(pSQLSetDescField, "SQLSetDescField");
    LOAD_FUNC!(pSQLSetDescFieldW, "SQLSetDescFieldW");
    LOAD_FUNC!(pSQLSetDescRec, "SQLSetDescRec");
    LOAD_FUNC!(pSQLSetEnvAttr, "SQLSetEnvAttr");
    LOAD_FUNC!(pSQLSetParam, "SQLSetParam");
    LOAD_FUNC!(pSQLSetPos, "SQLSetPos");
    LOAD_FUNC!(pSQLSetScrollOptions, "SQLSetScrollOptions");
    LOAD_FUNC!(pSQLSetStmtAttr, "SQLSetStmtAttr");
    LOAD_FUNC!(pSQLSetStmtAttrW, "SQLSetStmtAttrW");
    LOAD_FUNC!(pSQLSetStmtOption, "SQLSetStmtOption");
    LOAD_FUNC!(pSQLSpecialColumns, "SQLSpecialColumns");
    LOAD_FUNC!(pSQLSpecialColumnsW, "SQLSpecialColumnsW");
    LOAD_FUNC!(pSQLStatistics, "SQLStatistics");
    LOAD_FUNC!(pSQLStatisticsW, "SQLStatisticsW");
    LOAD_FUNC!(pSQLTablePrivileges, "SQLTablePrivileges");
    LOAD_FUNC!(pSQLTablePrivilegesW, "SQLTablePrivilegesW");
    LOAD_FUNC!(pSQLTables, "SQLTables");
    LOAD_FUNC!(pSQLTablesW, "SQLTablesW");
    LOAD_FUNC!(pSQLTransact, "SQLTransact");

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLAllocConnect(EnvironmentHandle: SQLHENV, ConnectionHandle: *mut SQLHDBC) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if !pSQLAllocConnect.is_some() {
        *ConnectionHandle = core::ptr::null_mut();
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLAllocConnect.unwrap_unchecked())(EnvironmentHandle, ConnectionHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLAllocEnv(EnvironmentHandle: *mut SQLHENV) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;

    if pSQLAllocEnv.is_none() {
        *EnvironmentHandle = core::ptr::null_mut();
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLAllocEnv.unwrap_unchecked())(EnvironmentHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLAllocHandle(
    HandleType: SQLSMALLINT,
    InputHandle: SQLHANDLE,
    OutputHandle: *mut SQLHANDLE,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLAllocHandle.is_none() {
        if nErrorType == ERROR_LIBRARY_NOT_FOUND {
            WARN!("ProxyODBC: Cannot load ODBC driver manager library.\n");
        }

        if HandleType == (SQL_HANDLE_ENV as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        } else if HandleType == (SQL_HANDLE_DBC as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        } else if HandleType == (SQL_HANDLE_STMT as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        } else if HandleType == (SQL_HANDLE_DESC as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        }

        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLAllocHandle.unwrap_unchecked())(HandleType, InputHandle, OutputHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLAllocStmt(
    ConnectionHandle: SQLHDBC,
    StatementHandle: *mut SQLHSTMT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLAllocStmt.is_none() {
        *StatementHandle = core::ptr::null_mut();
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLAllocStmt.unwrap_unchecked())(ConnectionHandle, StatementHandle);
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLAllocHandleStd(HandleType: SQLSMALLINT, InputHandle: SQLHANDLE, OutputHandle: *mut SQLHANDLE) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLAllocHandleStd.is_none() {
        if nErrorType == ERROR_LIBRARY_NOT_FOUND {
            WARN!("ProxyODBC: Cannot load ODBC driver manager library.\n");
        }

        if HandleType == (SQL_HANDLE_ENV as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        } else if HandleType == (SQL_HANDLE_DBC as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        } else if HandleType == (SQL_HANDLE_STMT as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        } else if HandleType == (SQL_HANDLE_DESC as SQLSMALLINT) {
            *OutputHandle = core::ptr::null_mut();
        }

        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLAllocHandleStd.unwrap_unchecked())(HandleType, InputHandle, OutputHandle);
    return ret;
}

unsafe extern "C" fn debugstr_sqllen(mut len: SQLLEN) -> *const ::core::ffi::c_char {
    if cfg!(target_pointer_width = "64") {
        return wine_dbg_sprintf(b"%ld\0".as_ptr() as *const ::core::ffi::c_char, len);
    } else {
        return wine_dbg_sprintf(b"%d\0".as_ptr() as *const ::core::ffi::c_char, len);
    }
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLBindCol(StatementHandle: SQLHSTMT, ColumnNumber: SQLUSMALLINT, TargetType: SQLSMALLINT, TargetValue: SQLPOINTER, BufferLength: SQLLEN, StrLen_or_Ind: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLBindCol.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLBindCol.unwrap_unchecked())(StatementHandle, ColumnNumber, TargetType, TargetValue, BufferLength, StrLen_or_Ind);
    return ret;
}

unsafe extern "C" fn debugstr_sqlulen(mut len: SQLULEN) -> *const ::core::ffi::c_char {
    if cfg!(target_pointer_width = "64") {
        return wine_dbg_sprintf(b"%lu\0".as_ptr() as *const ::core::ffi::c_char, len);
    } else {
        return wine_dbg_sprintf(b"%u\0".as_ptr() as *const ::core::ffi::c_char, len);
    }
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLBindParam(StatementHandle: SQLHSTMT, ParameterNumber: SQLUSMALLINT, ValueType: SQLSMALLINT, ParameterType: SQLSMALLINT, LengthPrecision: SQLULEN, ParameterScale: SQLSMALLINT, ParameterValue: SQLPOINTER, StrLen_or_Ind: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLBindParam.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLBindParam.unwrap_unchecked())(StatementHandle, ParameterNumber, ValueType, ParameterType, LengthPrecision, ParameterScale, ParameterValue, StrLen_or_Ind);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLCancel(StatementHandle: SQLHSTMT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLCancel.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLCancel.unwrap_unchecked())(StatementHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLCloseCursor(StatementHandle: SQLHSTMT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLCloseCursor.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLCloseCursor.unwrap_unchecked())(StatementHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColAttribute(StatementHandle: SQLHSTMT, ColumnNumber: SQLUSMALLINT, FieldIdentifier: SQLUSMALLINT, CharacterAttribute: SQLPOINTER, BufferLength: SQLSMALLINT, StringLength: *mut SQLSMALLINT, NumericAttribute: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLColAttribute.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLColAttribute.unwrap_unchecked())(StatementHandle, ColumnNumber, FieldIdentifier, CharacterAttribute, BufferLength, StringLength, NumericAttribute);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColumns(StatementHandle: SQLHSTMT, CatalogName: *mut SQLCHAR, NameLength1: SQLSMALLINT, SchemaName: *mut SQLCHAR, NameLength2: SQLSMALLINT, TableName: *mut SQLCHAR, NameLength3: SQLSMALLINT, ColumnName: *mut SQLCHAR, NameLength4: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLColumns.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLColumns.unwrap_unchecked())(StatementHandle, CatalogName, NameLength1, SchemaName, NameLength2, TableName,
                      NameLength3, ColumnName, NameLength4);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLConnect(
    ConnectionHandle: SQLHDBC,
    ServerName: *mut SQLCHAR,
    NameLength1: SQLSMALLINT,
    UserName: *mut SQLCHAR,
    NameLength2: SQLSMALLINT,
    Authentication: *mut SQLCHAR,
    NameLength3: SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLConnect.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLConnect.unwrap_unchecked())(ConnectionHandle, ServerName, NameLength1, UserName, NameLength2, Authentication, NameLength3);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLCopyDesc(SourceDescHandle: SQLHDESC, TargetDescHandle: SQLHDESC) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;
    if pSQLCopyDesc.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLCopyDesc.unwrap_unchecked())(SourceDescHandle, TargetDescHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDataSources(
    EnvironmentHandle: SQLHENV,
    Direction: SQLUSMALLINT,
    ServerName: *mut SQLCHAR,
    BufferLength1: SQLSMALLINT,
    NameLength1: *mut SQLSMALLINT,
    Description: *mut SQLCHAR,
    BufferLength2: SQLSMALLINT,
    NameLength2: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDataSources.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDataSources.unwrap_unchecked())(
        EnvironmentHandle,
        Direction,
        ServerName,
        BufferLength1,
        NameLength1,
        Description,
        BufferLength2,
        NameLength2,
    );
    if ret >= 0 && ((TRACE_ON!(__wine_dbch_odbc)) != 0) {
        if !ServerName.is_null() && !NameLength1.is_null() && *NameLength1 > 0 {
            TRACE!(
                " DataSource %s",
                debugstr_an(ServerName as *const i8, (*NameLength1) as _)
            );
        }
        if !Description.is_null() && !NameLength2.is_null() && *NameLength2 > 0 {
            TRACE!(
                " Description %s",
                debugstr_an(Description as *const i8, (*NameLength2) as _)
            );
        }
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDataSourcesA(EnvironmentHandle: SQLHENV, Direction: SQLUSMALLINT, ServerName: *mut SQLCHAR, BufferLength1: SQLSMALLINT, NameLength1: *mut SQLSMALLINT, Description: *mut SQLCHAR, BufferLength2: SQLSMALLINT, NameLength2: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDataSourcesA.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLDataSourcesA.unwrap_unchecked())(EnvironmentHandle, Direction, ServerName, BufferLength1, NameLength1, Description,
                           BufferLength2, NameLength2);
    if ((TRACE_ON!(__wine_dbch_odbc)) != 0)
    {
       if !ServerName.is_null() && !NameLength1.is_null() && *NameLength1 > 0
       {
            TRACE!(" DataSource %s", debugstr_an(ServerName as *const i8, *NameLength1 as i32));
       }
       if !Description.is_null() && !NameLength2.is_null() && *NameLength2 > 0
       {
            TRACE!(" Description %s", debugstr_an(Description as *const i8, *NameLength2 as i32));
       }
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDescribeCol(
    StatementHandle: SQLHSTMT,
    ColumnNumber: SQLUSMALLINT,
    ColumnName: *mut SQLCHAR,
    BufferLength: SQLSMALLINT,
    mut NameLength: *mut SQLSMALLINT,
    DataType: *mut SQLSMALLINT,
    ColumnSize: *mut SQLULEN,
    DecimalDigits: *mut SQLSMALLINT,
    Nullable: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut dummy: SQLSMALLINT = 0;
    let mut ret: SQLRETURN;

    if pSQLDescribeCol.is_none() {
        return SQL_ERROR as SQLRETURN;
    }
    if NameLength.is_null() {
        NameLength = core::ptr::addr_of_mut!(dummy); /* workaround for drivers that don't accept NULL NameLength */
    }

    ret = (pSQLDescribeCol.unwrap_unchecked())(
        StatementHandle,
        ColumnNumber,
        ColumnName,
        BufferLength,
        NameLength,
        DataType,
        ColumnSize,
        DecimalDigits,
        Nullable,
    );
    if ret as i32 >= 0 {
        if !ColumnName.is_null() && !NameLength.is_null() {
            TRACE!(
                " ColumnName %s\n",
                debugstr_an(ColumnName as *const i8, *NameLength as i32)
            );
        }
        if !DataType.is_null() {
            TRACE!(" DataType %d\n", *DataType as i32);
        }
        if !ColumnSize.is_null() {
            TRACE!(" ColumnSize %s\n", debugstr_sqlulen(*ColumnSize));
        }
        if !DecimalDigits.is_null() {
            TRACE!(" DecimalDigits %d\n", *DecimalDigits as i32);
        }
        if !Nullable.is_null() {
            TRACE!(" Nullable %d\n", *Nullable as i32);
        }
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDisconnect(ConnectionHandle: SQLHDBC) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDisconnect.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDisconnect.unwrap_unchecked())(ConnectionHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLEndTran(HandleType: SQLSMALLINT, Handle: SQLHANDLE, CompletionType: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLEndTran.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLEndTran.unwrap_unchecked())(HandleType, Handle, CompletionType);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLError(
    EnvironmentHandle: SQLHENV,
    ConnectionHandle: SQLHDBC,
    StatementHandle: SQLHSTMT,
    Sqlstate: *mut SQLCHAR,
    NativeError: *mut SQLINTEGER,
    MessageText: *mut SQLCHAR,
    BufferLength: SQLSMALLINT,
    TextLength: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;

    if pSQLError.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLError.unwrap_unchecked())(
        EnvironmentHandle,
        ConnectionHandle,
        StatementHandle,
        Sqlstate,
        NativeError,
        MessageText,
        BufferLength,
        TextLength,
    );

    if ret == (SQL_SUCCESS as SQLRETURN) {
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLExecDirect(StatementHandle: SQLHSTMT, StatementText: *mut SQLCHAR, TextLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLExecDirect.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLExecDirect.unwrap_unchecked())(StatementHandle, StatementText, TextLength);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLExecute(StatementHandle: SQLHSTMT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLExecute.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLExecute.unwrap_unchecked())(StatementHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLFetch(StatementHandle: SQLHSTMT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLFetch.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLFetch.unwrap_unchecked())(StatementHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLFetchScroll(StatementHandle: SQLHSTMT, FetchOrientation: SQLSMALLINT, FetchOffset: SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLFetchScroll.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLFetchScroll.unwrap_unchecked())(StatementHandle, FetchOrientation, FetchOffset);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLFreeConnect(ConnectionHandle: SQLHDBC) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLFreeConnect.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLFreeConnect.unwrap_unchecked())(ConnectionHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLFreeEnv(EnvironmentHandle: SQLHENV) -> SQLRETURN {
    let mut ret: SQLRETURN;
    if pSQLFreeEnv.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLFreeEnv.unwrap_unchecked())(EnvironmentHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLFreeHandle(HandleType: SQLSMALLINT, Handle: SQLHANDLE) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLFreeHandle.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLFreeHandle.unwrap_unchecked())(HandleType, Handle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLFreeStmt(StatementHandle: SQLHSTMT, Option: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLFreeStmt.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLFreeStmt.unwrap_unchecked())(StatementHandle, Option);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetConnectAttr(
    ConnectionHandle: SQLHDBC,
    Attribute: SQLINTEGER,
    Value: SQLPOINTER,
    BufferLength: SQLINTEGER,
    StringLength: *mut SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetConnectAttr.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetConnectAttr.unwrap_unchecked())(ConnectionHandle, Attribute, Value, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetConnectOption(ConnectionHandle: SQLHDBC, Option: SQLUSMALLINT, Value: SQLPOINTER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetConnectOption.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetConnectOption.unwrap_unchecked())(ConnectionHandle, Option, Value);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetCursorName(StatementHandle: SQLHSTMT, CursorName: *mut SQLCHAR, BufferLength: SQLSMALLINT, NameLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetCursorName.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetCursorName.unwrap_unchecked())(StatementHandle, CursorName, BufferLength, NameLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetData(StatementHandle: SQLHSTMT, ColumnNumber: SQLUSMALLINT, TargetType: SQLSMALLINT, TargetValue: SQLPOINTER, BufferLength: SQLLEN, StrLen_or_Ind: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetData.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLGetData.unwrap_unchecked())(StatementHandle, ColumnNumber, TargetType, TargetValue, BufferLength, StrLen_or_Ind);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDescField(
    DescriptorHandle: SQLHDESC,
    RecNumber: SQLSMALLINT,
    FieldIdentifier: SQLSMALLINT,
    Value: SQLPOINTER,
    BufferLength: SQLINTEGER,
    StringLength: *mut SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    let pSQLGetDescField_fn = pSQLGetDescField;
    if pSQLGetDescField_fn.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = pSQLGetDescField_fn.unwrap_unchecked()(
        DescriptorHandle,
        RecNumber,
        FieldIdentifier,
        Value,
        BufferLength,
        StringLength,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDescRec(
    DescriptorHandle: SQLHDESC,
    RecNumber: SQLSMALLINT,
    Name: *mut SQLCHAR,
    BufferLength: SQLSMALLINT,
    StringLength: *mut SQLSMALLINT,
    Type: *mut SQLSMALLINT,
    SubType: *mut SQLSMALLINT,
    Length: *mut SQLLEN,
    Precision: *mut SQLSMALLINT,
    Scale: *mut SQLSMALLINT,
    Nullable: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetDescRec.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetDescRec.unwrap_unchecked())(
        DescriptorHandle,
        RecNumber,
        Name,
        BufferLength,
        StringLength,
        Type,
        SubType,
        Length,
        Precision,
        Scale,
        Nullable,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDiagField(HandleType: SQLSMALLINT, Handle: SQLHANDLE, RecNumber: SQLSMALLINT, DiagIdentifier: SQLSMALLINT, DiagInfo: SQLPOINTER, BufferLength: SQLSMALLINT, StringLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetDiagField.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetDiagField.unwrap_unchecked())(HandleType, Handle, RecNumber, DiagIdentifier, DiagInfo, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDiagRec(HandleType: SQLSMALLINT, Handle: SQLHANDLE, RecNumber: SQLSMALLINT, Sqlstate: *mut SQLCHAR, NativeError: *mut SQLINTEGER, MessageText: *mut SQLCHAR, BufferLength: SQLSMALLINT, TextLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetDiagRec.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetDiagRec.unwrap_unchecked())(HandleType, Handle, RecNumber, Sqlstate, NativeError, MessageText, BufferLength, TextLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetEnvAttr(EnvironmentHandle: SQLHENV, Attribute: SQLINTEGER, Value: SQLPOINTER, BufferLength: SQLINTEGER, StringLength: *mut SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;

    if pSQLGetEnvAttr.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetEnvAttr.unwrap_unchecked())(EnvironmentHandle, Attribute, Value, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetFunctions(ConnectionHandle: SQLHDBC, FunctionId: SQLUSMALLINT, Supported: *mut SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;
    let f = pSQLGetFunctions;
    if f.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = f.unwrap_unchecked()(ConnectionHandle, FunctionId, Supported);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetInfo(ConnectionHandle: SQLHDBC, InfoType: SQLUSMALLINT, InfoValue: SQLPOINTER, BufferLength: SQLSMALLINT, StringLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if InfoValue.is_null() {
        WARN!("Unexpected NULL InfoValue address\n");
        return (SQL_ERROR) as SQLRETURN;
    }

    if pSQLGetInfo.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLGetInfo.unwrap_unchecked())(ConnectionHandle, InfoType, InfoValue, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetStmtAttr(StatementHandle: SQLHSTMT, Attribute: SQLINTEGER, Value: SQLPOINTER, BufferLength: SQLINTEGER, StringLength: *mut SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if Value.is_null() {
        WARN!("Unexpected NULL Value return address\n");
        return (SQL_ERROR) as SQLRETURN;
    }

    if pSQLGetStmtAttr.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetStmtAttr.unwrap_unchecked())(StatementHandle, Attribute, Value, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetStmtOption(StatementHandle: SQLHSTMT, Option: SQLUSMALLINT, Value: SQLPOINTER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetStmtOption.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLGetStmtOption.unwrap_unchecked())(StatementHandle, Option, Value);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetTypeInfo(StatementHandle: SQLHSTMT, DataType: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetTypeInfo.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetTypeInfo.unwrap_unchecked())(StatementHandle, DataType);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLNumResultCols(StatementHandle: SQLHSTMT, ColumnCount: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLNumResultCols.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLNumResultCols.unwrap_unchecked())(StatementHandle, ColumnCount);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLParamData(StatementHandle: SQLHSTMT, Value: *mut SQLPOINTER) -> SQLRETURN {
    let ret: SQLRETURN;
    if pSQLParamData.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLParamData.unwrap_unchecked())(StatementHandle, Value);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLPrepare(StatementHandle: SQLHSTMT, StatementText: *mut SQLCHAR, TextLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLPrepare.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLPrepare.unwrap_unchecked())(StatementHandle, StatementText, TextLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLPutData(StatementHandle: SQLHSTMT, Data: SQLPOINTER, StrLen_or_Ind: SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLPutData.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLPutData.unwrap_unchecked())(StatementHandle, Data, StrLen_or_Ind);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLRowCount(StatementHandle: SQLHSTMT, RowCount: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;

    if pSQLRowCount.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLRowCount.unwrap_unchecked())(StatementHandle, RowCount);
    if ret == (SQL_SUCCESS as SQLRETURN) && !RowCount.is_null() {
        TRACE!(" RowCount %s\n", debugstr_sqllen(*RowCount));
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetConnectAttr(
    ConnectionHandle: SQLHDBC,
    Attribute: SQLINTEGER,
    Value: SQLPOINTER,
    StringLength: SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetConnectAttr.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetConnectAttr.unwrap_unchecked())(ConnectionHandle, Attribute, Value, StringLength);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetConnectOption(ConnectionHandle: SQLHDBC, Option: SQLUSMALLINT, Value: SQLULEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetConnectOption.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetConnectOption.unwrap_unchecked())(ConnectionHandle, Option, Value);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetCursorName(StatementHandle: SQLHSTMT, CursorName: *mut SQLCHAR, NameLength: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetCursorName.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLSetCursorName.unwrap_unchecked())(StatementHandle, CursorName, NameLength);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetDescField(mut DescriptorHandle: SQLHDESC, mut RecNumber: SQLSMALLINT, mut FieldIdentifier: SQLSMALLINT, mut Value: SQLPOINTER, mut BufferLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;
    if pSQLSetDescField.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = pSQLSetDescField.unwrap_unchecked()(DescriptorHandle, RecNumber, FieldIdentifier, Value, BufferLength);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetDescRec(
    DescriptorHandle: SQLHDESC,
    RecNumber: SQLSMALLINT,
    Type: SQLSMALLINT,
    SubType: SQLSMALLINT,
    Length: SQLLEN,
    Precision: SQLSMALLINT,
    Scale: SQLSMALLINT,
    Data: SQLPOINTER,
    StringLength: *mut SQLLEN,
    Indicator: *mut SQLLEN,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetDescRec.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetDescRec.unwrap_unchecked())(
        DescriptorHandle,
        RecNumber,
        Type,
        SubType,
        Length,
        Precision,
        Scale,
        Data,
        StringLength,
        Indicator,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetEnvAttr(
    EnvironmentHandle: SQLHENV,
    Attribute: SQLINTEGER,
    Value: SQLPOINTER,
    StringLength: SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetEnvAttr.is_none() {
        return SQL_ERROR as SQLRETURN;
    }

    ret = (pSQLSetEnvAttr.unwrap_unchecked())(EnvironmentHandle, Attribute, Value, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetParam(StatementHandle: SQLHSTMT, ParameterNumber: SQLUSMALLINT, ValueType: SQLSMALLINT, ParameterType: SQLSMALLINT, LengthPrecision: SQLULEN, ParameterScale: SQLSMALLINT, ParameterValue: SQLPOINTER, StrLen_or_Ind: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetParam.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLSetParam.unwrap_unchecked())(StatementHandle, ParameterNumber, ValueType, ParameterType, LengthPrecision, ParameterScale, ParameterValue, StrLen_or_Ind);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetStmtAttr(StatementHandle: SQLHSTMT, Attribute: SQLINTEGER, Value: SQLPOINTER, StringLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetStmtAttr.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetStmtAttr.unwrap_unchecked())(StatementHandle, Attribute, Value, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetStmtOption(StatementHandle: SQLHSTMT, Option: SQLUSMALLINT, Value: SQLULEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetStmtOption.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetStmtOption.unwrap_unchecked())(StatementHandle, Option, Value);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSpecialColumns(
    StatementHandle: SQLHSTMT,
    IdentifierType: SQLUSMALLINT,
    CatalogName: *mut SQLCHAR,
    NameLength1: SQLSMALLINT,
    SchemaName: *mut SQLCHAR,
    NameLength2: SQLSMALLINT,
    TableName: *mut SQLCHAR,
    NameLength3: SQLSMALLINT,
    Scope: SQLUSMALLINT,
    Nullable: SQLUSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSpecialColumns.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSpecialColumns.unwrap_unchecked())(
        StatementHandle,
        IdentifierType,
        CatalogName,
        NameLength1,
        SchemaName,
        NameLength2,
        TableName,
        NameLength3,
        Scope,
        Nullable,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLStatistics(StatementHandle: SQLHSTMT, CatalogName: *mut SQLCHAR, NameLength1: SQLSMALLINT, SchemaName: *mut SQLCHAR, NameLength2: SQLSMALLINT, TableName: *mut SQLCHAR, NameLength3: SQLSMALLINT, Unique: SQLUSMALLINT, Reserved: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLStatistics.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLStatistics.unwrap_unchecked())(StatementHandle, CatalogName, NameLength1, SchemaName, NameLength2, TableName, NameLength3, Unique, Reserved);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLTables(StatementHandle: SQLHSTMT, CatalogName: *mut SQLCHAR, NameLength1: SQLSMALLINT, SchemaName: *mut SQLCHAR, NameLength2: SQLSMALLINT, TableName: *mut SQLCHAR, NameLength3: SQLSMALLINT, TableType: *mut SQLCHAR, NameLength4: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLTables.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLTables.unwrap_unchecked())(StatementHandle, CatalogName, NameLength1, SchemaName, NameLength2, TableName, NameLength3,
                     TableType, NameLength4);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLTransact(EnvironmentHandle: SQLHENV, ConnectionHandle: SQLHDBC, CompletionType: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if (pSQLTransact).map_or(0, |f| f as usize) as usize == 0 {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLTransact.unwrap_unchecked())(EnvironmentHandle, ConnectionHandle, CompletionType);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLBrowseConnect(
    hdbc: SQLHDBC,
    szConnStrIn: *mut SQLCHAR,
    cbConnStrIn: SQLSMALLINT,
    szConnStrOut: *mut SQLCHAR,
    cbConnStrOutMax: SQLSMALLINT,
    pcbConnStrOut: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    WINE_TRACE!("(hdbc %p, szConnStrIn %s, cbConnStrIn %d, szConnStrOut %p, cbConnStrOutMax %d, pcbConnStrOut %p)\n", hdbc, debugstr_an(szConnStrIn as *const i8, cbConnStrIn as i32), cbConnStrIn as i32, szConnStrOut, cbConnStrOutMax as i32, pcbConnStrOut);

    if pSQLBrowseConnect.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLBrowseConnect.unwrap_unchecked())(
        hdbc,
        szConnStrIn,
        cbConnStrIn,
        szConnStrOut,
        cbConnStrOutMax,
        pcbConnStrOut,
    );

    WINE_TRACE!("Returning %d\n", ret as i32);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLBulkOperations(StatementHandle: SQLHSTMT, Operation: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLBulkOperations.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLBulkOperations.unwrap_unchecked())(StatementHandle, Operation);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColAttributes(hstmt: SQLHSTMT, icol: SQLUSMALLINT, fDescType: SQLUSMALLINT, rgbDesc: SQLPOINTER, cbDescMax: SQLSMALLINT, pcbDesc: *mut SQLSMALLINT, pfDesc: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;
    WINE_TRACE!("(hstmt %p, icol %d, fDescType %d, rgbDesc %p, cbDescMax %d, pcbDesc %p, pfDesc %p)\n", hstmt, icol as ::core::ffi::c_int, fDescType as ::core::ffi::c_int, rgbDesc, cbDescMax as ::core::ffi::c_int, pcbDesc, pfDesc);
    if pSQLColAttributes.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLColAttributes.unwrap_unchecked())(
        hstmt, icol, fDescType, rgbDesc, cbDescMax, pcbDesc, pfDesc,
    );
    WINE_TRACE!("Returning %d\n", ret as ::core::ffi::c_int);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColumnPrivileges(
    hstmt: SQLHSTMT,
    szCatalogName: *mut SQLCHAR,
    cbCatalogName: SQLSMALLINT,
    szSchemaName: *mut SQLCHAR,
    cbSchemaName: SQLSMALLINT,
    szTableName: *mut SQLCHAR,
    cbTableName: SQLSMALLINT,
    szColumnName: *mut SQLCHAR,
    cbColumnName: SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if (pSQLColumnPrivileges).is_none() {
        return SQL_ERROR as SQLRETURN;
    }

    ret = pSQLColumnPrivileges.unwrap_unchecked()(
        hstmt,
        szCatalogName,
        cbCatalogName,
        szSchemaName,
        cbSchemaName,
        szTableName,
        cbTableName,
        szColumnName,
        cbColumnName,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDescribeParam(hstmt: SQLHSTMT, ipar: SQLUSMALLINT, pfSqlType: *mut SQLSMALLINT, pcbParamDef: *mut SQLULEN, pibScale: *mut SQLSMALLINT, pfNullable: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDescribeParam.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDescribeParam.unwrap_unchecked())(hstmt, ipar, pfSqlType, pcbParamDef, pibScale, pfNullable);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLExtendedFetch(hstmt: SQLHSTMT, fFetchType: SQLUSMALLINT, irow: SQLLEN, pcrow: *mut SQLULEN, rgfRowStatus: *mut SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLExtendedFetch.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLExtendedFetch.unwrap_unchecked())(hstmt, fFetchType, irow, pcrow, rgfRowStatus);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLForeignKeys(hstmt: SQLHSTMT, szPkCatalogName: *mut SQLCHAR, cbPkCatalogName: SQLSMALLINT, szPkSchemaName: *mut SQLCHAR, cbPkSchemaName: SQLSMALLINT, szPkTableName: *mut SQLCHAR, cbPkTableName: SQLSMALLINT, szFkCatalogName: *mut SQLCHAR, cbFkCatalogName: SQLSMALLINT, szFkSchemaName: *mut SQLCHAR, cbFkSchemaName: SQLSMALLINT, szFkTableName: *mut SQLCHAR, cbFkTableName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLForeignKeys.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLForeignKeys.unwrap_unchecked())(hstmt, szPkCatalogName, cbPkCatalogName, szPkSchemaName, cbPkSchemaName, szPkTableName,
                          cbPkTableName, szFkCatalogName, cbFkCatalogName, szFkSchemaName, cbFkSchemaName,
                          szFkTableName, cbFkTableName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLMoreResults(StatementHandle: SQLHSTMT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLMoreResults.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLMoreResults.unwrap_unchecked())(StatementHandle);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLNativeSql(hdbc: SQLHDBC, szSqlStrIn: *mut SQLCHAR, cbSqlStrIn: SQLINTEGER, szSqlStr: *mut SQLCHAR, cbSqlStrMax: SQLINTEGER, pcbSqlStr: *mut SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLNativeSql.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLNativeSql.unwrap_unchecked())(hdbc, szSqlStrIn, cbSqlStrIn, szSqlStr, cbSqlStrMax, pcbSqlStr);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLNumParams(hstmt: SQLHSTMT, pcpar: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLNumParams.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLNumParams.unwrap_unchecked())(hstmt, pcpar);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLParamOptions(hstmt: SQLHSTMT, crow: SQLULEN, pirow: *mut SQLULEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLParamOptions.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLParamOptions.unwrap_unchecked())(hstmt, crow, pirow);
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLPrimaryKeys(
    mut hstmt: SQLHSTMT,
    mut szCatalogName: *mut SQLCHAR,
    mut cbCatalogName: SQLSMALLINT,
    mut szSchemaName: *mut SQLCHAR,
    mut cbSchemaName: SQLSMALLINT,
    mut szTableName: *mut SQLCHAR,
    mut cbTableName: SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLPrimaryKeys.is_none() {
        return SQL_ERROR as SQLRETURN;
    }
    ret = (pSQLPrimaryKeys.unwrap_unchecked())(
        hstmt,
        szCatalogName,
        cbCatalogName,
        szSchemaName,
        cbSchemaName,
        szTableName,
        cbTableName,
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLProcedureColumns(hstmt: SQLHSTMT, szCatalogName: *mut SQLCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLCHAR, cbSchemaName: SQLSMALLINT, szProcName: *mut SQLCHAR, cbProcName: SQLSMALLINT, szColumnName: *mut SQLCHAR, cbColumnName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLProcedureColumns.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLProcedureColumns.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szProcName, cbProcName, szColumnName, cbColumnName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLProcedures(hstmt: SQLHSTMT, szCatalogName: *mut SQLCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLCHAR, cbSchemaName: SQLSMALLINT, szProcName: *mut SQLCHAR, cbProcName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLProcedures.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLProcedures.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szProcName, cbProcName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetPos(hstmt: SQLHSTMT, irow: SQLSETPOSIROW, fOption: SQLUSMALLINT, fLock: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetPos.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = pSQLSetPos.unwrap_unchecked()(hstmt, irow, fOption, fLock);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLTablePrivileges(
    hstmt: SQLHSTMT,
    szCatalogName: *mut SQLCHAR,
    cbCatalogName: SQLSMALLINT,
    szSchemaName: *mut SQLCHAR,
    cbSchemaName: SQLSMALLINT,
    szTableName: *mut SQLCHAR,
    cbTableName: SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLTablePrivileges.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLTablePrivileges.unwrap_unchecked())(
        hstmt,
        szCatalogName,
        cbCatalogName,
        szSchemaName,
        cbSchemaName,
        szTableName,
        cbTableName,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDrivers(
    EnvironmentHandle: SQLHENV,
    fDirection: SQLUSMALLINT,
    szDriverDesc: *mut SQLCHAR,
    cbDriverDescMax: SQLSMALLINT,
    pcbDriverDesc: *mut SQLSMALLINT,
    szDriverAttributes: *mut SQLCHAR,
    cbDriverAttrMax: SQLSMALLINT,
    pcbDriverAttr: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDrivers.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDrivers.unwrap_unchecked())(
        EnvironmentHandle,
        fDirection,
        szDriverDesc,
        cbDriverDescMax,
        pcbDriverDesc,
        szDriverAttributes,
        cbDriverAttrMax,
        pcbDriverAttr,
    );

    if ret == (SQL_NO_DATA as SQLRETURN) && fDirection == (SQL_FETCH_FIRST as SQLUSMALLINT) {
        WINE_ERR_!(__wine_dbch_winediag,"No ODBC drivers could be found. Check the settings for your libodbc provider.\n");
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLBindParameter(
    mut hstmt: SQLHSTMT,
    mut ipar: SQLUSMALLINT,
    mut fParamType: SQLSMALLINT,
    mut fCType: SQLSMALLINT,
    mut fSqlType: SQLSMALLINT,
    mut cbColDef: SQLULEN,
    mut ibScale: SQLSMALLINT,
    mut rgbValue: SQLPOINTER,
    mut cbValueMax: SQLLEN,
    mut pcbValue: *mut SQLLEN,
) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;
    WINE_TRACE!("(hstmt %p, ipar %d, fParamType %d, fCType %d, fSqlType %d, cbColDef %s, ibScale %d, rgbValue %p, cbValueMax %s, pcbValue %p)\n", hstmt, ipar as ::core::ffi::c_int, fParamType as ::core::ffi::c_int, fCType as ::core::ffi::c_int, fSqlType as ::core::ffi::c_int, debugstr_sqlulen(cbColDef), ibScale as ::core::ffi::c_int, rgbValue, debugstr_sqllen(cbValueMax), pcbValue);
    if pSQLBindParameter.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLBindParameter.unwrap_unchecked())(
        hstmt, ipar, fParamType, fCType, fSqlType, cbColDef, ibScale, rgbValue, cbValueMax,
        pcbValue,
    );
    WINE_TRACE!("Returning %d\n", ret as ::core::ffi::c_int);
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDriverConnect(
    hdbc: SQLHDBC,
    hwnd: SQLHWND,
    ConnectionString: *mut SQLCHAR,
    Length: SQLSMALLINT,
    conn_str_out: *mut SQLCHAR,
    conn_str_out_max: SQLSMALLINT,
    ptr_conn_str_out: *mut SQLSMALLINT,
    driver_completion: SQLUSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDriverConnect.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDriverConnect.unwrap_unchecked())(
        hdbc,
        hwnd,
        ConnectionString,
        Length,
        conn_str_out,
        conn_str_out_max,
        ptr_conn_str_out,
        driver_completion,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetScrollOptions(statement_handle: SQLHSTMT, f_concurrency: SQLUSMALLINT, crow_keyset: SQLLEN, crow_rowset: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetScrollOptions.is_none() {
        return SQL_ERROR as SQLRETURN;
    }

    ret = pSQLSetScrollOptions.unwrap_unchecked()(statement_handle, f_concurrency, crow_keyset, crow_rowset);

    return ret;
}

unsafe extern "C" fn SQLColAttributes_KnownStringAttribute(fDescType: SQLUSMALLINT) -> BOOL {
    static attrList: [SQLUSMALLINT; 17] = [
        SQL_COLUMN_OWNER_NAME as SQLUSMALLINT,
        SQL_COLUMN_QUALIFIER_NAME as SQLUSMALLINT,
        SQL_COLUMN_LABEL as SQLUSMALLINT,
        SQL_COLUMN_NAME as SQLUSMALLINT,
        SQL_COLUMN_TABLE_NAME as SQLUSMALLINT,
        SQL_COLUMN_TYPE_NAME as SQLUSMALLINT,
        SQL_DESC_BASE_COLUMN_NAME as SQLUSMALLINT,
        SQL_DESC_BASE_TABLE_NAME as SQLUSMALLINT,
        SQL_DESC_CATALOG_NAME as SQLUSMALLINT,
        SQL_DESC_LABEL as SQLUSMALLINT,
        SQL_DESC_LITERAL_PREFIX as SQLUSMALLINT,
        SQL_DESC_LITERAL_SUFFIX as SQLUSMALLINT,
        SQL_DESC_LOCAL_TYPE_NAME as SQLUSMALLINT,
        SQL_DESC_NAME as SQLUSMALLINT,
        SQL_DESC_SCHEMA_NAME as SQLUSMALLINT,
        SQL_DESC_TABLE_NAME as SQLUSMALLINT,
        SQL_DESC_TYPE_NAME as SQLUSMALLINT,
    ];
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < (ARRAY_SIZE!(attrList) as usize) {
        if attrList[i as usize] == fDescType {
            return TRUE as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return FALSE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColAttributesW(hstmt: SQLHSTMT, icol: SQLUSMALLINT, fDescType: SQLUSMALLINT, rgbDesc: SQLPOINTER, cbDescMax: SQLSMALLINT, pcbDesc: *mut SQLSMALLINT, pfDesc: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    TRACE!("(hstmt %p, icol %d, fDescType %d, rgbDesc %p, cbDescMax %d, pcbDesc %p, pfDesc %p)\n", hstmt, icol, fDescType, rgbDesc, cbDescMax, pcbDesc, pfDesc);

    if pSQLColAttributesW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLColAttributesW.unwrap_unchecked())(hstmt, icol, fDescType, rgbDesc, cbDescMax, pcbDesc, pfDesc);

    if ret == (SQL_SUCCESS as SQLRETURN)
        && (SQLColAttributes_KnownStringAttribute(fDescType) != 0)
        && !rgbDesc.is_null()
        && !pcbDesc.is_null()
        && ((*pcbDesc as i32) != (lstrlenW(rgbDesc as LPCWSTR) * 2))
    {
        TRACE!("CHEAT: resetting name length for ADO\n");
        *pcbDesc = (lstrlenW(rgbDesc as LPCWSTR) * 2) as SQLSMALLINT;
    }

    TRACE!("Returning %d\n", ret as i32);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLConnectW(ConnectionHandle: SQLHDBC, ServerName: *mut WCHAR, NameLength1: SQLSMALLINT, UserName: *mut WCHAR, NameLength2: SQLSMALLINT, Authentication: *mut WCHAR, NameLength3: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLConnectW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLConnectW.unwrap_unchecked())(ConnectionHandle, ServerName as *mut SQLWCHAR, NameLength1, UserName as *mut SQLWCHAR, NameLength2, Authentication as *mut SQLWCHAR, NameLength3);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDescribeColW(
    mut StatementHandle: SQLHSTMT,
    mut ColumnNumber: SQLUSMALLINT,
    mut ColumnName: *mut WCHAR,
    mut BufferLength: SQLSMALLINT,
    mut NameLength: *mut SQLSMALLINT,
    mut DataType: *mut SQLSMALLINT,
    mut ColumnSize: *mut SQLULEN,
    mut DecimalDigits: *mut SQLSMALLINT,
    mut Nullable: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut dummy: SQLSMALLINT = 0;
    let mut ret: SQLRETURN = 0;
    WINE_TRACE!("(StatementHandle %p, ColumnNumber %d, ColumnName %p, BufferLength %d, NameLength %p, DataType %p, ColumnSize %p, DecimalDigits %p, Nullable %p)\n", StatementHandle, ColumnNumber as ::core::ffi::c_int, ColumnName, BufferLength as ::core::ffi::c_int, NameLength, DataType, ColumnSize, DecimalDigits, Nullable);
    if pSQLDescribeColW.is_none() {
        return SQL_ERROR as SQLRETURN;
    }
    if NameLength.is_null() {
        NameLength = core::ptr::addr_of_mut!(dummy);
    }
    ret = pSQLDescribeColW.unwrap_unchecked()(
        StatementHandle,
        ColumnNumber,
        ColumnName as *mut SQLWCHAR,
        BufferLength,
        NameLength,
        DataType,
        ColumnSize,
        DecimalDigits,
        Nullable,
    );
    if ret as ::core::ffi::c_int >= 0 {
        if !ColumnName.is_null() && !NameLength.is_null() {
            WINE_TRACE!("ColumnName %s\n", debugstr_wn(ColumnName, *NameLength as ::core::ffi::c_int));
        }
        if !DataType.is_null() {
            WINE_TRACE!("DataType %d\n", *DataType as ::core::ffi::c_int);
        }
        if !ColumnSize.is_null() {
            WINE_TRACE!("ColumnSize %s\n", debugstr_sqlulen(*ColumnSize));
        }
        if !DecimalDigits.is_null() {
            WINE_TRACE!("DecimalDigits %d\n", *DecimalDigits as ::core::ffi::c_int);
        }
        if !Nullable.is_null() {
            WINE_TRACE!("Nullable %d\n", *Nullable as ::core::ffi::c_int);
        }
    }
    WINE_TRACE!("Returning %d\n", ret as ::core::ffi::c_int);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLErrorW(EnvironmentHandle: SQLHENV, ConnectionHandle: SQLHDBC, StatementHandle: SQLHSTMT, Sqlstate: *mut WCHAR, NativeError: *mut SQLINTEGER, MessageText: *mut WCHAR, BufferLength: SQLSMALLINT, TextLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLErrorW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLErrorW.unwrap_unchecked())(EnvironmentHandle, ConnectionHandle, StatementHandle, Sqlstate, NativeError, MessageText,
                     BufferLength, TextLength);

    if ret == (SQL_SUCCESS as SQLRETURN) {
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLExecDirectW(StatementHandle: SQLHSTMT, StatementText: *mut WCHAR, TextLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;
    if pSQLExecDirectW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLExecDirectW.unwrap_unchecked())(StatementHandle, StatementText, TextLength);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetCursorNameW(StatementHandle: SQLHSTMT, CursorName: *mut WCHAR, BufferLength: SQLSMALLINT, NameLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetCursorNameW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLGetCursorNameW.unwrap_unchecked())(StatementHandle, CursorName, BufferLength, NameLength);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLPrepareW(
    StatementHandle: SQLHSTMT,
    StatementText: *mut WCHAR,
    TextLength: SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLPrepareW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLPrepareW.unwrap_unchecked())(
        StatementHandle,
        StatementText as *mut SQLWCHAR,
        TextLength,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetCursorNameW(StatementHandle: SQLHSTMT, CursorName: *mut WCHAR, NameLength: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetCursorNameW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetCursorNameW.unwrap_unchecked())(StatementHandle, CursorName as *mut SQLWCHAR, NameLength);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColAttributeW(StatementHandle: SQLHSTMT, ColumnNumber: SQLUSMALLINT, FieldIdentifier: SQLUSMALLINT, CharacterAttribute: SQLPOINTER, BufferLength: SQLSMALLINT, StringLength: *mut SQLSMALLINT, NumericAttribute: *mut SQLLEN) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if ((TRACE_ON!(__wine_dbch_odbc)) != 0) {
        TRACE!("StatementHandle %p ColumnNumber %d FieldIdentifier %d CharacterAttribute %p BufferLength %d StringLength %p NumericAttribute %p\n", StatementHandle, ColumnNumber as i32, FieldIdentifier as i32, CharacterAttribute, BufferLength as i32, StringLength, NumericAttribute);
    }

    if pSQLColAttributeW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLColAttributeW.unwrap_unchecked())(StatementHandle, ColumnNumber, FieldIdentifier, CharacterAttribute, BufferLength,
                            StringLength, NumericAttribute);

    if ret == (SQL_SUCCESS as SQLRETURN) && !CharacterAttribute.is_null() && SQLColAttributes_KnownStringAttribute(FieldIdentifier) != 0 &&
        !StringLength.is_null() && (*StringLength as i32) != lstrlenW(CharacterAttribute as LPCWSTR) * 2
    {
        if ((TRACE_ON!(__wine_dbch_odbc)) != 0) {
            TRACE!("CHEAT: resetting name length for ADO\n");
        }
        *StringLength = (lstrlenW(CharacterAttribute as LPCWSTR) * 2) as SQLSMALLINT;
    }

    if ((TRACE_ON!(__wine_dbch_odbc)) != 0) {
        TRACE!("Returning %d\n", ret as i32);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetConnectAttrW(
    mut ConnectionHandle: SQLHDBC,
    mut Attribute: SQLINTEGER,
    mut Value: SQLPOINTER,
    mut BufferLength: SQLINTEGER,
    mut StringLength: *mut SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;
    WINE_TRACE!("(ConnectionHandle %p, Attribute %d, Value %p, BufferLength %d, StringLength %p)\n", ConnectionHandle, Attribute, Value, BufferLength, StringLength);
    if pSQLGetConnectAttrW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLGetConnectAttrW.unwrap_unchecked())(
        ConnectionHandle,
        Attribute,
        Value,
        BufferLength,
        StringLength,
    );
    WINE_TRACE!("Returning %d\n", ret as i32);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDescFieldW(DescriptorHandle: SQLHDESC, RecNumber: SQLSMALLINT, FieldIdentifier: SQLSMALLINT, Value: SQLPOINTER, BufferLength: SQLINTEGER, StringLength: *mut SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetDescFieldW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLGetDescFieldW.unwrap_unchecked())(DescriptorHandle, RecNumber, FieldIdentifier, Value, BufferLength, StringLength);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDescRecW(
    DescriptorHandle: SQLHDESC,
    RecNumber: SQLSMALLINT,
    Name: *mut WCHAR,
    BufferLength: SQLSMALLINT,
    StringLength: *mut SQLSMALLINT,
    Type: *mut SQLSMALLINT,
    SubType: *mut SQLSMALLINT,
    Length: *mut SQLLEN,
    Precision: *mut SQLSMALLINT,
    Scale: *mut SQLSMALLINT,
    Nullable: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    WINE_TRACE!("(DescriptorHandle %p, RecNumber %d, Name %p, BufferLength %d, StringLength %p, Type %p, SubType %p, Length %p, Precision %p, Scale %p, Nullable %p)\n", DescriptorHandle, RecNumber as ::core::ffi::c_int, Name, BufferLength as ::core::ffi::c_int, StringLength, Type, SubType, Length, Precision, Scale, Nullable);
    if pSQLGetDescRecW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = (pSQLGetDescRecW.unwrap_unchecked())(
        DescriptorHandle,
        RecNumber,
        Name as *mut SQLWCHAR,
        BufferLength,
        StringLength,
        Type,
        SubType,
        Length,
        Precision,
        Scale,
        Nullable,
    );
    WINE_TRACE!("Returning %d\n", ret as ::core::ffi::c_int);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDiagFieldW(HandleType: SQLSMALLINT, Handle: SQLHANDLE, RecNumber: SQLSMALLINT, DiagIdentifier: SQLSMALLINT, DiagInfo: SQLPOINTER, BufferLength: SQLSMALLINT, StringLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetDiagFieldW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLGetDiagFieldW.unwrap_unchecked())(HandleType, Handle, RecNumber, DiagIdentifier, DiagInfo, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDiagRecW(
    HandleType: SQLSMALLINT,
    Handle: SQLHANDLE,
    RecNumber: SQLSMALLINT,
    Sqlstate: *mut WCHAR,
    NativeError: *mut SQLINTEGER,
    MessageText: *mut WCHAR,
    BufferLength: SQLSMALLINT,
    TextLength: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN = 0;

    if pSQLGetDiagRecW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetDiagRecW.unwrap_unchecked())(
        HandleType,
        Handle,
        RecNumber,
        Sqlstate as *mut SQLWCHAR,
        NativeError,
        MessageText as *mut SQLWCHAR,
        BufferLength,
        TextLength,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetStmtAttrW(
    StatementHandle: SQLHSTMT,
    Attribute: SQLINTEGER,
    Value: SQLPOINTER,
    BufferLength: SQLINTEGER,
    StringLength: *mut SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if Value.is_null() {
        WARN!("Unexpected NULL Value return address\n");
        return (SQL_ERROR) as SQLRETURN;
    }

    if pSQLGetStmtAttrW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetStmtAttrW.unwrap_unchecked())(StatementHandle, Attribute, Value, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetConnectAttrW(ConnectionHandle: SQLHDBC, Attribute: SQLINTEGER, Value: SQLPOINTER, StringLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetConnectAttrW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetConnectAttrW.unwrap_unchecked())(ConnectionHandle, Attribute, Value, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColumnsW(StatementHandle: SQLHSTMT, CatalogName: *mut WCHAR, NameLength1: SQLSMALLINT, SchemaName: *mut WCHAR, NameLength2: SQLSMALLINT, TableName: *mut WCHAR, NameLength3: SQLSMALLINT, ColumnName: *mut WCHAR, NameLength4: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLColumnsW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLColumnsW.unwrap_unchecked())(StatementHandle, CatalogName as *mut SQLWCHAR, NameLength1, SchemaName as *mut SQLWCHAR, NameLength2, TableName as *mut SQLWCHAR, NameLength3, ColumnName as *mut SQLWCHAR, NameLength4);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDriverConnectW(ConnectionHandle: SQLHDBC, WindowHandle: SQLHWND, InConnectionString: *mut WCHAR, Length: SQLSMALLINT, OutConnectionString: *mut WCHAR, BufferLength: SQLSMALLINT, Length2: *mut SQLSMALLINT, DriverCompletion: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDriverConnectW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDriverConnectW.unwrap_unchecked())(ConnectionHandle, WindowHandle, InConnectionString, Length, OutConnectionString, BufferLength, Length2, DriverCompletion);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetConnectOptionW(ConnectionHandle: SQLHDBC, Option: SQLUSMALLINT, Value: SQLPOINTER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetConnectOptionW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetConnectOptionW.unwrap_unchecked())(ConnectionHandle, Option, Value);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetInfoW(ConnectionHandle: SQLHDBC, InfoType: SQLUSMALLINT, InfoValue: SQLPOINTER, BufferLength: SQLSMALLINT, StringLength: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if InfoValue.is_null() {
        WARN!("Unexpected NULL InfoValue address\n");
        return (SQL_ERROR) as SQLRETURN;
    }

    if pSQLGetInfoW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetInfoW.unwrap_unchecked())(ConnectionHandle, InfoType, InfoValue, BufferLength, StringLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetTypeInfoW(StatementHandle: SQLHSTMT, DataType: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetTypeInfoW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetTypeInfoW.unwrap_unchecked())(StatementHandle, DataType);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetConnectOptionW(ConnectionHandle: SQLHDBC, Option: SQLUSMALLINT, Value: SQLULEN) -> SQLRETURN {
    let ret: SQLRETURN;
    let f = pSQLSetConnectOptionW;
    if f.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }
    ret = f.unwrap_unchecked()(ConnectionHandle, Option, Value);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSpecialColumnsW(
    StatementHandle: SQLHSTMT,
    IdentifierType: SQLUSMALLINT,
    CatalogName: *mut SQLWCHAR,
    NameLength1: SQLSMALLINT,
    SchemaName: *mut SQLWCHAR,
    NameLength2: SQLSMALLINT,
    TableName: *mut SQLWCHAR,
    NameLength3: SQLSMALLINT,
    Scope: SQLUSMALLINT,
    Nullable: SQLUSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSpecialColumnsW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSpecialColumnsW.unwrap_unchecked())(
        StatementHandle,
        IdentifierType,
        CatalogName,
        NameLength1,
        SchemaName,
        NameLength2,
        TableName,
        NameLength3,
        Scope,
        Nullable,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLStatisticsW(StatementHandle: SQLHSTMT, CatalogName: *mut SQLWCHAR, NameLength1: SQLSMALLINT, SchemaName: *mut SQLWCHAR, NameLength2: SQLSMALLINT, TableName: *mut SQLWCHAR, NameLength3: SQLSMALLINT, Unique: SQLUSMALLINT, Reserved: SQLUSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLStatisticsW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLStatisticsW.unwrap_unchecked())(StatementHandle, CatalogName, NameLength1, SchemaName, NameLength2, TableName, NameLength3, Unique, Reserved);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLTablesW(StatementHandle: SQLHSTMT, CatalogName: *mut SQLWCHAR, NameLength1: SQLSMALLINT, SchemaName: *mut SQLWCHAR, NameLength2: SQLSMALLINT, TableName: *mut SQLWCHAR, NameLength3: SQLSMALLINT, TableType: *mut SQLWCHAR, NameLength4: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLTablesW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLTablesW.unwrap_unchecked())(StatementHandle, CatalogName, NameLength1, SchemaName, NameLength2, TableName, NameLength3, TableType, NameLength4);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLBrowseConnectW(hdbc: SQLHDBC, szConnStrIn: *mut SQLWCHAR, cbConnStrIn: SQLSMALLINT, szConnStrOut: *mut SQLWCHAR, cbConnStrOutMax: SQLSMALLINT, pcbConnStrOut: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLBrowseConnectW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLBrowseConnectW.unwrap_unchecked())(hdbc, szConnStrIn, cbConnStrIn, szConnStrOut, cbConnStrOutMax, pcbConnStrOut);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLColumnPrivilegesW(hstmt: SQLHSTMT, szCatalogName: *mut SQLWCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLWCHAR, cbSchemaName: SQLSMALLINT, szTableName: *mut SQLWCHAR, cbTableName: SQLSMALLINT, szColumnName: *mut SQLWCHAR, cbColumnName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLColumnPrivilegesW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLColumnPrivilegesW.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szTableName,
                                cbTableName, szColumnName, cbColumnName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDataSourcesW(
    EnvironmentHandle: SQLHENV,
    Direction: SQLUSMALLINT,
    ServerName: *mut WCHAR,
    BufferLength1: SQLSMALLINT,
    NameLength1: *mut SQLSMALLINT,
    Description: *mut WCHAR,
    BufferLength2: SQLSMALLINT,
    NameLength2: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDataSourcesW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLDataSourcesW.unwrap_unchecked())(
        EnvironmentHandle,
        Direction,
        ServerName,
        BufferLength1,
        NameLength1,
        Description,
        BufferLength2,
        NameLength2,
    );

    if ret as i32 >= 0 && ((TRACE_ON!(__wine_dbch_odbc)) != 0) {
        if !ServerName.is_null() && !NameLength1.is_null() && *NameLength1 > 0 {
            TRACE!(" DataSource %s", debugstr_wn(ServerName, (*NameLength1) as _));
        }
        if !Description.is_null() && !NameLength2.is_null() && *NameLength2 > 0 {
            TRACE!(" Description %s", debugstr_wn(Description, (*NameLength2) as _));
        }
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLForeignKeysW(
    hstmt: SQLHSTMT,
    szPkCatalogName: *mut SQLWCHAR,
    cbPkCatalogName: SQLSMALLINT,
    szPkSchemaName: *mut SQLWCHAR,
    cbPkSchemaName: SQLSMALLINT,
    szPkTableName: *mut SQLWCHAR,
    cbPkTableName: SQLSMALLINT,
    szFkCatalogName: *mut SQLWCHAR,
    cbFkCatalogName: SQLSMALLINT,
    szFkSchemaName: *mut SQLWCHAR,
    cbFkSchemaName: SQLSMALLINT,
    szFkTableName: *mut SQLWCHAR,
    cbFkTableName: SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLForeignKeysW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLForeignKeysW.unwrap_unchecked())(
        hstmt,
        szPkCatalogName,
        cbPkCatalogName,
        szPkSchemaName,
        cbPkSchemaName,
        szPkTableName,
        cbPkTableName,
        szFkCatalogName,
        cbFkCatalogName,
        szFkSchemaName,
        cbFkSchemaName,
        szFkTableName,
        cbFkTableName,
    );

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLNativeSqlW(hdbc: SQLHDBC, szSqlStrIn: *mut SQLWCHAR, cbSqlStrIn: SQLINTEGER, szSqlStr: *mut SQLWCHAR, cbSqlStrMax: SQLINTEGER, pcbSqlStr: *mut SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLNativeSqlW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLNativeSqlW.unwrap_unchecked())(hdbc, szSqlStrIn, cbSqlStrIn, szSqlStr, cbSqlStrMax, pcbSqlStr);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLPrimaryKeysW(hstmt: SQLHSTMT, szCatalogName: *mut SQLWCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLWCHAR, cbSchemaName: SQLSMALLINT, szTableName: *mut SQLWCHAR, cbTableName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLPrimaryKeysW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLPrimaryKeysW.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szTableName, cbTableName);

    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLProcedureColumnsW(hstmt: SQLHSTMT, szCatalogName: *mut SQLWCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLWCHAR, cbSchemaName: SQLSMALLINT, szProcName: *mut SQLWCHAR, cbProcName: SQLSMALLINT, szColumnName: *mut SQLWCHAR, cbColumnName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLProcedureColumnsW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLProcedureColumnsW.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szProcName, cbProcName, szColumnName, cbColumnName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLProceduresW(hstmt: SQLHSTMT, szCatalogName: *mut SQLWCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLWCHAR, cbSchemaName: SQLSMALLINT, szProcName: *mut SQLWCHAR, cbProcName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLProceduresW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLProceduresW.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szProcName, cbProcName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLTablePrivilegesW(hstmt: SQLHSTMT, szCatalogName: *mut SQLWCHAR, cbCatalogName: SQLSMALLINT, szSchemaName: *mut SQLWCHAR, cbSchemaName: SQLSMALLINT, szTableName: *mut SQLWCHAR, cbTableName: SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLTablePrivilegesW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLTablePrivilegesW.unwrap_unchecked())(hstmt, szCatalogName, cbCatalogName, szSchemaName, cbSchemaName, szTableName, cbTableName);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLDriversW(EnvironmentHandle: SQLHENV, fDirection: SQLUSMALLINT, szDriverDesc: *mut SQLWCHAR, cbDriverDescMax: SQLSMALLINT, pcbDriverDesc: *mut SQLSMALLINT, szDriverAttributes: *mut SQLWCHAR, cbDriverAttrMax: SQLSMALLINT, pcbDriverAttr: *mut SQLSMALLINT) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLDriversW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLDriversW.unwrap_unchecked())(EnvironmentHandle, fDirection, szDriverDesc, cbDriverDescMax, pcbDriverDesc,
                       szDriverAttributes, cbDriverAttrMax, pcbDriverAttr);

    if ret == (SQL_NO_DATA as SQLRETURN) && fDirection == (SQL_FETCH_FIRST as SQLUSMALLINT) {
        WINE_ERR_!(__wine_dbch_winediag,"No ODBC drivers could be found. Check the settings for your libodbc provider.\n");
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetDescFieldW(DescriptorHandle: SQLHDESC, RecNumber: SQLSMALLINT, FieldIdentifier: SQLSMALLINT, Value: SQLPOINTER, BufferLength: SQLINTEGER) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetDescFieldW.is_none() { return (SQL_ERROR) as SQLRETURN; }

    ret = (pSQLSetDescFieldW.unwrap_unchecked())(DescriptorHandle, RecNumber, FieldIdentifier, Value, BufferLength);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLSetStmtAttrW(
    StatementHandle: SQLHSTMT,
    Attribute: SQLINTEGER,
    Value: SQLPOINTER,
    StringLength: SQLINTEGER,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLSetStmtAttrW.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLSetStmtAttrW.unwrap_unchecked())(StatementHandle, Attribute, Value, StringLength);
    if ret == (SQL_ERROR as SQLRETURN)
        && (Attribute == (SQL_ROWSET_SIZE as SQLINTEGER) || Attribute == (SQL_ATTR_ROW_ARRAY_SIZE as SQLINTEGER))
    {
        return (SQL_SUCCESS) as SQLRETURN;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ODBC32_SQLGetDiagRecA(
    HandleType: SQLSMALLINT,
    Handle: SQLHANDLE,
    RecNumber: SQLSMALLINT,
    Sqlstate: *mut SQLCHAR,
    NativeError: *mut SQLINTEGER,
    MessageText: *mut SQLCHAR,
    BufferLength: SQLSMALLINT,
    TextLength: *mut SQLSMALLINT,
) -> SQLRETURN {
    let mut ret: SQLRETURN;

    if pSQLGetDiagRecA.is_none() {
        return (SQL_ERROR) as SQLRETURN;
    }

    ret = (pSQLGetDiagRecA.unwrap_unchecked())(HandleType, Handle, RecNumber, Sqlstate, NativeError, MessageText, BufferLength, TextLength);

    return ret;
}
