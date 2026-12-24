use super::registry::Registry;

mod os;
mod time;
mod math;

pub(super) fn register(registry: &mut Registry) {
    registry.add_module("os", os::build);
    registry.add_module("time", time::build);
    registry.add_module("math", math::build);
}
