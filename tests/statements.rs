mod common;

#[test]
fn declarations_assignments_and_compound_assignments() {
    common::assert_stdout(
        "x:i64 = 4\nx += 3\nx *= 2\nx **= 2\nprint(x)\na, b = 8, 3\nprint(a // b, a % b)\n",
        "196\n2 2\n",
    );
}

#[test]
fn conditionals_choose_if_elif_else_branch() {
    common::assert_stdout(
        "n = 2\nif[n == 1][\n print(\"one\")\n], elif[n == 2][\n print(\"two\")\n], else[\n print(\"other\")\n]\n",
        "two\n",
    );
}

#[test]
fn try_catch_finally_and_err() {
    common::assert_stdout(
        "try[\n err(\"problem\")\n], catch[err][\n print(\"caught\")\n], finally[\n print(\"cleaned\")\n]\n",
        "caught\ncleaned\n",
    );
}

#[test]
fn line_and_multiline_comments_do_not_change_execution() {
    common::assert_stdout(
        "!# line comment\n<# block\ncomment #>\nprint(\"ok\")\n",
        "ok\n",
    );
}
