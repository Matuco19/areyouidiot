mod common;

#[test]
fn arithmetic_precedence_and_numeric_forms() {
    common::assert_stdout(
        "print(2 + 3 * 4, (2 + 3) * 4, 2 ** 3 ** 2)\nprint(10 // 3, 10 % 3, 0xff, 0b101, 1_000)\n",
        "14 20 512\n3 1 255 5 1000\n",
    );
}

#[test]
fn comparisons_logical_operators_and_short_circuiting() {
    common::assert_stdout(
        "print(1 < 2, 2 <= 2, 3 > 2, 3 >= 3, 1 != 2, 2 == 2)\nprint(false and missing_name, true or missing_name)\n",
        "true true true true true true\nfalse true\n",
    );
}

#[test]
fn strings_interpolation_escapes_and_unicode() {
    common::assert_stdout(
        "name = \"Matuco19\"\nprint('Hello, ${name}!\\nUnicode: \\u{1f642}')\nprint(\"quote: \\\"\")\n",
        "Hello, Matuco19!\nUnicode: 🙂\nquote: \"\n",
    );
}

#[test]
fn arrays_dictionaries_indexing_and_slicing() {
    common::assert_stdout(
        "items = [0, 1, 2, 3, 4]\nprint(items[0], items[-1], items[1:4], items[:3], items[::2])\nrecord = {\"name\": \"Matuco19\", \"age\": 19}\nrecord[\"age\"] += 1\nprint(record[\"name\"], record[\"age\"], len(record))\n",
        "0 4 [1, 2, 3] [0, 1, 2] [0, 2, 4]\nMatuco19 20 2\n",
    );
}

#[test]
fn match_expression_supports_type_literal_and_wildcard_patterns() {
    common::assert_stdout(
        "print(match(7)[int = \"integer\", 7 = \"seven\", _ = \"other\"])\nprint(match(\"x\")[str], match(null)[null])\n",
        "integer\ntrue true\n",
    );
}

#[test]
fn bigint_and_float_values_are_evaluated() {
    common::assert_stdout(
        "print(1.5 + 2.5, 999999999999999999999n + 1)\n",
        "4.0 1000000000000000000000\n",
    );
}
