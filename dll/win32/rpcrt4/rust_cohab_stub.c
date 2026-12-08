/* rpcrt4 is Rust (sdk/lib/rust/rpcrt4-rust); a CMake target needs one TU. */
typedef int rpcrt4_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char rpcrt4_export_anchor_0 __asm__("_CStdStubBuffer_AddRef@4");
extern char rpcrt4_export_anchor_1 __asm__("_CStdStubBuffer_Connect@8");
extern char rpcrt4_export_anchor_2 __asm__("_CStdStubBuffer_CountRefs@4");
extern char rpcrt4_export_anchor_3 __asm__("_CStdStubBuffer_DebugServerQueryInterface@8");
extern char rpcrt4_export_anchor_4 __asm__("_CStdStubBuffer_DebugServerRelease@8");
extern char rpcrt4_export_anchor_5 __asm__("_CStdStubBuffer_Disconnect@4");
extern char rpcrt4_export_anchor_6 __asm__("_CStdStubBuffer_Invoke@12");
extern char rpcrt4_export_anchor_7 __asm__("_CStdStubBuffer_IsIIDSupported@8");
extern char rpcrt4_export_anchor_8 __asm__("_CStdStubBuffer_QueryInterface@12");
extern char rpcrt4_export_anchor_9 __asm__("_CreateProxyFromTypeInfo@20");
extern char rpcrt4_export_anchor_10 __asm__("_CreateStubFromTypeInfo@16");
extern char rpcrt4_export_anchor_11 __asm__("_DceErrorInqTextA@8");
extern char rpcrt4_export_anchor_12 __asm__("_DceErrorInqTextW@8");
extern char rpcrt4_export_anchor_13 __asm__("_DllRegisterServer@0");
extern char rpcrt4_export_anchor_14 __asm__("_IUnknown_AddRef_Proxy@4");
extern char rpcrt4_export_anchor_15 __asm__("_IUnknown_QueryInterface_Proxy@12");
extern char rpcrt4_export_anchor_16 __asm__("_IUnknown_Release_Proxy@4");
extern char rpcrt4_export_anchor_17 __asm__("_I_RpcAllocate@4");
extern char rpcrt4_export_anchor_18 __asm__("_I_RpcAsyncAbortCall@8");
extern char rpcrt4_export_anchor_19 __asm__("_I_RpcAsyncSetHandle@8");
extern char rpcrt4_export_anchor_20 __asm__("_I_RpcBindingInqLocalClientPID@8");
extern char rpcrt4_export_anchor_21 __asm__("_I_RpcBindingInqTransportType@8");
extern char rpcrt4_export_anchor_22 __asm__("_I_RpcBindingSetAsync@8");
extern char rpcrt4_export_anchor_23 __asm__("_I_RpcFree@4");
extern char rpcrt4_export_anchor_24 __asm__("_I_RpcFreeBuffer@4");
extern char rpcrt4_export_anchor_25 __asm__("_I_RpcGetBuffer@4");
extern char rpcrt4_export_anchor_26 __asm__("_I_RpcGetCurrentCallHandle@0");
extern char rpcrt4_export_anchor_27 __asm__("_I_RpcMapWin32Status@4");
extern char rpcrt4_export_anchor_28 __asm__("_I_RpcNegotiateTransferSyntax@4");
extern char rpcrt4_export_anchor_29 __asm__("_I_RpcOpenClientProcess@12");
extern char rpcrt4_export_anchor_30 __asm__("_I_RpcReceive@4");
extern char rpcrt4_export_anchor_31 __asm__("_I_RpcSend@4");
extern char rpcrt4_export_anchor_32 __asm__("_I_RpcSendReceive@4");
extern char rpcrt4_export_anchor_33 __asm__("_I_RpcServerStartListening@4");
extern char rpcrt4_export_anchor_34 __asm__("_I_RpcServerStopListening@0");
extern char rpcrt4_export_anchor_35 __asm__("_I_RpcWindowProc@16");
extern char rpcrt4_export_anchor_36 __asm__("_I_UuidCreate@4");
extern char rpcrt4_export_anchor_37 __asm__("_MesBufferHandleReset@24");
extern char rpcrt4_export_anchor_38 __asm__("_MesDecodeBufferHandleCreate@12");
extern char rpcrt4_export_anchor_39 __asm__("_MesDecodeIncrementalHandleCreate@12");
extern char rpcrt4_export_anchor_40 __asm__("_MesEncodeDynBufferHandleCreate@12");
extern char rpcrt4_export_anchor_41 __asm__("_MesEncodeFixedBufferHandleCreate@16");
extern char rpcrt4_export_anchor_42 __asm__("_MesEncodeIncrementalHandleCreate@16");
extern char rpcrt4_export_anchor_43 __asm__("_MesHandleFree@4");
extern char rpcrt4_export_anchor_44 __asm__("_MesIncrementalHandleReset@24");
extern char rpcrt4_export_anchor_45 __asm__("_NDRCContextBinding@4");
extern char rpcrt4_export_anchor_46 __asm__("_NDRCContextMarshall@8");
extern char rpcrt4_export_anchor_47 __asm__("_NDRCContextUnmarshall@16");
extern char rpcrt4_export_anchor_48 __asm__("_NDRSContextMarshall2@24");
extern char rpcrt4_export_anchor_49 __asm__("_NDRSContextMarshall@12");
extern char rpcrt4_export_anchor_50 __asm__("_NDRSContextMarshallEx@16");
extern char rpcrt4_export_anchor_51 __asm__("_NDRSContextUnmarshall2@20");
extern char rpcrt4_export_anchor_52 __asm__("_NDRSContextUnmarshall@8");
extern char rpcrt4_export_anchor_53 __asm__("_NDRSContextUnmarshallEx@12");
extern char rpcrt4_export_anchor_54 __asm__("_NdrAllocate@8");
extern char rpcrt4_export_anchor_55 __asm__("_NdrAsyncClientCall");
extern char rpcrt4_export_anchor_56 __asm__("_NdrAsyncServerCall@4");
extern char rpcrt4_export_anchor_57 __asm__("_NdrAsyncStubCall@16");
extern char rpcrt4_export_anchor_58 __asm__("_NdrByteCountPointerBufferSize@12");
extern char rpcrt4_export_anchor_59 __asm__("_NdrByteCountPointerFree@12");
extern char rpcrt4_export_anchor_60 __asm__("_NdrByteCountPointerMarshall@12");
extern char rpcrt4_export_anchor_61 __asm__("_NdrByteCountPointerUnmarshall@16");
extern char rpcrt4_export_anchor_62 __asm__("_NdrCStdStubBuffer2_Release@8");
extern char rpcrt4_export_anchor_63 __asm__("_NdrCStdStubBuffer_Release@8");
extern char rpcrt4_export_anchor_64 __asm__("_NdrClearOutParameters@12");
extern char rpcrt4_export_anchor_65 __asm__("_NdrClientCall2");
extern char rpcrt4_export_anchor_66 __asm__("_NdrClientContextMarshall@12");
extern char rpcrt4_export_anchor_67 __asm__("_NdrClientContextUnmarshall@12");
extern char rpcrt4_export_anchor_68 __asm__("_NdrClientInitializeNew@16");
extern char rpcrt4_export_anchor_69 __asm__("_NdrComplexArrayBufferSize@12");
extern char rpcrt4_export_anchor_70 __asm__("_NdrComplexArrayFree@12");
extern char rpcrt4_export_anchor_71 __asm__("_NdrComplexArrayMarshall@12");
extern char rpcrt4_export_anchor_72 __asm__("_NdrComplexArrayMemorySize@8");
extern char rpcrt4_export_anchor_73 __asm__("_NdrComplexArrayUnmarshall@16");
extern char rpcrt4_export_anchor_74 __asm__("_NdrComplexStructBufferSize@12");
extern char rpcrt4_export_anchor_75 __asm__("_NdrComplexStructFree@12");
extern char rpcrt4_export_anchor_76 __asm__("_NdrComplexStructMarshall@12");
extern char rpcrt4_export_anchor_77 __asm__("_NdrComplexStructMemorySize@8");
extern char rpcrt4_export_anchor_78 __asm__("_NdrComplexStructUnmarshall@16");
extern char rpcrt4_export_anchor_79 __asm__("_NdrConformantArrayBufferSize@12");
extern char rpcrt4_export_anchor_80 __asm__("_NdrConformantArrayFree@12");
extern char rpcrt4_export_anchor_81 __asm__("_NdrConformantArrayMarshall@12");
extern char rpcrt4_export_anchor_82 __asm__("_NdrConformantArrayMemorySize@8");
extern char rpcrt4_export_anchor_83 __asm__("_NdrConformantArrayUnmarshall@16");
extern char rpcrt4_export_anchor_84 __asm__("_NdrConformantStringBufferSize@12");
extern char rpcrt4_export_anchor_85 __asm__("_NdrConformantStringMarshall@12");
extern char rpcrt4_export_anchor_86 __asm__("_NdrConformantStringMemorySize@8");
extern char rpcrt4_export_anchor_87 __asm__("_NdrConformantStringUnmarshall@16");
extern char rpcrt4_export_anchor_88 __asm__("_NdrConformantStructBufferSize@12");
extern char rpcrt4_export_anchor_89 __asm__("_NdrConformantStructFree@12");
extern char rpcrt4_export_anchor_90 __asm__("_NdrConformantStructMarshall@12");
extern char rpcrt4_export_anchor_91 __asm__("_NdrConformantStructMemorySize@8");
extern char rpcrt4_export_anchor_92 __asm__("_NdrConformantStructUnmarshall@16");
extern char rpcrt4_export_anchor_93 __asm__("_NdrConformantVaryingArrayBufferSize@12");
extern char rpcrt4_export_anchor_94 __asm__("_NdrConformantVaryingArrayFree@12");
extern char rpcrt4_export_anchor_95 __asm__("_NdrConformantVaryingArrayMarshall@12");
extern char rpcrt4_export_anchor_96 __asm__("_NdrConformantVaryingArrayMemorySize@8");
extern char rpcrt4_export_anchor_97 __asm__("_NdrConformantVaryingArrayUnmarshall@16");
extern char rpcrt4_export_anchor_98 __asm__("_NdrConformantVaryingStructBufferSize@12");
extern char rpcrt4_export_anchor_99 __asm__("_NdrConformantVaryingStructFree@12");
extern char rpcrt4_export_anchor_100 __asm__("_NdrConformantVaryingStructMarshall@12");
extern char rpcrt4_export_anchor_101 __asm__("_NdrConformantVaryingStructMemorySize@8");
extern char rpcrt4_export_anchor_102 __asm__("_NdrConformantVaryingStructUnmarshall@16");
extern char rpcrt4_export_anchor_103 __asm__("_NdrContextHandleInitialize@8");
extern char rpcrt4_export_anchor_104 __asm__("_NdrContextHandleSize@12");
extern char rpcrt4_export_anchor_105 __asm__("_NdrConvert2@12");
extern char rpcrt4_export_anchor_106 __asm__("_NdrConvert@8");
extern char rpcrt4_export_anchor_107 __asm__("_NdrCorrelationFree@4");
extern char rpcrt4_export_anchor_108 __asm__("_NdrCorrelationInitialize@16");
extern char rpcrt4_export_anchor_109 __asm__("_NdrCorrelationPass@4");
extern char rpcrt4_export_anchor_110 __asm__("_NdrDllCanUnloadNow@4");
extern char rpcrt4_export_anchor_111 __asm__("_NdrDllGetClassObject@24");
extern char rpcrt4_export_anchor_112 __asm__("_NdrDllRegisterProxy@12");
extern char rpcrt4_export_anchor_113 __asm__("_NdrDllUnregisterProxy@12");
extern char rpcrt4_export_anchor_114 __asm__("_NdrEncapsulatedUnionBufferSize@12");
extern char rpcrt4_export_anchor_115 __asm__("_NdrEncapsulatedUnionFree@12");
extern char rpcrt4_export_anchor_116 __asm__("_NdrEncapsulatedUnionMarshall@12");
extern char rpcrt4_export_anchor_117 __asm__("_NdrEncapsulatedUnionMemorySize@8");
extern char rpcrt4_export_anchor_118 __asm__("_NdrEncapsulatedUnionUnmarshall@16");
extern char rpcrt4_export_anchor_119 __asm__("_NdrFixedArrayBufferSize@12");
extern char rpcrt4_export_anchor_120 __asm__("_NdrFixedArrayFree@12");
extern char rpcrt4_export_anchor_121 __asm__("_NdrFixedArrayMarshall@12");
extern char rpcrt4_export_anchor_122 __asm__("_NdrFixedArrayMemorySize@8");
extern char rpcrt4_export_anchor_123 __asm__("_NdrFixedArrayUnmarshall@16");
extern char rpcrt4_export_anchor_124 __asm__("_NdrFreeBuffer@4");
extern char rpcrt4_export_anchor_125 __asm__("_NdrFullPointerFree@8");
extern char rpcrt4_export_anchor_126 __asm__("_NdrFullPointerInsertRefId@12");
extern char rpcrt4_export_anchor_127 __asm__("_NdrFullPointerQueryPointer@16");
extern char rpcrt4_export_anchor_128 __asm__("_NdrFullPointerQueryRefId@16");
extern char rpcrt4_export_anchor_129 __asm__("_NdrFullPointerXlatFree@4");
extern char rpcrt4_export_anchor_130 __asm__("_NdrFullPointerXlatInit@8");
extern char rpcrt4_export_anchor_131 __asm__("_NdrGetBuffer@12");
extern char rpcrt4_export_anchor_132 __asm__("_NdrGetUserMarshalInfo@12");
extern char rpcrt4_export_anchor_133 __asm__("_NdrInterfacePointerBufferSize@12");
extern char rpcrt4_export_anchor_134 __asm__("_NdrInterfacePointerFree@12");
extern char rpcrt4_export_anchor_135 __asm__("_NdrInterfacePointerMarshall@12");
extern char rpcrt4_export_anchor_136 __asm__("_NdrInterfacePointerMemorySize@8");
extern char rpcrt4_export_anchor_137 __asm__("_NdrInterfacePointerUnmarshall@16");
extern char rpcrt4_export_anchor_138 __asm__("_NdrMapCommAndFaultStatus@16");
extern char rpcrt4_export_anchor_139 __asm__("_NdrMesProcEncodeDecode");
extern char rpcrt4_export_anchor_140 __asm__("_NdrMesTypeDecode2@20");
extern char rpcrt4_export_anchor_141 __asm__("_NdrMesTypeEncode2@20");
extern char rpcrt4_export_anchor_142 __asm__("_NdrMesTypeFree2@20");
extern char rpcrt4_export_anchor_143 __asm__("_NdrNonConformantStringBufferSize@12");
extern char rpcrt4_export_anchor_144 __asm__("_NdrNonConformantStringMarshall@12");
extern char rpcrt4_export_anchor_145 __asm__("_NdrNonConformantStringMemorySize@8");
extern char rpcrt4_export_anchor_146 __asm__("_NdrNonConformantStringUnmarshall@16");
extern char rpcrt4_export_anchor_147 __asm__("_NdrNonEncapsulatedUnionBufferSize@12");
extern char rpcrt4_export_anchor_148 __asm__("_NdrNonEncapsulatedUnionFree@12");
extern char rpcrt4_export_anchor_149 __asm__("_NdrNonEncapsulatedUnionMarshall@12");
extern char rpcrt4_export_anchor_150 __asm__("_NdrNonEncapsulatedUnionMemorySize@8");
extern char rpcrt4_export_anchor_151 __asm__("_NdrNonEncapsulatedUnionUnmarshall@16");
extern char rpcrt4_export_anchor_152 __asm__("_NdrOleAllocate@4");
extern char rpcrt4_export_anchor_153 __asm__("_NdrOleFree@4");
extern char rpcrt4_export_anchor_154 __asm__("_NdrPointerBufferSize@12");
extern char rpcrt4_export_anchor_155 __asm__("_NdrPointerFree@12");
extern char rpcrt4_export_anchor_156 __asm__("_NdrPointerMarshall@12");
extern char rpcrt4_export_anchor_157 __asm__("_NdrPointerMemorySize@8");
extern char rpcrt4_export_anchor_158 __asm__("_NdrPointerUnmarshall@16");
extern char rpcrt4_export_anchor_159 __asm__("_NdrProxyErrorHandler@4");
extern char rpcrt4_export_anchor_160 __asm__("_NdrProxyFreeBuffer@8");
extern char rpcrt4_export_anchor_161 __asm__("_NdrProxyGetBuffer@8");
extern char rpcrt4_export_anchor_162 __asm__("_NdrProxyInitialize@20");
extern char rpcrt4_export_anchor_163 __asm__("_NdrProxySendReceive@8");
extern char rpcrt4_export_anchor_164 __asm__("_NdrRangeUnmarshall@16");
extern char rpcrt4_export_anchor_165 __asm__("_NdrRpcSmSetClientToOsf@4");
extern char rpcrt4_export_anchor_166 __asm__("_NdrSendReceive@8");
extern char rpcrt4_export_anchor_167 __asm__("_NdrServerCall2@4");
extern char rpcrt4_export_anchor_168 __asm__("_NdrServerCall@4");
extern char rpcrt4_export_anchor_169 __asm__("_NdrServerContextMarshall@12");
extern char rpcrt4_export_anchor_170 __asm__("_NdrServerContextNewMarshall@16");
extern char rpcrt4_export_anchor_171 __asm__("_NdrServerContextNewUnmarshall@8");
extern char rpcrt4_export_anchor_172 __asm__("_NdrServerContextUnmarshall@4");
extern char rpcrt4_export_anchor_173 __asm__("_NdrServerInitializeNew@12");
extern char rpcrt4_export_anchor_174 __asm__("_NdrSimpleStructBufferSize@12");
extern char rpcrt4_export_anchor_175 __asm__("_NdrSimpleStructFree@12");
extern char rpcrt4_export_anchor_176 __asm__("_NdrSimpleStructMarshall@12");
extern char rpcrt4_export_anchor_177 __asm__("_NdrSimpleStructMemorySize@8");
extern char rpcrt4_export_anchor_178 __asm__("_NdrSimpleStructUnmarshall@16");
extern char rpcrt4_export_anchor_179 __asm__("_NdrSimpleTypeMarshall@12");
extern char rpcrt4_export_anchor_180 __asm__("_NdrSimpleTypeUnmarshall@12");
extern char rpcrt4_export_anchor_181 __asm__("_NdrStubCall2@16");
extern char rpcrt4_export_anchor_182 __asm__("_NdrStubCall@16");
extern char rpcrt4_export_anchor_183 __asm__("_NdrStubForwardingFunction@16");
extern char rpcrt4_export_anchor_184 __asm__("_NdrStubGetBuffer@12");
extern char rpcrt4_export_anchor_185 __asm__("_NdrStubInitialize@16");
extern char rpcrt4_export_anchor_186 __asm__("_NdrUserMarshalBufferSize@12");
extern char rpcrt4_export_anchor_187 __asm__("_NdrUserMarshalFree@12");
extern char rpcrt4_export_anchor_188 __asm__("_NdrUserMarshalMarshall@12");
extern char rpcrt4_export_anchor_189 __asm__("_NdrUserMarshalMemorySize@8");
extern char rpcrt4_export_anchor_190 __asm__("_NdrUserMarshalUnmarshall@16");
extern char rpcrt4_export_anchor_191 __asm__("_NdrVaryingArrayBufferSize@12");
extern char rpcrt4_export_anchor_192 __asm__("_NdrVaryingArrayFree@12");
extern char rpcrt4_export_anchor_193 __asm__("_NdrVaryingArrayMarshall@12");
extern char rpcrt4_export_anchor_194 __asm__("_NdrVaryingArrayMemorySize@8");
extern char rpcrt4_export_anchor_195 __asm__("_NdrVaryingArrayUnmarshall@16");
extern char rpcrt4_export_anchor_196 __asm__("_NdrXmitOrRepAsBufferSize@12");
extern char rpcrt4_export_anchor_197 __asm__("_NdrXmitOrRepAsFree@12");
extern char rpcrt4_export_anchor_198 __asm__("_NdrXmitOrRepAsMarshall@12");
extern char rpcrt4_export_anchor_199 __asm__("_NdrXmitOrRepAsMemorySize@8");
extern char rpcrt4_export_anchor_200 __asm__("_NdrXmitOrRepAsUnmarshall@16");
extern char rpcrt4_export_anchor_201 __asm__("_RpcAsyncAbortCall@8");
extern char rpcrt4_export_anchor_202 __asm__("_RpcAsyncCancelCall@8");
extern char rpcrt4_export_anchor_203 __asm__("_RpcAsyncCompleteCall@8");
extern char rpcrt4_export_anchor_204 __asm__("_RpcAsyncGetCallStatus@4");
extern char rpcrt4_export_anchor_205 __asm__("_RpcAsyncInitializeHandle@8");
extern char rpcrt4_export_anchor_206 __asm__("_RpcBindingCopy@8");
extern char rpcrt4_export_anchor_207 __asm__("_RpcBindingFree@4");
extern char rpcrt4_export_anchor_208 __asm__("_RpcBindingFromStringBindingA@8");
extern char rpcrt4_export_anchor_209 __asm__("_RpcBindingFromStringBindingW@8");
extern char rpcrt4_export_anchor_210 __asm__("_RpcBindingInqAuthClientA@24");
extern char rpcrt4_export_anchor_211 __asm__("_RpcBindingInqAuthClientExA@28");
extern char rpcrt4_export_anchor_212 __asm__("_RpcBindingInqAuthClientExW@28");
extern char rpcrt4_export_anchor_213 __asm__("_RpcBindingInqAuthClientW@24");
extern char rpcrt4_export_anchor_214 __asm__("_RpcBindingInqAuthInfoA@24");
extern char rpcrt4_export_anchor_215 __asm__("_RpcBindingInqAuthInfoExA@32");
extern char rpcrt4_export_anchor_216 __asm__("_RpcBindingInqAuthInfoExW@32");
extern char rpcrt4_export_anchor_217 __asm__("_RpcBindingInqAuthInfoW@24");
extern char rpcrt4_export_anchor_218 __asm__("_RpcBindingInqObject@8");
extern char rpcrt4_export_anchor_219 __asm__("_RpcBindingReset@4");
extern char rpcrt4_export_anchor_220 __asm__("_RpcBindingServerFromClient@8");
extern char rpcrt4_export_anchor_221 __asm__("_RpcBindingSetAuthInfoA@24");
extern char rpcrt4_export_anchor_222 __asm__("_RpcBindingSetAuthInfoExA@28");
extern char rpcrt4_export_anchor_223 __asm__("_RpcBindingSetAuthInfoExW@28");
extern char rpcrt4_export_anchor_224 __asm__("_RpcBindingSetAuthInfoW@24");
extern char rpcrt4_export_anchor_225 __asm__("_RpcBindingSetObject@8");
extern char rpcrt4_export_anchor_226 __asm__("_RpcBindingSetOption@12");
extern char rpcrt4_export_anchor_227 __asm__("_RpcBindingToStringBindingA@8");
extern char rpcrt4_export_anchor_228 __asm__("_RpcBindingToStringBindingW@8");
extern char rpcrt4_export_anchor_229 __asm__("_RpcBindingVectorFree@4");
extern char rpcrt4_export_anchor_230 __asm__("_RpcCancelThread@4");
extern char rpcrt4_export_anchor_231 __asm__("_RpcCancelThreadEx@8");
extern char rpcrt4_export_anchor_232 __asm__("_RpcEpRegisterA@16");
extern char rpcrt4_export_anchor_233 __asm__("_RpcEpRegisterNoReplaceA@16");
extern char rpcrt4_export_anchor_234 __asm__("_RpcEpRegisterNoReplaceW@16");
extern char rpcrt4_export_anchor_235 __asm__("_RpcEpRegisterW@16");
extern char rpcrt4_export_anchor_236 __asm__("_RpcEpResolveBinding@8");
extern char rpcrt4_export_anchor_237 __asm__("_RpcEpUnregister@12");
extern char rpcrt4_export_anchor_238 __asm__("_RpcErrorEndEnumeration@4");
extern char rpcrt4_export_anchor_239 __asm__("_RpcErrorGetNextRecord@12");
extern char rpcrt4_export_anchor_240 __asm__("_RpcErrorLoadErrorInfo@12");
extern char rpcrt4_export_anchor_241 __asm__("_RpcErrorSaveErrorInfo@12");
extern char rpcrt4_export_anchor_242 __asm__("_RpcErrorStartEnumeration@4");
extern char rpcrt4_export_anchor_243 __asm__("_RpcExceptionFilter@4");
extern char rpcrt4_export_anchor_244 __asm__("_RpcGetAuthorizationContextForClient@36");
extern char rpcrt4_export_anchor_245 __asm__("_RpcIfInqId@8");
extern char rpcrt4_export_anchor_246 __asm__("_RpcImpersonateClient@4");
extern char rpcrt4_export_anchor_247 __asm__("_RpcMgmtEnableIdleCleanup@0");
extern char rpcrt4_export_anchor_248 __asm__("_RpcMgmtEpEltInqBegin@24");
extern char rpcrt4_export_anchor_249 __asm__("_RpcMgmtInqIfIds@8");
extern char rpcrt4_export_anchor_250 __asm__("_RpcMgmtInqStats@8");
extern char rpcrt4_export_anchor_251 __asm__("_RpcMgmtIsServerListening@4");
extern char rpcrt4_export_anchor_252 __asm__("_RpcMgmtSetAuthorizationFn@4");
extern char rpcrt4_export_anchor_253 __asm__("_RpcMgmtSetCancelTimeout@4");
extern char rpcrt4_export_anchor_254 __asm__("_RpcMgmtSetComTimeout@8");
extern char rpcrt4_export_anchor_255 __asm__("_RpcMgmtSetServerStackSize@4");
extern char rpcrt4_export_anchor_256 __asm__("_RpcMgmtStatsVectorFree@4");
extern char rpcrt4_export_anchor_257 __asm__("_RpcMgmtStopServerListening@4");
extern char rpcrt4_export_anchor_258 __asm__("_RpcMgmtWaitServerListen@0");
extern char rpcrt4_export_anchor_259 __asm__("_RpcNetworkInqProtseqsA@4");
extern char rpcrt4_export_anchor_260 __asm__("_RpcNetworkInqProtseqsW@4");
extern char rpcrt4_export_anchor_261 __asm__("_RpcNetworkIsProtseqValidA@4");
extern char rpcrt4_export_anchor_262 __asm__("_RpcNetworkIsProtseqValidW@4");
extern char rpcrt4_export_anchor_263 __asm__("_RpcObjectSetType@8");
extern char rpcrt4_export_anchor_264 __asm__("_RpcProtseqVectorFreeA@4");
extern char rpcrt4_export_anchor_265 __asm__("_RpcProtseqVectorFreeW@4");
extern char rpcrt4_export_anchor_266 __asm__("_RpcRaiseException@4");
extern char rpcrt4_export_anchor_267 __asm__("_RpcRevertToSelf@0");
extern char rpcrt4_export_anchor_268 __asm__("_RpcRevertToSelfEx@4");
extern char rpcrt4_export_anchor_269 __asm__("_RpcServerInqBindings@4");
extern char rpcrt4_export_anchor_270 __asm__("_RpcServerInqCallAttributesA@8");
extern char rpcrt4_export_anchor_271 __asm__("_RpcServerInqCallAttributesW@8");
extern char rpcrt4_export_anchor_272 __asm__("_RpcServerInqDefaultPrincNameA@8");
extern char rpcrt4_export_anchor_273 __asm__("_RpcServerInqDefaultPrincNameW@8");
extern char rpcrt4_export_anchor_274 __asm__("_RpcServerListen@12");
extern char rpcrt4_export_anchor_275 __asm__("_RpcServerRegisterAuthInfoA@16");
extern char rpcrt4_export_anchor_276 __asm__("_RpcServerRegisterAuthInfoW@16");
extern char rpcrt4_export_anchor_277 __asm__("_RpcServerRegisterIf2@28");
extern char rpcrt4_export_anchor_278 __asm__("_RpcServerRegisterIf3@32");
extern char rpcrt4_export_anchor_279 __asm__("_RpcServerRegisterIf@12");
extern char rpcrt4_export_anchor_280 __asm__("_RpcServerRegisterIfEx@24");
extern char rpcrt4_export_anchor_281 __asm__("_RpcServerUnregisterIf@12");
extern char rpcrt4_export_anchor_282 __asm__("_RpcServerUnregisterIfEx@12");
extern char rpcrt4_export_anchor_283 __asm__("_RpcServerUseProtseqA@12");
extern char rpcrt4_export_anchor_284 __asm__("_RpcServerUseProtseqEpA@16");
extern char rpcrt4_export_anchor_285 __asm__("_RpcServerUseProtseqEpExA@20");
extern char rpcrt4_export_anchor_286 __asm__("_RpcServerUseProtseqEpExW@20");
extern char rpcrt4_export_anchor_287 __asm__("_RpcServerUseProtseqEpW@16");
extern char rpcrt4_export_anchor_288 __asm__("_RpcServerUseProtseqW@12");
extern char rpcrt4_export_anchor_289 __asm__("_RpcSmDestroyClientContext@4");
extern char rpcrt4_export_anchor_290 __asm__("_RpcSsDestroyClientContext@4");
extern char rpcrt4_export_anchor_291 __asm__("_RpcSsDontSerializeContext@0");
extern char rpcrt4_export_anchor_292 __asm__("_RpcStringBindingComposeA@24");
extern char rpcrt4_export_anchor_293 __asm__("_RpcStringBindingComposeW@24");
extern char rpcrt4_export_anchor_294 __asm__("_RpcStringBindingParseA@24");
extern char rpcrt4_export_anchor_295 __asm__("_RpcStringBindingParseW@24");
extern char rpcrt4_export_anchor_296 __asm__("_RpcStringFreeA@4");
extern char rpcrt4_export_anchor_297 __asm__("_RpcStringFreeW@4");
extern char rpcrt4_export_anchor_298 __asm__("_TowerConstruct@24");
extern char rpcrt4_export_anchor_299 __asm__("_TowerExplode@24");
extern char rpcrt4_export_anchor_300 __asm__("_UuidCompare@12");
extern char rpcrt4_export_anchor_301 __asm__("_UuidCreate@4");
extern char rpcrt4_export_anchor_302 __asm__("_UuidCreateNil@4");
extern char rpcrt4_export_anchor_303 __asm__("_UuidCreateSequential@4");
extern char rpcrt4_export_anchor_304 __asm__("_UuidEqual@12");
extern char rpcrt4_export_anchor_305 __asm__("_UuidFromStringA@8");
extern char rpcrt4_export_anchor_306 __asm__("_UuidFromStringW@8");
extern char rpcrt4_export_anchor_307 __asm__("_UuidHash@8");
extern char rpcrt4_export_anchor_308 __asm__("_UuidIsNil@8");
extern char rpcrt4_export_anchor_309 __asm__("_UuidToStringA@8");
extern char rpcrt4_export_anchor_310 __asm__("_UuidToStringW@8");
__attribute__((used)) static const void *const rpcrt4_export_anchors[] = {
    &rpcrt4_export_anchor_0,
    &rpcrt4_export_anchor_1,
    &rpcrt4_export_anchor_2,
    &rpcrt4_export_anchor_3,
    &rpcrt4_export_anchor_4,
    &rpcrt4_export_anchor_5,
    &rpcrt4_export_anchor_6,
    &rpcrt4_export_anchor_7,
    &rpcrt4_export_anchor_8,
    &rpcrt4_export_anchor_9,
    &rpcrt4_export_anchor_10,
    &rpcrt4_export_anchor_11,
    &rpcrt4_export_anchor_12,
    &rpcrt4_export_anchor_13,
    &rpcrt4_export_anchor_14,
    &rpcrt4_export_anchor_15,
    &rpcrt4_export_anchor_16,
    &rpcrt4_export_anchor_17,
    &rpcrt4_export_anchor_18,
    &rpcrt4_export_anchor_19,
    &rpcrt4_export_anchor_20,
    &rpcrt4_export_anchor_21,
    &rpcrt4_export_anchor_22,
    &rpcrt4_export_anchor_23,
    &rpcrt4_export_anchor_24,
    &rpcrt4_export_anchor_25,
    &rpcrt4_export_anchor_26,
    &rpcrt4_export_anchor_27,
    &rpcrt4_export_anchor_28,
    &rpcrt4_export_anchor_29,
    &rpcrt4_export_anchor_30,
    &rpcrt4_export_anchor_31,
    &rpcrt4_export_anchor_32,
    &rpcrt4_export_anchor_33,
    &rpcrt4_export_anchor_34,
    &rpcrt4_export_anchor_35,
    &rpcrt4_export_anchor_36,
    &rpcrt4_export_anchor_37,
    &rpcrt4_export_anchor_38,
    &rpcrt4_export_anchor_39,
    &rpcrt4_export_anchor_40,
    &rpcrt4_export_anchor_41,
    &rpcrt4_export_anchor_42,
    &rpcrt4_export_anchor_43,
    &rpcrt4_export_anchor_44,
    &rpcrt4_export_anchor_45,
    &rpcrt4_export_anchor_46,
    &rpcrt4_export_anchor_47,
    &rpcrt4_export_anchor_48,
    &rpcrt4_export_anchor_49,
    &rpcrt4_export_anchor_50,
    &rpcrt4_export_anchor_51,
    &rpcrt4_export_anchor_52,
    &rpcrt4_export_anchor_53,
    &rpcrt4_export_anchor_54,
    &rpcrt4_export_anchor_55,
    &rpcrt4_export_anchor_56,
    &rpcrt4_export_anchor_57,
    &rpcrt4_export_anchor_58,
    &rpcrt4_export_anchor_59,
    &rpcrt4_export_anchor_60,
    &rpcrt4_export_anchor_61,
    &rpcrt4_export_anchor_62,
    &rpcrt4_export_anchor_63,
    &rpcrt4_export_anchor_64,
    &rpcrt4_export_anchor_65,
    &rpcrt4_export_anchor_66,
    &rpcrt4_export_anchor_67,
    &rpcrt4_export_anchor_68,
    &rpcrt4_export_anchor_69,
    &rpcrt4_export_anchor_70,
    &rpcrt4_export_anchor_71,
    &rpcrt4_export_anchor_72,
    &rpcrt4_export_anchor_73,
    &rpcrt4_export_anchor_74,
    &rpcrt4_export_anchor_75,
    &rpcrt4_export_anchor_76,
    &rpcrt4_export_anchor_77,
    &rpcrt4_export_anchor_78,
    &rpcrt4_export_anchor_79,
    &rpcrt4_export_anchor_80,
    &rpcrt4_export_anchor_81,
    &rpcrt4_export_anchor_82,
    &rpcrt4_export_anchor_83,
    &rpcrt4_export_anchor_84,
    &rpcrt4_export_anchor_85,
    &rpcrt4_export_anchor_86,
    &rpcrt4_export_anchor_87,
    &rpcrt4_export_anchor_88,
    &rpcrt4_export_anchor_89,
    &rpcrt4_export_anchor_90,
    &rpcrt4_export_anchor_91,
    &rpcrt4_export_anchor_92,
    &rpcrt4_export_anchor_93,
    &rpcrt4_export_anchor_94,
    &rpcrt4_export_anchor_95,
    &rpcrt4_export_anchor_96,
    &rpcrt4_export_anchor_97,
    &rpcrt4_export_anchor_98,
    &rpcrt4_export_anchor_99,
    &rpcrt4_export_anchor_100,
    &rpcrt4_export_anchor_101,
    &rpcrt4_export_anchor_102,
    &rpcrt4_export_anchor_103,
    &rpcrt4_export_anchor_104,
    &rpcrt4_export_anchor_105,
    &rpcrt4_export_anchor_106,
    &rpcrt4_export_anchor_107,
    &rpcrt4_export_anchor_108,
    &rpcrt4_export_anchor_109,
    &rpcrt4_export_anchor_110,
    &rpcrt4_export_anchor_111,
    &rpcrt4_export_anchor_112,
    &rpcrt4_export_anchor_113,
    &rpcrt4_export_anchor_114,
    &rpcrt4_export_anchor_115,
    &rpcrt4_export_anchor_116,
    &rpcrt4_export_anchor_117,
    &rpcrt4_export_anchor_118,
    &rpcrt4_export_anchor_119,
    &rpcrt4_export_anchor_120,
    &rpcrt4_export_anchor_121,
    &rpcrt4_export_anchor_122,
    &rpcrt4_export_anchor_123,
    &rpcrt4_export_anchor_124,
    &rpcrt4_export_anchor_125,
    &rpcrt4_export_anchor_126,
    &rpcrt4_export_anchor_127,
    &rpcrt4_export_anchor_128,
    &rpcrt4_export_anchor_129,
    &rpcrt4_export_anchor_130,
    &rpcrt4_export_anchor_131,
    &rpcrt4_export_anchor_132,
    &rpcrt4_export_anchor_133,
    &rpcrt4_export_anchor_134,
    &rpcrt4_export_anchor_135,
    &rpcrt4_export_anchor_136,
    &rpcrt4_export_anchor_137,
    &rpcrt4_export_anchor_138,
    &rpcrt4_export_anchor_139,
    &rpcrt4_export_anchor_140,
    &rpcrt4_export_anchor_141,
    &rpcrt4_export_anchor_142,
    &rpcrt4_export_anchor_143,
    &rpcrt4_export_anchor_144,
    &rpcrt4_export_anchor_145,
    &rpcrt4_export_anchor_146,
    &rpcrt4_export_anchor_147,
    &rpcrt4_export_anchor_148,
    &rpcrt4_export_anchor_149,
    &rpcrt4_export_anchor_150,
    &rpcrt4_export_anchor_151,
    &rpcrt4_export_anchor_152,
    &rpcrt4_export_anchor_153,
    &rpcrt4_export_anchor_154,
    &rpcrt4_export_anchor_155,
    &rpcrt4_export_anchor_156,
    &rpcrt4_export_anchor_157,
    &rpcrt4_export_anchor_158,
    &rpcrt4_export_anchor_159,
    &rpcrt4_export_anchor_160,
    &rpcrt4_export_anchor_161,
    &rpcrt4_export_anchor_162,
    &rpcrt4_export_anchor_163,
    &rpcrt4_export_anchor_164,
    &rpcrt4_export_anchor_165,
    &rpcrt4_export_anchor_166,
    &rpcrt4_export_anchor_167,
    &rpcrt4_export_anchor_168,
    &rpcrt4_export_anchor_169,
    &rpcrt4_export_anchor_170,
    &rpcrt4_export_anchor_171,
    &rpcrt4_export_anchor_172,
    &rpcrt4_export_anchor_173,
    &rpcrt4_export_anchor_174,
    &rpcrt4_export_anchor_175,
    &rpcrt4_export_anchor_176,
    &rpcrt4_export_anchor_177,
    &rpcrt4_export_anchor_178,
    &rpcrt4_export_anchor_179,
    &rpcrt4_export_anchor_180,
    &rpcrt4_export_anchor_181,
    &rpcrt4_export_anchor_182,
    &rpcrt4_export_anchor_183,
    &rpcrt4_export_anchor_184,
    &rpcrt4_export_anchor_185,
    &rpcrt4_export_anchor_186,
    &rpcrt4_export_anchor_187,
    &rpcrt4_export_anchor_188,
    &rpcrt4_export_anchor_189,
    &rpcrt4_export_anchor_190,
    &rpcrt4_export_anchor_191,
    &rpcrt4_export_anchor_192,
    &rpcrt4_export_anchor_193,
    &rpcrt4_export_anchor_194,
    &rpcrt4_export_anchor_195,
    &rpcrt4_export_anchor_196,
    &rpcrt4_export_anchor_197,
    &rpcrt4_export_anchor_198,
    &rpcrt4_export_anchor_199,
    &rpcrt4_export_anchor_200,
    &rpcrt4_export_anchor_201,
    &rpcrt4_export_anchor_202,
    &rpcrt4_export_anchor_203,
    &rpcrt4_export_anchor_204,
    &rpcrt4_export_anchor_205,
    &rpcrt4_export_anchor_206,
    &rpcrt4_export_anchor_207,
    &rpcrt4_export_anchor_208,
    &rpcrt4_export_anchor_209,
    &rpcrt4_export_anchor_210,
    &rpcrt4_export_anchor_211,
    &rpcrt4_export_anchor_212,
    &rpcrt4_export_anchor_213,
    &rpcrt4_export_anchor_214,
    &rpcrt4_export_anchor_215,
    &rpcrt4_export_anchor_216,
    &rpcrt4_export_anchor_217,
    &rpcrt4_export_anchor_218,
    &rpcrt4_export_anchor_219,
    &rpcrt4_export_anchor_220,
    &rpcrt4_export_anchor_221,
    &rpcrt4_export_anchor_222,
    &rpcrt4_export_anchor_223,
    &rpcrt4_export_anchor_224,
    &rpcrt4_export_anchor_225,
    &rpcrt4_export_anchor_226,
    &rpcrt4_export_anchor_227,
    &rpcrt4_export_anchor_228,
    &rpcrt4_export_anchor_229,
    &rpcrt4_export_anchor_230,
    &rpcrt4_export_anchor_231,
    &rpcrt4_export_anchor_232,
    &rpcrt4_export_anchor_233,
    &rpcrt4_export_anchor_234,
    &rpcrt4_export_anchor_235,
    &rpcrt4_export_anchor_236,
    &rpcrt4_export_anchor_237,
    &rpcrt4_export_anchor_238,
    &rpcrt4_export_anchor_239,
    &rpcrt4_export_anchor_240,
    &rpcrt4_export_anchor_241,
    &rpcrt4_export_anchor_242,
    &rpcrt4_export_anchor_243,
    &rpcrt4_export_anchor_244,
    &rpcrt4_export_anchor_245,
    &rpcrt4_export_anchor_246,
    &rpcrt4_export_anchor_247,
    &rpcrt4_export_anchor_248,
    &rpcrt4_export_anchor_249,
    &rpcrt4_export_anchor_250,
    &rpcrt4_export_anchor_251,
    &rpcrt4_export_anchor_252,
    &rpcrt4_export_anchor_253,
    &rpcrt4_export_anchor_254,
    &rpcrt4_export_anchor_255,
    &rpcrt4_export_anchor_256,
    &rpcrt4_export_anchor_257,
    &rpcrt4_export_anchor_258,
    &rpcrt4_export_anchor_259,
    &rpcrt4_export_anchor_260,
    &rpcrt4_export_anchor_261,
    &rpcrt4_export_anchor_262,
    &rpcrt4_export_anchor_263,
    &rpcrt4_export_anchor_264,
    &rpcrt4_export_anchor_265,
    &rpcrt4_export_anchor_266,
    &rpcrt4_export_anchor_267,
    &rpcrt4_export_anchor_268,
    &rpcrt4_export_anchor_269,
    &rpcrt4_export_anchor_270,
    &rpcrt4_export_anchor_271,
    &rpcrt4_export_anchor_272,
    &rpcrt4_export_anchor_273,
    &rpcrt4_export_anchor_274,
    &rpcrt4_export_anchor_275,
    &rpcrt4_export_anchor_276,
    &rpcrt4_export_anchor_277,
    &rpcrt4_export_anchor_278,
    &rpcrt4_export_anchor_279,
    &rpcrt4_export_anchor_280,
    &rpcrt4_export_anchor_281,
    &rpcrt4_export_anchor_282,
    &rpcrt4_export_anchor_283,
    &rpcrt4_export_anchor_284,
    &rpcrt4_export_anchor_285,
    &rpcrt4_export_anchor_286,
    &rpcrt4_export_anchor_287,
    &rpcrt4_export_anchor_288,
    &rpcrt4_export_anchor_289,
    &rpcrt4_export_anchor_290,
    &rpcrt4_export_anchor_291,
    &rpcrt4_export_anchor_292,
    &rpcrt4_export_anchor_293,
    &rpcrt4_export_anchor_294,
    &rpcrt4_export_anchor_295,
    &rpcrt4_export_anchor_296,
    &rpcrt4_export_anchor_297,
    &rpcrt4_export_anchor_298,
    &rpcrt4_export_anchor_299,
    &rpcrt4_export_anchor_300,
    &rpcrt4_export_anchor_301,
    &rpcrt4_export_anchor_302,
    &rpcrt4_export_anchor_303,
    &rpcrt4_export_anchor_304,
    &rpcrt4_export_anchor_305,
    &rpcrt4_export_anchor_306,
    &rpcrt4_export_anchor_307,
    &rpcrt4_export_anchor_308,
    &rpcrt4_export_anchor_309,
    &rpcrt4_export_anchor_310,
    0,
};
#elif defined(__x86_64__)
extern char rpcrt4_export_anchor_0 __asm__("CStdStubBuffer_AddRef");
extern char rpcrt4_export_anchor_1 __asm__("CStdStubBuffer_Connect");
extern char rpcrt4_export_anchor_2 __asm__("CStdStubBuffer_CountRefs");
extern char rpcrt4_export_anchor_3 __asm__("CStdStubBuffer_DebugServerQueryInterface");
extern char rpcrt4_export_anchor_4 __asm__("CStdStubBuffer_DebugServerRelease");
extern char rpcrt4_export_anchor_5 __asm__("CStdStubBuffer_Disconnect");
extern char rpcrt4_export_anchor_6 __asm__("CStdStubBuffer_Invoke");
extern char rpcrt4_export_anchor_7 __asm__("CStdStubBuffer_IsIIDSupported");
extern char rpcrt4_export_anchor_8 __asm__("CStdStubBuffer_QueryInterface");
extern char rpcrt4_export_anchor_9 __asm__("CreateProxyFromTypeInfo");
extern char rpcrt4_export_anchor_10 __asm__("CreateStubFromTypeInfo");
extern char rpcrt4_export_anchor_11 __asm__("DceErrorInqTextA");
extern char rpcrt4_export_anchor_12 __asm__("DceErrorInqTextW");
extern char rpcrt4_export_anchor_13 __asm__("DllRegisterServer");
extern char rpcrt4_export_anchor_14 __asm__("IUnknown_AddRef_Proxy");
extern char rpcrt4_export_anchor_15 __asm__("IUnknown_QueryInterface_Proxy");
extern char rpcrt4_export_anchor_16 __asm__("IUnknown_Release_Proxy");
extern char rpcrt4_export_anchor_17 __asm__("I_RpcAllocate");
extern char rpcrt4_export_anchor_18 __asm__("I_RpcAsyncAbortCall");
extern char rpcrt4_export_anchor_19 __asm__("I_RpcAsyncSetHandle");
extern char rpcrt4_export_anchor_20 __asm__("I_RpcBindingInqLocalClientPID");
extern char rpcrt4_export_anchor_21 __asm__("I_RpcBindingInqTransportType");
extern char rpcrt4_export_anchor_22 __asm__("I_RpcBindingSetAsync");
extern char rpcrt4_export_anchor_23 __asm__("I_RpcFree");
extern char rpcrt4_export_anchor_24 __asm__("I_RpcFreeBuffer");
extern char rpcrt4_export_anchor_25 __asm__("I_RpcGetBuffer");
extern char rpcrt4_export_anchor_26 __asm__("I_RpcGetCurrentCallHandle");
extern char rpcrt4_export_anchor_27 __asm__("I_RpcMapWin32Status");
extern char rpcrt4_export_anchor_28 __asm__("I_RpcNegotiateTransferSyntax");
extern char rpcrt4_export_anchor_29 __asm__("I_RpcOpenClientProcess");
extern char rpcrt4_export_anchor_30 __asm__("I_RpcReceive");
extern char rpcrt4_export_anchor_31 __asm__("I_RpcSend");
extern char rpcrt4_export_anchor_32 __asm__("I_RpcSendReceive");
extern char rpcrt4_export_anchor_33 __asm__("I_RpcServerStartListening");
extern char rpcrt4_export_anchor_34 __asm__("I_RpcServerStopListening");
extern char rpcrt4_export_anchor_35 __asm__("I_RpcWindowProc");
extern char rpcrt4_export_anchor_36 __asm__("I_UuidCreate");
extern char rpcrt4_export_anchor_37 __asm__("MesBufferHandleReset");
extern char rpcrt4_export_anchor_38 __asm__("MesDecodeBufferHandleCreate");
extern char rpcrt4_export_anchor_39 __asm__("MesDecodeIncrementalHandleCreate");
extern char rpcrt4_export_anchor_40 __asm__("MesEncodeDynBufferHandleCreate");
extern char rpcrt4_export_anchor_41 __asm__("MesEncodeFixedBufferHandleCreate");
extern char rpcrt4_export_anchor_42 __asm__("MesEncodeIncrementalHandleCreate");
extern char rpcrt4_export_anchor_43 __asm__("MesHandleFree");
extern char rpcrt4_export_anchor_44 __asm__("MesIncrementalHandleReset");
extern char rpcrt4_export_anchor_45 __asm__("NDRCContextBinding");
extern char rpcrt4_export_anchor_46 __asm__("NDRCContextMarshall");
extern char rpcrt4_export_anchor_47 __asm__("NDRCContextUnmarshall");
extern char rpcrt4_export_anchor_48 __asm__("NDRSContextMarshall");
extern char rpcrt4_export_anchor_49 __asm__("NDRSContextMarshall2");
extern char rpcrt4_export_anchor_50 __asm__("NDRSContextMarshallEx");
extern char rpcrt4_export_anchor_51 __asm__("NDRSContextUnmarshall");
extern char rpcrt4_export_anchor_52 __asm__("NDRSContextUnmarshall2");
extern char rpcrt4_export_anchor_53 __asm__("NDRSContextUnmarshallEx");
extern char rpcrt4_export_anchor_54 __asm__("Ndr64AsyncClientCall");
extern char rpcrt4_export_anchor_55 __asm__("NdrAllocate");
extern char rpcrt4_export_anchor_56 __asm__("NdrAsyncClientCall");
extern char rpcrt4_export_anchor_57 __asm__("NdrAsyncServerCall");
extern char rpcrt4_export_anchor_58 __asm__("NdrAsyncStubCall");
extern char rpcrt4_export_anchor_59 __asm__("NdrByteCountPointerBufferSize");
extern char rpcrt4_export_anchor_60 __asm__("NdrByteCountPointerFree");
extern char rpcrt4_export_anchor_61 __asm__("NdrByteCountPointerMarshall");
extern char rpcrt4_export_anchor_62 __asm__("NdrByteCountPointerUnmarshall");
extern char rpcrt4_export_anchor_63 __asm__("NdrCStdStubBuffer2_Release");
extern char rpcrt4_export_anchor_64 __asm__("NdrCStdStubBuffer_Release");
extern char rpcrt4_export_anchor_65 __asm__("NdrClearOutParameters");
extern char rpcrt4_export_anchor_66 __asm__("NdrClientCall2");
extern char rpcrt4_export_anchor_67 __asm__("NdrClientCall3");
extern char rpcrt4_export_anchor_68 __asm__("NdrClientContextMarshall");
extern char rpcrt4_export_anchor_69 __asm__("NdrClientContextUnmarshall");
extern char rpcrt4_export_anchor_70 __asm__("NdrClientInitializeNew");
extern char rpcrt4_export_anchor_71 __asm__("NdrComplexArrayBufferSize");
extern char rpcrt4_export_anchor_72 __asm__("NdrComplexArrayFree");
extern char rpcrt4_export_anchor_73 __asm__("NdrComplexArrayMarshall");
extern char rpcrt4_export_anchor_74 __asm__("NdrComplexArrayMemorySize");
extern char rpcrt4_export_anchor_75 __asm__("NdrComplexArrayUnmarshall");
extern char rpcrt4_export_anchor_76 __asm__("NdrComplexStructBufferSize");
extern char rpcrt4_export_anchor_77 __asm__("NdrComplexStructFree");
extern char rpcrt4_export_anchor_78 __asm__("NdrComplexStructMarshall");
extern char rpcrt4_export_anchor_79 __asm__("NdrComplexStructMemorySize");
extern char rpcrt4_export_anchor_80 __asm__("NdrComplexStructUnmarshall");
extern char rpcrt4_export_anchor_81 __asm__("NdrConformantArrayBufferSize");
extern char rpcrt4_export_anchor_82 __asm__("NdrConformantArrayFree");
extern char rpcrt4_export_anchor_83 __asm__("NdrConformantArrayMarshall");
extern char rpcrt4_export_anchor_84 __asm__("NdrConformantArrayMemorySize");
extern char rpcrt4_export_anchor_85 __asm__("NdrConformantArrayUnmarshall");
extern char rpcrt4_export_anchor_86 __asm__("NdrConformantStringBufferSize");
extern char rpcrt4_export_anchor_87 __asm__("NdrConformantStringMarshall");
extern char rpcrt4_export_anchor_88 __asm__("NdrConformantStringMemorySize");
extern char rpcrt4_export_anchor_89 __asm__("NdrConformantStringUnmarshall");
extern char rpcrt4_export_anchor_90 __asm__("NdrConformantStructBufferSize");
extern char rpcrt4_export_anchor_91 __asm__("NdrConformantStructFree");
extern char rpcrt4_export_anchor_92 __asm__("NdrConformantStructMarshall");
extern char rpcrt4_export_anchor_93 __asm__("NdrConformantStructMemorySize");
extern char rpcrt4_export_anchor_94 __asm__("NdrConformantStructUnmarshall");
extern char rpcrt4_export_anchor_95 __asm__("NdrConformantVaryingArrayBufferSize");
extern char rpcrt4_export_anchor_96 __asm__("NdrConformantVaryingArrayFree");
extern char rpcrt4_export_anchor_97 __asm__("NdrConformantVaryingArrayMarshall");
extern char rpcrt4_export_anchor_98 __asm__("NdrConformantVaryingArrayMemorySize");
extern char rpcrt4_export_anchor_99 __asm__("NdrConformantVaryingArrayUnmarshall");
extern char rpcrt4_export_anchor_100 __asm__("NdrConformantVaryingStructBufferSize");
extern char rpcrt4_export_anchor_101 __asm__("NdrConformantVaryingStructFree");
extern char rpcrt4_export_anchor_102 __asm__("NdrConformantVaryingStructMarshall");
extern char rpcrt4_export_anchor_103 __asm__("NdrConformantVaryingStructMemorySize");
extern char rpcrt4_export_anchor_104 __asm__("NdrConformantVaryingStructUnmarshall");
extern char rpcrt4_export_anchor_105 __asm__("NdrContextHandleInitialize");
extern char rpcrt4_export_anchor_106 __asm__("NdrContextHandleSize");
extern char rpcrt4_export_anchor_107 __asm__("NdrConvert");
extern char rpcrt4_export_anchor_108 __asm__("NdrConvert2");
extern char rpcrt4_export_anchor_109 __asm__("NdrCorrelationFree");
extern char rpcrt4_export_anchor_110 __asm__("NdrCorrelationInitialize");
extern char rpcrt4_export_anchor_111 __asm__("NdrCorrelationPass");
extern char rpcrt4_export_anchor_112 __asm__("NdrDllCanUnloadNow");
extern char rpcrt4_export_anchor_113 __asm__("NdrDllGetClassObject");
extern char rpcrt4_export_anchor_114 __asm__("NdrDllRegisterProxy");
extern char rpcrt4_export_anchor_115 __asm__("NdrDllUnregisterProxy");
extern char rpcrt4_export_anchor_116 __asm__("NdrEncapsulatedUnionBufferSize");
extern char rpcrt4_export_anchor_117 __asm__("NdrEncapsulatedUnionFree");
extern char rpcrt4_export_anchor_118 __asm__("NdrEncapsulatedUnionMarshall");
extern char rpcrt4_export_anchor_119 __asm__("NdrEncapsulatedUnionMemorySize");
extern char rpcrt4_export_anchor_120 __asm__("NdrEncapsulatedUnionUnmarshall");
extern char rpcrt4_export_anchor_121 __asm__("NdrFixedArrayBufferSize");
extern char rpcrt4_export_anchor_122 __asm__("NdrFixedArrayFree");
extern char rpcrt4_export_anchor_123 __asm__("NdrFixedArrayMarshall");
extern char rpcrt4_export_anchor_124 __asm__("NdrFixedArrayMemorySize");
extern char rpcrt4_export_anchor_125 __asm__("NdrFixedArrayUnmarshall");
extern char rpcrt4_export_anchor_126 __asm__("NdrFreeBuffer");
extern char rpcrt4_export_anchor_127 __asm__("NdrFullPointerFree");
extern char rpcrt4_export_anchor_128 __asm__("NdrFullPointerInsertRefId");
extern char rpcrt4_export_anchor_129 __asm__("NdrFullPointerQueryPointer");
extern char rpcrt4_export_anchor_130 __asm__("NdrFullPointerQueryRefId");
extern char rpcrt4_export_anchor_131 __asm__("NdrFullPointerXlatFree");
extern char rpcrt4_export_anchor_132 __asm__("NdrFullPointerXlatInit");
extern char rpcrt4_export_anchor_133 __asm__("NdrGetBuffer");
extern char rpcrt4_export_anchor_134 __asm__("NdrGetUserMarshalInfo");
extern char rpcrt4_export_anchor_135 __asm__("NdrInterfacePointerBufferSize");
extern char rpcrt4_export_anchor_136 __asm__("NdrInterfacePointerFree");
extern char rpcrt4_export_anchor_137 __asm__("NdrInterfacePointerMarshall");
extern char rpcrt4_export_anchor_138 __asm__("NdrInterfacePointerMemorySize");
extern char rpcrt4_export_anchor_139 __asm__("NdrInterfacePointerUnmarshall");
extern char rpcrt4_export_anchor_140 __asm__("NdrMapCommAndFaultStatus");
extern char rpcrt4_export_anchor_141 __asm__("NdrMesProcEncodeDecode");
extern char rpcrt4_export_anchor_142 __asm__("NdrMesTypeDecode2");
extern char rpcrt4_export_anchor_143 __asm__("NdrMesTypeEncode2");
extern char rpcrt4_export_anchor_144 __asm__("NdrMesTypeFree2");
extern char rpcrt4_export_anchor_145 __asm__("NdrNonConformantStringBufferSize");
extern char rpcrt4_export_anchor_146 __asm__("NdrNonConformantStringMarshall");
extern char rpcrt4_export_anchor_147 __asm__("NdrNonConformantStringMemorySize");
extern char rpcrt4_export_anchor_148 __asm__("NdrNonConformantStringUnmarshall");
extern char rpcrt4_export_anchor_149 __asm__("NdrNonEncapsulatedUnionBufferSize");
extern char rpcrt4_export_anchor_150 __asm__("NdrNonEncapsulatedUnionFree");
extern char rpcrt4_export_anchor_151 __asm__("NdrNonEncapsulatedUnionMarshall");
extern char rpcrt4_export_anchor_152 __asm__("NdrNonEncapsulatedUnionMemorySize");
extern char rpcrt4_export_anchor_153 __asm__("NdrNonEncapsulatedUnionUnmarshall");
extern char rpcrt4_export_anchor_154 __asm__("NdrOleAllocate");
extern char rpcrt4_export_anchor_155 __asm__("NdrOleFree");
extern char rpcrt4_export_anchor_156 __asm__("NdrPointerBufferSize");
extern char rpcrt4_export_anchor_157 __asm__("NdrPointerFree");
extern char rpcrt4_export_anchor_158 __asm__("NdrPointerMarshall");
extern char rpcrt4_export_anchor_159 __asm__("NdrPointerMemorySize");
extern char rpcrt4_export_anchor_160 __asm__("NdrPointerUnmarshall");
extern char rpcrt4_export_anchor_161 __asm__("NdrProxyErrorHandler");
extern char rpcrt4_export_anchor_162 __asm__("NdrProxyFreeBuffer");
extern char rpcrt4_export_anchor_163 __asm__("NdrProxyGetBuffer");
extern char rpcrt4_export_anchor_164 __asm__("NdrProxyInitialize");
extern char rpcrt4_export_anchor_165 __asm__("NdrProxySendReceive");
extern char rpcrt4_export_anchor_166 __asm__("NdrRangeUnmarshall");
extern char rpcrt4_export_anchor_167 __asm__("NdrRpcSmSetClientToOsf");
extern char rpcrt4_export_anchor_168 __asm__("NdrSendReceive");
extern char rpcrt4_export_anchor_169 __asm__("NdrServerCall");
extern char rpcrt4_export_anchor_170 __asm__("NdrServerCall2");
extern char rpcrt4_export_anchor_171 __asm__("NdrServerCallAll");
extern char rpcrt4_export_anchor_172 __asm__("NdrServerContextMarshall");
extern char rpcrt4_export_anchor_173 __asm__("NdrServerContextNewMarshall");
extern char rpcrt4_export_anchor_174 __asm__("NdrServerContextNewUnmarshall");
extern char rpcrt4_export_anchor_175 __asm__("NdrServerContextUnmarshall");
extern char rpcrt4_export_anchor_176 __asm__("NdrServerInitializeNew");
extern char rpcrt4_export_anchor_177 __asm__("NdrSimpleStructBufferSize");
extern char rpcrt4_export_anchor_178 __asm__("NdrSimpleStructFree");
extern char rpcrt4_export_anchor_179 __asm__("NdrSimpleStructMarshall");
extern char rpcrt4_export_anchor_180 __asm__("NdrSimpleStructMemorySize");
extern char rpcrt4_export_anchor_181 __asm__("NdrSimpleStructUnmarshall");
extern char rpcrt4_export_anchor_182 __asm__("NdrSimpleTypeMarshall");
extern char rpcrt4_export_anchor_183 __asm__("NdrSimpleTypeUnmarshall");
extern char rpcrt4_export_anchor_184 __asm__("NdrStubCall");
extern char rpcrt4_export_anchor_185 __asm__("NdrStubCall2");
extern char rpcrt4_export_anchor_186 __asm__("NdrStubForwardingFunction");
extern char rpcrt4_export_anchor_187 __asm__("NdrStubGetBuffer");
extern char rpcrt4_export_anchor_188 __asm__("NdrStubInitialize");
extern char rpcrt4_export_anchor_189 __asm__("NdrUserMarshalBufferSize");
extern char rpcrt4_export_anchor_190 __asm__("NdrUserMarshalFree");
extern char rpcrt4_export_anchor_191 __asm__("NdrUserMarshalMarshall");
extern char rpcrt4_export_anchor_192 __asm__("NdrUserMarshalMemorySize");
extern char rpcrt4_export_anchor_193 __asm__("NdrUserMarshalUnmarshall");
extern char rpcrt4_export_anchor_194 __asm__("NdrVaryingArrayBufferSize");
extern char rpcrt4_export_anchor_195 __asm__("NdrVaryingArrayFree");
extern char rpcrt4_export_anchor_196 __asm__("NdrVaryingArrayMarshall");
extern char rpcrt4_export_anchor_197 __asm__("NdrVaryingArrayMemorySize");
extern char rpcrt4_export_anchor_198 __asm__("NdrVaryingArrayUnmarshall");
extern char rpcrt4_export_anchor_199 __asm__("NdrXmitOrRepAsBufferSize");
extern char rpcrt4_export_anchor_200 __asm__("NdrXmitOrRepAsFree");
extern char rpcrt4_export_anchor_201 __asm__("NdrXmitOrRepAsMarshall");
extern char rpcrt4_export_anchor_202 __asm__("NdrXmitOrRepAsMemorySize");
extern char rpcrt4_export_anchor_203 __asm__("NdrXmitOrRepAsUnmarshall");
extern char rpcrt4_export_anchor_204 __asm__("RpcAsyncAbortCall");
extern char rpcrt4_export_anchor_205 __asm__("RpcAsyncCancelCall");
extern char rpcrt4_export_anchor_206 __asm__("RpcAsyncCompleteCall");
extern char rpcrt4_export_anchor_207 __asm__("RpcAsyncGetCallStatus");
extern char rpcrt4_export_anchor_208 __asm__("RpcAsyncInitializeHandle");
extern char rpcrt4_export_anchor_209 __asm__("RpcBindingCopy");
extern char rpcrt4_export_anchor_210 __asm__("RpcBindingFree");
extern char rpcrt4_export_anchor_211 __asm__("RpcBindingFromStringBindingA");
extern char rpcrt4_export_anchor_212 __asm__("RpcBindingFromStringBindingW");
extern char rpcrt4_export_anchor_213 __asm__("RpcBindingInqAuthClientA");
extern char rpcrt4_export_anchor_214 __asm__("RpcBindingInqAuthClientExA");
extern char rpcrt4_export_anchor_215 __asm__("RpcBindingInqAuthClientExW");
extern char rpcrt4_export_anchor_216 __asm__("RpcBindingInqAuthClientW");
extern char rpcrt4_export_anchor_217 __asm__("RpcBindingInqAuthInfoA");
extern char rpcrt4_export_anchor_218 __asm__("RpcBindingInqAuthInfoExA");
extern char rpcrt4_export_anchor_219 __asm__("RpcBindingInqAuthInfoExW");
extern char rpcrt4_export_anchor_220 __asm__("RpcBindingInqAuthInfoW");
extern char rpcrt4_export_anchor_221 __asm__("RpcBindingInqObject");
extern char rpcrt4_export_anchor_222 __asm__("RpcBindingReset");
extern char rpcrt4_export_anchor_223 __asm__("RpcBindingServerFromClient");
extern char rpcrt4_export_anchor_224 __asm__("RpcBindingSetAuthInfoA");
extern char rpcrt4_export_anchor_225 __asm__("RpcBindingSetAuthInfoExA");
extern char rpcrt4_export_anchor_226 __asm__("RpcBindingSetAuthInfoExW");
extern char rpcrt4_export_anchor_227 __asm__("RpcBindingSetAuthInfoW");
extern char rpcrt4_export_anchor_228 __asm__("RpcBindingSetObject");
extern char rpcrt4_export_anchor_229 __asm__("RpcBindingSetOption");
extern char rpcrt4_export_anchor_230 __asm__("RpcBindingToStringBindingA");
extern char rpcrt4_export_anchor_231 __asm__("RpcBindingToStringBindingW");
extern char rpcrt4_export_anchor_232 __asm__("RpcBindingVectorFree");
extern char rpcrt4_export_anchor_233 __asm__("RpcCancelThread");
extern char rpcrt4_export_anchor_234 __asm__("RpcCancelThreadEx");
extern char rpcrt4_export_anchor_235 __asm__("RpcEpRegisterA");
extern char rpcrt4_export_anchor_236 __asm__("RpcEpRegisterNoReplaceA");
extern char rpcrt4_export_anchor_237 __asm__("RpcEpRegisterNoReplaceW");
extern char rpcrt4_export_anchor_238 __asm__("RpcEpRegisterW");
extern char rpcrt4_export_anchor_239 __asm__("RpcEpResolveBinding");
extern char rpcrt4_export_anchor_240 __asm__("RpcEpUnregister");
extern char rpcrt4_export_anchor_241 __asm__("RpcErrorEndEnumeration");
extern char rpcrt4_export_anchor_242 __asm__("RpcErrorGetNextRecord");
extern char rpcrt4_export_anchor_243 __asm__("RpcErrorLoadErrorInfo");
extern char rpcrt4_export_anchor_244 __asm__("RpcErrorSaveErrorInfo");
extern char rpcrt4_export_anchor_245 __asm__("RpcErrorStartEnumeration");
extern char rpcrt4_export_anchor_246 __asm__("RpcExceptionFilter");
extern char rpcrt4_export_anchor_247 __asm__("RpcGetAuthorizationContextForClient");
extern char rpcrt4_export_anchor_248 __asm__("RpcIfInqId");
extern char rpcrt4_export_anchor_249 __asm__("RpcImpersonateClient");
extern char rpcrt4_export_anchor_250 __asm__("RpcMgmtEnableIdleCleanup");
extern char rpcrt4_export_anchor_251 __asm__("RpcMgmtEpEltInqBegin");
extern char rpcrt4_export_anchor_252 __asm__("RpcMgmtInqIfIds");
extern char rpcrt4_export_anchor_253 __asm__("RpcMgmtInqStats");
extern char rpcrt4_export_anchor_254 __asm__("RpcMgmtIsServerListening");
extern char rpcrt4_export_anchor_255 __asm__("RpcMgmtSetAuthorizationFn");
extern char rpcrt4_export_anchor_256 __asm__("RpcMgmtSetCancelTimeout");
extern char rpcrt4_export_anchor_257 __asm__("RpcMgmtSetComTimeout");
extern char rpcrt4_export_anchor_258 __asm__("RpcMgmtSetServerStackSize");
extern char rpcrt4_export_anchor_259 __asm__("RpcMgmtStatsVectorFree");
extern char rpcrt4_export_anchor_260 __asm__("RpcMgmtStopServerListening");
extern char rpcrt4_export_anchor_261 __asm__("RpcMgmtWaitServerListen");
extern char rpcrt4_export_anchor_262 __asm__("RpcNetworkInqProtseqsA");
extern char rpcrt4_export_anchor_263 __asm__("RpcNetworkInqProtseqsW");
extern char rpcrt4_export_anchor_264 __asm__("RpcNetworkIsProtseqValidA");
extern char rpcrt4_export_anchor_265 __asm__("RpcNetworkIsProtseqValidW");
extern char rpcrt4_export_anchor_266 __asm__("RpcObjectSetType");
extern char rpcrt4_export_anchor_267 __asm__("RpcProtseqVectorFreeA");
extern char rpcrt4_export_anchor_268 __asm__("RpcProtseqVectorFreeW");
extern char rpcrt4_export_anchor_269 __asm__("RpcRaiseException");
extern char rpcrt4_export_anchor_270 __asm__("RpcRevertToSelf");
extern char rpcrt4_export_anchor_271 __asm__("RpcRevertToSelfEx");
extern char rpcrt4_export_anchor_272 __asm__("RpcServerInqBindings");
extern char rpcrt4_export_anchor_273 __asm__("RpcServerInqCallAttributesA");
extern char rpcrt4_export_anchor_274 __asm__("RpcServerInqCallAttributesW");
extern char rpcrt4_export_anchor_275 __asm__("RpcServerInqDefaultPrincNameA");
extern char rpcrt4_export_anchor_276 __asm__("RpcServerInqDefaultPrincNameW");
extern char rpcrt4_export_anchor_277 __asm__("RpcServerListen");
extern char rpcrt4_export_anchor_278 __asm__("RpcServerRegisterAuthInfoA");
extern char rpcrt4_export_anchor_279 __asm__("RpcServerRegisterAuthInfoW");
extern char rpcrt4_export_anchor_280 __asm__("RpcServerRegisterIf");
extern char rpcrt4_export_anchor_281 __asm__("RpcServerRegisterIf2");
extern char rpcrt4_export_anchor_282 __asm__("RpcServerRegisterIf3");
extern char rpcrt4_export_anchor_283 __asm__("RpcServerRegisterIfEx");
extern char rpcrt4_export_anchor_284 __asm__("RpcServerUnregisterIf");
extern char rpcrt4_export_anchor_285 __asm__("RpcServerUnregisterIfEx");
extern char rpcrt4_export_anchor_286 __asm__("RpcServerUseProtseqA");
extern char rpcrt4_export_anchor_287 __asm__("RpcServerUseProtseqEpA");
extern char rpcrt4_export_anchor_288 __asm__("RpcServerUseProtseqEpExA");
extern char rpcrt4_export_anchor_289 __asm__("RpcServerUseProtseqEpExW");
extern char rpcrt4_export_anchor_290 __asm__("RpcServerUseProtseqEpW");
extern char rpcrt4_export_anchor_291 __asm__("RpcServerUseProtseqW");
extern char rpcrt4_export_anchor_292 __asm__("RpcSmDestroyClientContext");
extern char rpcrt4_export_anchor_293 __asm__("RpcSsDestroyClientContext");
extern char rpcrt4_export_anchor_294 __asm__("RpcSsDontSerializeContext");
extern char rpcrt4_export_anchor_295 __asm__("RpcStringBindingComposeA");
extern char rpcrt4_export_anchor_296 __asm__("RpcStringBindingComposeW");
extern char rpcrt4_export_anchor_297 __asm__("RpcStringBindingParseA");
extern char rpcrt4_export_anchor_298 __asm__("RpcStringBindingParseW");
extern char rpcrt4_export_anchor_299 __asm__("RpcStringFreeA");
extern char rpcrt4_export_anchor_300 __asm__("RpcStringFreeW");
extern char rpcrt4_export_anchor_301 __asm__("TowerConstruct");
extern char rpcrt4_export_anchor_302 __asm__("TowerExplode");
extern char rpcrt4_export_anchor_303 __asm__("UuidCompare");
extern char rpcrt4_export_anchor_304 __asm__("UuidCreate");
extern char rpcrt4_export_anchor_305 __asm__("UuidCreateNil");
extern char rpcrt4_export_anchor_306 __asm__("UuidCreateSequential");
extern char rpcrt4_export_anchor_307 __asm__("UuidEqual");
extern char rpcrt4_export_anchor_308 __asm__("UuidFromStringA");
extern char rpcrt4_export_anchor_309 __asm__("UuidFromStringW");
extern char rpcrt4_export_anchor_310 __asm__("UuidHash");
extern char rpcrt4_export_anchor_311 __asm__("UuidIsNil");
extern char rpcrt4_export_anchor_312 __asm__("UuidToStringA");
extern char rpcrt4_export_anchor_313 __asm__("UuidToStringW");
__attribute__((used)) static const void *const rpcrt4_export_anchors[] = {
    &rpcrt4_export_anchor_0,
    &rpcrt4_export_anchor_1,
    &rpcrt4_export_anchor_2,
    &rpcrt4_export_anchor_3,
    &rpcrt4_export_anchor_4,
    &rpcrt4_export_anchor_5,
    &rpcrt4_export_anchor_6,
    &rpcrt4_export_anchor_7,
    &rpcrt4_export_anchor_8,
    &rpcrt4_export_anchor_9,
    &rpcrt4_export_anchor_10,
    &rpcrt4_export_anchor_11,
    &rpcrt4_export_anchor_12,
    &rpcrt4_export_anchor_13,
    &rpcrt4_export_anchor_14,
    &rpcrt4_export_anchor_15,
    &rpcrt4_export_anchor_16,
    &rpcrt4_export_anchor_17,
    &rpcrt4_export_anchor_18,
    &rpcrt4_export_anchor_19,
    &rpcrt4_export_anchor_20,
    &rpcrt4_export_anchor_21,
    &rpcrt4_export_anchor_22,
    &rpcrt4_export_anchor_23,
    &rpcrt4_export_anchor_24,
    &rpcrt4_export_anchor_25,
    &rpcrt4_export_anchor_26,
    &rpcrt4_export_anchor_27,
    &rpcrt4_export_anchor_28,
    &rpcrt4_export_anchor_29,
    &rpcrt4_export_anchor_30,
    &rpcrt4_export_anchor_31,
    &rpcrt4_export_anchor_32,
    &rpcrt4_export_anchor_33,
    &rpcrt4_export_anchor_34,
    &rpcrt4_export_anchor_35,
    &rpcrt4_export_anchor_36,
    &rpcrt4_export_anchor_37,
    &rpcrt4_export_anchor_38,
    &rpcrt4_export_anchor_39,
    &rpcrt4_export_anchor_40,
    &rpcrt4_export_anchor_41,
    &rpcrt4_export_anchor_42,
    &rpcrt4_export_anchor_43,
    &rpcrt4_export_anchor_44,
    &rpcrt4_export_anchor_45,
    &rpcrt4_export_anchor_46,
    &rpcrt4_export_anchor_47,
    &rpcrt4_export_anchor_48,
    &rpcrt4_export_anchor_49,
    &rpcrt4_export_anchor_50,
    &rpcrt4_export_anchor_51,
    &rpcrt4_export_anchor_52,
    &rpcrt4_export_anchor_53,
    &rpcrt4_export_anchor_54,
    &rpcrt4_export_anchor_55,
    &rpcrt4_export_anchor_56,
    &rpcrt4_export_anchor_57,
    &rpcrt4_export_anchor_58,
    &rpcrt4_export_anchor_59,
    &rpcrt4_export_anchor_60,
    &rpcrt4_export_anchor_61,
    &rpcrt4_export_anchor_62,
    &rpcrt4_export_anchor_63,
    &rpcrt4_export_anchor_64,
    &rpcrt4_export_anchor_65,
    &rpcrt4_export_anchor_66,
    &rpcrt4_export_anchor_67,
    &rpcrt4_export_anchor_68,
    &rpcrt4_export_anchor_69,
    &rpcrt4_export_anchor_70,
    &rpcrt4_export_anchor_71,
    &rpcrt4_export_anchor_72,
    &rpcrt4_export_anchor_73,
    &rpcrt4_export_anchor_74,
    &rpcrt4_export_anchor_75,
    &rpcrt4_export_anchor_76,
    &rpcrt4_export_anchor_77,
    &rpcrt4_export_anchor_78,
    &rpcrt4_export_anchor_79,
    &rpcrt4_export_anchor_80,
    &rpcrt4_export_anchor_81,
    &rpcrt4_export_anchor_82,
    &rpcrt4_export_anchor_83,
    &rpcrt4_export_anchor_84,
    &rpcrt4_export_anchor_85,
    &rpcrt4_export_anchor_86,
    &rpcrt4_export_anchor_87,
    &rpcrt4_export_anchor_88,
    &rpcrt4_export_anchor_89,
    &rpcrt4_export_anchor_90,
    &rpcrt4_export_anchor_91,
    &rpcrt4_export_anchor_92,
    &rpcrt4_export_anchor_93,
    &rpcrt4_export_anchor_94,
    &rpcrt4_export_anchor_95,
    &rpcrt4_export_anchor_96,
    &rpcrt4_export_anchor_97,
    &rpcrt4_export_anchor_98,
    &rpcrt4_export_anchor_99,
    &rpcrt4_export_anchor_100,
    &rpcrt4_export_anchor_101,
    &rpcrt4_export_anchor_102,
    &rpcrt4_export_anchor_103,
    &rpcrt4_export_anchor_104,
    &rpcrt4_export_anchor_105,
    &rpcrt4_export_anchor_106,
    &rpcrt4_export_anchor_107,
    &rpcrt4_export_anchor_108,
    &rpcrt4_export_anchor_109,
    &rpcrt4_export_anchor_110,
    &rpcrt4_export_anchor_111,
    &rpcrt4_export_anchor_112,
    &rpcrt4_export_anchor_113,
    &rpcrt4_export_anchor_114,
    &rpcrt4_export_anchor_115,
    &rpcrt4_export_anchor_116,
    &rpcrt4_export_anchor_117,
    &rpcrt4_export_anchor_118,
    &rpcrt4_export_anchor_119,
    &rpcrt4_export_anchor_120,
    &rpcrt4_export_anchor_121,
    &rpcrt4_export_anchor_122,
    &rpcrt4_export_anchor_123,
    &rpcrt4_export_anchor_124,
    &rpcrt4_export_anchor_125,
    &rpcrt4_export_anchor_126,
    &rpcrt4_export_anchor_127,
    &rpcrt4_export_anchor_128,
    &rpcrt4_export_anchor_129,
    &rpcrt4_export_anchor_130,
    &rpcrt4_export_anchor_131,
    &rpcrt4_export_anchor_132,
    &rpcrt4_export_anchor_133,
    &rpcrt4_export_anchor_134,
    &rpcrt4_export_anchor_135,
    &rpcrt4_export_anchor_136,
    &rpcrt4_export_anchor_137,
    &rpcrt4_export_anchor_138,
    &rpcrt4_export_anchor_139,
    &rpcrt4_export_anchor_140,
    &rpcrt4_export_anchor_141,
    &rpcrt4_export_anchor_142,
    &rpcrt4_export_anchor_143,
    &rpcrt4_export_anchor_144,
    &rpcrt4_export_anchor_145,
    &rpcrt4_export_anchor_146,
    &rpcrt4_export_anchor_147,
    &rpcrt4_export_anchor_148,
    &rpcrt4_export_anchor_149,
    &rpcrt4_export_anchor_150,
    &rpcrt4_export_anchor_151,
    &rpcrt4_export_anchor_152,
    &rpcrt4_export_anchor_153,
    &rpcrt4_export_anchor_154,
    &rpcrt4_export_anchor_155,
    &rpcrt4_export_anchor_156,
    &rpcrt4_export_anchor_157,
    &rpcrt4_export_anchor_158,
    &rpcrt4_export_anchor_159,
    &rpcrt4_export_anchor_160,
    &rpcrt4_export_anchor_161,
    &rpcrt4_export_anchor_162,
    &rpcrt4_export_anchor_163,
    &rpcrt4_export_anchor_164,
    &rpcrt4_export_anchor_165,
    &rpcrt4_export_anchor_166,
    &rpcrt4_export_anchor_167,
    &rpcrt4_export_anchor_168,
    &rpcrt4_export_anchor_169,
    &rpcrt4_export_anchor_170,
    &rpcrt4_export_anchor_171,
    &rpcrt4_export_anchor_172,
    &rpcrt4_export_anchor_173,
    &rpcrt4_export_anchor_174,
    &rpcrt4_export_anchor_175,
    &rpcrt4_export_anchor_176,
    &rpcrt4_export_anchor_177,
    &rpcrt4_export_anchor_178,
    &rpcrt4_export_anchor_179,
    &rpcrt4_export_anchor_180,
    &rpcrt4_export_anchor_181,
    &rpcrt4_export_anchor_182,
    &rpcrt4_export_anchor_183,
    &rpcrt4_export_anchor_184,
    &rpcrt4_export_anchor_185,
    &rpcrt4_export_anchor_186,
    &rpcrt4_export_anchor_187,
    &rpcrt4_export_anchor_188,
    &rpcrt4_export_anchor_189,
    &rpcrt4_export_anchor_190,
    &rpcrt4_export_anchor_191,
    &rpcrt4_export_anchor_192,
    &rpcrt4_export_anchor_193,
    &rpcrt4_export_anchor_194,
    &rpcrt4_export_anchor_195,
    &rpcrt4_export_anchor_196,
    &rpcrt4_export_anchor_197,
    &rpcrt4_export_anchor_198,
    &rpcrt4_export_anchor_199,
    &rpcrt4_export_anchor_200,
    &rpcrt4_export_anchor_201,
    &rpcrt4_export_anchor_202,
    &rpcrt4_export_anchor_203,
    &rpcrt4_export_anchor_204,
    &rpcrt4_export_anchor_205,
    &rpcrt4_export_anchor_206,
    &rpcrt4_export_anchor_207,
    &rpcrt4_export_anchor_208,
    &rpcrt4_export_anchor_209,
    &rpcrt4_export_anchor_210,
    &rpcrt4_export_anchor_211,
    &rpcrt4_export_anchor_212,
    &rpcrt4_export_anchor_213,
    &rpcrt4_export_anchor_214,
    &rpcrt4_export_anchor_215,
    &rpcrt4_export_anchor_216,
    &rpcrt4_export_anchor_217,
    &rpcrt4_export_anchor_218,
    &rpcrt4_export_anchor_219,
    &rpcrt4_export_anchor_220,
    &rpcrt4_export_anchor_221,
    &rpcrt4_export_anchor_222,
    &rpcrt4_export_anchor_223,
    &rpcrt4_export_anchor_224,
    &rpcrt4_export_anchor_225,
    &rpcrt4_export_anchor_226,
    &rpcrt4_export_anchor_227,
    &rpcrt4_export_anchor_228,
    &rpcrt4_export_anchor_229,
    &rpcrt4_export_anchor_230,
    &rpcrt4_export_anchor_231,
    &rpcrt4_export_anchor_232,
    &rpcrt4_export_anchor_233,
    &rpcrt4_export_anchor_234,
    &rpcrt4_export_anchor_235,
    &rpcrt4_export_anchor_236,
    &rpcrt4_export_anchor_237,
    &rpcrt4_export_anchor_238,
    &rpcrt4_export_anchor_239,
    &rpcrt4_export_anchor_240,
    &rpcrt4_export_anchor_241,
    &rpcrt4_export_anchor_242,
    &rpcrt4_export_anchor_243,
    &rpcrt4_export_anchor_244,
    &rpcrt4_export_anchor_245,
    &rpcrt4_export_anchor_246,
    &rpcrt4_export_anchor_247,
    &rpcrt4_export_anchor_248,
    &rpcrt4_export_anchor_249,
    &rpcrt4_export_anchor_250,
    &rpcrt4_export_anchor_251,
    &rpcrt4_export_anchor_252,
    &rpcrt4_export_anchor_253,
    &rpcrt4_export_anchor_254,
    &rpcrt4_export_anchor_255,
    &rpcrt4_export_anchor_256,
    &rpcrt4_export_anchor_257,
    &rpcrt4_export_anchor_258,
    &rpcrt4_export_anchor_259,
    &rpcrt4_export_anchor_260,
    &rpcrt4_export_anchor_261,
    &rpcrt4_export_anchor_262,
    &rpcrt4_export_anchor_263,
    &rpcrt4_export_anchor_264,
    &rpcrt4_export_anchor_265,
    &rpcrt4_export_anchor_266,
    &rpcrt4_export_anchor_267,
    &rpcrt4_export_anchor_268,
    &rpcrt4_export_anchor_269,
    &rpcrt4_export_anchor_270,
    &rpcrt4_export_anchor_271,
    &rpcrt4_export_anchor_272,
    &rpcrt4_export_anchor_273,
    &rpcrt4_export_anchor_274,
    &rpcrt4_export_anchor_275,
    &rpcrt4_export_anchor_276,
    &rpcrt4_export_anchor_277,
    &rpcrt4_export_anchor_278,
    &rpcrt4_export_anchor_279,
    &rpcrt4_export_anchor_280,
    &rpcrt4_export_anchor_281,
    &rpcrt4_export_anchor_282,
    &rpcrt4_export_anchor_283,
    &rpcrt4_export_anchor_284,
    &rpcrt4_export_anchor_285,
    &rpcrt4_export_anchor_286,
    &rpcrt4_export_anchor_287,
    &rpcrt4_export_anchor_288,
    &rpcrt4_export_anchor_289,
    &rpcrt4_export_anchor_290,
    &rpcrt4_export_anchor_291,
    &rpcrt4_export_anchor_292,
    &rpcrt4_export_anchor_293,
    &rpcrt4_export_anchor_294,
    &rpcrt4_export_anchor_295,
    &rpcrt4_export_anchor_296,
    &rpcrt4_export_anchor_297,
    &rpcrt4_export_anchor_298,
    &rpcrt4_export_anchor_299,
    &rpcrt4_export_anchor_300,
    &rpcrt4_export_anchor_301,
    &rpcrt4_export_anchor_302,
    &rpcrt4_export_anchor_303,
    &rpcrt4_export_anchor_304,
    &rpcrt4_export_anchor_305,
    &rpcrt4_export_anchor_306,
    &rpcrt4_export_anchor_307,
    &rpcrt4_export_anchor_308,
    &rpcrt4_export_anchor_309,
    &rpcrt4_export_anchor_310,
    &rpcrt4_export_anchor_311,
    &rpcrt4_export_anchor_312,
    &rpcrt4_export_anchor_313,
    0,
};
#elif defined(__aarch64__)
extern char rpcrt4_export_anchor_0 __asm__("CStdStubBuffer_AddRef");
extern char rpcrt4_export_anchor_1 __asm__("CStdStubBuffer_Connect");
extern char rpcrt4_export_anchor_2 __asm__("CStdStubBuffer_CountRefs");
extern char rpcrt4_export_anchor_3 __asm__("CStdStubBuffer_DebugServerQueryInterface");
extern char rpcrt4_export_anchor_4 __asm__("CStdStubBuffer_DebugServerRelease");
extern char rpcrt4_export_anchor_5 __asm__("CStdStubBuffer_Disconnect");
extern char rpcrt4_export_anchor_6 __asm__("CStdStubBuffer_Invoke");
extern char rpcrt4_export_anchor_7 __asm__("CStdStubBuffer_IsIIDSupported");
extern char rpcrt4_export_anchor_8 __asm__("CStdStubBuffer_QueryInterface");
extern char rpcrt4_export_anchor_9 __asm__("CreateProxyFromTypeInfo");
extern char rpcrt4_export_anchor_10 __asm__("CreateStubFromTypeInfo");
extern char rpcrt4_export_anchor_11 __asm__("DceErrorInqTextA");
extern char rpcrt4_export_anchor_12 __asm__("DceErrorInqTextW");
extern char rpcrt4_export_anchor_13 __asm__("DllRegisterServer");
extern char rpcrt4_export_anchor_14 __asm__("IUnknown_AddRef_Proxy");
extern char rpcrt4_export_anchor_15 __asm__("IUnknown_QueryInterface_Proxy");
extern char rpcrt4_export_anchor_16 __asm__("IUnknown_Release_Proxy");
extern char rpcrt4_export_anchor_17 __asm__("I_RpcAllocate");
extern char rpcrt4_export_anchor_18 __asm__("I_RpcAsyncAbortCall");
extern char rpcrt4_export_anchor_19 __asm__("I_RpcAsyncSetHandle");
extern char rpcrt4_export_anchor_20 __asm__("I_RpcBindingInqLocalClientPID");
extern char rpcrt4_export_anchor_21 __asm__("I_RpcBindingInqTransportType");
extern char rpcrt4_export_anchor_22 __asm__("I_RpcBindingSetAsync");
extern char rpcrt4_export_anchor_23 __asm__("I_RpcFree");
extern char rpcrt4_export_anchor_24 __asm__("I_RpcFreeBuffer");
extern char rpcrt4_export_anchor_25 __asm__("I_RpcGetBuffer");
extern char rpcrt4_export_anchor_26 __asm__("I_RpcGetCurrentCallHandle");
extern char rpcrt4_export_anchor_27 __asm__("I_RpcMapWin32Status");
extern char rpcrt4_export_anchor_28 __asm__("I_RpcNegotiateTransferSyntax");
extern char rpcrt4_export_anchor_29 __asm__("I_RpcOpenClientProcess");
extern char rpcrt4_export_anchor_30 __asm__("I_RpcReceive");
extern char rpcrt4_export_anchor_31 __asm__("I_RpcSend");
extern char rpcrt4_export_anchor_32 __asm__("I_RpcSendReceive");
extern char rpcrt4_export_anchor_33 __asm__("I_RpcServerStartListening");
extern char rpcrt4_export_anchor_34 __asm__("I_RpcServerStopListening");
extern char rpcrt4_export_anchor_35 __asm__("I_RpcWindowProc");
extern char rpcrt4_export_anchor_36 __asm__("I_UuidCreate");
extern char rpcrt4_export_anchor_37 __asm__("MesBufferHandleReset");
extern char rpcrt4_export_anchor_38 __asm__("MesDecodeBufferHandleCreate");
extern char rpcrt4_export_anchor_39 __asm__("MesDecodeIncrementalHandleCreate");
extern char rpcrt4_export_anchor_40 __asm__("MesEncodeDynBufferHandleCreate");
extern char rpcrt4_export_anchor_41 __asm__("MesEncodeFixedBufferHandleCreate");
extern char rpcrt4_export_anchor_42 __asm__("MesEncodeIncrementalHandleCreate");
extern char rpcrt4_export_anchor_43 __asm__("MesHandleFree");
extern char rpcrt4_export_anchor_44 __asm__("MesIncrementalHandleReset");
extern char rpcrt4_export_anchor_45 __asm__("NDRCContextBinding");
extern char rpcrt4_export_anchor_46 __asm__("NDRCContextMarshall");
extern char rpcrt4_export_anchor_47 __asm__("NDRCContextUnmarshall");
extern char rpcrt4_export_anchor_48 __asm__("NDRSContextMarshall");
extern char rpcrt4_export_anchor_49 __asm__("NDRSContextMarshall2");
extern char rpcrt4_export_anchor_50 __asm__("NDRSContextMarshallEx");
extern char rpcrt4_export_anchor_51 __asm__("NDRSContextUnmarshall");
extern char rpcrt4_export_anchor_52 __asm__("NDRSContextUnmarshall2");
extern char rpcrt4_export_anchor_53 __asm__("NDRSContextUnmarshallEx");
extern char rpcrt4_export_anchor_54 __asm__("Ndr64AsyncClientCall");
extern char rpcrt4_export_anchor_55 __asm__("NdrAllocate");
extern char rpcrt4_export_anchor_56 __asm__("NdrAsyncClientCall");
extern char rpcrt4_export_anchor_57 __asm__("NdrAsyncServerCall");
extern char rpcrt4_export_anchor_58 __asm__("NdrAsyncStubCall");
extern char rpcrt4_export_anchor_59 __asm__("NdrByteCountPointerBufferSize");
extern char rpcrt4_export_anchor_60 __asm__("NdrByteCountPointerFree");
extern char rpcrt4_export_anchor_61 __asm__("NdrByteCountPointerMarshall");
extern char rpcrt4_export_anchor_62 __asm__("NdrByteCountPointerUnmarshall");
extern char rpcrt4_export_anchor_63 __asm__("NdrCStdStubBuffer2_Release");
extern char rpcrt4_export_anchor_64 __asm__("NdrCStdStubBuffer_Release");
extern char rpcrt4_export_anchor_65 __asm__("NdrClearOutParameters");
extern char rpcrt4_export_anchor_66 __asm__("NdrClientCall2");
extern char rpcrt4_export_anchor_67 __asm__("NdrClientCall3");
extern char rpcrt4_export_anchor_68 __asm__("NdrClientContextMarshall");
extern char rpcrt4_export_anchor_69 __asm__("NdrClientContextUnmarshall");
extern char rpcrt4_export_anchor_70 __asm__("NdrClientInitializeNew");
extern char rpcrt4_export_anchor_71 __asm__("NdrComplexArrayBufferSize");
extern char rpcrt4_export_anchor_72 __asm__("NdrComplexArrayFree");
extern char rpcrt4_export_anchor_73 __asm__("NdrComplexArrayMarshall");
extern char rpcrt4_export_anchor_74 __asm__("NdrComplexArrayMemorySize");
extern char rpcrt4_export_anchor_75 __asm__("NdrComplexArrayUnmarshall");
extern char rpcrt4_export_anchor_76 __asm__("NdrComplexStructBufferSize");
extern char rpcrt4_export_anchor_77 __asm__("NdrComplexStructFree");
extern char rpcrt4_export_anchor_78 __asm__("NdrComplexStructMarshall");
extern char rpcrt4_export_anchor_79 __asm__("NdrComplexStructMemorySize");
extern char rpcrt4_export_anchor_80 __asm__("NdrComplexStructUnmarshall");
extern char rpcrt4_export_anchor_81 __asm__("NdrConformantArrayBufferSize");
extern char rpcrt4_export_anchor_82 __asm__("NdrConformantArrayFree");
extern char rpcrt4_export_anchor_83 __asm__("NdrConformantArrayMarshall");
extern char rpcrt4_export_anchor_84 __asm__("NdrConformantArrayMemorySize");
extern char rpcrt4_export_anchor_85 __asm__("NdrConformantArrayUnmarshall");
extern char rpcrt4_export_anchor_86 __asm__("NdrConformantStringBufferSize");
extern char rpcrt4_export_anchor_87 __asm__("NdrConformantStringMarshall");
extern char rpcrt4_export_anchor_88 __asm__("NdrConformantStringMemorySize");
extern char rpcrt4_export_anchor_89 __asm__("NdrConformantStringUnmarshall");
extern char rpcrt4_export_anchor_90 __asm__("NdrConformantStructBufferSize");
extern char rpcrt4_export_anchor_91 __asm__("NdrConformantStructFree");
extern char rpcrt4_export_anchor_92 __asm__("NdrConformantStructMarshall");
extern char rpcrt4_export_anchor_93 __asm__("NdrConformantStructMemorySize");
extern char rpcrt4_export_anchor_94 __asm__("NdrConformantStructUnmarshall");
extern char rpcrt4_export_anchor_95 __asm__("NdrConformantVaryingArrayBufferSize");
extern char rpcrt4_export_anchor_96 __asm__("NdrConformantVaryingArrayFree");
extern char rpcrt4_export_anchor_97 __asm__("NdrConformantVaryingArrayMarshall");
extern char rpcrt4_export_anchor_98 __asm__("NdrConformantVaryingArrayMemorySize");
extern char rpcrt4_export_anchor_99 __asm__("NdrConformantVaryingArrayUnmarshall");
extern char rpcrt4_export_anchor_100 __asm__("NdrConformantVaryingStructBufferSize");
extern char rpcrt4_export_anchor_101 __asm__("NdrConformantVaryingStructFree");
extern char rpcrt4_export_anchor_102 __asm__("NdrConformantVaryingStructMarshall");
extern char rpcrt4_export_anchor_103 __asm__("NdrConformantVaryingStructMemorySize");
extern char rpcrt4_export_anchor_104 __asm__("NdrConformantVaryingStructUnmarshall");
extern char rpcrt4_export_anchor_105 __asm__("NdrContextHandleInitialize");
extern char rpcrt4_export_anchor_106 __asm__("NdrContextHandleSize");
extern char rpcrt4_export_anchor_107 __asm__("NdrConvert");
extern char rpcrt4_export_anchor_108 __asm__("NdrConvert2");
extern char rpcrt4_export_anchor_109 __asm__("NdrCorrelationFree");
extern char rpcrt4_export_anchor_110 __asm__("NdrCorrelationInitialize");
extern char rpcrt4_export_anchor_111 __asm__("NdrCorrelationPass");
extern char rpcrt4_export_anchor_112 __asm__("NdrDllCanUnloadNow");
extern char rpcrt4_export_anchor_113 __asm__("NdrDllGetClassObject");
extern char rpcrt4_export_anchor_114 __asm__("NdrDllRegisterProxy");
extern char rpcrt4_export_anchor_115 __asm__("NdrDllUnregisterProxy");
extern char rpcrt4_export_anchor_116 __asm__("NdrEncapsulatedUnionBufferSize");
extern char rpcrt4_export_anchor_117 __asm__("NdrEncapsulatedUnionFree");
extern char rpcrt4_export_anchor_118 __asm__("NdrEncapsulatedUnionMarshall");
extern char rpcrt4_export_anchor_119 __asm__("NdrEncapsulatedUnionMemorySize");
extern char rpcrt4_export_anchor_120 __asm__("NdrEncapsulatedUnionUnmarshall");
extern char rpcrt4_export_anchor_121 __asm__("NdrFixedArrayBufferSize");
extern char rpcrt4_export_anchor_122 __asm__("NdrFixedArrayFree");
extern char rpcrt4_export_anchor_123 __asm__("NdrFixedArrayMarshall");
extern char rpcrt4_export_anchor_124 __asm__("NdrFixedArrayMemorySize");
extern char rpcrt4_export_anchor_125 __asm__("NdrFixedArrayUnmarshall");
extern char rpcrt4_export_anchor_126 __asm__("NdrFreeBuffer");
extern char rpcrt4_export_anchor_127 __asm__("NdrFullPointerFree");
extern char rpcrt4_export_anchor_128 __asm__("NdrFullPointerInsertRefId");
extern char rpcrt4_export_anchor_129 __asm__("NdrFullPointerQueryPointer");
extern char rpcrt4_export_anchor_130 __asm__("NdrFullPointerQueryRefId");
extern char rpcrt4_export_anchor_131 __asm__("NdrFullPointerXlatFree");
extern char rpcrt4_export_anchor_132 __asm__("NdrFullPointerXlatInit");
extern char rpcrt4_export_anchor_133 __asm__("NdrGetBuffer");
extern char rpcrt4_export_anchor_134 __asm__("NdrGetUserMarshalInfo");
extern char rpcrt4_export_anchor_135 __asm__("NdrInterfacePointerBufferSize");
extern char rpcrt4_export_anchor_136 __asm__("NdrInterfacePointerFree");
extern char rpcrt4_export_anchor_137 __asm__("NdrInterfacePointerMarshall");
extern char rpcrt4_export_anchor_138 __asm__("NdrInterfacePointerMemorySize");
extern char rpcrt4_export_anchor_139 __asm__("NdrInterfacePointerUnmarshall");
extern char rpcrt4_export_anchor_140 __asm__("NdrMapCommAndFaultStatus");
extern char rpcrt4_export_anchor_141 __asm__("NdrMesProcEncodeDecode");
extern char rpcrt4_export_anchor_142 __asm__("NdrMesTypeDecode2");
extern char rpcrt4_export_anchor_143 __asm__("NdrMesTypeEncode2");
extern char rpcrt4_export_anchor_144 __asm__("NdrMesTypeFree2");
extern char rpcrt4_export_anchor_145 __asm__("NdrNonConformantStringBufferSize");
extern char rpcrt4_export_anchor_146 __asm__("NdrNonConformantStringMarshall");
extern char rpcrt4_export_anchor_147 __asm__("NdrNonConformantStringMemorySize");
extern char rpcrt4_export_anchor_148 __asm__("NdrNonConformantStringUnmarshall");
extern char rpcrt4_export_anchor_149 __asm__("NdrNonEncapsulatedUnionBufferSize");
extern char rpcrt4_export_anchor_150 __asm__("NdrNonEncapsulatedUnionFree");
extern char rpcrt4_export_anchor_151 __asm__("NdrNonEncapsulatedUnionMarshall");
extern char rpcrt4_export_anchor_152 __asm__("NdrNonEncapsulatedUnionMemorySize");
extern char rpcrt4_export_anchor_153 __asm__("NdrNonEncapsulatedUnionUnmarshall");
extern char rpcrt4_export_anchor_154 __asm__("NdrOleAllocate");
extern char rpcrt4_export_anchor_155 __asm__("NdrOleFree");
extern char rpcrt4_export_anchor_156 __asm__("NdrPointerBufferSize");
extern char rpcrt4_export_anchor_157 __asm__("NdrPointerFree");
extern char rpcrt4_export_anchor_158 __asm__("NdrPointerMarshall");
extern char rpcrt4_export_anchor_159 __asm__("NdrPointerMemorySize");
extern char rpcrt4_export_anchor_160 __asm__("NdrPointerUnmarshall");
extern char rpcrt4_export_anchor_161 __asm__("NdrProxyErrorHandler");
extern char rpcrt4_export_anchor_162 __asm__("NdrProxyFreeBuffer");
extern char rpcrt4_export_anchor_163 __asm__("NdrProxyGetBuffer");
extern char rpcrt4_export_anchor_164 __asm__("NdrProxyInitialize");
extern char rpcrt4_export_anchor_165 __asm__("NdrProxySendReceive");
extern char rpcrt4_export_anchor_166 __asm__("NdrRangeUnmarshall");
extern char rpcrt4_export_anchor_167 __asm__("NdrRpcSmSetClientToOsf");
extern char rpcrt4_export_anchor_168 __asm__("NdrSendReceive");
extern char rpcrt4_export_anchor_169 __asm__("NdrServerCall");
extern char rpcrt4_export_anchor_170 __asm__("NdrServerCall2");
extern char rpcrt4_export_anchor_171 __asm__("NdrServerContextMarshall");
extern char rpcrt4_export_anchor_172 __asm__("NdrServerContextNewMarshall");
extern char rpcrt4_export_anchor_173 __asm__("NdrServerContextNewUnmarshall");
extern char rpcrt4_export_anchor_174 __asm__("NdrServerContextUnmarshall");
extern char rpcrt4_export_anchor_175 __asm__("NdrServerInitializeNew");
extern char rpcrt4_export_anchor_176 __asm__("NdrSimpleStructBufferSize");
extern char rpcrt4_export_anchor_177 __asm__("NdrSimpleStructFree");
extern char rpcrt4_export_anchor_178 __asm__("NdrSimpleStructMarshall");
extern char rpcrt4_export_anchor_179 __asm__("NdrSimpleStructMemorySize");
extern char rpcrt4_export_anchor_180 __asm__("NdrSimpleStructUnmarshall");
extern char rpcrt4_export_anchor_181 __asm__("NdrSimpleTypeMarshall");
extern char rpcrt4_export_anchor_182 __asm__("NdrSimpleTypeUnmarshall");
extern char rpcrt4_export_anchor_183 __asm__("NdrStubCall");
extern char rpcrt4_export_anchor_184 __asm__("NdrStubCall2");
extern char rpcrt4_export_anchor_185 __asm__("NdrStubForwardingFunction");
extern char rpcrt4_export_anchor_186 __asm__("NdrStubGetBuffer");
extern char rpcrt4_export_anchor_187 __asm__("NdrStubInitialize");
extern char rpcrt4_export_anchor_188 __asm__("NdrUserMarshalBufferSize");
extern char rpcrt4_export_anchor_189 __asm__("NdrUserMarshalFree");
extern char rpcrt4_export_anchor_190 __asm__("NdrUserMarshalMarshall");
extern char rpcrt4_export_anchor_191 __asm__("NdrUserMarshalMemorySize");
extern char rpcrt4_export_anchor_192 __asm__("NdrUserMarshalUnmarshall");
extern char rpcrt4_export_anchor_193 __asm__("NdrVaryingArrayBufferSize");
extern char rpcrt4_export_anchor_194 __asm__("NdrVaryingArrayFree");
extern char rpcrt4_export_anchor_195 __asm__("NdrVaryingArrayMarshall");
extern char rpcrt4_export_anchor_196 __asm__("NdrVaryingArrayMemorySize");
extern char rpcrt4_export_anchor_197 __asm__("NdrVaryingArrayUnmarshall");
extern char rpcrt4_export_anchor_198 __asm__("NdrXmitOrRepAsBufferSize");
extern char rpcrt4_export_anchor_199 __asm__("NdrXmitOrRepAsFree");
extern char rpcrt4_export_anchor_200 __asm__("NdrXmitOrRepAsMarshall");
extern char rpcrt4_export_anchor_201 __asm__("NdrXmitOrRepAsMemorySize");
extern char rpcrt4_export_anchor_202 __asm__("NdrXmitOrRepAsUnmarshall");
extern char rpcrt4_export_anchor_203 __asm__("RpcAsyncAbortCall");
extern char rpcrt4_export_anchor_204 __asm__("RpcAsyncCancelCall");
extern char rpcrt4_export_anchor_205 __asm__("RpcAsyncCompleteCall");
extern char rpcrt4_export_anchor_206 __asm__("RpcAsyncGetCallStatus");
extern char rpcrt4_export_anchor_207 __asm__("RpcAsyncInitializeHandle");
extern char rpcrt4_export_anchor_208 __asm__("RpcBindingCopy");
extern char rpcrt4_export_anchor_209 __asm__("RpcBindingFree");
extern char rpcrt4_export_anchor_210 __asm__("RpcBindingFromStringBindingA");
extern char rpcrt4_export_anchor_211 __asm__("RpcBindingFromStringBindingW");
extern char rpcrt4_export_anchor_212 __asm__("RpcBindingInqAuthClientA");
extern char rpcrt4_export_anchor_213 __asm__("RpcBindingInqAuthClientExA");
extern char rpcrt4_export_anchor_214 __asm__("RpcBindingInqAuthClientExW");
extern char rpcrt4_export_anchor_215 __asm__("RpcBindingInqAuthClientW");
extern char rpcrt4_export_anchor_216 __asm__("RpcBindingInqAuthInfoA");
extern char rpcrt4_export_anchor_217 __asm__("RpcBindingInqAuthInfoExA");
extern char rpcrt4_export_anchor_218 __asm__("RpcBindingInqAuthInfoExW");
extern char rpcrt4_export_anchor_219 __asm__("RpcBindingInqAuthInfoW");
extern char rpcrt4_export_anchor_220 __asm__("RpcBindingInqObject");
extern char rpcrt4_export_anchor_221 __asm__("RpcBindingReset");
extern char rpcrt4_export_anchor_222 __asm__("RpcBindingServerFromClient");
extern char rpcrt4_export_anchor_223 __asm__("RpcBindingSetAuthInfoA");
extern char rpcrt4_export_anchor_224 __asm__("RpcBindingSetAuthInfoExA");
extern char rpcrt4_export_anchor_225 __asm__("RpcBindingSetAuthInfoExW");
extern char rpcrt4_export_anchor_226 __asm__("RpcBindingSetAuthInfoW");
extern char rpcrt4_export_anchor_227 __asm__("RpcBindingSetObject");
extern char rpcrt4_export_anchor_228 __asm__("RpcBindingSetOption");
extern char rpcrt4_export_anchor_229 __asm__("RpcBindingToStringBindingA");
extern char rpcrt4_export_anchor_230 __asm__("RpcBindingToStringBindingW");
extern char rpcrt4_export_anchor_231 __asm__("RpcBindingVectorFree");
extern char rpcrt4_export_anchor_232 __asm__("RpcCancelThread");
extern char rpcrt4_export_anchor_233 __asm__("RpcCancelThreadEx");
extern char rpcrt4_export_anchor_234 __asm__("RpcEpRegisterA");
extern char rpcrt4_export_anchor_235 __asm__("RpcEpRegisterNoReplaceA");
extern char rpcrt4_export_anchor_236 __asm__("RpcEpRegisterNoReplaceW");
extern char rpcrt4_export_anchor_237 __asm__("RpcEpRegisterW");
extern char rpcrt4_export_anchor_238 __asm__("RpcEpResolveBinding");
extern char rpcrt4_export_anchor_239 __asm__("RpcEpUnregister");
extern char rpcrt4_export_anchor_240 __asm__("RpcErrorEndEnumeration");
extern char rpcrt4_export_anchor_241 __asm__("RpcErrorGetNextRecord");
extern char rpcrt4_export_anchor_242 __asm__("RpcErrorLoadErrorInfo");
extern char rpcrt4_export_anchor_243 __asm__("RpcErrorSaveErrorInfo");
extern char rpcrt4_export_anchor_244 __asm__("RpcErrorStartEnumeration");
extern char rpcrt4_export_anchor_245 __asm__("RpcExceptionFilter");
extern char rpcrt4_export_anchor_246 __asm__("RpcGetAuthorizationContextForClient");
extern char rpcrt4_export_anchor_247 __asm__("RpcIfInqId");
extern char rpcrt4_export_anchor_248 __asm__("RpcImpersonateClient");
extern char rpcrt4_export_anchor_249 __asm__("RpcMgmtEnableIdleCleanup");
extern char rpcrt4_export_anchor_250 __asm__("RpcMgmtEpEltInqBegin");
extern char rpcrt4_export_anchor_251 __asm__("RpcMgmtInqIfIds");
extern char rpcrt4_export_anchor_252 __asm__("RpcMgmtInqStats");
extern char rpcrt4_export_anchor_253 __asm__("RpcMgmtIsServerListening");
extern char rpcrt4_export_anchor_254 __asm__("RpcMgmtSetAuthorizationFn");
extern char rpcrt4_export_anchor_255 __asm__("RpcMgmtSetCancelTimeout");
extern char rpcrt4_export_anchor_256 __asm__("RpcMgmtSetComTimeout");
extern char rpcrt4_export_anchor_257 __asm__("RpcMgmtSetServerStackSize");
extern char rpcrt4_export_anchor_258 __asm__("RpcMgmtStatsVectorFree");
extern char rpcrt4_export_anchor_259 __asm__("RpcMgmtStopServerListening");
extern char rpcrt4_export_anchor_260 __asm__("RpcMgmtWaitServerListen");
extern char rpcrt4_export_anchor_261 __asm__("RpcNetworkInqProtseqsA");
extern char rpcrt4_export_anchor_262 __asm__("RpcNetworkInqProtseqsW");
extern char rpcrt4_export_anchor_263 __asm__("RpcNetworkIsProtseqValidA");
extern char rpcrt4_export_anchor_264 __asm__("RpcNetworkIsProtseqValidW");
extern char rpcrt4_export_anchor_265 __asm__("RpcObjectSetType");
extern char rpcrt4_export_anchor_266 __asm__("RpcProtseqVectorFreeA");
extern char rpcrt4_export_anchor_267 __asm__("RpcProtseqVectorFreeW");
extern char rpcrt4_export_anchor_268 __asm__("RpcRaiseException");
extern char rpcrt4_export_anchor_269 __asm__("RpcRevertToSelf");
extern char rpcrt4_export_anchor_270 __asm__("RpcRevertToSelfEx");
extern char rpcrt4_export_anchor_271 __asm__("RpcServerInqBindings");
extern char rpcrt4_export_anchor_272 __asm__("RpcServerInqCallAttributesA");
extern char rpcrt4_export_anchor_273 __asm__("RpcServerInqCallAttributesW");
extern char rpcrt4_export_anchor_274 __asm__("RpcServerInqDefaultPrincNameA");
extern char rpcrt4_export_anchor_275 __asm__("RpcServerInqDefaultPrincNameW");
extern char rpcrt4_export_anchor_276 __asm__("RpcServerListen");
extern char rpcrt4_export_anchor_277 __asm__("RpcServerRegisterAuthInfoA");
extern char rpcrt4_export_anchor_278 __asm__("RpcServerRegisterAuthInfoW");
extern char rpcrt4_export_anchor_279 __asm__("RpcServerRegisterIf");
extern char rpcrt4_export_anchor_280 __asm__("RpcServerRegisterIf2");
extern char rpcrt4_export_anchor_281 __asm__("RpcServerRegisterIf3");
extern char rpcrt4_export_anchor_282 __asm__("RpcServerRegisterIfEx");
extern char rpcrt4_export_anchor_283 __asm__("RpcServerUnregisterIf");
extern char rpcrt4_export_anchor_284 __asm__("RpcServerUnregisterIfEx");
extern char rpcrt4_export_anchor_285 __asm__("RpcServerUseProtseqA");
extern char rpcrt4_export_anchor_286 __asm__("RpcServerUseProtseqEpA");
extern char rpcrt4_export_anchor_287 __asm__("RpcServerUseProtseqEpExA");
extern char rpcrt4_export_anchor_288 __asm__("RpcServerUseProtseqEpExW");
extern char rpcrt4_export_anchor_289 __asm__("RpcServerUseProtseqEpW");
extern char rpcrt4_export_anchor_290 __asm__("RpcServerUseProtseqW");
extern char rpcrt4_export_anchor_291 __asm__("RpcSmDestroyClientContext");
extern char rpcrt4_export_anchor_292 __asm__("RpcSsDestroyClientContext");
extern char rpcrt4_export_anchor_293 __asm__("RpcSsDontSerializeContext");
extern char rpcrt4_export_anchor_294 __asm__("RpcStringBindingComposeA");
extern char rpcrt4_export_anchor_295 __asm__("RpcStringBindingComposeW");
extern char rpcrt4_export_anchor_296 __asm__("RpcStringBindingParseA");
extern char rpcrt4_export_anchor_297 __asm__("RpcStringBindingParseW");
extern char rpcrt4_export_anchor_298 __asm__("RpcStringFreeA");
extern char rpcrt4_export_anchor_299 __asm__("RpcStringFreeW");
extern char rpcrt4_export_anchor_300 __asm__("TowerConstruct");
extern char rpcrt4_export_anchor_301 __asm__("TowerExplode");
extern char rpcrt4_export_anchor_302 __asm__("UuidCompare");
extern char rpcrt4_export_anchor_303 __asm__("UuidCreate");
extern char rpcrt4_export_anchor_304 __asm__("UuidCreateNil");
extern char rpcrt4_export_anchor_305 __asm__("UuidCreateSequential");
extern char rpcrt4_export_anchor_306 __asm__("UuidEqual");
extern char rpcrt4_export_anchor_307 __asm__("UuidFromStringA");
extern char rpcrt4_export_anchor_308 __asm__("UuidFromStringW");
extern char rpcrt4_export_anchor_309 __asm__("UuidHash");
extern char rpcrt4_export_anchor_310 __asm__("UuidIsNil");
extern char rpcrt4_export_anchor_311 __asm__("UuidToStringA");
extern char rpcrt4_export_anchor_312 __asm__("UuidToStringW");
__attribute__((used)) static const void *const rpcrt4_export_anchors[] = {
    &rpcrt4_export_anchor_0,
    &rpcrt4_export_anchor_1,
    &rpcrt4_export_anchor_2,
    &rpcrt4_export_anchor_3,
    &rpcrt4_export_anchor_4,
    &rpcrt4_export_anchor_5,
    &rpcrt4_export_anchor_6,
    &rpcrt4_export_anchor_7,
    &rpcrt4_export_anchor_8,
    &rpcrt4_export_anchor_9,
    &rpcrt4_export_anchor_10,
    &rpcrt4_export_anchor_11,
    &rpcrt4_export_anchor_12,
    &rpcrt4_export_anchor_13,
    &rpcrt4_export_anchor_14,
    &rpcrt4_export_anchor_15,
    &rpcrt4_export_anchor_16,
    &rpcrt4_export_anchor_17,
    &rpcrt4_export_anchor_18,
    &rpcrt4_export_anchor_19,
    &rpcrt4_export_anchor_20,
    &rpcrt4_export_anchor_21,
    &rpcrt4_export_anchor_22,
    &rpcrt4_export_anchor_23,
    &rpcrt4_export_anchor_24,
    &rpcrt4_export_anchor_25,
    &rpcrt4_export_anchor_26,
    &rpcrt4_export_anchor_27,
    &rpcrt4_export_anchor_28,
    &rpcrt4_export_anchor_29,
    &rpcrt4_export_anchor_30,
    &rpcrt4_export_anchor_31,
    &rpcrt4_export_anchor_32,
    &rpcrt4_export_anchor_33,
    &rpcrt4_export_anchor_34,
    &rpcrt4_export_anchor_35,
    &rpcrt4_export_anchor_36,
    &rpcrt4_export_anchor_37,
    &rpcrt4_export_anchor_38,
    &rpcrt4_export_anchor_39,
    &rpcrt4_export_anchor_40,
    &rpcrt4_export_anchor_41,
    &rpcrt4_export_anchor_42,
    &rpcrt4_export_anchor_43,
    &rpcrt4_export_anchor_44,
    &rpcrt4_export_anchor_45,
    &rpcrt4_export_anchor_46,
    &rpcrt4_export_anchor_47,
    &rpcrt4_export_anchor_48,
    &rpcrt4_export_anchor_49,
    &rpcrt4_export_anchor_50,
    &rpcrt4_export_anchor_51,
    &rpcrt4_export_anchor_52,
    &rpcrt4_export_anchor_53,
    &rpcrt4_export_anchor_54,
    &rpcrt4_export_anchor_55,
    &rpcrt4_export_anchor_56,
    &rpcrt4_export_anchor_57,
    &rpcrt4_export_anchor_58,
    &rpcrt4_export_anchor_59,
    &rpcrt4_export_anchor_60,
    &rpcrt4_export_anchor_61,
    &rpcrt4_export_anchor_62,
    &rpcrt4_export_anchor_63,
    &rpcrt4_export_anchor_64,
    &rpcrt4_export_anchor_65,
    &rpcrt4_export_anchor_66,
    &rpcrt4_export_anchor_67,
    &rpcrt4_export_anchor_68,
    &rpcrt4_export_anchor_69,
    &rpcrt4_export_anchor_70,
    &rpcrt4_export_anchor_71,
    &rpcrt4_export_anchor_72,
    &rpcrt4_export_anchor_73,
    &rpcrt4_export_anchor_74,
    &rpcrt4_export_anchor_75,
    &rpcrt4_export_anchor_76,
    &rpcrt4_export_anchor_77,
    &rpcrt4_export_anchor_78,
    &rpcrt4_export_anchor_79,
    &rpcrt4_export_anchor_80,
    &rpcrt4_export_anchor_81,
    &rpcrt4_export_anchor_82,
    &rpcrt4_export_anchor_83,
    &rpcrt4_export_anchor_84,
    &rpcrt4_export_anchor_85,
    &rpcrt4_export_anchor_86,
    &rpcrt4_export_anchor_87,
    &rpcrt4_export_anchor_88,
    &rpcrt4_export_anchor_89,
    &rpcrt4_export_anchor_90,
    &rpcrt4_export_anchor_91,
    &rpcrt4_export_anchor_92,
    &rpcrt4_export_anchor_93,
    &rpcrt4_export_anchor_94,
    &rpcrt4_export_anchor_95,
    &rpcrt4_export_anchor_96,
    &rpcrt4_export_anchor_97,
    &rpcrt4_export_anchor_98,
    &rpcrt4_export_anchor_99,
    &rpcrt4_export_anchor_100,
    &rpcrt4_export_anchor_101,
    &rpcrt4_export_anchor_102,
    &rpcrt4_export_anchor_103,
    &rpcrt4_export_anchor_104,
    &rpcrt4_export_anchor_105,
    &rpcrt4_export_anchor_106,
    &rpcrt4_export_anchor_107,
    &rpcrt4_export_anchor_108,
    &rpcrt4_export_anchor_109,
    &rpcrt4_export_anchor_110,
    &rpcrt4_export_anchor_111,
    &rpcrt4_export_anchor_112,
    &rpcrt4_export_anchor_113,
    &rpcrt4_export_anchor_114,
    &rpcrt4_export_anchor_115,
    &rpcrt4_export_anchor_116,
    &rpcrt4_export_anchor_117,
    &rpcrt4_export_anchor_118,
    &rpcrt4_export_anchor_119,
    &rpcrt4_export_anchor_120,
    &rpcrt4_export_anchor_121,
    &rpcrt4_export_anchor_122,
    &rpcrt4_export_anchor_123,
    &rpcrt4_export_anchor_124,
    &rpcrt4_export_anchor_125,
    &rpcrt4_export_anchor_126,
    &rpcrt4_export_anchor_127,
    &rpcrt4_export_anchor_128,
    &rpcrt4_export_anchor_129,
    &rpcrt4_export_anchor_130,
    &rpcrt4_export_anchor_131,
    &rpcrt4_export_anchor_132,
    &rpcrt4_export_anchor_133,
    &rpcrt4_export_anchor_134,
    &rpcrt4_export_anchor_135,
    &rpcrt4_export_anchor_136,
    &rpcrt4_export_anchor_137,
    &rpcrt4_export_anchor_138,
    &rpcrt4_export_anchor_139,
    &rpcrt4_export_anchor_140,
    &rpcrt4_export_anchor_141,
    &rpcrt4_export_anchor_142,
    &rpcrt4_export_anchor_143,
    &rpcrt4_export_anchor_144,
    &rpcrt4_export_anchor_145,
    &rpcrt4_export_anchor_146,
    &rpcrt4_export_anchor_147,
    &rpcrt4_export_anchor_148,
    &rpcrt4_export_anchor_149,
    &rpcrt4_export_anchor_150,
    &rpcrt4_export_anchor_151,
    &rpcrt4_export_anchor_152,
    &rpcrt4_export_anchor_153,
    &rpcrt4_export_anchor_154,
    &rpcrt4_export_anchor_155,
    &rpcrt4_export_anchor_156,
    &rpcrt4_export_anchor_157,
    &rpcrt4_export_anchor_158,
    &rpcrt4_export_anchor_159,
    &rpcrt4_export_anchor_160,
    &rpcrt4_export_anchor_161,
    &rpcrt4_export_anchor_162,
    &rpcrt4_export_anchor_163,
    &rpcrt4_export_anchor_164,
    &rpcrt4_export_anchor_165,
    &rpcrt4_export_anchor_166,
    &rpcrt4_export_anchor_167,
    &rpcrt4_export_anchor_168,
    &rpcrt4_export_anchor_169,
    &rpcrt4_export_anchor_170,
    &rpcrt4_export_anchor_171,
    &rpcrt4_export_anchor_172,
    &rpcrt4_export_anchor_173,
    &rpcrt4_export_anchor_174,
    &rpcrt4_export_anchor_175,
    &rpcrt4_export_anchor_176,
    &rpcrt4_export_anchor_177,
    &rpcrt4_export_anchor_178,
    &rpcrt4_export_anchor_179,
    &rpcrt4_export_anchor_180,
    &rpcrt4_export_anchor_181,
    &rpcrt4_export_anchor_182,
    &rpcrt4_export_anchor_183,
    &rpcrt4_export_anchor_184,
    &rpcrt4_export_anchor_185,
    &rpcrt4_export_anchor_186,
    &rpcrt4_export_anchor_187,
    &rpcrt4_export_anchor_188,
    &rpcrt4_export_anchor_189,
    &rpcrt4_export_anchor_190,
    &rpcrt4_export_anchor_191,
    &rpcrt4_export_anchor_192,
    &rpcrt4_export_anchor_193,
    &rpcrt4_export_anchor_194,
    &rpcrt4_export_anchor_195,
    &rpcrt4_export_anchor_196,
    &rpcrt4_export_anchor_197,
    &rpcrt4_export_anchor_198,
    &rpcrt4_export_anchor_199,
    &rpcrt4_export_anchor_200,
    &rpcrt4_export_anchor_201,
    &rpcrt4_export_anchor_202,
    &rpcrt4_export_anchor_203,
    &rpcrt4_export_anchor_204,
    &rpcrt4_export_anchor_205,
    &rpcrt4_export_anchor_206,
    &rpcrt4_export_anchor_207,
    &rpcrt4_export_anchor_208,
    &rpcrt4_export_anchor_209,
    &rpcrt4_export_anchor_210,
    &rpcrt4_export_anchor_211,
    &rpcrt4_export_anchor_212,
    &rpcrt4_export_anchor_213,
    &rpcrt4_export_anchor_214,
    &rpcrt4_export_anchor_215,
    &rpcrt4_export_anchor_216,
    &rpcrt4_export_anchor_217,
    &rpcrt4_export_anchor_218,
    &rpcrt4_export_anchor_219,
    &rpcrt4_export_anchor_220,
    &rpcrt4_export_anchor_221,
    &rpcrt4_export_anchor_222,
    &rpcrt4_export_anchor_223,
    &rpcrt4_export_anchor_224,
    &rpcrt4_export_anchor_225,
    &rpcrt4_export_anchor_226,
    &rpcrt4_export_anchor_227,
    &rpcrt4_export_anchor_228,
    &rpcrt4_export_anchor_229,
    &rpcrt4_export_anchor_230,
    &rpcrt4_export_anchor_231,
    &rpcrt4_export_anchor_232,
    &rpcrt4_export_anchor_233,
    &rpcrt4_export_anchor_234,
    &rpcrt4_export_anchor_235,
    &rpcrt4_export_anchor_236,
    &rpcrt4_export_anchor_237,
    &rpcrt4_export_anchor_238,
    &rpcrt4_export_anchor_239,
    &rpcrt4_export_anchor_240,
    &rpcrt4_export_anchor_241,
    &rpcrt4_export_anchor_242,
    &rpcrt4_export_anchor_243,
    &rpcrt4_export_anchor_244,
    &rpcrt4_export_anchor_245,
    &rpcrt4_export_anchor_246,
    &rpcrt4_export_anchor_247,
    &rpcrt4_export_anchor_248,
    &rpcrt4_export_anchor_249,
    &rpcrt4_export_anchor_250,
    &rpcrt4_export_anchor_251,
    &rpcrt4_export_anchor_252,
    &rpcrt4_export_anchor_253,
    &rpcrt4_export_anchor_254,
    &rpcrt4_export_anchor_255,
    &rpcrt4_export_anchor_256,
    &rpcrt4_export_anchor_257,
    &rpcrt4_export_anchor_258,
    &rpcrt4_export_anchor_259,
    &rpcrt4_export_anchor_260,
    &rpcrt4_export_anchor_261,
    &rpcrt4_export_anchor_262,
    &rpcrt4_export_anchor_263,
    &rpcrt4_export_anchor_264,
    &rpcrt4_export_anchor_265,
    &rpcrt4_export_anchor_266,
    &rpcrt4_export_anchor_267,
    &rpcrt4_export_anchor_268,
    &rpcrt4_export_anchor_269,
    &rpcrt4_export_anchor_270,
    &rpcrt4_export_anchor_271,
    &rpcrt4_export_anchor_272,
    &rpcrt4_export_anchor_273,
    &rpcrt4_export_anchor_274,
    &rpcrt4_export_anchor_275,
    &rpcrt4_export_anchor_276,
    &rpcrt4_export_anchor_277,
    &rpcrt4_export_anchor_278,
    &rpcrt4_export_anchor_279,
    &rpcrt4_export_anchor_280,
    &rpcrt4_export_anchor_281,
    &rpcrt4_export_anchor_282,
    &rpcrt4_export_anchor_283,
    &rpcrt4_export_anchor_284,
    &rpcrt4_export_anchor_285,
    &rpcrt4_export_anchor_286,
    &rpcrt4_export_anchor_287,
    &rpcrt4_export_anchor_288,
    &rpcrt4_export_anchor_289,
    &rpcrt4_export_anchor_290,
    &rpcrt4_export_anchor_291,
    &rpcrt4_export_anchor_292,
    &rpcrt4_export_anchor_293,
    &rpcrt4_export_anchor_294,
    &rpcrt4_export_anchor_295,
    &rpcrt4_export_anchor_296,
    &rpcrt4_export_anchor_297,
    &rpcrt4_export_anchor_298,
    &rpcrt4_export_anchor_299,
    &rpcrt4_export_anchor_300,
    &rpcrt4_export_anchor_301,
    &rpcrt4_export_anchor_302,
    &rpcrt4_export_anchor_303,
    &rpcrt4_export_anchor_304,
    &rpcrt4_export_anchor_305,
    &rpcrt4_export_anchor_306,
    &rpcrt4_export_anchor_307,
    &rpcrt4_export_anchor_308,
    &rpcrt4_export_anchor_309,
    &rpcrt4_export_anchor_310,
    &rpcrt4_export_anchor_311,
    &rpcrt4_export_anchor_312,
    0,
};
#endif
