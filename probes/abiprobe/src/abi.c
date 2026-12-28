/* The C side of abiprobe: structs returned and passed by value. */
struct S1 { unsigned char a; };
struct S2 { unsigned short a; };
struct S3 { unsigned char a, b, c; };
struct S4 { unsigned a; };
struct S5 { unsigned char a[5]; };
struct S6 { unsigned short a, b, c; };
struct S7 { unsigned char a[7]; };
struct S8 { unsigned a, b; };
struct S8d { double d; };
struct S8f { float a, b; };
struct S4f { float a; };
struct S12 { unsigned a, b, c; };

struct S1 c_ret1(void) { struct S1 s = { 0x11 }; return s; }
struct S2 c_ret2(void) { struct S2 s = { 0x1122 }; return s; }
struct S3 c_ret3(void) { struct S3 s = { 0x11, 0x22, 0x33 }; return s; }
struct S4 c_ret4(void) { struct S4 s = { 0x11223344 }; return s; }
struct S5 c_ret5(void) { struct S5 s = { { 0x11, 0x22, 0x33, 0x44, 0x55 } }; return s; }
struct S6 c_ret6(void) { struct S6 s = { 0x1122, 0x3344, 0x5566 }; return s; }
struct S7 c_ret7(void) { struct S7 s = { { 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77 } }; return s; }
struct S8 c_ret8(void) { struct S8 s = { 0x11223344, 0x55667788 }; return s; }
struct S8d c_ret8d(void) { struct S8d s = { 1.5 }; return s; }
struct S8f c_ret8f(void) { struct S8f s = { 1.5f, -2.25f }; return s; }
struct S4f c_ret4f(void) { struct S4f s = { 3.75f }; return s; }
struct S12 c_ret12(void) { struct S12 s = { 1, 2, 3 }; return s; }

/* Arguments: a struct between two integers, to show a shifted register. */
unsigned c_arg3(unsigned x, struct S3 s, unsigned y) { return x + s.a + s.b + s.c + y; }
unsigned c_arg8(unsigned x, struct S8 s, unsigned y) { return x + s.a + s.b + y; }
unsigned c_arg12(unsigned x, struct S12 s, unsigned y) { return x + s.a + s.b + s.c + y; }

/* C calling Rust: the values come back through C, as numbers. */
struct S1 rust_ret1(void);
struct S3 rust_ret3(void);
struct S5 rust_ret5(void);
struct S7 rust_ret7(void);
struct S8 rust_ret8(void);
struct S8d rust_ret8d(void);
struct S12 rust_ret12(void);
unsigned rust_arg8(unsigned x, struct S8 s, unsigned y);

unsigned c_calls_rust(void)
{
    unsigned bad = 0;
    struct S1 s1 = rust_ret1();
    struct S3 s3 = rust_ret3();
    struct S5 s5 = rust_ret5();
    struct S7 s7 = rust_ret7();
    struct S8 s8 = rust_ret8();
    struct S8d s8d = rust_ret8d();
    struct S12 s12 = rust_ret12();
    struct S8 arg = { 100, 20 };
    int i;

    if (s1.a != 0xA1) bad |= 1;
    if (s3.a != 0xA1 || s3.b != 0xA2 || s3.c != 0xA3) bad |= 2;
    for (i = 0; i < 5; i++) if (s5.a[i] != 0xB1 + i) bad |= 4;
    for (i = 0; i < 7; i++) if (s7.a[i] != 0xC1 + i) bad |= 8;
    if (s8.a != 0xDEADBEEF || s8.b != 0x01020304) bad |= 16;
    if (s8d.d != 2.5) bad |= 32;
    if (s12.a != 7 || s12.b != 8 || s12.c != 9) bad |= 64;
    if (rust_arg8(1000, arg, 3) != 1123) bad |= 128;
    return bad;
}
