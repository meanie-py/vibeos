/* odbc32 is Rust (sdk/lib/rust/odbc32-rust); a CMake target needs one TU. */
typedef int odbc32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char odbc32_export_anchor_0 __asm__("_ODBC32_SQLAllocConnect@8");
extern char odbc32_export_anchor_1 __asm__("_ODBC32_SQLAllocEnv@4");
extern char odbc32_export_anchor_2 __asm__("_ODBC32_SQLAllocHandle@12");
extern char odbc32_export_anchor_3 __asm__("_ODBC32_SQLAllocHandleStd@12");
extern char odbc32_export_anchor_4 __asm__("_ODBC32_SQLAllocStmt@8");
extern char odbc32_export_anchor_5 __asm__("_ODBC32_SQLBindCol@24");
extern char odbc32_export_anchor_6 __asm__("_ODBC32_SQLBindParam@32");
extern char odbc32_export_anchor_7 __asm__("_ODBC32_SQLBindParameter@40");
extern char odbc32_export_anchor_8 __asm__("_ODBC32_SQLBrowseConnect@24");
extern char odbc32_export_anchor_9 __asm__("_ODBC32_SQLBrowseConnectW@24");
extern char odbc32_export_anchor_10 __asm__("_ODBC32_SQLBulkOperations@8");
extern char odbc32_export_anchor_11 __asm__("_ODBC32_SQLCancel@4");
extern char odbc32_export_anchor_12 __asm__("_ODBC32_SQLCloseCursor@4");
extern char odbc32_export_anchor_13 __asm__("_ODBC32_SQLColAttribute@28");
extern char odbc32_export_anchor_14 __asm__("_ODBC32_SQLColAttributeW@28");
extern char odbc32_export_anchor_15 __asm__("_ODBC32_SQLColAttributes@28");
extern char odbc32_export_anchor_16 __asm__("_ODBC32_SQLColAttributesW@28");
extern char odbc32_export_anchor_17 __asm__("_ODBC32_SQLColumnPrivileges@36");
extern char odbc32_export_anchor_18 __asm__("_ODBC32_SQLColumnPrivilegesW@36");
extern char odbc32_export_anchor_19 __asm__("_ODBC32_SQLColumns@36");
extern char odbc32_export_anchor_20 __asm__("_ODBC32_SQLColumnsW@36");
extern char odbc32_export_anchor_21 __asm__("_ODBC32_SQLConnect@28");
extern char odbc32_export_anchor_22 __asm__("_ODBC32_SQLConnectW@28");
extern char odbc32_export_anchor_23 __asm__("_ODBC32_SQLCopyDesc@8");
extern char odbc32_export_anchor_24 __asm__("_ODBC32_SQLDataSources@32");
extern char odbc32_export_anchor_25 __asm__("_ODBC32_SQLDataSourcesA@32");
extern char odbc32_export_anchor_26 __asm__("_ODBC32_SQLDataSourcesW@32");
extern char odbc32_export_anchor_27 __asm__("_ODBC32_SQLDescribeCol@36");
extern char odbc32_export_anchor_28 __asm__("_ODBC32_SQLDescribeColW@36");
extern char odbc32_export_anchor_29 __asm__("_ODBC32_SQLDescribeParam@24");
extern char odbc32_export_anchor_30 __asm__("_ODBC32_SQLDisconnect@4");
extern char odbc32_export_anchor_31 __asm__("_ODBC32_SQLDriverConnect@32");
extern char odbc32_export_anchor_32 __asm__("_ODBC32_SQLDriverConnectW@32");
extern char odbc32_export_anchor_33 __asm__("_ODBC32_SQLDrivers@32");
extern char odbc32_export_anchor_34 __asm__("_ODBC32_SQLDriversW@32");
extern char odbc32_export_anchor_35 __asm__("_ODBC32_SQLEndTran@12");
extern char odbc32_export_anchor_36 __asm__("_ODBC32_SQLError@32");
extern char odbc32_export_anchor_37 __asm__("_ODBC32_SQLErrorW@32");
extern char odbc32_export_anchor_38 __asm__("_ODBC32_SQLExecDirect@12");
extern char odbc32_export_anchor_39 __asm__("_ODBC32_SQLExecDirectW@12");
extern char odbc32_export_anchor_40 __asm__("_ODBC32_SQLExecute@4");
extern char odbc32_export_anchor_41 __asm__("_ODBC32_SQLExtendedFetch@20");
extern char odbc32_export_anchor_42 __asm__("_ODBC32_SQLFetch@4");
extern char odbc32_export_anchor_43 __asm__("_ODBC32_SQLFetchScroll@12");
extern char odbc32_export_anchor_44 __asm__("_ODBC32_SQLForeignKeys@52");
extern char odbc32_export_anchor_45 __asm__("_ODBC32_SQLForeignKeysW@52");
extern char odbc32_export_anchor_46 __asm__("_ODBC32_SQLFreeConnect@4");
extern char odbc32_export_anchor_47 __asm__("_ODBC32_SQLFreeEnv@4");
extern char odbc32_export_anchor_48 __asm__("_ODBC32_SQLFreeHandle@8");
extern char odbc32_export_anchor_49 __asm__("_ODBC32_SQLFreeStmt@8");
extern char odbc32_export_anchor_50 __asm__("_ODBC32_SQLGetConnectAttr@20");
extern char odbc32_export_anchor_51 __asm__("_ODBC32_SQLGetConnectAttrW@20");
extern char odbc32_export_anchor_52 __asm__("_ODBC32_SQLGetConnectOption@12");
extern char odbc32_export_anchor_53 __asm__("_ODBC32_SQLGetConnectOptionW@12");
extern char odbc32_export_anchor_54 __asm__("_ODBC32_SQLGetCursorName@16");
extern char odbc32_export_anchor_55 __asm__("_ODBC32_SQLGetCursorNameW@16");
extern char odbc32_export_anchor_56 __asm__("_ODBC32_SQLGetData@24");
extern char odbc32_export_anchor_57 __asm__("_ODBC32_SQLGetDescField@24");
extern char odbc32_export_anchor_58 __asm__("_ODBC32_SQLGetDescFieldW@24");
extern char odbc32_export_anchor_59 __asm__("_ODBC32_SQLGetDescRec@44");
extern char odbc32_export_anchor_60 __asm__("_ODBC32_SQLGetDescRecW@44");
extern char odbc32_export_anchor_61 __asm__("_ODBC32_SQLGetDiagField@28");
extern char odbc32_export_anchor_62 __asm__("_ODBC32_SQLGetDiagFieldW@28");
extern char odbc32_export_anchor_63 __asm__("_ODBC32_SQLGetDiagRec@32");
extern char odbc32_export_anchor_64 __asm__("_ODBC32_SQLGetDiagRecA@32");
extern char odbc32_export_anchor_65 __asm__("_ODBC32_SQLGetDiagRecW@32");
extern char odbc32_export_anchor_66 __asm__("_ODBC32_SQLGetEnvAttr@20");
extern char odbc32_export_anchor_67 __asm__("_ODBC32_SQLGetFunctions@12");
extern char odbc32_export_anchor_68 __asm__("_ODBC32_SQLGetInfo@20");
extern char odbc32_export_anchor_69 __asm__("_ODBC32_SQLGetInfoW@20");
extern char odbc32_export_anchor_70 __asm__("_ODBC32_SQLGetStmtAttr@20");
extern char odbc32_export_anchor_71 __asm__("_ODBC32_SQLGetStmtAttrW@20");
extern char odbc32_export_anchor_72 __asm__("_ODBC32_SQLGetStmtOption@12");
extern char odbc32_export_anchor_73 __asm__("_ODBC32_SQLGetTypeInfo@8");
extern char odbc32_export_anchor_74 __asm__("_ODBC32_SQLGetTypeInfoW@8");
extern char odbc32_export_anchor_75 __asm__("_ODBC32_SQLMoreResults@4");
extern char odbc32_export_anchor_76 __asm__("_ODBC32_SQLNativeSql@24");
extern char odbc32_export_anchor_77 __asm__("_ODBC32_SQLNativeSqlW@24");
extern char odbc32_export_anchor_78 __asm__("_ODBC32_SQLNumParams@8");
extern char odbc32_export_anchor_79 __asm__("_ODBC32_SQLNumResultCols@8");
extern char odbc32_export_anchor_80 __asm__("_ODBC32_SQLParamData@8");
extern char odbc32_export_anchor_81 __asm__("_ODBC32_SQLParamOptions@12");
extern char odbc32_export_anchor_82 __asm__("_ODBC32_SQLPrepare@12");
extern char odbc32_export_anchor_83 __asm__("_ODBC32_SQLPrepareW@12");
extern char odbc32_export_anchor_84 __asm__("_ODBC32_SQLPrimaryKeys@28");
extern char odbc32_export_anchor_85 __asm__("_ODBC32_SQLPrimaryKeysW@28");
extern char odbc32_export_anchor_86 __asm__("_ODBC32_SQLProcedureColumns@36");
extern char odbc32_export_anchor_87 __asm__("_ODBC32_SQLProcedureColumnsW@36");
extern char odbc32_export_anchor_88 __asm__("_ODBC32_SQLProcedures@28");
extern char odbc32_export_anchor_89 __asm__("_ODBC32_SQLProceduresW@28");
extern char odbc32_export_anchor_90 __asm__("_ODBC32_SQLPutData@12");
extern char odbc32_export_anchor_91 __asm__("_ODBC32_SQLRowCount@8");
extern char odbc32_export_anchor_92 __asm__("_ODBC32_SQLSetConnectAttr@16");
extern char odbc32_export_anchor_93 __asm__("_ODBC32_SQLSetConnectAttrW@16");
extern char odbc32_export_anchor_94 __asm__("_ODBC32_SQLSetConnectOption@12");
extern char odbc32_export_anchor_95 __asm__("_ODBC32_SQLSetConnectOptionW@12");
extern char odbc32_export_anchor_96 __asm__("_ODBC32_SQLSetCursorName@12");
extern char odbc32_export_anchor_97 __asm__("_ODBC32_SQLSetCursorNameW@12");
extern char odbc32_export_anchor_98 __asm__("_ODBC32_SQLSetDescField@20");
extern char odbc32_export_anchor_99 __asm__("_ODBC32_SQLSetDescFieldW@20");
extern char odbc32_export_anchor_100 __asm__("_ODBC32_SQLSetDescRec@40");
extern char odbc32_export_anchor_101 __asm__("_ODBC32_SQLSetEnvAttr@16");
extern char odbc32_export_anchor_102 __asm__("_ODBC32_SQLSetParam@32");
extern char odbc32_export_anchor_103 __asm__("_ODBC32_SQLSetPos@16");
extern char odbc32_export_anchor_104 __asm__("_ODBC32_SQLSetScrollOptions@16");
extern char odbc32_export_anchor_105 __asm__("_ODBC32_SQLSetStmtAttr@16");
extern char odbc32_export_anchor_106 __asm__("_ODBC32_SQLSetStmtAttrW@16");
extern char odbc32_export_anchor_107 __asm__("_ODBC32_SQLSetStmtOption@12");
extern char odbc32_export_anchor_108 __asm__("_ODBC32_SQLSpecialColumns@40");
extern char odbc32_export_anchor_109 __asm__("_ODBC32_SQLSpecialColumnsW@40");
extern char odbc32_export_anchor_110 __asm__("_ODBC32_SQLStatistics@36");
extern char odbc32_export_anchor_111 __asm__("_ODBC32_SQLStatisticsW@36");
extern char odbc32_export_anchor_112 __asm__("_ODBC32_SQLTablePrivileges@28");
extern char odbc32_export_anchor_113 __asm__("_ODBC32_SQLTablePrivilegesW@28");
extern char odbc32_export_anchor_114 __asm__("_ODBC32_SQLTables@36");
extern char odbc32_export_anchor_115 __asm__("_ODBC32_SQLTablesW@36");
extern char odbc32_export_anchor_116 __asm__("_ODBC32_SQLTransact@12");
__attribute__((used)) static const void *const odbc32_export_anchors[] = {
    &odbc32_export_anchor_0,
    &odbc32_export_anchor_1,
    &odbc32_export_anchor_2,
    &odbc32_export_anchor_3,
    &odbc32_export_anchor_4,
    &odbc32_export_anchor_5,
    &odbc32_export_anchor_6,
    &odbc32_export_anchor_7,
    &odbc32_export_anchor_8,
    &odbc32_export_anchor_9,
    &odbc32_export_anchor_10,
    &odbc32_export_anchor_11,
    &odbc32_export_anchor_12,
    &odbc32_export_anchor_13,
    &odbc32_export_anchor_14,
    &odbc32_export_anchor_15,
    &odbc32_export_anchor_16,
    &odbc32_export_anchor_17,
    &odbc32_export_anchor_18,
    &odbc32_export_anchor_19,
    &odbc32_export_anchor_20,
    &odbc32_export_anchor_21,
    &odbc32_export_anchor_22,
    &odbc32_export_anchor_23,
    &odbc32_export_anchor_24,
    &odbc32_export_anchor_25,
    &odbc32_export_anchor_26,
    &odbc32_export_anchor_27,
    &odbc32_export_anchor_28,
    &odbc32_export_anchor_29,
    &odbc32_export_anchor_30,
    &odbc32_export_anchor_31,
    &odbc32_export_anchor_32,
    &odbc32_export_anchor_33,
    &odbc32_export_anchor_34,
    &odbc32_export_anchor_35,
    &odbc32_export_anchor_36,
    &odbc32_export_anchor_37,
    &odbc32_export_anchor_38,
    &odbc32_export_anchor_39,
    &odbc32_export_anchor_40,
    &odbc32_export_anchor_41,
    &odbc32_export_anchor_42,
    &odbc32_export_anchor_43,
    &odbc32_export_anchor_44,
    &odbc32_export_anchor_45,
    &odbc32_export_anchor_46,
    &odbc32_export_anchor_47,
    &odbc32_export_anchor_48,
    &odbc32_export_anchor_49,
    &odbc32_export_anchor_50,
    &odbc32_export_anchor_51,
    &odbc32_export_anchor_52,
    &odbc32_export_anchor_53,
    &odbc32_export_anchor_54,
    &odbc32_export_anchor_55,
    &odbc32_export_anchor_56,
    &odbc32_export_anchor_57,
    &odbc32_export_anchor_58,
    &odbc32_export_anchor_59,
    &odbc32_export_anchor_60,
    &odbc32_export_anchor_61,
    &odbc32_export_anchor_62,
    &odbc32_export_anchor_63,
    &odbc32_export_anchor_64,
    &odbc32_export_anchor_65,
    &odbc32_export_anchor_66,
    &odbc32_export_anchor_67,
    &odbc32_export_anchor_68,
    &odbc32_export_anchor_69,
    &odbc32_export_anchor_70,
    &odbc32_export_anchor_71,
    &odbc32_export_anchor_72,
    &odbc32_export_anchor_73,
    &odbc32_export_anchor_74,
    &odbc32_export_anchor_75,
    &odbc32_export_anchor_76,
    &odbc32_export_anchor_77,
    &odbc32_export_anchor_78,
    &odbc32_export_anchor_79,
    &odbc32_export_anchor_80,
    &odbc32_export_anchor_81,
    &odbc32_export_anchor_82,
    &odbc32_export_anchor_83,
    &odbc32_export_anchor_84,
    &odbc32_export_anchor_85,
    &odbc32_export_anchor_86,
    &odbc32_export_anchor_87,
    &odbc32_export_anchor_88,
    &odbc32_export_anchor_89,
    &odbc32_export_anchor_90,
    &odbc32_export_anchor_91,
    &odbc32_export_anchor_92,
    &odbc32_export_anchor_93,
    &odbc32_export_anchor_94,
    &odbc32_export_anchor_95,
    &odbc32_export_anchor_96,
    &odbc32_export_anchor_97,
    &odbc32_export_anchor_98,
    &odbc32_export_anchor_99,
    &odbc32_export_anchor_100,
    &odbc32_export_anchor_101,
    &odbc32_export_anchor_102,
    &odbc32_export_anchor_103,
    &odbc32_export_anchor_104,
    &odbc32_export_anchor_105,
    &odbc32_export_anchor_106,
    &odbc32_export_anchor_107,
    &odbc32_export_anchor_108,
    &odbc32_export_anchor_109,
    &odbc32_export_anchor_110,
    &odbc32_export_anchor_111,
    &odbc32_export_anchor_112,
    &odbc32_export_anchor_113,
    &odbc32_export_anchor_114,
    &odbc32_export_anchor_115,
    &odbc32_export_anchor_116,
    0,
};
#elif defined(__x86_64__)
extern char odbc32_export_anchor_0 __asm__("ODBC32_SQLAllocConnect");
extern char odbc32_export_anchor_1 __asm__("ODBC32_SQLAllocEnv");
extern char odbc32_export_anchor_2 __asm__("ODBC32_SQLAllocHandle");
extern char odbc32_export_anchor_3 __asm__("ODBC32_SQLAllocHandleStd");
extern char odbc32_export_anchor_4 __asm__("ODBC32_SQLAllocStmt");
extern char odbc32_export_anchor_5 __asm__("ODBC32_SQLBindCol");
extern char odbc32_export_anchor_6 __asm__("ODBC32_SQLBindParam");
extern char odbc32_export_anchor_7 __asm__("ODBC32_SQLBindParameter");
extern char odbc32_export_anchor_8 __asm__("ODBC32_SQLBrowseConnect");
extern char odbc32_export_anchor_9 __asm__("ODBC32_SQLBrowseConnectW");
extern char odbc32_export_anchor_10 __asm__("ODBC32_SQLBulkOperations");
extern char odbc32_export_anchor_11 __asm__("ODBC32_SQLCancel");
extern char odbc32_export_anchor_12 __asm__("ODBC32_SQLCloseCursor");
extern char odbc32_export_anchor_13 __asm__("ODBC32_SQLColAttribute");
extern char odbc32_export_anchor_14 __asm__("ODBC32_SQLColAttributeW");
extern char odbc32_export_anchor_15 __asm__("ODBC32_SQLColAttributes");
extern char odbc32_export_anchor_16 __asm__("ODBC32_SQLColAttributesW");
extern char odbc32_export_anchor_17 __asm__("ODBC32_SQLColumnPrivileges");
extern char odbc32_export_anchor_18 __asm__("ODBC32_SQLColumnPrivilegesW");
extern char odbc32_export_anchor_19 __asm__("ODBC32_SQLColumns");
extern char odbc32_export_anchor_20 __asm__("ODBC32_SQLColumnsW");
extern char odbc32_export_anchor_21 __asm__("ODBC32_SQLConnect");
extern char odbc32_export_anchor_22 __asm__("ODBC32_SQLConnectW");
extern char odbc32_export_anchor_23 __asm__("ODBC32_SQLCopyDesc");
extern char odbc32_export_anchor_24 __asm__("ODBC32_SQLDataSources");
extern char odbc32_export_anchor_25 __asm__("ODBC32_SQLDataSourcesA");
extern char odbc32_export_anchor_26 __asm__("ODBC32_SQLDataSourcesW");
extern char odbc32_export_anchor_27 __asm__("ODBC32_SQLDescribeCol");
extern char odbc32_export_anchor_28 __asm__("ODBC32_SQLDescribeColW");
extern char odbc32_export_anchor_29 __asm__("ODBC32_SQLDescribeParam");
extern char odbc32_export_anchor_30 __asm__("ODBC32_SQLDisconnect");
extern char odbc32_export_anchor_31 __asm__("ODBC32_SQLDriverConnect");
extern char odbc32_export_anchor_32 __asm__("ODBC32_SQLDriverConnectW");
extern char odbc32_export_anchor_33 __asm__("ODBC32_SQLDrivers");
extern char odbc32_export_anchor_34 __asm__("ODBC32_SQLDriversW");
extern char odbc32_export_anchor_35 __asm__("ODBC32_SQLEndTran");
extern char odbc32_export_anchor_36 __asm__("ODBC32_SQLError");
extern char odbc32_export_anchor_37 __asm__("ODBC32_SQLErrorW");
extern char odbc32_export_anchor_38 __asm__("ODBC32_SQLExecDirect");
extern char odbc32_export_anchor_39 __asm__("ODBC32_SQLExecDirectW");
extern char odbc32_export_anchor_40 __asm__("ODBC32_SQLExecute");
extern char odbc32_export_anchor_41 __asm__("ODBC32_SQLExtendedFetch");
extern char odbc32_export_anchor_42 __asm__("ODBC32_SQLFetch");
extern char odbc32_export_anchor_43 __asm__("ODBC32_SQLFetchScroll");
extern char odbc32_export_anchor_44 __asm__("ODBC32_SQLForeignKeys");
extern char odbc32_export_anchor_45 __asm__("ODBC32_SQLForeignKeysW");
extern char odbc32_export_anchor_46 __asm__("ODBC32_SQLFreeConnect");
extern char odbc32_export_anchor_47 __asm__("ODBC32_SQLFreeEnv");
extern char odbc32_export_anchor_48 __asm__("ODBC32_SQLFreeHandle");
extern char odbc32_export_anchor_49 __asm__("ODBC32_SQLFreeStmt");
extern char odbc32_export_anchor_50 __asm__("ODBC32_SQLGetConnectAttr");
extern char odbc32_export_anchor_51 __asm__("ODBC32_SQLGetConnectAttrW");
extern char odbc32_export_anchor_52 __asm__("ODBC32_SQLGetConnectOption");
extern char odbc32_export_anchor_53 __asm__("ODBC32_SQLGetConnectOptionW");
extern char odbc32_export_anchor_54 __asm__("ODBC32_SQLGetCursorName");
extern char odbc32_export_anchor_55 __asm__("ODBC32_SQLGetCursorNameW");
extern char odbc32_export_anchor_56 __asm__("ODBC32_SQLGetData");
extern char odbc32_export_anchor_57 __asm__("ODBC32_SQLGetDescField");
extern char odbc32_export_anchor_58 __asm__("ODBC32_SQLGetDescFieldW");
extern char odbc32_export_anchor_59 __asm__("ODBC32_SQLGetDescRec");
extern char odbc32_export_anchor_60 __asm__("ODBC32_SQLGetDescRecW");
extern char odbc32_export_anchor_61 __asm__("ODBC32_SQLGetDiagField");
extern char odbc32_export_anchor_62 __asm__("ODBC32_SQLGetDiagFieldW");
extern char odbc32_export_anchor_63 __asm__("ODBC32_SQLGetDiagRec");
extern char odbc32_export_anchor_64 __asm__("ODBC32_SQLGetDiagRecA");
extern char odbc32_export_anchor_65 __asm__("ODBC32_SQLGetDiagRecW");
extern char odbc32_export_anchor_66 __asm__("ODBC32_SQLGetEnvAttr");
extern char odbc32_export_anchor_67 __asm__("ODBC32_SQLGetFunctions");
extern char odbc32_export_anchor_68 __asm__("ODBC32_SQLGetInfo");
extern char odbc32_export_anchor_69 __asm__("ODBC32_SQLGetInfoW");
extern char odbc32_export_anchor_70 __asm__("ODBC32_SQLGetStmtAttr");
extern char odbc32_export_anchor_71 __asm__("ODBC32_SQLGetStmtAttrW");
extern char odbc32_export_anchor_72 __asm__("ODBC32_SQLGetStmtOption");
extern char odbc32_export_anchor_73 __asm__("ODBC32_SQLGetTypeInfo");
extern char odbc32_export_anchor_74 __asm__("ODBC32_SQLGetTypeInfoW");
extern char odbc32_export_anchor_75 __asm__("ODBC32_SQLMoreResults");
extern char odbc32_export_anchor_76 __asm__("ODBC32_SQLNativeSql");
extern char odbc32_export_anchor_77 __asm__("ODBC32_SQLNativeSqlW");
extern char odbc32_export_anchor_78 __asm__("ODBC32_SQLNumParams");
extern char odbc32_export_anchor_79 __asm__("ODBC32_SQLNumResultCols");
extern char odbc32_export_anchor_80 __asm__("ODBC32_SQLParamData");
extern char odbc32_export_anchor_81 __asm__("ODBC32_SQLParamOptions");
extern char odbc32_export_anchor_82 __asm__("ODBC32_SQLPrepare");
extern char odbc32_export_anchor_83 __asm__("ODBC32_SQLPrepareW");
extern char odbc32_export_anchor_84 __asm__("ODBC32_SQLPrimaryKeys");
extern char odbc32_export_anchor_85 __asm__("ODBC32_SQLPrimaryKeysW");
extern char odbc32_export_anchor_86 __asm__("ODBC32_SQLProcedureColumns");
extern char odbc32_export_anchor_87 __asm__("ODBC32_SQLProcedureColumnsW");
extern char odbc32_export_anchor_88 __asm__("ODBC32_SQLProcedures");
extern char odbc32_export_anchor_89 __asm__("ODBC32_SQLProceduresW");
extern char odbc32_export_anchor_90 __asm__("ODBC32_SQLPutData");
extern char odbc32_export_anchor_91 __asm__("ODBC32_SQLRowCount");
extern char odbc32_export_anchor_92 __asm__("ODBC32_SQLSetConnectAttr");
extern char odbc32_export_anchor_93 __asm__("ODBC32_SQLSetConnectAttrW");
extern char odbc32_export_anchor_94 __asm__("ODBC32_SQLSetConnectOption");
extern char odbc32_export_anchor_95 __asm__("ODBC32_SQLSetConnectOptionW");
extern char odbc32_export_anchor_96 __asm__("ODBC32_SQLSetCursorName");
extern char odbc32_export_anchor_97 __asm__("ODBC32_SQLSetCursorNameW");
extern char odbc32_export_anchor_98 __asm__("ODBC32_SQLSetDescField");
extern char odbc32_export_anchor_99 __asm__("ODBC32_SQLSetDescFieldW");
extern char odbc32_export_anchor_100 __asm__("ODBC32_SQLSetDescRec");
extern char odbc32_export_anchor_101 __asm__("ODBC32_SQLSetEnvAttr");
extern char odbc32_export_anchor_102 __asm__("ODBC32_SQLSetParam");
extern char odbc32_export_anchor_103 __asm__("ODBC32_SQLSetPos");
extern char odbc32_export_anchor_104 __asm__("ODBC32_SQLSetScrollOptions");
extern char odbc32_export_anchor_105 __asm__("ODBC32_SQLSetStmtAttr");
extern char odbc32_export_anchor_106 __asm__("ODBC32_SQLSetStmtAttrW");
extern char odbc32_export_anchor_107 __asm__("ODBC32_SQLSetStmtOption");
extern char odbc32_export_anchor_108 __asm__("ODBC32_SQLSpecialColumns");
extern char odbc32_export_anchor_109 __asm__("ODBC32_SQLSpecialColumnsW");
extern char odbc32_export_anchor_110 __asm__("ODBC32_SQLStatistics");
extern char odbc32_export_anchor_111 __asm__("ODBC32_SQLStatisticsW");
extern char odbc32_export_anchor_112 __asm__("ODBC32_SQLTablePrivileges");
extern char odbc32_export_anchor_113 __asm__("ODBC32_SQLTablePrivilegesW");
extern char odbc32_export_anchor_114 __asm__("ODBC32_SQLTables");
extern char odbc32_export_anchor_115 __asm__("ODBC32_SQLTablesW");
extern char odbc32_export_anchor_116 __asm__("ODBC32_SQLTransact");
__attribute__((used)) static const void *const odbc32_export_anchors[] = {
    &odbc32_export_anchor_0,
    &odbc32_export_anchor_1,
    &odbc32_export_anchor_2,
    &odbc32_export_anchor_3,
    &odbc32_export_anchor_4,
    &odbc32_export_anchor_5,
    &odbc32_export_anchor_6,
    &odbc32_export_anchor_7,
    &odbc32_export_anchor_8,
    &odbc32_export_anchor_9,
    &odbc32_export_anchor_10,
    &odbc32_export_anchor_11,
    &odbc32_export_anchor_12,
    &odbc32_export_anchor_13,
    &odbc32_export_anchor_14,
    &odbc32_export_anchor_15,
    &odbc32_export_anchor_16,
    &odbc32_export_anchor_17,
    &odbc32_export_anchor_18,
    &odbc32_export_anchor_19,
    &odbc32_export_anchor_20,
    &odbc32_export_anchor_21,
    &odbc32_export_anchor_22,
    &odbc32_export_anchor_23,
    &odbc32_export_anchor_24,
    &odbc32_export_anchor_25,
    &odbc32_export_anchor_26,
    &odbc32_export_anchor_27,
    &odbc32_export_anchor_28,
    &odbc32_export_anchor_29,
    &odbc32_export_anchor_30,
    &odbc32_export_anchor_31,
    &odbc32_export_anchor_32,
    &odbc32_export_anchor_33,
    &odbc32_export_anchor_34,
    &odbc32_export_anchor_35,
    &odbc32_export_anchor_36,
    &odbc32_export_anchor_37,
    &odbc32_export_anchor_38,
    &odbc32_export_anchor_39,
    &odbc32_export_anchor_40,
    &odbc32_export_anchor_41,
    &odbc32_export_anchor_42,
    &odbc32_export_anchor_43,
    &odbc32_export_anchor_44,
    &odbc32_export_anchor_45,
    &odbc32_export_anchor_46,
    &odbc32_export_anchor_47,
    &odbc32_export_anchor_48,
    &odbc32_export_anchor_49,
    &odbc32_export_anchor_50,
    &odbc32_export_anchor_51,
    &odbc32_export_anchor_52,
    &odbc32_export_anchor_53,
    &odbc32_export_anchor_54,
    &odbc32_export_anchor_55,
    &odbc32_export_anchor_56,
    &odbc32_export_anchor_57,
    &odbc32_export_anchor_58,
    &odbc32_export_anchor_59,
    &odbc32_export_anchor_60,
    &odbc32_export_anchor_61,
    &odbc32_export_anchor_62,
    &odbc32_export_anchor_63,
    &odbc32_export_anchor_64,
    &odbc32_export_anchor_65,
    &odbc32_export_anchor_66,
    &odbc32_export_anchor_67,
    &odbc32_export_anchor_68,
    &odbc32_export_anchor_69,
    &odbc32_export_anchor_70,
    &odbc32_export_anchor_71,
    &odbc32_export_anchor_72,
    &odbc32_export_anchor_73,
    &odbc32_export_anchor_74,
    &odbc32_export_anchor_75,
    &odbc32_export_anchor_76,
    &odbc32_export_anchor_77,
    &odbc32_export_anchor_78,
    &odbc32_export_anchor_79,
    &odbc32_export_anchor_80,
    &odbc32_export_anchor_81,
    &odbc32_export_anchor_82,
    &odbc32_export_anchor_83,
    &odbc32_export_anchor_84,
    &odbc32_export_anchor_85,
    &odbc32_export_anchor_86,
    &odbc32_export_anchor_87,
    &odbc32_export_anchor_88,
    &odbc32_export_anchor_89,
    &odbc32_export_anchor_90,
    &odbc32_export_anchor_91,
    &odbc32_export_anchor_92,
    &odbc32_export_anchor_93,
    &odbc32_export_anchor_94,
    &odbc32_export_anchor_95,
    &odbc32_export_anchor_96,
    &odbc32_export_anchor_97,
    &odbc32_export_anchor_98,
    &odbc32_export_anchor_99,
    &odbc32_export_anchor_100,
    &odbc32_export_anchor_101,
    &odbc32_export_anchor_102,
    &odbc32_export_anchor_103,
    &odbc32_export_anchor_104,
    &odbc32_export_anchor_105,
    &odbc32_export_anchor_106,
    &odbc32_export_anchor_107,
    &odbc32_export_anchor_108,
    &odbc32_export_anchor_109,
    &odbc32_export_anchor_110,
    &odbc32_export_anchor_111,
    &odbc32_export_anchor_112,
    &odbc32_export_anchor_113,
    &odbc32_export_anchor_114,
    &odbc32_export_anchor_115,
    &odbc32_export_anchor_116,
    0,
};
#elif defined(__aarch64__)
extern char odbc32_export_anchor_0 __asm__("ODBC32_SQLAllocConnect");
extern char odbc32_export_anchor_1 __asm__("ODBC32_SQLAllocEnv");
extern char odbc32_export_anchor_2 __asm__("ODBC32_SQLAllocHandle");
extern char odbc32_export_anchor_3 __asm__("ODBC32_SQLAllocHandleStd");
extern char odbc32_export_anchor_4 __asm__("ODBC32_SQLAllocStmt");
extern char odbc32_export_anchor_5 __asm__("ODBC32_SQLBindCol");
extern char odbc32_export_anchor_6 __asm__("ODBC32_SQLBindParam");
extern char odbc32_export_anchor_7 __asm__("ODBC32_SQLBindParameter");
extern char odbc32_export_anchor_8 __asm__("ODBC32_SQLBrowseConnect");
extern char odbc32_export_anchor_9 __asm__("ODBC32_SQLBrowseConnectW");
extern char odbc32_export_anchor_10 __asm__("ODBC32_SQLBulkOperations");
extern char odbc32_export_anchor_11 __asm__("ODBC32_SQLCancel");
extern char odbc32_export_anchor_12 __asm__("ODBC32_SQLCloseCursor");
extern char odbc32_export_anchor_13 __asm__("ODBC32_SQLColAttribute");
extern char odbc32_export_anchor_14 __asm__("ODBC32_SQLColAttributeW");
extern char odbc32_export_anchor_15 __asm__("ODBC32_SQLColAttributes");
extern char odbc32_export_anchor_16 __asm__("ODBC32_SQLColAttributesW");
extern char odbc32_export_anchor_17 __asm__("ODBC32_SQLColumnPrivileges");
extern char odbc32_export_anchor_18 __asm__("ODBC32_SQLColumnPrivilegesW");
extern char odbc32_export_anchor_19 __asm__("ODBC32_SQLColumns");
extern char odbc32_export_anchor_20 __asm__("ODBC32_SQLColumnsW");
extern char odbc32_export_anchor_21 __asm__("ODBC32_SQLConnect");
extern char odbc32_export_anchor_22 __asm__("ODBC32_SQLConnectW");
extern char odbc32_export_anchor_23 __asm__("ODBC32_SQLCopyDesc");
extern char odbc32_export_anchor_24 __asm__("ODBC32_SQLDataSources");
extern char odbc32_export_anchor_25 __asm__("ODBC32_SQLDataSourcesA");
extern char odbc32_export_anchor_26 __asm__("ODBC32_SQLDataSourcesW");
extern char odbc32_export_anchor_27 __asm__("ODBC32_SQLDescribeCol");
extern char odbc32_export_anchor_28 __asm__("ODBC32_SQLDescribeColW");
extern char odbc32_export_anchor_29 __asm__("ODBC32_SQLDescribeParam");
extern char odbc32_export_anchor_30 __asm__("ODBC32_SQLDisconnect");
extern char odbc32_export_anchor_31 __asm__("ODBC32_SQLDriverConnect");
extern char odbc32_export_anchor_32 __asm__("ODBC32_SQLDriverConnectW");
extern char odbc32_export_anchor_33 __asm__("ODBC32_SQLDrivers");
extern char odbc32_export_anchor_34 __asm__("ODBC32_SQLDriversW");
extern char odbc32_export_anchor_35 __asm__("ODBC32_SQLEndTran");
extern char odbc32_export_anchor_36 __asm__("ODBC32_SQLError");
extern char odbc32_export_anchor_37 __asm__("ODBC32_SQLErrorW");
extern char odbc32_export_anchor_38 __asm__("ODBC32_SQLExecDirect");
extern char odbc32_export_anchor_39 __asm__("ODBC32_SQLExecDirectW");
extern char odbc32_export_anchor_40 __asm__("ODBC32_SQLExecute");
extern char odbc32_export_anchor_41 __asm__("ODBC32_SQLExtendedFetch");
extern char odbc32_export_anchor_42 __asm__("ODBC32_SQLFetch");
extern char odbc32_export_anchor_43 __asm__("ODBC32_SQLFetchScroll");
extern char odbc32_export_anchor_44 __asm__("ODBC32_SQLForeignKeys");
extern char odbc32_export_anchor_45 __asm__("ODBC32_SQLForeignKeysW");
extern char odbc32_export_anchor_46 __asm__("ODBC32_SQLFreeConnect");
extern char odbc32_export_anchor_47 __asm__("ODBC32_SQLFreeEnv");
extern char odbc32_export_anchor_48 __asm__("ODBC32_SQLFreeHandle");
extern char odbc32_export_anchor_49 __asm__("ODBC32_SQLFreeStmt");
extern char odbc32_export_anchor_50 __asm__("ODBC32_SQLGetConnectAttr");
extern char odbc32_export_anchor_51 __asm__("ODBC32_SQLGetConnectAttrW");
extern char odbc32_export_anchor_52 __asm__("ODBC32_SQLGetConnectOption");
extern char odbc32_export_anchor_53 __asm__("ODBC32_SQLGetConnectOptionW");
extern char odbc32_export_anchor_54 __asm__("ODBC32_SQLGetCursorName");
extern char odbc32_export_anchor_55 __asm__("ODBC32_SQLGetCursorNameW");
extern char odbc32_export_anchor_56 __asm__("ODBC32_SQLGetData");
extern char odbc32_export_anchor_57 __asm__("ODBC32_SQLGetDescField");
extern char odbc32_export_anchor_58 __asm__("ODBC32_SQLGetDescFieldW");
extern char odbc32_export_anchor_59 __asm__("ODBC32_SQLGetDescRec");
extern char odbc32_export_anchor_60 __asm__("ODBC32_SQLGetDescRecW");
extern char odbc32_export_anchor_61 __asm__("ODBC32_SQLGetDiagField");
extern char odbc32_export_anchor_62 __asm__("ODBC32_SQLGetDiagFieldW");
extern char odbc32_export_anchor_63 __asm__("ODBC32_SQLGetDiagRec");
extern char odbc32_export_anchor_64 __asm__("ODBC32_SQLGetDiagRecA");
extern char odbc32_export_anchor_65 __asm__("ODBC32_SQLGetDiagRecW");
extern char odbc32_export_anchor_66 __asm__("ODBC32_SQLGetEnvAttr");
extern char odbc32_export_anchor_67 __asm__("ODBC32_SQLGetFunctions");
extern char odbc32_export_anchor_68 __asm__("ODBC32_SQLGetInfo");
extern char odbc32_export_anchor_69 __asm__("ODBC32_SQLGetInfoW");
extern char odbc32_export_anchor_70 __asm__("ODBC32_SQLGetStmtAttr");
extern char odbc32_export_anchor_71 __asm__("ODBC32_SQLGetStmtAttrW");
extern char odbc32_export_anchor_72 __asm__("ODBC32_SQLGetStmtOption");
extern char odbc32_export_anchor_73 __asm__("ODBC32_SQLGetTypeInfo");
extern char odbc32_export_anchor_74 __asm__("ODBC32_SQLGetTypeInfoW");
extern char odbc32_export_anchor_75 __asm__("ODBC32_SQLMoreResults");
extern char odbc32_export_anchor_76 __asm__("ODBC32_SQLNativeSql");
extern char odbc32_export_anchor_77 __asm__("ODBC32_SQLNativeSqlW");
extern char odbc32_export_anchor_78 __asm__("ODBC32_SQLNumParams");
extern char odbc32_export_anchor_79 __asm__("ODBC32_SQLNumResultCols");
extern char odbc32_export_anchor_80 __asm__("ODBC32_SQLParamData");
extern char odbc32_export_anchor_81 __asm__("ODBC32_SQLParamOptions");
extern char odbc32_export_anchor_82 __asm__("ODBC32_SQLPrepare");
extern char odbc32_export_anchor_83 __asm__("ODBC32_SQLPrepareW");
extern char odbc32_export_anchor_84 __asm__("ODBC32_SQLPrimaryKeys");
extern char odbc32_export_anchor_85 __asm__("ODBC32_SQLPrimaryKeysW");
extern char odbc32_export_anchor_86 __asm__("ODBC32_SQLProcedureColumns");
extern char odbc32_export_anchor_87 __asm__("ODBC32_SQLProcedureColumnsW");
extern char odbc32_export_anchor_88 __asm__("ODBC32_SQLProcedures");
extern char odbc32_export_anchor_89 __asm__("ODBC32_SQLProceduresW");
extern char odbc32_export_anchor_90 __asm__("ODBC32_SQLPutData");
extern char odbc32_export_anchor_91 __asm__("ODBC32_SQLRowCount");
extern char odbc32_export_anchor_92 __asm__("ODBC32_SQLSetConnectAttr");
extern char odbc32_export_anchor_93 __asm__("ODBC32_SQLSetConnectAttrW");
extern char odbc32_export_anchor_94 __asm__("ODBC32_SQLSetConnectOption");
extern char odbc32_export_anchor_95 __asm__("ODBC32_SQLSetConnectOptionW");
extern char odbc32_export_anchor_96 __asm__("ODBC32_SQLSetCursorName");
extern char odbc32_export_anchor_97 __asm__("ODBC32_SQLSetCursorNameW");
extern char odbc32_export_anchor_98 __asm__("ODBC32_SQLSetDescField");
extern char odbc32_export_anchor_99 __asm__("ODBC32_SQLSetDescFieldW");
extern char odbc32_export_anchor_100 __asm__("ODBC32_SQLSetDescRec");
extern char odbc32_export_anchor_101 __asm__("ODBC32_SQLSetEnvAttr");
extern char odbc32_export_anchor_102 __asm__("ODBC32_SQLSetParam");
extern char odbc32_export_anchor_103 __asm__("ODBC32_SQLSetPos");
extern char odbc32_export_anchor_104 __asm__("ODBC32_SQLSetScrollOptions");
extern char odbc32_export_anchor_105 __asm__("ODBC32_SQLSetStmtAttr");
extern char odbc32_export_anchor_106 __asm__("ODBC32_SQLSetStmtAttrW");
extern char odbc32_export_anchor_107 __asm__("ODBC32_SQLSetStmtOption");
extern char odbc32_export_anchor_108 __asm__("ODBC32_SQLSpecialColumns");
extern char odbc32_export_anchor_109 __asm__("ODBC32_SQLSpecialColumnsW");
extern char odbc32_export_anchor_110 __asm__("ODBC32_SQLStatistics");
extern char odbc32_export_anchor_111 __asm__("ODBC32_SQLStatisticsW");
extern char odbc32_export_anchor_112 __asm__("ODBC32_SQLTablePrivileges");
extern char odbc32_export_anchor_113 __asm__("ODBC32_SQLTablePrivilegesW");
extern char odbc32_export_anchor_114 __asm__("ODBC32_SQLTables");
extern char odbc32_export_anchor_115 __asm__("ODBC32_SQLTablesW");
extern char odbc32_export_anchor_116 __asm__("ODBC32_SQLTransact");
__attribute__((used)) static const void *const odbc32_export_anchors[] = {
    &odbc32_export_anchor_0,
    &odbc32_export_anchor_1,
    &odbc32_export_anchor_2,
    &odbc32_export_anchor_3,
    &odbc32_export_anchor_4,
    &odbc32_export_anchor_5,
    &odbc32_export_anchor_6,
    &odbc32_export_anchor_7,
    &odbc32_export_anchor_8,
    &odbc32_export_anchor_9,
    &odbc32_export_anchor_10,
    &odbc32_export_anchor_11,
    &odbc32_export_anchor_12,
    &odbc32_export_anchor_13,
    &odbc32_export_anchor_14,
    &odbc32_export_anchor_15,
    &odbc32_export_anchor_16,
    &odbc32_export_anchor_17,
    &odbc32_export_anchor_18,
    &odbc32_export_anchor_19,
    &odbc32_export_anchor_20,
    &odbc32_export_anchor_21,
    &odbc32_export_anchor_22,
    &odbc32_export_anchor_23,
    &odbc32_export_anchor_24,
    &odbc32_export_anchor_25,
    &odbc32_export_anchor_26,
    &odbc32_export_anchor_27,
    &odbc32_export_anchor_28,
    &odbc32_export_anchor_29,
    &odbc32_export_anchor_30,
    &odbc32_export_anchor_31,
    &odbc32_export_anchor_32,
    &odbc32_export_anchor_33,
    &odbc32_export_anchor_34,
    &odbc32_export_anchor_35,
    &odbc32_export_anchor_36,
    &odbc32_export_anchor_37,
    &odbc32_export_anchor_38,
    &odbc32_export_anchor_39,
    &odbc32_export_anchor_40,
    &odbc32_export_anchor_41,
    &odbc32_export_anchor_42,
    &odbc32_export_anchor_43,
    &odbc32_export_anchor_44,
    &odbc32_export_anchor_45,
    &odbc32_export_anchor_46,
    &odbc32_export_anchor_47,
    &odbc32_export_anchor_48,
    &odbc32_export_anchor_49,
    &odbc32_export_anchor_50,
    &odbc32_export_anchor_51,
    &odbc32_export_anchor_52,
    &odbc32_export_anchor_53,
    &odbc32_export_anchor_54,
    &odbc32_export_anchor_55,
    &odbc32_export_anchor_56,
    &odbc32_export_anchor_57,
    &odbc32_export_anchor_58,
    &odbc32_export_anchor_59,
    &odbc32_export_anchor_60,
    &odbc32_export_anchor_61,
    &odbc32_export_anchor_62,
    &odbc32_export_anchor_63,
    &odbc32_export_anchor_64,
    &odbc32_export_anchor_65,
    &odbc32_export_anchor_66,
    &odbc32_export_anchor_67,
    &odbc32_export_anchor_68,
    &odbc32_export_anchor_69,
    &odbc32_export_anchor_70,
    &odbc32_export_anchor_71,
    &odbc32_export_anchor_72,
    &odbc32_export_anchor_73,
    &odbc32_export_anchor_74,
    &odbc32_export_anchor_75,
    &odbc32_export_anchor_76,
    &odbc32_export_anchor_77,
    &odbc32_export_anchor_78,
    &odbc32_export_anchor_79,
    &odbc32_export_anchor_80,
    &odbc32_export_anchor_81,
    &odbc32_export_anchor_82,
    &odbc32_export_anchor_83,
    &odbc32_export_anchor_84,
    &odbc32_export_anchor_85,
    &odbc32_export_anchor_86,
    &odbc32_export_anchor_87,
    &odbc32_export_anchor_88,
    &odbc32_export_anchor_89,
    &odbc32_export_anchor_90,
    &odbc32_export_anchor_91,
    &odbc32_export_anchor_92,
    &odbc32_export_anchor_93,
    &odbc32_export_anchor_94,
    &odbc32_export_anchor_95,
    &odbc32_export_anchor_96,
    &odbc32_export_anchor_97,
    &odbc32_export_anchor_98,
    &odbc32_export_anchor_99,
    &odbc32_export_anchor_100,
    &odbc32_export_anchor_101,
    &odbc32_export_anchor_102,
    &odbc32_export_anchor_103,
    &odbc32_export_anchor_104,
    &odbc32_export_anchor_105,
    &odbc32_export_anchor_106,
    &odbc32_export_anchor_107,
    &odbc32_export_anchor_108,
    &odbc32_export_anchor_109,
    &odbc32_export_anchor_110,
    &odbc32_export_anchor_111,
    &odbc32_export_anchor_112,
    &odbc32_export_anchor_113,
    &odbc32_export_anchor_114,
    &odbc32_export_anchor_115,
    &odbc32_export_anchor_116,
    0,
};
#endif
