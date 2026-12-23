mod common;

#[test]
fn named_functions_recursion_and_default_arguments() {
    common::assert_stdout(
        "fn:factorial(n:i64) [i64] [\n if[n <= 1][ return 1 ]\n return n * factorial(n - 1)\n]\nfn:greet(name = \"world\") [\n return \"hello ${name}\"\n]\nprint(factorial(5), greet(), greet(\"Ada\"))\n",
        "120 hello world hello Ada\n",
    );
}

#[test]
fn anonymous_functions_closures_and_higher_order_builtins() {
    common::assert_stdout(
        "fn:scale_by(n)[\n return fn(x)[ return x * n ]\n]\ndouble = scale_by(2)\nprint(map(double, [1, 2, 3]))\nprint(filter(fn(x)[ return x > 2 ], [1, 2, 3, 4]))\n",
        "[2, 4, 6]\n[3, 4]\n",
    );
}

#[test]
fn class_instances_methods_and_inheritance() {
    common::assert_stdout(
        "class:Base [\n value = 1\n fn:get(self)[ return self.value ]\n]\nclass:Child(Base) [\n fn:set(self, value)[ self.value = value ]\n]\nitem = Child()\nitem.set(9)\nprint(item.get())\n",
        "9\n",
    );
}
