use godot::prelude::*;

pub mod test;

struct RustExtension;

#[gdextension]
unsafe impl ExtensionLibrary for RustExtension {}
