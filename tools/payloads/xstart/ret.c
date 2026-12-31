/* A program without a C runtime, whose entry point returns. */
unsigned long __stdcall start(void *peb) { (void)peb; return 42; }
