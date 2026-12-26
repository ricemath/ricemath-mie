/* Own declarations for the 64-bit Windows Excel C interface; no SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL supports 64-bit Windows only
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest union member occupies 24 bytes; the 4-byte tag follows it.
 * Eight-byte union alignment rounds 28 bytes to a 32-byte XLOPER12. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256,
       xlerrNA = 42,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xltypeMask = 0x0fff, xlSpecial = 0x4000, xlFree = xlSpecial, xlGetName = xlSpecial | 9,
       xlCoerce = xlSpecial | 2, xlfRegister = 149 };
#define ARGS_COUNT "x"
#define ARGS_COEFF "x,m"
#define TYPE_COUNT "QB$"
#define TYPE_COEFF "QBQ$"
#endif
