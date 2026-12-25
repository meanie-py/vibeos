/* The MS CRT classifiers sdk/lib/crt/math/libm.h maps isnan/isnanf to; the host libc has
 * neither name. Plain C, so the reference does not borrow from the subject. */
int _isnan(double x) { return x != x; }
int _isnanf(float x) { return x != x; }
