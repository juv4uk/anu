
#if defined(__wasi__)
#include <errno.h>
#include <stdarg.h>
#include <unistd.h>
#else
#include <stdio.h>
#endif
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <limits.h>
#include <stdint.h>
#include <inttypes.h>

typedef struct Value Value;
typedef enum { TAG_NIL, TAG_INT, TAG_SYM, TAG_CONS, TAG_I32_BUFFER, TAG_CLOSURE, TAG_BUILTIN, TAG_RATIONAL, TAG_STRING, TAG_PREDICATE_BIT, TAG_DOMAIN_IDENTITY } Tag;
struct Value {
    Tag tag;
    union {
        int64_t i;
        const char *sym;
        struct { Value *car; Value *cdr; } cons;
        struct { int32_t *data; size_t len; } i32_buffer;
        struct { Value *(*fn)(Value *args, Value *env); Value *env; } closure;
        struct { const char *name; Value *(*fn)(Value *args, Value *env); } builtin;
        uint8_t predicate_bit;
        struct { uint8_t width; uint8_t packed_bits; } domain_identity;
        struct { int64_t num; int64_t den; } rat;
        const char *str;
    } u;
};
#if defined(__wasi__)
_Static_assert(sizeof(void *) == 4, "WASI backend requires wasm32 pointers");
_Static_assert(sizeof(size_t) == 4, "WASI backend requires wasm32 size_t");
_Static_assert(sizeof(Tag) == 4, "WASI backend requires a 32-bit C enum Tag");
_Static_assert(sizeof(int32_t) == 4, "CML I32 buffers require 32-bit int32_t");
_Static_assert(sizeof(int64_t) == 8, "CML integers require 64-bit int64_t");
_Static_assert(offsetof(Value, u) == 8, "unexpected wasm32 CML Value union offset");
_Static_assert(sizeof(Value) == 24, "unexpected wasm32 CML Value layout");

static void cml_wasi_write_all(int fd, const char *data, size_t length) {
    while (length != 0) {
        ssize_t written = write(fd, data, length);
        if (written < 0) {
            if (errno == EINTR) continue;
            return;
        }
        if (written == 0) return;
        data += written;
        length -= (size_t)written;
    }
}

static void cml_wasi_write_u64(int fd, uint64_t value) {
    char digits[20];
    size_t length = 0;
    do {
        digits[length++] = (char)('0' + value % 10);
        value /= 10;
    } while (value != 0);
    while (length != 0) cml_wasi_write_all(fd, &digits[--length], 1);
}

static void cml_wasi_write_i64(int fd, int64_t value) {
    uint64_t magnitude;
    if (value < 0) {
        cml_wasi_write_all(fd, "-", 1);
        magnitude = (uint64_t)(-(value + 1)) + UINT64_C(1);
    } else {
        magnitude = (uint64_t)value;
    }
    cml_wasi_write_u64(fd, magnitude);
}

static void cml_wasi_write_string(int fd, const char *value) {
    if (value == NULL) value = "(null)";
    cml_wasi_write_all(fd, value, strlen(value));
}

static void cml_wasi_vprintf_fd(int fd, const char *format, va_list arguments) {
    while (*format != '\0') {
        if (*format != '%') {
            const char *start = format;
            while (*format != '\0' && *format != '%') ++format;
            cml_wasi_write_all(fd, start, (size_t)(format - start));
            continue;
        }
        ++format;
        if (*format == '%') {
            cml_wasi_write_all(fd, "%", 1);
            ++format;
            continue;
        }
        int is_long = 0;
        while (*format == 'l') { is_long = 1; ++format; }
        switch (*format++) {
            case 's': cml_wasi_write_string(fd, va_arg(arguments, const char *)); break;
            case 'd':
            case 'i':
                if (is_long) cml_wasi_write_i64(fd, va_arg(arguments, int64_t));
                else cml_wasi_write_i64(fd, (int64_t)va_arg(arguments, int));
                break;
            case 'u':
                if (is_long) cml_wasi_write_u64(fd, va_arg(arguments, uint64_t));
                else cml_wasi_write_u64(fd, (uint64_t)va_arg(arguments, unsigned int));
                break;
            default: cml_wasi_write_all(fd, "<?>", 3); break;
        }
    }
}

static void cml_wasi_printf_fd(int fd, const char *format, ...) {
    va_list arguments;
    va_start(arguments, format);
    cml_wasi_vprintf_fd(fd, format, arguments);
    va_end(arguments);
}

static void cml_wasi_printf(const char *format, ...) {
    va_list arguments;
    va_start(arguments, format);
    cml_wasi_vprintf_fd(STDOUT_FILENO, format, arguments);
    va_end(arguments);
}

static int cml_wasi_putchar(int character) {
    char byte = (char)character;
    cml_wasi_write_all(STDOUT_FILENO, &byte, 1);
    return (unsigned char)byte;
}

#define printf cml_wasi_printf
#define putchar cml_wasi_putchar
#endif

static Value NIL_V = { TAG_NIL, { .i = 0 } };
/* Canonical `t` as an ordinary Symbol, not a manufactured Tag::True
 * primitive -- 2026-09-04, applying the owner's paradigm (substrates
 * witness my-lisp's semantics, never invent their own; see
 * docs/language-core-axioms.md's G1/G6/G7 boundary note in my-lisp).
 * Same fix shape already proven in fpga-lisp's RTL and wsm-my-lisp's
 * asm nucleus: t goes through the exact same representation any other
 * interned symbol already uses. Every existing `&TRUE_V` call site is
 * left untouched -- only what TRUE_V itself is changes. */
static Value TRUE_V = { TAG_SYM, { .sym = "T" } };
static Value *global_env = &NIL_V;

static void runtime_error(const char *kind, const char *detail);
/* COMPILER-08: optional bounded heap. Default unbounded (SIZE_MAX).
 * Compile with -DCML_HEAP_LIMIT=N to cap total bytes from checked_malloc. */
#ifndef CML_HEAP_LIMIT
#define CML_HEAP_LIMIT ((size_t)-1)
#endif
static size_t cml_bytes_allocated = 0;
static void *checked_malloc(size_t bytes) {
    size_t need = bytes == 0 ? 1 : bytes;
    if (CML_HEAP_LIMIT != ((size_t)-1)) {
        if (cml_bytes_allocated > CML_HEAP_LIMIT || need > CML_HEAP_LIMIT - cml_bytes_allocated)
            runtime_error("OutOfMemory", "C backend heap limit exceeded");
    }
    void *memory = malloc(need);
    if (memory == NULL) runtime_error("OutOfMemory", "C backend heap allocation");
    cml_bytes_allocated += need;
    return memory;
}

static Value *mk_int(int64_t n) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_INT; v->u.i = n; return v; }
static Value *mk_sym(const char *s) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_SYM; v->u.sym = s; return v; }
static Value *mk_cons(Value *a, Value *b) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_CONS; v->u.cons.car = a; v->u.cons.cdr = b; return v; }
static Value *mk_i32_buffer(const int32_t *data, size_t len) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_I32_BUFFER; v->u.i32_buffer.data = checked_malloc(len * sizeof(int32_t)); v->u.i32_buffer.len = len; memcpy(v->u.i32_buffer.data, data, len * sizeof(int32_t)); return v; }
static Value *mk_closure(Value *(*fn)(Value*, Value*), Value *env) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_CLOSURE; v->u.closure.fn = fn; v->u.closure.env = env; return v; }
static Value *mk_builtin(const char *name, Value *(*fn)(Value*, Value*)) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_BUILTIN; v->u.builtin.name = name; v->u.builtin.fn = fn; return v; }
/* Current SENS D1 is an exact one-bit domain value, not NIL, integer 0/1,
 * a one-element list, a symbol, or host/C truth. This is a backend-private
 * carrier only; SENS still owns when a computation has D1 semantics. */
static Value *mk_predicate_bit(int bit) {
    if (bit != 0 && bit != 1) runtime_error("Type", "PredicateBit must be exactly 0 or 1");
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_PREDICATE_BIT;
    v->u.predicate_bit = (uint8_t)bit;
    return v;
}
static Value *mk_string(const char *s) { Value *v = checked_malloc(sizeof(Value)); v->tag = TAG_STRING; v->u.str = s; return v; }

/* Exact-domain program-data carrier for the C1 driver. This is representation
 * only: width/payload are preserved exactly; no compiler role or mechanism is
 * selected here. */
static Value *mk_domain_identity(uint8_t width, uint8_t packed_bits) {
    if (width < 1 || width > 8) runtime_error("Type", "DomainIdentity width must be 1..8");
    uint16_t limit = (uint16_t)1u << width;
    if ((uint16_t)packed_bits >= limit)
        runtime_error("Type", "DomainIdentity payload exceeds declared width");
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_DOMAIN_IDENTITY;
    v->u.domain_identity.width = width;
    v->u.domain_identity.packed_bits = packed_bits;
    return v;
}

static Value *domain_identity_shape(Value *identity) {
    if (identity->tag != TAG_DOMAIN_IDENTITY)
        runtime_error("Type", "domain identity shape expects exact DomainIdentity");
    uint8_t width = identity->u.domain_identity.width;
    uint8_t bits = identity->u.domain_identity.packed_bits;
    Value *bit_list = &NIL_V;
    /* cons prepends, so consume packed bits LSB->MSB to materialize the
     * source-order list MSB-first, matching SENS domain_identity_shape_mechanism. */
    for (uint8_t index = 0; index < width; ++index) {
        bit_list = mk_cons(mk_predicate_bit((bits >> index) & 1u), bit_list);
    }
    return mk_cons(mk_int(width), mk_cons(bit_list, &NIL_V));
}


static int64_t checked_i64_add(int64_t a, int64_t b);
static int64_t checked_i64_sub(int64_t a, int64_t b);

static uint64_t rational_gcd(int64_t a, int64_t b) {
    uint64_t left = a < 0 ? (uint64_t)(-(a + 1)) + UINT64_C(1) : (uint64_t)a;
    uint64_t right = b < 0 ? (uint64_t)(-(b + 1)) + UINT64_C(1) : (uint64_t)b;
    while (right != 0) { uint64_t t = left % right; left = right; right = t; }
    return left;
}

static int64_t rational_checked_mul(int64_t a, int64_t b) {
    // Contract 3.0 named kind: NumericOverflow
    if (a > 0) {
        if (b > 0) { if (a > INT64_MAX / b) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
        else if (b < 0) { if (b < INT64_MIN / a) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
    } else if (a < 0) {
        if (b > 0) { if (a < INT64_MIN / b) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
        else if (b < 0) { if (a != 0 && b < INT64_MAX / a) runtime_error("NumericOverflow", "rational numerator/denominator overflow"); }
    }
    return a * b;
}

// Build a normalized rational: denominator normalized positive (a negative
// value lives in the numerator), and both divided by their gcd. Values that
// reduce to an integer are not collapsed here -- they stay TAG_RATIONAL so
// the printed form is stable and the exact denominator is preserved -- but a
// zero denominator is a hard Type error, matching the WSM exact-arithmetic
// contract.
static Value *mk_rational(int64_t num, int64_t den) {
    if (den == 0) runtime_error("Type", "rational denominator is zero");
    if (den < 0) {
        num = rational_checked_mul(num, -1);
        den = rational_checked_mul(den, -1);
    }
    uint64_t g = rational_gcd(num, den);
    if (g != 0) {
        int64_t signed_g = (int64_t)g;
        num /= signed_g;
        den /= signed_g;
    }
    Value *v = checked_malloc(sizeof(Value));
    v->tag = TAG_RATIONAL;
    v->u.rat.num = num;
    v->u.rat.den = den;
    return v;
}

static int rat_is_integer(Value *v) { return v->tag == TAG_RATIONAL && v->u.rat.den == 1; }

static Value *v_rat_add(Value *a, Value *b) {
    int64_t n = checked_i64_add(rational_checked_mul(a->u.rat.num, b->u.rat.den), rational_checked_mul(b->u.rat.num, a->u.rat.den));
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.den);
    return mk_rational(n, d);
}
static Value *v_rat_sub(Value *a, Value *b) {
    int64_t n = checked_i64_sub(rational_checked_mul(a->u.rat.num, b->u.rat.den), rational_checked_mul(b->u.rat.num, a->u.rat.den));
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.den);
    return mk_rational(n, d);
}
static Value *v_rat_mul(Value *a, Value *b) {
    int64_t n = rational_checked_mul(a->u.rat.num, b->u.rat.num);
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.den);
    return mk_rational(n, d);
}
static Value *v_rat_div(Value *a, Value *b) {
    if (b->u.rat.num == 0) runtime_error("DivisionByZero", "rational division by zero");
    int64_t n = rational_checked_mul(a->u.rat.num, b->u.rat.den);
    int64_t d = rational_checked_mul(a->u.rat.den, b->u.rat.num);
    return mk_rational(n, d);
}

static Value *v_car(Value *v) { return v->u.cons.car; }
static Value *v_cdr(Value *v) { return v->u.cons.cdr; }
static int is_atom(Value *v) { return v->tag != TAG_CONS; }

static Value *relation_record(const char *kind, const char *value) {
    return mk_cons(mk_sym(kind), mk_cons(mk_sym(value), &NIL_V));
}

/// Truthy result for primitives per corpus: (1) for true, (0) for false, () for nil/false in atom?.
static Value *truthy_val(int same) {
    return same ? mk_cons(mk_int(1), &NIL_V) : mk_cons(mk_int(0), &NIL_V);
}

static Value *falsy_val(void) {
    return &NIL_V;
}

static Value *v_structural_kind(Value *v) {
    if (v->tag == TAG_NIL) return &NIL_V;           // nil -> ()
    if (!is_atom(v)) return truthy_val(0);          // pair -> (0)
    return truthy_val(1);                           // atom -> (1)
}

static Value *identity_relation(int same) {
    return truthy_val(same);
}

static Value *structural_relation(int same) {
    return truthy_val(same);
}

static int v_eq_same(Value *a, Value *b) {
    if (a->tag != b->tag) return 0;
    switch (a->tag) {
        case TAG_NIL: return 1;
        case TAG_INT: return a->u.i == b->u.i;
        case TAG_RATIONAL:
            return rational_checked_mul(a->u.rat.num, b->u.rat.den)
                == rational_checked_mul(b->u.rat.num, a->u.rat.den);
        case TAG_SYM: return strcmp(a->u.sym, b->u.sym) == 0;
        case TAG_STRING: return strcmp(a->u.str, b->u.str) == 0;
        case TAG_PREDICATE_BIT: return a->u.predicate_bit == b->u.predicate_bit;
        case TAG_DOMAIN_IDENTITY:
            return a->u.domain_identity.width == b->u.domain_identity.width
                && a->u.domain_identity.packed_bits == b->u.domain_identity.packed_bits;
        default: return a == b;
    }
}

static Value *v_eq(Value *a, Value *b) {
    return truthy_val(v_eq_same(a, b));
}

/* Current exact-domain predicate mechanisms. They are deliberately separate
 * from the historical builtin/DomainIdentity mechanisms below, whose observable result
 * carrier remains the compatibility (1)/(0) list representation. */
static Value *v_atom_predicate(Value *v) {
    return mk_predicate_bit(is_atom(v));
}

static Value *v_eq_predicate(Value *a, Value *b) {
    if (a->tag == TAG_CONS || b->tag == TAG_CONS) runtime_error("Type", "eq");
    return mk_predicate_bit(v_eq_same(a, b));
}

static int v_equal_p(Value *a, Value *b) {
    if (a->tag != b->tag) return 0;
    switch (a->tag) {
        case TAG_NIL: return 1;
        case TAG_INT: return a->u.i == b->u.i;
        case TAG_RATIONAL: return rational_checked_mul(a->u.rat.num, b->u.rat.den) == rational_checked_mul(b->u.rat.num, a->u.rat.den);
        case TAG_SYM: return strcmp(a->u.sym, b->u.sym) == 0;
        case TAG_DOMAIN_IDENTITY:
            return a->u.domain_identity.width == b->u.domain_identity.width
                && a->u.domain_identity.packed_bits == b->u.domain_identity.packed_bits;
        case TAG_PREDICATE_BIT: return a->u.predicate_bit == b->u.predicate_bit;
        case TAG_CONS: return v_equal_p(a->u.cons.car, b->u.cons.car) && v_equal_p(a->u.cons.cdr, b->u.cons.cdr);
        case TAG_I32_BUFFER:
            if (a->u.i32_buffer.len != b->u.i32_buffer.len) return 0;
            for (size_t i = 0; i < a->u.i32_buffer.len; i++) if (a->u.i32_buffer.data[i] != b->u.i32_buffer.data[i]) return 0;
            return 1;
        default: return a == b;
    }
}

// If either operand is rational, compute exactly using cross-multiplication;
// otherwise use plain fixnum traces, preserving the existing fast path.
static Value *to_rational(Value *v) {
    if (v->tag == TAG_RATIONAL) return v;
    if (v->tag == TAG_INT) return mk_rational(v->u.i, 1);
    return NULL;
}

// Backend mechanism for semantic 1014. The semantic identity/result domain
// remains upstream-owned; this projection returns exact numeric 0/1 rather
// than C truth or Lisp t/nil. Cross multiplication preserves exact rational
// ordering within this backend's existing checked-long representation.
static Value *v_exact_q_lt(Value *a, Value *b) {
    if ((a->tag != TAG_INT && a->tag != TAG_RATIONAL) ||
        (b->tag != TAG_INT && b->tag != TAG_RATIONAL))
        runtime_error("Type", "<");
    int64_t a_num = a->tag == TAG_INT ? a->u.i : a->u.rat.num;
    int64_t a_den = a->tag == TAG_INT ? 1 : a->u.rat.den;
    int64_t b_num = b->tag == TAG_INT ? b->u.i : b->u.rat.num;
    int64_t b_den = b->tag == TAG_INT ? 1 : b->u.rat.den;
    int64_t left = rational_checked_mul(a_num, b_den);
    int64_t right = rational_checked_mul(b_num, a_den);
    return mk_int(left < right ? 1 : 0);
}
static int64_t checked_i64_add(int64_t a, int64_t b) {
    if ((b > 0 && a > INT64_MAX - b) || (b < 0 && a < INT64_MIN - b))
        runtime_error("NumericOverflow", "integer addition overflow");
    return a + b;
}
static int64_t checked_i64_sub(int64_t a, int64_t b) {
    if ((b < 0 && a > INT64_MAX + b) || (b > 0 && a < INT64_MIN + b))
        runtime_error("NumericOverflow", "integer subtraction overflow");
    return a - b;
}
static int64_t checked_i64_mul(int64_t a, int64_t b) {
    if (a > 0) {
        if (b > 0) { if (a > INT64_MAX / b) runtime_error("NumericOverflow", "integer multiplication overflow"); }
        else if (b < 0) { if (b < INT64_MIN / a) runtime_error("NumericOverflow", "integer multiplication overflow"); }
    } else if (a < 0) {
        if (b > 0) { if (a < INT64_MIN / b) runtime_error("NumericOverflow", "integer multiplication overflow"); }
        else if (b < 0) { if (a != 0 && b < INT64_MAX / a) runtime_error("NumericOverflow", "integer multiplication overflow"); }
    }
    return a * b;
}
static Value *v_add(Value *a, Value *b) {
    if (a->tag == TAG_RATIONAL || b->tag == TAG_RATIONAL)
        return v_rat_add(to_rational(a), to_rational(b));
    return mk_int(checked_i64_add(a->u.i, b->u.i));
}
static Value *v_sub(Value *a, Value *b) {
    if (a->tag == TAG_RATIONAL || b->tag == TAG_RATIONAL)
        return v_rat_sub(to_rational(a), to_rational(b));
    return mk_int(checked_i64_sub(a->u.i, b->u.i));
}

static void runtime_error(const char *kind, const char *detail) {
#if defined(__wasi__)
    cml_wasi_printf_fd(STDERR_FILENO, "%s: %s\n", kind, detail);
    _Exit(1);
#else
    fprintf(stderr, "%s: %s\n", kind, detail);
    exit(1);
#endif
}

static int list_length(Value *args) {
    int length = 0;
    while (args->tag == TAG_CONS) { length++; args = v_cdr(args); }
    if (args->tag != TAG_NIL) runtime_error("Type", "call arguments must form a proper list");
    return length;
}

static void require_arity(Value *args, int expected, const char *name) {
    if (list_length(args) != expected) runtime_error("Arity", name);
}

static void require_min_arity(Value *args, int minimum, const char *name) {
    if (list_length(args) < minimum) runtime_error("Arity", name);
}

static void require_tag(Value *value, Tag expected, const char *name) {
    if (value->tag != expected) runtime_error("Type", name);
}

/* Mechanism seam for current exact COND (#609/#1663): D1:1 selects,
 * D1:0 skips, and structural EMPTY is the distinct no-witness non-selection.
 * Never use generic truthiness or numeric/list coercion here. */
static int require_predicate_bit(Value *value, const char *name) {
    if (value->tag != TAG_PREDICATE_BIT) runtime_error("Type", name);
    return value->u.predicate_bit == 1;
}

static Value *arg_at(Value *args, int index) {
    while (index-- > 0) args = v_cdr(args);
    return v_car(args);
}

static void require_number(Value *value, const char *name) {
    if (value->tag != TAG_INT && value->tag != TAG_RATIONAL) runtime_error("Type", name);
}

static Value *builtin_add(Value *args, Value *env) { (void)env; require_arity(args, 2, "+"); require_number(arg_at(args, 0), "+"); require_number(arg_at(args, 1), "+"); return v_add(arg_at(args, 0), arg_at(args, 1)); }
static Value *builtin_subtract(Value *args, Value *env) {
    (void)env;
    require_min_arity(args, 1, "-");
    Value *result = arg_at(args, 0);
    require_number(result, "-");
    args = v_cdr(args);
    if (args->tag == TAG_NIL) {
        if (result->tag == TAG_RATIONAL)
            return mk_rational(rational_checked_mul(result->u.rat.num, -1), result->u.rat.den);
        return mk_int(checked_i64_sub(0, result->u.i));
    }
    while (args->tag == TAG_CONS) {
        Value *operand = v_car(args);
        require_number(operand, "-");
        result = v_sub(result, operand);
        args = v_cdr(args);
    }
    return result;
}
static Value *builtin_mul(Value *args, Value *env) {
    (void)env;
    require_min_arity(args, 2, "*");
    Value *result = arg_at(args, 0);
    require_number(result, "*");
    args = v_cdr(args);
    while (args->tag == TAG_CONS) {
        Value *operand = v_car(args);
        require_number(operand, "*");
        if (result->tag == TAG_RATIONAL || operand->tag == TAG_RATIONAL)
            result = v_rat_mul(to_rational(result), to_rational(operand));
        else result = mk_int(checked_i64_mul(result->u.i, operand->u.i));
        args = v_cdr(args);
    }
    return result;
}
static Value *builtin_div(Value *args, Value *env) {
    (void)env;
    require_min_arity(args, 2, "/");
    Value *result = arg_at(args, 0);
    require_number(result, "/");
    args = v_cdr(args);
    while (args->tag == TAG_CONS) {
        Value *operand = v_car(args);
        require_number(operand, "/");
        result = v_rat_div(to_rational(result), to_rational(operand));
        args = v_cdr(args);
    }
    return result;
}
/* Ratified SENS syntax wire SW\x01 decoder for C1 program-data.
 *
 * This is transport only. DomainCall is not a special runtime node on the
 * wire: it is a list whose head is TAG_DOMAIN_IDENTITY. The decoder therefore
 * cannot select a compiler role or backend mechanism. Unsupported/historical
 * tags fail closed.
 */
static uint64_t sw_get_varint(const uint8_t *bytes, size_t len, size_t *pos) {
    uint64_t value = 0;
    for (unsigned shift = 0; shift < 64; shift += 7) {
        if (*pos >= len) runtime_error("Wire", "truncated SW varint");
        uint8_t byte = bytes[(*pos)++];
        value |= ((uint64_t)(byte & 0x7fu)) << shift;
        if (byte < 0x80u) return value;
    }
    runtime_error("Wire", "overlong SW varint");
    return 0;
}

static Value *sw_decode_expr(const uint8_t *bytes, size_t len, size_t *pos, unsigned depth);

static Value *sw_decode_list(
    const uint8_t *bytes,
    size_t len,
    size_t *pos,
    size_t count,
    unsigned depth
) {
    if (count > len - *pos) runtime_error("Wire", "impossible SW list length");
    if (count > SIZE_MAX / sizeof(Value *))
        runtime_error("Wire", "SW list allocation overflow");
    Value **items = checked_malloc(count * sizeof(Value *));
    for (size_t i = 0; i < count; ++i)
        items[i] = sw_decode_expr(bytes, len, pos, depth + 1);

    Value *list = &NIL_V;
    for (size_t i = count; i > 0; --i)
        list = mk_cons(items[i - 1], list);
    free(items);
    return list;
}

static char *sw_decode_text(const uint8_t *bytes, size_t len, size_t *pos) {
    uint64_t raw_len = sw_get_varint(bytes, len, pos);
    if (raw_len > SIZE_MAX - 1) runtime_error("Wire", "SW text length overflow");
    size_t text_len = (size_t)raw_len;
    if (text_len > len - *pos) runtime_error("Wire", "truncated SW text");
    char *text = checked_malloc(text_len + 1);
    memcpy(text, bytes + *pos, text_len);
    text[text_len] = '\0';
    *pos += text_len;
    return text;
}

static Value *sw_decode_expr(const uint8_t *bytes, size_t len, size_t *pos, unsigned depth) {
    if (depth > 768u) runtime_error("Wire", "SW structure nesting limit exceeded");
    if (*pos >= len) runtime_error("Wire", "truncated SW expression");

    uint8_t tag = bytes[(*pos)++];
    if (tag < 0x40u) return mk_int((int64_t)tag);
    if (tag >= 0x40u && tag < 0x50u)
        return sw_decode_list(bytes, len, pos, (size_t)(tag - 0x40u), depth);

    switch (tag) {
        case 0x50u: {
            uint64_t raw_count = sw_get_varint(bytes, len, pos);
            if (raw_count > SIZE_MAX) runtime_error("Wire", "SW list length overflow");
            return sw_decode_list(bytes, len, pos, (size_t)raw_count, depth);
        }
        case 0x51u:
            runtime_error("Wire", "legacy byte identity is forbidden in current C1 program-data");
            return &NIL_V;
        case 0x52u: {
            uint64_t zigzag = sw_get_varint(bytes, len, pos);
            int64_t integer = (int64_t)(zigzag >> 1) ^ -(int64_t)(zigzag & 1u);
            return mk_int(integer);
        }
        case 0x53u:
            runtime_error("Wire", "floating SW number unsupported in current C1 nucleus");
            return &NIL_V;
        case 0x54u:
            runtime_error("Wire", "rational SW literal unsupported in current C1 nucleus");
            return &NIL_V;
        case 0x55u:
            return mk_string(sw_decode_text(bytes, len, pos));
        case 0x56u:
            return mk_sym(sw_decode_text(bytes, len, pos));
        case 0x57u: {
            Value *head = sw_decode_expr(bytes, len, pos, depth + 1);
            Value *tail = sw_decode_expr(bytes, len, pos, depth + 1);
            return mk_cons(head, tail);
        }
        case 0x58u:
            runtime_error("Wire", "resolved Local is forbidden in source-shaped C1 program-data");
            return &NIL_V;
        case 0x59u: {
            if (*pos + 2 > len) runtime_error("Wire", "truncated DomainIdentity");
            uint8_t width = bytes[(*pos)++];
            uint8_t payload = bytes[(*pos)++];
            if (width == 1) return mk_predicate_bit(payload);
            return mk_domain_identity(width, payload);
        }
        case 0x5au:
            runtime_error("Wire", "binary-number SW literal unsupported in current C1 nucleus");
            return &NIL_V;
        default:
            runtime_error("Wire", "unknown SENS SW tag");
            return &NIL_V;
    }
}

static Value *decode_sens_program_wire(const uint8_t *bytes, size_t len) {
    if (len < 4 || bytes[0] != 0x53u || bytes[1] != 0x57u || bytes[2] != 0x01u)
        runtime_error("Wire", "invalid SENS SW\\x01 magic");

    size_t pos = 3;
    uint64_t raw_count = sw_get_varint(bytes, len, &pos);
    if (raw_count > SIZE_MAX) runtime_error("Wire", "SW program length overflow");
    Value *program = sw_decode_list(bytes, len, &pos, (size_t)raw_count, 0);
    if (pos != len) runtime_error("Wire", "trailing bytes after SENS program");
    return program;
}

static Value *builtin_domain_identity_shape(Value *args, Value *env) {
    (void)env;
    require_arity(args, 1, "domain-identity-shape");
    return domain_identity_shape(arg_at(args, 0));
}
static Value *builtin_domain_identity_shape_or_empty(Value *args, Value *env) {
    (void)env;
    require_arity(args, 1, "domain-identity-shape-or-empty");
    Value *value = arg_at(args, 0);
    if (value->tag != TAG_DOMAIN_IDENTITY) return &NIL_V;
    return domain_identity_shape(value);
}
static Value *builtin_cons(Value *args, Value *env) { (void)env; require_arity(args, 2, "cons"); return mk_cons(arg_at(args, 0), arg_at(args, 1)); }
static Value *builtin_car(Value *args, Value *env) { (void)env; require_arity(args, 1, "car"); require_tag(arg_at(args, 0), TAG_CONS, "car"); return v_car(arg_at(args, 0)); }
static Value *builtin_cdr(Value *args, Value *env) { (void)env; require_arity(args, 1, "cdr"); require_tag(arg_at(args, 0), TAG_CONS, "cdr"); return v_cdr(arg_at(args, 0)); }
static Value *builtin_eq(Value *args, Value *env) {
    (void)env;
    require_arity(args, 2, "eq");
    Value *left = arg_at(args, 0);
    Value *right = arg_at(args, 1);
    if (left->tag == TAG_CONS || right->tag == TAG_CONS) runtime_error("Type", "eq");
    return v_eq(left, right);
}
static Value *builtin_atom(Value *args, Value *env) { (void)env; require_arity(args, 1, "atom"); return v_structural_kind(arg_at(args, 0)); }
static Value *builtin_equal_p(Value *args, Value *env) { (void)env; require_arity(args, 2, "equal?"); return structural_relation(v_equal_p(arg_at(args, 0), arg_at(args, 1))); }
static Value *builtin_exact_q_lt(Value *args, Value *env) {
    (void)env;
    require_arity(args, 2, "<");
    require_number(arg_at(args, 0), "<");
    require_number(arg_at(args, 1), "<");
    return v_exact_q_lt(arg_at(args, 0), arg_at(args, 1));
}

static Value *v_apply(Value *callable, Value *args) {
    if (callable->tag == TAG_CLOSURE) return callable->u.closure.fn(args, callable->u.closure.env);
    if (callable->tag == TAG_BUILTIN) return callable->u.builtin.fn(args, &NIL_V);
    // Issue cml#3 item 4: my-lisp authority classifies a non-callable
    // application under ErrorKind::Type (crates/my-lisp/src/eval/closures.rs),
    // not a dedicated NotCallable kind -- observable output must agree with
    // authority even though "not callable" is a distinct internal condition.
    runtime_error("Type", "attempted to call a non-callable value");
    return &NIL_V;
}

static Value *v_map_i32_buffer(Value *callable, Value *buffer) {
    require_tag(buffer, TAG_I32_BUFFER, "numeric-buffer-map");
    size_t len = buffer->u.i32_buffer.len;
    int32_t *out = checked_malloc(len * sizeof(int32_t));
    for (size_t i = 0; i < len; i++) {
        Value *mapped = v_apply(callable, mk_cons(mk_int(buffer->u.i32_buffer.data[i]), &NIL_V));
        require_tag(mapped, TAG_INT, "numeric-buffer-map");
        if (mapped->u.i < INT32_MIN || mapped->u.i > INT32_MAX) {
            runtime_error("NumericOverflow", "numeric-buffer-map");
        }
        out[i] = (int32_t)mapped->u.i;
    }
    Value *result = mk_i32_buffer(out, len);
    free(out);
    return result;
}

// Environment lookup: env is an alist chain, ((sym . val) . rest), same
// shape as compiler.rs's cml_lookup on fpga-lisp.
static Value *env_lookup(Value *env, const char *name) {
    while (env->tag == TAG_CONS) {
        Value *pair = env->u.cons.car;
        if (strcmp(pair->u.cons.car->u.sym, name) == 0) {
            return pair->u.cons.cdr;
        }
        env = env->u.cons.cdr;
    }
    runtime_error("UnknownSymbol", name);
    return &NIL_V;
}

static void bind_global(const char *name, Value *value) {
    global_env = mk_cons(mk_cons(mk_sym(name), value), global_env);
}

static void bootstrap_builtins(void) {
    bind_global("+", mk_builtin("+", builtin_add));
    bind_global("-", mk_builtin("-", builtin_subtract));
    bind_global("*", mk_builtin("*", builtin_mul));
    bind_global("/", mk_builtin("/", builtin_div));
    bind_global("CONS", mk_builtin("cons", builtin_cons));
    bind_global("CAR", mk_builtin("car", builtin_car));
    bind_global("CDR", mk_builtin("cdr", builtin_cdr));
    bind_global("EQ", mk_builtin("eq", builtin_eq));
    bind_global("ATOM", mk_builtin("atom", builtin_atom));
    bind_global("EQUAL?", mk_builtin("equal?", builtin_equal_p));
    bind_global("<", mk_builtin("<", builtin_exact_q_lt));
}

// Standard Lisp list printing (`(a b c)`, `(a b . c)` for a genuine
// dotted tail), not a raw nested-dotted-pair dump -- lets a compiled
// program's printed output be compared directly against my-lisp's own
// printer / tests/fixtures/conformance.lisp's `expected` field.
static void print_value(Value *v) {
    switch (v->tag) {
        case TAG_NIL: printf("()"); break;
        case TAG_INT: printf("%" PRId64, v->u.i); break;
        case TAG_RATIONAL:
            // Same shape as my-lisp's Value::Rational Display: `n` when the
            // reduced denominator is 1, else `n/d`. Keeps a compiled
            // program's output directly comparable against the oracle.
            if (v->u.rat.den == 1) printf("%" PRId64, v->u.rat.num);
            else printf("%" PRId64 "/%" PRId64, v->u.rat.num, v->u.rat.den);
            break;
        case TAG_SYM: printf("%s", v->u.sym); break;
        case TAG_STRING: printf("%s", v->u.str); break;
        case TAG_PREDICATE_BIT: printf("#<d1 %u>", (unsigned)v->u.predicate_bit); break;
        case TAG_DOMAIN_IDENTITY: {
            printf("#<domain D%u:", (unsigned)v->u.domain_identity.width);
            for (int bit = (int)v->u.domain_identity.width - 1; bit >= 0; --bit)
                putchar((v->u.domain_identity.packed_bits & (1u << bit)) ? '1' : '0');
            printf(">");
            break;
        }
        case TAG_CLOSURE: printf("<closure>"); break;
        case TAG_BUILTIN: printf("#<builtin %s>", v->u.builtin.name); break;
        case TAG_I32_BUFFER:
            printf("#i32(");
            for (size_t i = 0; i < v->u.i32_buffer.len; i++) { if (i) printf(" "); printf("%" PRId32, v->u.i32_buffer.data[i]); }
            printf(")");
            break;
        case TAG_CONS: {
            printf("(");
            Value *cur = v;
            int first = 1;
            while (cur->tag == TAG_CONS) {
                if (!first) printf(" ");
                print_value(cur->u.cons.car);
                first = 0;
                cur = cur->u.cons.cdr;
            }
            if (cur->tag != TAG_NIL) {
                printf(" . ");
                print_value(cur);
            }
            printf(")");
            break;
        }
    }
}



int main(void) {
    { Value *result = ({ Value *_f = mk_int(INT64_C(42)); v_apply(_f, (mk_cons(mk_int(INT64_C(1)), mk_cons(mk_int(INT64_C(2)), (&NIL_V))))); }); print_value(result); printf("\n"); }
    return 0;
}
