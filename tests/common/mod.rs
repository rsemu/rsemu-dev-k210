//! Board catalog shared by the integration tests.

// Each test binary uses a different subset of the helpers.
#![allow(dead_code)]

pub(crate) mod catalog {
    use rsemu_core::machine::{
        Bindings, BuildOptions, Catalog, CatalogEntry, ClassTable, Includes,
    };
    use rsemu_core::{Registry, Result};

    /// Every family a K210 board names.
    ///
    /// # Errors
    ///
    /// If two families claim the same class.
    fn compose() -> Result<Catalog> {
        let mut c = Catalog::new();
        rsemu_cpu_riscv::register(&mut c)?;
        rsemu_bus::register(&mut c)?;
        rsemu_dev_platform::register(&mut c)?;
        rsemu_dev_storage::register(&mut c)?;
        rsemu_dev_display::register(&mut c)?;
        rsemu_dev_periph::register(&mut c)?;
        rsemu_dev_k210::register(&mut c)?;
        Ok(c)
    }

    fn composed() -> Catalog {
        compose().expect("this build's families compose")
    }

    /// The device classes the families register.
    pub(crate) fn registry() -> Result<Registry> {
        Ok(compose()?.registry().clone())
    }

    /// The families' bindings.
    pub(crate) fn bindings() -> Result<Bindings> {
        Ok(compose()?.bindings().clone())
    }

    /// The validator's class table.
    pub(crate) fn classes() -> ClassTable {
        composed().classes().clone()
    }

    /// Every description the families ship, as an `include` table.
    pub(crate) fn includes() -> Includes {
        composed().includes()
    }

    /// Build options wired to the families' classes, bindings, shipped
    /// descriptions and snapshot migrations.
    pub(crate) fn build_options() -> Result<BuildOptions> {
        Ok(compose()?.build_options())
    }

    /// One shipped board by name, with or without its `.machine` suffix.
    pub(crate) fn machine(name: &str) -> Option<&'static CatalogEntry> {
        compose().ok()?.machine(name)
    }
}
