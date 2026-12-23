use super::registry::Registry;

mod os;

pub(super) fn register(registry: &mut Registry) {
    registry.add_module("os", os::build);
}
