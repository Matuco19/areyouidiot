use super::registry::Registry;

mod json;
mod math;
mod os;
mod regex;
mod time;

pub(super) fn register(registry: &mut Registry) {
    registry.add_module("os", os::build);
    registry.add_module("time", time::build);
    registry.add_module("math", math::build);
    registry.add_module("json", json::build);
    registry.add_module("regex", regex::build);
}
