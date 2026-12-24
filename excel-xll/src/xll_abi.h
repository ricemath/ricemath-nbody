#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interoperability declarations, for 64-bit Windows only. No SDK header used.
 * The largest union member is a single reference: a 2-byte count, 2-byte
 * alignment gap and four 4-byte coordinates. Union alignment is 8, giving
 * 24 bytes; xltype follows at 24 and trailing alignment gives 32 bytes. */
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t w;
        int32_t err;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XCHAR) == 2 && sizeof(void *) == 8, "Windows x64 ABI");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
typedef int (WINAPI *Excel12v)(int, XLOPER12 *, int, XLOPER12 **);
#endif
