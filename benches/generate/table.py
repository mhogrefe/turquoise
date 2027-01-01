# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""What the functions' types don't tell: which operands an operation gets, and how GMP or MPFR computes the same.

The operands are the fields of `Pool` in `benches/suite/common`. A counterpart is `kind: calls`, where the kind says what the calls leave to be
hashed (see `KINDS` in `peers.py`), and `~` before it marks a composition: GMP or MPFR has no function for the operation, so what a user would write
instead is timed. For floats, that is not always rounded correctly. `-` and a reason stand where there is nothing to compare with."""

# Operands of floats' functions, for `self` and the parameters in order, by the type. The default is the first list.
FLOATS = dict(Float=["x", "y", "z", "w"], Rational=["p", "q"], Integer=["l"], Natural=["a"])
BELOW_1 = ["asin", "acos", "atanh", "asech"]
ABOVE_1 = ["acosh", "acoth", "asec", "acsc"]
WHOLE = ["to_integer", "to_natural", "round_to_integer", "round_to_integer_ties_away", "round_to_integer_then", "round_to_integer_ties_away_then",
         "is_integer", "fractional_part", "integer_and_fractional_parts"]

# Operands of single operations, by name: everything but the precision and the rounding mode, in order.
OPERANDS = {
    "with_period": ["360"], "log_base": ["7"], "log_base_1_plus_x": ["7"], "log_base_power_of_2": ["3"], "log_base_power_of_2_1_plus_x": ["3"],
}

# One float argument, computed by one function.
UNARY = dict(
    sin="sin", cos="cos", tan="tan", sec="sec", csc="csc", cot="cot", sinh="sinh", cosh="cosh", tanh="tanh", sech="sech", csch="csch", coth="coth",
    asin="asin", acos="acos", atan="atan", asinh="asinh", acosh="acosh", atanh="atanh", exp="exp", exp_x_minus_1="expm1", ln="log",
    ln_1_plus_x="log1p", log_base_2="log2", log_base_10="log10", log_base_2_1_plus_x="log2p1", log_base_10_1_plus_x="log10p1",
    power_of_2_of_float="exp2", power_of_10_of_float="exp10", power_of_2_x_minus_1="exp2m1", power_of_10_x_minus_1="exp10m1",
    sqrt="sqrt", square="sqr", reciprocal_sqrt="rec_sqrt",
    sin_pi="sinpi", cos_pi="cospi", tan_pi="tanpi", asin_pi="asinpi", acos_pi="acospi", atan_pi="atanpi",
)
# The same of the reciprocal of the argument.
OF_RECIPROCAL = dict(acot="atan", asec="acos", acsc="asin", acoth="atanh", asech="acosh", acsch="asinh", acot_pi="atanpi", asec_pi="acospi", acsc_pi="asinpi")
RECIPROCAL_OF = dict(sec_pi="cospi", csc_pi="sinpi", cot_pi="tanpi")
WITH_PERIOD = dict(sin="sinu", cos="cosu", tan="tanu", asin="asinu", acos="acosu", atan="atanu")


def unary(name, v):
    """The calls for `name` of `v`, or None."""
    if name in UNARY:
        return f"f: mpfr_{UNARY[name]}(r, {v}, N)"
    if name in OF_RECIPROCAL:
        return f"~f: mpfr_ui_div(t1, 1, {v}, N); mpfr_{OF_RECIPROCAL[name]}(r, t1, N)"
    if name in RECIPROCAL_OF:
        return f"~f: mpfr_{RECIPROCAL_OF[name]}(t1, {v}, N); mpfr_ui_div(r, 1, t1, N)"
    if name.endswith("_with_period"):
        b = name[:-12]
        if b in WITH_PERIOD:
            return f"f: mpfr_{WITH_PERIOD[b]}(r, {v}, 360, N)"
        if b == "sin_cos":
            return f"~ff: mpfr_sinu(r, {v}, 360, N); mpfr_cosu(s, {v}, 360, N)"
        if b in OF_RECIPROCAL:
            return f"~f: mpfr_ui_div(t1, 1, {v}, N); mpfr_{OF_RECIPROCAL[b]}u(r, t1, 360, N)"
        return f"~f: mpfr_{dict(sec='cosu', csc='sinu', cot='tanu')[b]}(t1, {v}, 360, N); mpfr_ui_div(r, 1, t1, N)"
    return {
        "reciprocal": f"f: mpfr_ui_div(r, 1, {v}, N)",
        "sin_cos": f"sc: mpfr_sin_cos(r, s, {v}, N)",
        "sinh_cosh": f"sc: mpfr_sinh_cosh(r, s, {v}, N)",
        "sin_cos_pi": f"~ff: mpfr_sinpi(r, {v}, N); mpfr_cospi(s, {v}, N)",
        "log_base": f"~f: mpfr_log(t1, {v}, N); mpfr_log_ui(t2, 7, N); mpfr_div(r, t1, t2, N)",
        "log_base_1_plus_x": f"~f: mpfr_log1p(t1, {v}, N); mpfr_log_ui(t2, 7, N); mpfr_div(r, t1, t2, N)",
        "log_base_power_of_2": f"~f: mpfr_log2(t1, {v}, N); mpfr_div_ui(r, t1, 3, N)",
        "log_base_power_of_2_1_plus_x": f"~f: mpfr_log2p1(t1, {v}, N); mpfr_div_ui(r, t1, 3, N)",
    }.get(name)


FLOAT = {
    "add": "f: mpfr_add(r, x, y, N)", "sub": "f: mpfr_sub(r, x, y, N)", "mul": "f: mpfr_mul(r, x, y, N)", "div": "f: mpfr_div(r, x, y, N)",
    "pow": "f: mpfr_pow(r, x, y, N)", "powr": "f: mpfr_powr(r, x, y, N)", "agm": "f: mpfr_agm(r, x, y, N)",
    "atan2": "f: mpfr_atan2(r, x, y, N)", "atan2_pi": "f: mpfr_atan2pi(r, x, y, N)", "atan2_with_period": "f: mpfr_atan2u(r, x, y, 360, N)",
    "add_mul": "f: mpfr_fma(r, y, z, x, N)", "sub_mul": "~-f: mpfr_fms(t0, y, z, x, N); mpfr_neg(r, t0, N)",
    "mul_add_mul": "f: mpfr_fmma(r, x, y, z, w, N)", "mul_sub_mul": "f: mpfr_fmms(r, x, y, z, w, N)",
    "add_rational": "f: mpfr_add_q(r, x, p, N)", "sub_rational": "f: mpfr_sub_q(r, x, p, N)", "mul_rational": "f: mpfr_mul_q(r, x, p, N)",
    "div_rational": "f: mpfr_div_q(r, y, p, N)", "rational_add_float": "F: mpfr_add_q(r, x, p, N)", "rational_mul_float": "F: mpfr_mul_q(r, x, p, N)",
    "rational_sub_float": "~F: mpfr_sub_q(t0, x, p, N); mpfr_neg(r, t0, N)",
    "rational_div_float": "~f: mpfr_set_q(t1, p, N); mpfr_div(r, t1, x, N)",
    "add_mul_rational": "~f: mpfr_set_q(t1, q, N); mpfr_fma(r, y, t1, x, N)",
    "sub_mul_rational": "~-f: mpfr_set_q(t1, q, N); mpfr_fms(t0, y, t1, x, N); mpfr_neg(r, t0, N)",
    "mul_add_mul_rational": "~f: mpfr_set_q(t1, p, N); mpfr_fmma(r, x, y, z, t1, N)",
    "mul_sub_mul_rational": "~f: mpfr_set_q(t1, p, N); mpfr_fmms(r, x, y, z, t1, N)",
    "agm_float_rational": "~f: mpfr_set_q(t1, p, N); mpfr_agm(r, x, t1, N)",
    "agm_rational": "~f: mpfr_set_q(t1, p, N); mpfr_set_q(t2, q, N); mpfr_agm(r, t1, t2, N)",
    "atan2_rational": "~f: mpfr_set_q(t1, p, N); mpfr_set_q(t2, q, N); mpfr_atan2(r, t1, t2, N)",
    "atan2_pi_rational": "~f: mpfr_set_q(t1, p, N); mpfr_set_q(t2, q, N); mpfr_atan2pi(r, t1, t2, N)",
    "atan2_with_period_rational": "~f: mpfr_set_q(t1, p, N); mpfr_set_q(t2, q, N); mpfr_atan2u(r, t1, t2, 360, N)",
    "pow_integer": "f: mpfr_pow_z(r, x, l, N)", "pow_u": "f: mpfr_pow_ui(r, x, 1000, N)", "pow_s": "f: mpfr_pow_si(r, x, -1000, N)",
    "pow_rational": "~f: mpfr_set_q(t1, p, N); mpfr_pow(r, x, t1, N)", "rational_pow": "~f: mpfr_set_q(t1, p, N); mpfr_pow(r, t1, x, N)",
    "rational_pow_rational": "~f: mpfr_set_q(t1, p, N); mpfr_set_q(t2, q, N); mpfr_pow(r, t1, t2, N)",
    "unsigned_pow": "f: mpfr_ui_pow(r, 7, x, N)", "unsigned_pow_unsigned": "f: mpfr_ui_pow_ui(r, 7, 1000, N)",
    "unsigned_pow_rational": "~f: mpfr_set_q(t1, p, N); mpfr_ui_pow(r, 7, t1, N)",
    "power_of_2": "f: mpfr_set_ui_2exp(r, 1, -5, N)",
    "pi": "f: mpfr_free_cache(); mpfr_const_pi(r, N)", "ln_2": "f: mpfr_free_cache(); mpfr_const_log2(r, N)",
    "from_rational": "f: mpfr_set_q(r, p, N)", "from_natural": "f: mpfr_set_z(r, a, N)", "from_integer": "f: mpfr_set_z(r, j, N)",
    "from_float_prec": "h: mpfr_set(rh, x, N)", "set": "~v: mpfr_set_prec(tp, S); mpfr_set(tp, x, N); mpfr_prec_round(tp, HS, N)",
    "to_decimal_string": "~v: mpfr_get_str(buf, exp, 10, 0, x, N)", "to_decimal_string_with_precision": "~v: mpfr_get_str(buf, exp, 10, 0, x, N)",
    "to_shortest_string": "-MPFR doesn't look for the shortest digits", "to_shortest_string_with_precision": "-MPFR doesn't look for the shortest digits",
    "fmt": "~v: mpfr_get_str(buf, exp, 10, 0, x, N)", "from_decimal_string": "~v: mpfr_strtofr(r, sx, NULL, 10, N)", "from_str": "~v: mpfr_strtofr(r, sx, NULL, 10, N)",
    "to_hex_string": "~v: mpfr_get_str(buf, exp, 16, 0, x, N)", "to_hex_string_upper": "~v: mpfr_get_str(buf, exp, -16, 0, x, N)",
    "from_hex_string": "~v: mpfr_strtofr(r, hx, NULL, 16, N)",
    "from_f64": "~v: mpfr_set_d(r, fd, N)", "from_f32": "~v: mpfr_set_flt(r, ff, N)", "to_f64": "~d: mpfr_get_d(x, N)", "to_f32": "~e: mpfr_get_flt(x, N)",
    "nan": "~v: mpfr_set_nan(r)", "infinity": "~v: mpfr_set_inf(r, 1)", "negative_infinity": "~v: mpfr_set_inf(r, -1)",
    "zero": "~v: mpfr_set_zero(r, 1)", "negative_zero": "~v: mpfr_set_zero(r, -1)", "one": "F: mpfr_set_ui(r, 1, N)", "two": "F: mpfr_set_ui(r, 2, N)",
    "one_half": "F: mpfr_set_ui_2exp(r, 1, -1, N)", "negative_one": "F: mpfr_set_si(r, -1, N)",
    "max_finite_value_with": "~v: mpfr_set_inf(r, 1); mpfr_nextbelow(r)", "min_positive_value": "~v: mpfr_set_zero(r, 1); mpfr_nextabove(r)",
    "is_nan": "b: mpfr_nan_p(x)", "is_infinite": "b: mpfr_inf_p(x)", "is_zero": "b: mpfr_zero_p(x)", "is_finite": "b: mpfr_number_p(x)",
    "is_normal": "b: mpfr_regular_p(x)", "is_sign_negative": "b: mpfr_signbit(x)", "is_integer": "b: mpfr_integer_p(t)",
    "is_power_of_2": "~v: mpfr_min_prec(x)", "get_prec": "~v: mpfr_get_prec(x)", "get_exponent": "~v: mpfr_get_exp(x)", "get_min_prec": "~v: mpfr_min_prec(x)",
    "abs": "F: mpfr_abs(r, x, N)", "neg": "F: mpfr_neg(r, x, N)", "clone": "F: mpfr_set(r, x, N)",
    "eq": "b: mpfr_equal_p(x, x2)", "partial_cmp": "o: mpfr_cmp(x, x2)", "partial_cmp_abs": "o: mpfr_cmpabs(x, x2)", "eq_abs": "~v: mpfr_cmpabs(x, x2)",
    "total_cmp": "~v: mpfr_total_order_p(x, x2)", "ComparableFloat.eq": "~v: mpfr_total_order_p(x, x2)",
    "ComparableFloat.partial_cmp": "~v: mpfr_total_order_p(x, x2)", "ComparableFloat.cmp": "~v: mpfr_total_order_p(x, x2)",
    "partial_cmp_natural": "o: mpfr_cmp_z(n, a)", "partial_cmp_integer": "o: mpfr_cmp_z(n, ia)", "partial_cmp_rational": "o: mpfr_cmp_q(x, px)",
    "partial_cmp_u64": "o: mpfr_cmp_ui(x, 3)", "partial_cmp_i64": "o: mpfr_cmp_si(x, -3)", "partial_cmp_u128": "-MPFR has no 128-bit integers",
    "partial_cmp_i128": "-MPFR has no 128-bit integers", "partial_cmp_f64": "o: mpfr_cmp_d(x, fd)", "partial_cmp_f32": "~v: mpfr_cmp_d(x, FF)",
    "max": "f: mpfr_max(r, x, y, N)", "min": "f: mpfr_min(r, x, y, N)",
    "max_rational": "~f: mpfr_set_q(t1, p, N); mpfr_max(r, x, t1, N)", "min_rational": "~f: mpfr_set_q(t1, p, N); mpfr_min(r, x, t1, N)",
    "fractional_part": "f: mpfr_frac(r, t, N)", "integer_and_fractional_parts": "~v: mpfr_modf(r, s, t, N)",
    "round_to_integer": "~v: mpfr_rint(r, t, N)", "round_to_integer_ties_away": "~v: mpfr_round(r, t)",
    "round_to_integer_then": "f: mpfr_rint_roundeven(r, t, N)", "round_to_integer_ties_away_then": "f: mpfr_rint_round(r, t, N)",
    "to_integer": "zio: mpfr_get_z(rz, t, N)", "to_natural": "zno: mpfr_get_z(rz, t, N)",
    "increment": "~v: mpfr_set(r, x, N); mpfr_nextabove(r)", "decrement": "~v: mpfr_set(r, x, N); mpfr_nextbelow(r)", "ulp": "-MPFR has no function for it",
    "into_core": "-the type is Turquoise's", "from_float": "-moves the value", "significand": "-the significand is read from the struct", "to_significand": "-the significand is read from the struct",
    "into_significand": "-the significand is read from the struct",
    "shl": "F: mpfr_mul_2ui(r, x, 37, N)", "shr": "F: mpfr_div_2ui(r, x, 37, N)", "shl_i64": "F: mpfr_mul_2si(r, x, -37, N)", "shr_i64": "F: mpfr_div_2si(r, x, -37, N)",
    "shl_round": "f: mpfr_mul_2ui(r, x, 37, N)", "shr_round": "f: mpfr_div_2ui(r, x, 37, N)",
}

# Operands of floats' functions that the lists above don't give.
FLOAT_OPERANDS = {
    "eq": ["x", "x2"], "partial_cmp": ["x", "x2"], "partial_cmp_abs": ["x", "x2"], "eq_abs": ["x", "x2"], "total_cmp": ["x", "x2"],
    "partial_cmp_natural": ["n", "a"], "partial_cmp_integer": ["n", "ia"], "partial_cmp_rational": ["x", "px"], "partial_cmp_u64": ["x", "3"],
    "partial_cmp_i64": ["x", "-3"], "partial_cmp_u128": ["x", "3"], "partial_cmp_i128": ["x", "-3"], "partial_cmp_f64": ["x", "fd"], "partial_cmp_f32": ["x", "ff"],
    "from_f64": ["fd"], "from_f32": ["ff"], "from_decimal_string": ["sx"], "from_str": ["sx"], "from_hex_string": ["hx"], "from_integer": ["j"],
    "power_of_2": ["-5"], "pow_u": ["x", "1000"], "pow_s": ["x", "-1000"], "unsigned_pow": ["7", "x"], "unsigned_pow_unsigned": ["7", "1000"],
    "unsigned_pow_rational": ["7", "p"],
    # `x / p` is exact, since `x` and `p`'s numerator have the same bits.
    "div_rational": ["y", "p"],
}

# `type operation(operand types)`: operands and counterpart.
NUMBERS = {
    "Natural add(Natural)": ("a b", "z: mpz_add(rz, a, b)"),
    "Natural checked_sub(Natural)": ("hi lo", "z: mpz_sub(rz, hi, lo)"),
    "Natural saturating_sub(Natural)": ("hi lo", "z: mpz_sub(rz, hi, lo)"),
    "Natural sub(Natural)": ("hi lo", "z: mpz_sub(rz, hi, lo)"),
    "Natural increment()": ("a", "z: mpz_add_ui(rz, a, 1)"), "Natural decrement()": ("a", "z: mpz_sub_ui(rz, a, 1)"),
    "Natural shl(u128)": ("a 37", "z: mpz_mul_2exp(rz, a, 37)"), "Natural shr(u128)": ("a 37", "z: mpz_tdiv_q_2exp(rz, a, 37)"),
    "Natural shl(i128)": ("a 37", "z: mpz_mul_2exp(rz, a, 37)"), "Natural shr(i128)": ("a 37", "z: mpz_tdiv_q_2exp(rz, a, 37)"),
    "Natural get_bit(u64)": ("a HS", "b: mpz_tstbit(a, HS)"),
    "Natural set_bit(u64)": ("a HS", "~z: mpz_set(rz, a); mpz_setbit(rz, HS)"), "Natural clear_bit(u64)": ("a HS", "~z: mpz_set(rz, a); mpz_clrbit(rz, HS)"),
    "Natural assign_bit(u64, bool)": ("a HS true", "~z: mpz_set(rz, a); mpz_setbit(rz, HS)"), "Natural flip_bit(u64)": ("a HS", "~z: mpz_set(rz, a); mpz_combit(rz, HS)"),
    "Natural trailing_zeros()": ("a", "~v: mpz_scan1(a, 0)"),
    "Natural to_digits_asc(u64)": ("a 10", "~v: mpz_get_str(buf, 10, a)"), "Natural to_digits_desc(u64)": ("a 10", "~v: mpz_get_str(buf, 10, a)"),
    "Natural from_digits_asc(u64, [u64])": ("10 da", "~v: mpz_set_str(rz, sa, 10)"), "Natural from_digits_desc(u64, [u64])": ("10 da", "~v: mpz_set_str(rz, sa, 10)"),
    "Natural div(Natural)": ("c a", "z: mpz_tdiv_q(rz, c, a)"), "Natural rem(Natural)": ("c a", "z: mpz_tdiv_r(rz, c, a)"),
    "Natural div_rem(Natural)": ("c a", "zz: mpz_tdiv_qr(rz, sz, c, a)"), "Natural mod_op(Natural)": ("c a", "z: mpz_mod(rz, c, a)"),
    "Natural div_mod(Natural)": ("c a", "zz: mpz_fdiv_qr(rz, sz, c, a)"), "Natural div_exact(Natural)": ("ab b", "z: mpz_divexact(rz, ab, b)"),
    "Natural div_round(Natural)": ("c a", "~v: mpz_tdiv_qr(rz, sz, c, a); mpz_mul_2exp(sz, sz, 1); mpz_cmp(sz, a)"),
    "Natural gcd(Natural)": ("a b", "z: mpz_gcd(rz, a, b)"), "Natural lcm(Natural)": ("a b", "z: mpz_lcm(rz, a, b)"),
    "Natural to_limbs_asc()": ("a", "~v: mpz_export(buf, count, -1, 8, 0, 0, a)"), "Natural limb_count()": ("a", "~v: mpz_size(a)"),
    "Natural significant_bits()": ("a", "~v: mpz_sizeinbase(a, 2)"), "Natural from_u128(u128)": ("3", "-GMP has no 128-bit integers"),
    "Natural low_u128()": ("a", "-GMP has no 128-bit integers"), "Natural from_owned_limbs_asc(Vec<u64>)": ("la", "~v: mpz_import(rz, LN, -1, 8, 0, 0, la)"),
    "Natural clone()": ("a", "z: mpz_set(rz, a)"), "Natural eq(Natural)": ("a a2", "~v: mpz_cmp(a, a2)"),
    "Natural partial_cmp(Natural)": ("a a2", "o: mpz_cmp(a, a2)"), "Natural cmp(Natural)": ("a a2", "o: mpz_cmp(a, a2)"),
    "Natural mul(Natural)": ("a b", "z: mpz_mul(rz, a, b)"), "Natural square()": ("a", "z: mpz_mul(rz, a, a)"), "Natural pow(u64)": ("a 10", "z: mpz_pow_ui(rz, a, 10)"),
    "Natural mod_power_of_two(u128)": ("a HS", "z: mpz_tdiv_r_2exp(rz, a, HS)"), "Natural divisible_by_power_of_two(u128)": ("a HS", "b: mpz_divisible_2exp_p(a, HS)"),
    "Natural floor_sqrt()": ("c", "z: mpz_sqrt(rz, c)"), "Natural ceiling_sqrt()": ("c", "~v: mpz_sqrtrem(rz, sz, c)"),
    "Natural checked_sqrt()": ("aa", "~z: mpz_sqrtrem(rz, sz, aa)"), "Natural sqrt_rem()": ("c", "zz: mpz_sqrtrem(rz, sz, c)"),
    "Natural decimal_string()": ("a", "~v: mpz_get_str(buf, 10, a)"), "Natural to_string_base(u8)": ("a 10", "~v: mpz_get_str(buf, 10, a)"),
    "Natural fmt()": ("a", "~v: mpz_get_str(buf, 10, a)"), "Natural from_string_base(u8, str)": ("10 sa", "~z: mpz_set_str(rz, sa, 10)"),
    "Natural from_str(str)": ("sa", "~z: mpz_set_str(rz, sa, 10)"),
    "Integer add(Integer)": ("i j", "zi: mpz_add(rz, i, j)"), "Integer sub(Integer)": ("i j", "zi: mpz_sub(rz, i, j)"), "Integer mul(Integer)": ("i j", "zi: mpz_mul(rz, i, j)"),
    "Integer shl(u64)": ("i 37", "zi: mpz_mul_2exp(rz, i, 37)"), "Integer shr(u64)": ("i 37", "zi: mpz_fdiv_q_2exp(rz, i, 37)"),
    "Integer shr_round(u64)": ("i 37", "-GMP doesn't round to the nearest"),
    "Natural convertible_from(Integer)": ("j", "-the sign is read from the struct"), "Natural checked_from(Integer)": ("j", "~z: mpz_set(rz, j)"),
    "Natural saturating_from(Integer)": ("j", "~z: mpz_set(rz, j)"),
    "Integer div(Integer)": ("k j", "zi: mpz_tdiv_q(rz, k, j)"), "Integer rem(Integer)": ("k j", "zi: mpz_tdiv_r(rz, k, j)"), "Integer div_rem(Integer)": ("k j", "zzi: mpz_tdiv_qr(rz, sz, k, j)"),
    "Integer div_round(Integer)": ("k j", "~v: mpz_tdiv_qr(rz, sz, k, j); mpz_mul_2exp(sz, sz, 1); mpz_cmpabs(sz, j)"),
    "Integer div_exact(Integer)": ("ij j", "zi: mpz_divexact(rz, ij, j)"), "Integer mod_op(Integer)": ("k j", "zi: mpz_fdiv_r(rz, k, j)"),
    "Integer div_mod(Integer)": ("k j", "zzi: mpz_fdiv_qr(rz, sz, k, j)"), "Integer ceiling_mod(Integer)": ("k j", "zi: mpz_cdiv_r(rz, k, j)"),
    "Integer ceiling_div_mod(Integer)": ("k j", "zzi: mpz_cdiv_qr(rz, sz, k, j)"),
    "Integer from_sign_and_abs(bool, Natural)": ("false a", "~zi: mpz_neg(rz, a)"), "Integer sign()": ("i", "-the sign is read from the struct"),
    "Integer is_negative()": ("i", "-the sign is read from the struct"), "Integer abs()": ("i", "zi: mpz_abs(rz, i)"), "Integer unsigned_abs()": ("i", "z: mpz_abs(rz, i)"),
    "Integer into_unsigned_abs()": ("i", "z: mpz_abs(rz, i)"), "Integer eq_natural(Natural)": ("ia a", "~v: mpz_cmp(ia, a)"), "Integer cmp_natural(Natural)": ("ia a", "o: mpz_cmp(ia, a)"),
    "Integer from(Natural)": ("a", "zi: mpz_set(rz, a)"), "Integer clone()": ("i", "zi: mpz_set(rz, i)"), "Integer eq(Integer)": ("i i2", "~v: mpz_cmp(i, i2)"),
    "Integer partial_cmp(Integer)": ("i i2", "o: mpz_cmp(i, i2)"), "Integer cmp(Integer)": ("i i2", "o: mpz_cmp(i, i2)"), "Integer neg()": ("i", "zi: mpz_neg(rz, i)"),
    "Integer not()": ("i", "zi: mpz_com(rz, i)"), "Integer pow(u64)": ("i 11", "zi: mpz_pow_ui(rz, i, 11)"), "Integer square()": ("i", "zi: mpz_mul(rz, i, i)"),
    "Integer fmt()": ("i", "~v: mpz_get_str(buf, 10, i)"), "Integer from_str(str)": ("si", "~zi: mpz_set_str(rz, si, 10)"),
    "Rational zero()": ("", "~v: mpq_set_ui(rq, 0, 1)"), "Rational abs()": ("p", "q: mpq_abs(rq, p)"), "Rational reciprocal()": ("p", "q: mpq_inv(rq, p)"),
    "Rational add(Rational)": ("p q", "q: mpq_add(rq, p, q)"), "Rational sub(Rational)": ("p q", "q: mpq_sub(rq, p, q)"), "Rational neg()": ("p", "q: mpq_neg(rq, p)"),
    "Rational mul(Rational)": ("p q", "q: mpq_mul(rq, p, q)"), "Rational div(Rational)": ("p q", "q: mpq_div(rq, p, q)"),
    "Rational numerator()": ("p", "zi: mpq_get_num(rz, p)"), "Rational denominator()": ("p", "z: mpq_get_den(rz, p)"),
    "Rational from_naturals(Natural, Natural)": ("a b", "~q: mpq_set_num(rq, a); mpq_set_den(rq, b); mpq_canonicalize(rq)"),
    "Rational from(Natural)": ("a", "q: mpq_set_z(rq, a)"), "Rational from(Integer)": ("i", "q: mpq_set_z(rq, i)"), "Rational clone()": ("p", "q: mpq_set(rq, p)"),
    "Rational eq(Rational)": ("p p2", "~v: mpq_equal(p, p2)"), "Rational partial_cmp(Rational)": ("p p2", "o: mpq_cmp(p, p2)"), "Rational cmp(Rational)": ("p p2", "o: mpq_cmp(p, p2)"),
}

# What macros make, or what has to be called in its own way: `name: (Turquoise, counterpart, Malachite if it differs)`.
EXTRA = {
    "natural": {
        "Natural.bitand": ("&p.a[i] & &p.b[i]", "z: mpz_and(rz, a, b)"), "Natural.bitor": ("&p.a[i] | &p.b[i]", "z: mpz_ior(rz, a, b)"),
        "Natural.bitxor": ("&p.a[i] ^ &p.b[i]", "z: mpz_xor(rz, a, b)"),
        "Natural.shr_round": ("(&p.a[i]).shr_round(37u64, RoundingMode::Nearest)", "-GMP doesn't round to the nearest"),
        "Natural.from_u64": ("Natural::from(black_box(12345678901u64))", "~z: mpz_set_ui(rz, 12345678901)"),
        "Natural.checked_from_i64": ("Natural::checked_from(black_box(12345678901i64))", "~z: mpz_set_si(rz, 12345678901)", "Natural::try_from(black_box(12345678901i64)).ok()"),
        "u64.convertible_from_natural": ("u64::convertible_from(&p.a[i])", "b: mpz_fits_ulong_p(a)"),
        "u64.checked_from_natural": ("u64::checked_from(&p.a[i])", "~v: mpz_fits_ulong_p(a); mpz_get_ui(a)", "u64::try_from(&p.a[i]).ok()"),
        "u64.wrapping_from_natural": ("u64::wrapping_from(&p.a[i])", "~v: mpz_get_ui(a)"),
        "u64.overflowing_from_natural": ("u64::overflowing_from(&p.a[i])", "~v: mpz_fits_ulong_p(a); mpz_get_ui(a)"),
        "u64.saturating_from_natural": ("u64::saturating_from(&p.a[i])", "~v: mpz_fits_ulong_p(a); mpz_get_ui(a)"),
    },
    "integer": {
        "Integer.bitand": ("&p.i[i] & &p.j[i]", "zi: mpz_and(rz, i, j)"), "Integer.bitor": ("&p.i[i] | &p.j[i]", "zi: mpz_ior(rz, i, j)"),
        "Integer.bitxor": ("&p.i[i] ^ &p.j[i]", "zi: mpz_xor(rz, i, j)"),
        "Integer.from_i64": ("Integer::from(black_box(-12345678901i64))", "~zi: mpz_set_si(rz, -12345678901)"),
        "i64.convertible_from_integer": ("i64::convertible_from(&p.i[i])", "b: mpz_fits_slong_p(i)"),
        "i64.checked_from_integer": ("i64::checked_from(&p.i[i])", "~v: mpz_fits_slong_p(i); mpz_get_si(i)", "i64::try_from(&p.i[i]).ok()"),
        "i64.wrapping_from_integer": ("i64::wrapping_from(&p.i[i])", "~v: mpz_get_si(i)"),
        "i64.overflowing_from_integer": ("i64::overflowing_from(&p.i[i])", "~v: mpz_fits_slong_p(i); mpz_get_si(i)"),
        "i64.saturating_from_integer": ("i64::saturating_from(&p.i[i])", "~v: mpz_fits_slong_p(i); mpz_get_si(i)"),
    },
}

# Exact division, whose operands need a proof that they divide: `(Turquoise, counterpart)`.
EXACT = {
    "Natural.div_exact": ("c.div_exact(b)", "z: mpz_divexact(rz, ab, b)", "let b = &p.b[i]; let c = &p.ab[i]; let r = c % b; if !guards::is_zero(&r) { return; }"),
    "Integer.div_exact": ("c.div_exact(b)", "zi: mpz_divexact(rz, ij, j)", "let b = &p.j[i]; let c = &p.ij[i]; let r = c % b; if !guards::is_zero_integer(&r) { return; }"),
}

# `Modulus`: `md` is the modulus `m`, `x` and `y` are `u` and `v` below it.
MODULAR = {
    "Modulus.new": ("Modulus::new(m.clone()).modulus()", "-GMP keeps nothing for a modulus"), "Modulus.modulus": ("md.modulus()", "~z: mpz_set(rz, m)"),
    "Modulus.reduce": ("md.reduce(&p.c[i])", "z: mpz_mod(rz, c, m)"),
    "Modulus.add": ("md.add(&x, &y)", "~z: mpz_add(sz, u, v); mpz_mod(rz, sz, m)"), "Modulus.sub": ("md.sub(&x, &y)", "~z: mpz_sub(sz, u, v); mpz_mod(rz, sz, m)"),
    "Modulus.neg": ("md.neg(&x)", "~z: mpz_sub(rz, m, u)"), "Modulus.mul": ("md.mul(&x, &y)", "~z: mpz_mul(sz, u, v); mpz_mod(rz, sz, m)"),
    "Modulus.square": ("md.square(&x)", "~z: mpz_mul(sz, u, u); mpz_mod(rz, sz, m)"), "Modulus.inverse": ("md.inverse(&x)", "~v: mpz_invert(rz, u, m)"),
    "Modulus.pow": ("md.pow(&x, &y)", "z: mpz_powm(rz, u, v, m)"),
}

# Functions on limbs with a counterpart among `mpn`'s: setup, call, counterpart. `x` is at least `y`, `z` twice as long.
LIMBS = {
    "limbs_add.add": ("limbs_add::add(x, y)", "~v: mpn_add_n(L0, x, y, n)"),
    "limbs_add.add_in_place": ("{ let mut r = p.la[i].clone(); limbs_add::add_in_place(&mut r, y); r }", "~v: mpn_add_n(L0, x, y, n)"),
    "limbs_add.add_limb_in_place": ("{ let mut r = p.la[i].clone(); if r.len() == 0 { panic!(); } limbs_add::add_limb_in_place(&mut r, 5) }", "~v: mpn_add_1(L0, x, n, 5)"),
    "limbs_cmp.cmp_same_length": ("{ if x.len() != y.len() { panic!(); } limbs_cmp::cmp_same_length(x, y) }", "o: mpn_cmp(x, y, n)"),
    "limbs_cmp.all_zero": ("limbs_cmp::all_zero(&p.lz[i])", "b: mpn_zero_p(lz, n)"),
    "limbs_mul.mul_limb": ("limbs_mul::mul_limb(x, 0x9e3779b97f4a7c15)", "~v: mpn_mul_1(L0, x, n, K)"),
    "limbs_mul.add_mul_limb_at": ("{ let mut r = p.la[i].clone(); if r.len() < y.len() { panic!(); } limbs_mul::add_mul_limb_at(&mut r, 0, y, 0x9e3779b97f4a7c15) }", "~v: mpn_copyi(L0, x, n); mpn_addmul_1(L0, y, n, K)"),
    "limbs_mul.sub_mul_limb_at": ("{ let mut r = p.la[i].clone(); if r.len() < y.len() { panic!(); } limbs_mul::sub_mul_limb_at(&mut r, 0, y, 0x9e3779b97f4a7c15) }", "~v: mpn_copyi(L0, x, n); mpn_submul_1(L0, y, n, K)"),
    "limbs_mul.mul": ("limbs_mul::mul(x, y)", "~v: mpn_mul_n(L0, x, y, n)"), "limbs_mul.square": ("limbs_mul::square(x)", "~v: mpn_sqr(L0, x, n)"),
    "limbs_product.mul": ("limbs_product::mul(x, y)", "~v: mpn_mul_n(L0, x, y, n)"), "limbs_product.square": ("limbs_product::square(x)", "~v: mpn_sqr(L0, x, n)"),
    "limbs_div.div_mod_limb": ("limbs_div::div_mod_limb(x, 1000000007)", "~v: mpn_divrem_1(L0, 0, x, n, 1000000007)"),
    "limbs_div.div_mod": ("{ if !guards::normal(y) || z.len() < y.len() { panic!(); } limbs_div::div_mod(z, y) }", "~v: mpn_tdiv_qr(L0, L1, 0, z, n2, y, n)"),
    "limbs_quotient.div_mod": ("{ if !guards::normal(y) || z.len() < y.len() { panic!(); } limbs_quotient::div_mod(z, y) }", "~v: mpn_tdiv_qr(L0, L1, 0, z, n2, y, n)"),
    "limbs_shift.shl": ("limbs_shift::shl(x, 37)", "~v: mpn_lshift(L0, x, n, 37)"), "limbs_shift.shr": ("limbs_shift::shr(x, 37)", "~v: mpn_rshift(L0, x, n, 37)"),
    "limbs_logic.and": ("limbs_logic::and(x, y)", "~v: mpn_and_n(L0, x, y, n)"), "limbs_logic.or": ("limbs_logic::or(x, y)", "~v: mpn_ior_n(L0, x, y, n)"),
    "limbs_logic.xor": ("limbs_logic::xor(x, y)", "~v: mpn_xor_n(L0, x, y, n)"),
    "limbs_sqrt.floor_sqrt_rem": ("{ if !guards::normal(z) { panic!(); } limbs_sqrt::floor_sqrt_rem(z) }", "~v: mpn_sqrtrem(L0, L1, z, n2)"),
}
# Their basecases stop being used far below these sizes.
QUADRATIC = {"limbs_mul.mul", "limbs_mul.square", "limbs_div.div_mod"}
