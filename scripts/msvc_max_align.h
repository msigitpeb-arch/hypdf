/* MSVC defines max_align_t only for C++, and the libclang package ships without
   clang's own stddef.h. The Rust binding for MuPDF needs the type. */
typedef double max_align_t;
