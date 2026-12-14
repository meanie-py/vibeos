#[no_mangle]
pub unsafe extern "system" fn AVISaveVW(
    szFile: LPCWSTR,
    pclsidHandler: *mut CLSID,
    mut lpfnCallback: AVISAVECALLBACK,
    mut nStreams: ::core::ffi::c_int,
    ppavi: *mut PAVISTREAM,
    plpOptions: *mut LPAVICOMPRESSOPTIONS,
) -> HRESULT {
    let mut lStart: [LONG; MAX_AVISTREAMS as usize] = [0; MAX_AVISTREAMS as usize];
    let mut pOutStreams: [PAVISTREAM; MAX_AVISTREAMS as usize] =
        [core::ptr::null_mut(); MAX_AVISTREAMS as usize];
    let mut pInStreams: [PAVISTREAM; MAX_AVISTREAMS as usize] =
        [core::ptr::null_mut(); MAX_AVISTREAMS as usize];
    let mut fInfo: AVIFILEINFOW = core::mem::zeroed();
    let mut sInfo: AVISTREAMINFOW = core::mem::zeroed();

    let mut pfile: PAVIFILE = core::ptr::null_mut();
    let mut lFirstVideo: LONG = -1;
    let mut curStream: ::core::ffi::c_int;

    let mut dwInterleave: DWORD = 0;
    let mut dwFileInitialFrames: DWORD;
    let mut lFileLength: LONG;
    let mut lSampleInc: LONG;

    let mut lpBuffer: LPVOID = core::ptr::null_mut();
    let mut cbBuffer: LONG;
    let mut lBufferSize: LONG;
    let mut lReadBytes: LONG = 0;
    let mut lReadSamples: LONG = 0;
    let mut hres: HRESULT = 0;

    if szFile.is_null() || ppavi.is_null() || plpOptions.is_null() {
        return AVIERR_BADPARAM;
    }
    if nStreams >= MAX_AVISTREAMS as ::core::ffi::c_int {
        WARN!(
            "Can't write AVI with %d streams only supports %d -- change MAX_AVISTREAMS!\n",
            nStreams,
            MAX_AVISTREAMS
        );
        return AVIERR_INTERNAL;
    }

    if lpfnCallback.is_none() {
        lpfnCallback = Some(AVIFILE_AVISaveDefaultCallback);
    }
    let callback = lpfnCallback.unwrap_or(AVIFILE_AVISaveDefaultCallback);

    // clear local variable(s)
    curStream = 0;
    while curStream < nStreams {
        pInStreams[curStream as usize] = core::ptr::null_mut();
        pOutStreams[curStream as usize] = core::ptr::null_mut();
        curStream += 1;
    }

    // open output AVI file (create it if it doesn't exist)
    hres = AVIFileOpenW(
        &raw mut pfile,
        szFile,
        OF_CREATE | OF_SHARE_EXCLUSIVE | OF_WRITE,
        pclsidHandler,
    );
    if hres < 0 {
        return hres;
    }
    AVIFileInfoW(pfile, &raw mut fInfo, ::core::mem::size_of::<AVIFILEINFOW>() as LONG); // for dwCaps

    'error: {
        // initialize our data structures part 1
        curStream = 0;
        while curStream < nStreams {
            let mut pCurStream: PAVISTREAM = *ppavi.add(curStream as usize);

            hres = AVIStreamInfoW(pCurStream, &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
            if hres < 0 {
                break 'error;
            }

            // search first video stream and check for interleaving
            if sInfo.fccType == streamtypeVIDEO {
                // remember first video stream -- needed for interleaving
                if lFirstVideo < 0 {
                    lFirstVideo = curStream as LONG;
                }
            } else if dwInterleave == 0 {
                // check if any non-video stream wants to be interleaved
                let opt = *plpOptions.add(curStream as usize);
                // C dereferenced the options here before its NULL check; read them only when present
                if !opt.is_null() {
                    WARN!(
                        "options.flags=0x%lX options.dwInterleave=%lu\n",
                        (*opt).dwFlags,
                        (*opt).dwInterleaveEvery
                    );
                    if ((*opt).dwFlags & AVICOMPRESSF_INTERLEAVE) != 0 {
                        dwInterleave = (*opt).dwInterleaveEvery;
                    }
                }
            }

            // create de-/compressed stream interface if needed
            pInStreams[curStream as usize] = core::ptr::null_mut();
            let opt = *plpOptions.add(curStream as usize);
            if !opt.is_null() && ((*opt).fccHandler != 0 || !(*opt).lpFormat.is_null()) {
                let dwKeySave: DWORD = (*opt).dwKeyFrameEvery;

                if (fInfo.dwCaps & AVIFILECAPS_ALLKEYFRAMES) != 0 {
                    (*opt).dwKeyFrameEvery = 1;
                }

                hres = AVIMakeCompressedStream(
                    &raw mut pInStreams[curStream as usize],
                    pCurStream,
                    opt,
                    core::ptr::null_mut(),
                );
                (*opt).dwKeyFrameEvery = dwKeySave;
                if hres < 0 || pInStreams[curStream as usize].is_null() {
                    pInStreams[curStream as usize] = core::ptr::null_mut();
                    break 'error;
                }

                // test stream interface and update stream-info
                hres = AVIStreamInfoW(pInStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
                if hres < 0 {
                    break 'error;
                }
            }

            // now handle streams which will only be copied
            if pInStreams[curStream as usize].is_null() {
                pCurStream = *ppavi.add(curStream as usize);
                pInStreams[curStream as usize] = pCurStream;
                AVIStreamAddRef(pCurStream);
            } else {
                pCurStream = pInStreams[curStream as usize];
            }
            let _ = pCurStream;

            lStart[curStream as usize] = sInfo.dwStart as LONG;
            curStream += 1;
        } // for all streams

        // check that first video stream is the first stream
        if lFirstVideo > 0 {
            let pTmp: PAVISTREAM = pInStreams[lFirstVideo as usize];
            let lTmp: LONG = lStart[lFirstVideo as usize];

            pInStreams[lFirstVideo as usize] = pInStreams[0];
            pInStreams[0] = pTmp;
            lStart[lFirstVideo as usize] = lStart[0];
            lStart[0] = lTmp;
            lFirstVideo = 0;
        }

        // allocate buffer for formats, data, etc. of an initial size of 64 kBytes
        cbBuffer = 0x0001_0000;
        lpBuffer = malloc(cbBuffer as usize);
        if lpBuffer.is_null() {
            hres = AVIERR_MEMORY;
            break 'error;
        }

        AVIStreamInfoW(pInStreams[0], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
        lFileLength = sInfo.dwLength as LONG;
        dwFileInitialFrames = 0;
        if lFirstVideo >= 0 {
            // check for correct version of the format -- need at least BITMAPINFOHEADER or newer
            lSampleInc = 1;
            lBufferSize = cbBuffer;
            hres = AVIStreamReadFormat(
                pInStreams[lFirstVideo as usize],
                AVIStreamStart(pInStreams[lFirstVideo as usize]),
                lpBuffer,
                &raw mut lBufferSize,
            );
            if lBufferSize < ::core::mem::size_of::<BITMAPINFOHEADER>() as LONG {
                hres = AVIERR_INTERNAL;
            }
            if hres < 0 {
                break 'error;
            }
        } else {
            // use one second blocks for interleaving if no video present
            lSampleInc = AVIStreamTimeToSample(pInStreams[0], 1_000_000);
        }

        // create output streams
        curStream = 0;
        while curStream < nStreams {
            AVIStreamInfoW(pInStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);

            sInfo.dwInitialFrames = 0;
            if dwInterleave != 0 && curStream > 0 && sInfo.fccType != streamtypeVIDEO {
                // 750 ms initial frames for non-video streams
                sInfo.dwInitialFrames = AVIStreamTimeToSample(pInStreams[0], 750) as DWORD;
            }

            hres = AVIFileCreateStreamW(pfile, &raw mut pOutStreams[curStream as usize], &raw mut sInfo);
            if !pOutStreams[curStream as usize].is_null() && hres >= 0 {
                // copy initial format for this stream
                lBufferSize = cbBuffer;
                hres = AVIStreamReadFormat(
                    pInStreams[curStream as usize],
                    sInfo.dwStart as LONG,
                    lpBuffer,
                    &raw mut lBufferSize,
                );
                if hres < 0 {
                    break 'error;
                }
                hres = AVIStreamSetFormat(pOutStreams[curStream as usize], 0, lpBuffer, lBufferSize);
                if hres < 0 {
                    break 'error;
                }

                // try to copy stream handler data
                lBufferSize = cbBuffer;
                hres = AVIStreamReadData(
                    pInStreams[curStream as usize],
                    ckidSTREAMHANDLERDATA,
                    lpBuffer,
                    &raw mut lBufferSize,
                );
                if hres >= 0 && lBufferSize > 0 {
                    hres = AVIStreamWriteData(
                        pOutStreams[curStream as usize],
                        ckidSTREAMHANDLERDATA,
                        lpBuffer,
                        lBufferSize,
                    );
                    if hres < 0 {
                        break 'error;
                    }
                }

                if dwFileInitialFrames < sInfo.dwInitialFrames {
                    dwFileInitialFrames = sInfo.dwInitialFrames;
                }
                lReadBytes = AVIStreamSampleToSample(
                    pOutStreams[0],
                    pInStreams[curStream as usize],
                    sInfo.dwLength as LONG,
                );
                if lFileLength < lReadBytes {
                    lFileLength = lReadBytes;
                }
            } else {
                // creation of de-/compression stream interface failed
                WARN!("creation of (de-)compression stream failed for stream %d\n", curStream);
                AVIStreamRelease(pInStreams[curStream as usize]);
                // C: `if (curStream + 1 >= nStreams)` with a do/while that never terminates for
                // n <= 0 (it hangs on the last stream). The intent is to drop this stream and move
                // the later ones up one slot, which is what this does.
                if curStream + 1 < nStreams {
                    let mut k = curStream as usize;
                    while k + 1 < nStreams as usize {
                        pInStreams[k] = pInStreams[k + 1];
                        k += 1;
                    }
                }
                nStreams -= 1;
                curStream -= 1;
            }
            curStream += 1;
        } // create output streams for all input streams

        // have we still something to write, or lost everything?
        if nStreams <= 0 {
            break 'error;
        }

        if dwInterleave != 0 {
            let mut lCurFrame: LONG = (dwFileInitialFrames as LONG).wrapping_neg();

            // interleaved file
            if dwInterleave == 1 {
                AVIFileEndRecord(pfile);
            }

            while lCurFrame < lFileLength {
                curStream = 0;
                while curStream < nStreams {
                    'next_stream: {
                        let mut lLastSample: LONG;

                        hres = AVIStreamInfoW(pOutStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);
                        if hres < 0 {
                            break 'error;
                        }

                        // initial frames phase at the end for this stream?
                        if -(sInfo.dwInitialFrames as LONG) > lCurFrame {
                            break 'next_stream;
                        }

                        if (lFileLength - lSampleInc) <= lCurFrame {
                            lLastSample = AVIStreamLength(pInStreams[curStream as usize]);
                            lFirstVideo = lLastSample + AVIStreamStart(pInStreams[curStream as usize]);
                        } else {
                            if curStream != 0 {
                                let step: LONG = if sInfo.fccType == streamtypeVIDEO {
                                    dwInterleave as LONG
                                } else {
                                    lSampleInc
                                };
                                lFirstVideo = AVIStreamSampleToSample(
                                    pInStreams[curStream as usize],
                                    pInStreams[0],
                                    step
                                        .wrapping_add(sInfo.dwInitialFrames as LONG)
                                        .wrapping_add(lCurFrame),
                                );
                            } else {
                                lFirstVideo = lSampleInc
                                    .wrapping_add(sInfo.dwInitialFrames as LONG)
                                    .wrapping_add(lCurFrame);
                            }

                            lLastSample = AVIStreamEnd(pInStreams[curStream as usize]);
                            if lLastSample <= lFirstVideo {
                                lFirstVideo = lLastSample;
                            }
                        }

                        // copy needed samples now
                        WARN!(
                            "copy from stream %d samples %ld to %ld...\n",
                            curStream,
                            lStart[curStream as usize],
                            lFirstVideo
                        );
                        while lFirstVideo > lStart[curStream as usize] {
                            let mut flags: DWORD = 0;

                            // copy format in case it can change
                            lBufferSize = cbBuffer;
                            hres = AVIStreamReadFormat(
                                pInStreams[curStream as usize],
                                lStart[curStream as usize],
                                lpBuffer,
                                &raw mut lBufferSize,
                            );
                            if hres < 0 {
                                break 'error;
                            }
                            AVIStreamSetFormat(
                                pOutStreams[curStream as usize],
                                lStart[curStream as usize],
                                lpBuffer,
                                lBufferSize,
                            );

                            // try to read data until we got it, or error
                            loop {
                                hres = AVIStreamRead(
                                    pInStreams[curStream as usize],
                                    lStart[curStream as usize],
                                    lFirstVideo - lStart[curStream as usize],
                                    lpBuffer,
                                    cbBuffer,
                                    &raw mut lReadBytes,
                                    &raw mut lReadSamples,
                                );
                                if hres != AVIERR_BUFFERTOOSMALL {
                                    break;
                                }
                                // C: lpBuffer = realloc(...) then NULL-check, leaking the old block.
                                let grown = realloc(lpBuffer, (cbBuffer as usize) * 2);
                                if grown.is_null() {
                                    hres = AVIERR_MEMORY;
                                    break;
                                }
                                cbBuffer *= 2;
                                lpBuffer = grown;
                            }
                            if FAILED(hres) {
                                break 'error;
                            }

                            if AVIStreamIsKeyFrame(pInStreams[curStream as usize], sInfo.dwStart as LONG) != 0 {
                                flags = AVIIF_KEYFRAME;
                            }
                            hres = AVIStreamWrite(
                                pOutStreams[curStream as usize],
                                -1,
                                lReadSamples,
                                lpBuffer,
                                lReadBytes,
                                flags,
                                core::ptr::null_mut(),
                                core::ptr::null_mut(),
                            );
                            if hres < 0 {
                                break 'error;
                            }

                            lStart[curStream as usize] += lReadSamples;
                        }
                        lStart[curStream as usize] = lFirstVideo;
                    } // stream by stream

                    curStream += 1;
                }

                // need to close this block?
                if dwInterleave == 1 {
                    hres = AVIFileEndRecord(pfile);
                    if hres < 0 {
                        break;
                    }
                }

                // show progress
                let progress = MulDiv(
                    (dwFileInitialFrames as LONG + lCurFrame) as i32,
                    100,
                    (dwFileInitialFrames as LONG + lFileLength) as i32,
                );
                if callback(progress) != 0 {
                    hres = AVIERR_USERABORT;
                    break;
                }
                lCurFrame += lSampleInc;
            } // copy frame by frame
        } else {
            // non-interleaved file
            curStream = 0;
            while curStream < nStreams {
                // show progress
                if callback(MulDiv(curStream, 100, nStreams)) != 0 {
                    hres = AVIERR_USERABORT;
                    break 'error;
                }

                AVIStreamInfoW(pInStreams[curStream as usize], &raw mut sInfo, ::core::mem::size_of::<AVISTREAMINFOW>() as LONG);

                if sInfo.dwSampleSize != 0 {
                    // sample-based data like audio
                    while sInfo.dwStart < sInfo.dwLength {
                        let mut lSamples: LONG = (cbBuffer as DWORD / sInfo.dwSampleSize) as LONG;

                        // copy format in case it can change
                        lBufferSize = cbBuffer;
                        hres = AVIStreamReadFormat(
                            pInStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            &raw mut lBufferSize,
                        );
                        if hres < 0 {
                            break 'error;
                        }
                        AVIStreamSetFormat(
                            pOutStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            lBufferSize,
                        );

                        // limit to stream boundaries
                        if lSamples != (sInfo.dwLength - sInfo.dwStart) as LONG {
                            lSamples = (sInfo.dwLength - sInfo.dwStart) as LONG;
                        }

                        // now try to read until we get it, or an error occurs
                        loop {
                            lReadBytes = cbBuffer;
                            lReadSamples = 0;
                            hres = AVIStreamRead(
                                pInStreams[curStream as usize],
                                sInfo.dwStart as LONG,
                                lSamples,
                                lpBuffer,
                                cbBuffer,
                                &raw mut lReadBytes,
                                &raw mut lReadSamples,
                            );
                            if hres != AVIERR_BUFFERTOOSMALL {
                                break;
                            }
                            let grown = realloc(lpBuffer, (cbBuffer as usize) * 2);
                            if grown.is_null() {
                                hres = AVIERR_MEMORY;
                                break;
                            }
                            cbBuffer *= 2;
                            lpBuffer = grown;
                        }
                        if FAILED(hres) {
                            break 'error;
                        }
                        if lReadSamples != 0 {
                            sInfo.dwStart += lReadSamples as DWORD;
                            hres = AVIStreamWrite(
                                pOutStreams[curStream as usize],
                                -1,
                                lReadSamples,
                                lpBuffer,
                                lReadBytes,
                                0,
                                core::ptr::null_mut(),
                                core::ptr::null_mut(),
                            );
                            if hres < 0 {
                                break 'error;
                            }

                            // show progress
                            if callback(
                                MulDiv(sInfo.dwStart as i32, 100, (nStreams as DWORD * sInfo.dwLength) as i32)
                                    + MulDiv(curStream, 100, nStreams),
                            ) != 0
                            {
                                hres = AVIERR_USERABORT;
                                break 'error;
                            }
                        } else if (sInfo.dwLength - sInfo.dwStart) != 1 {
                            hres = AVIERR_FILEREAD;
                            break 'error;
                        }
                    }
                } else {
                    // block-based data like video
                    while sInfo.dwStart < sInfo.dwLength {
                        let mut flags: DWORD = 0;

                        // copy format in case it can change
                        lBufferSize = cbBuffer;
                        hres = AVIStreamReadFormat(
                            pInStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            &raw mut lBufferSize,
                        );
                        if hres < 0 {
                            break 'error;
                        }
                        AVIStreamSetFormat(
                            pOutStreams[curStream as usize],
                            sInfo.dwStart as LONG,
                            lpBuffer,
                            lBufferSize,
                        );

                        // try to read block and resize buffer if necessary
                        loop {
                            lReadSamples = 0;
                            lReadBytes = cbBuffer;
                            hres = AVIStreamRead(
                                pInStreams[curStream as usize],
                                sInfo.dwStart as LONG,
                                1,
                                lpBuffer,
                                cbBuffer,
                                &raw mut lReadBytes,
                                &raw mut lReadSamples,
                            );
                            if hres != AVIERR_BUFFERTOOSMALL {
                                break;
                            }
                            let grown = realloc(lpBuffer, (cbBuffer as usize) * 2);
                            if grown.is_null() {
                                hres = AVIERR_MEMORY;
                                break;
                            }
                            cbBuffer *= 2;
                            lpBuffer = grown;
                        }
                        if FAILED(hres) {
                            break 'error;
                        }
                        if lReadSamples != 1 {
                            hres = AVIERR_FILEREAD;
                            break 'error;
                        }

                        if AVIStreamIsKeyFrame(pInStreams[curStream as usize], sInfo.dwStart as LONG) != 0 {
                            flags = AVIIF_KEYFRAME;
                        }
                        hres = AVIStreamWrite(
                            pOutStreams[curStream as usize],
                            -1,
                            lReadSamples,
                            lpBuffer,
                            lReadBytes,
                            flags,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                        );
                        if hres < 0 {
                            break 'error;
                        }

                        // show progress
                        if callback(
                            MulDiv(sInfo.dwStart as i32, 100, (nStreams as DWORD * sInfo.dwLength) as i32)
                                + MulDiv(curStream, 100, nStreams),
                        ) != 0
                        {
                            hres = AVIERR_USERABORT;
                            break 'error;
                        }
                        sInfo.dwStart += 1;
                    } // copy all blocks
                }
                curStream += 1;
            } // copy data stream by stream
        }
    } // 'error

    // error:
    free(lpBuffer);
    if !pfile.is_null() {
        for curStream in 0..nStreams {
            if !pOutStreams[curStream as usize].is_null() {
                AVIStreamRelease(pOutStreams[curStream as usize]);
            }
            if !pInStreams[curStream as usize].is_null() {
                AVIStreamRelease(pInStreams[curStream as usize]);
            }
        }
        AVIFileRelease(pfile);
    }

    hres
}
