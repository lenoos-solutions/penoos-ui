//! Plugin registration, capabilities, lifecycle and unload.

use penoos_ui_plugin_api::{Capability, Permissions, Plugin, PluginError, Registry};

struct TestPlugin {
    name: String,
    permissions: Permissions,
    mounted: bool,
    unmounted: bool,
}

impl Plugin for TestPlugin {
    fn name(&self) -> &str {
        &self.name
    }
    fn permissions(&self) -> Permissions {
        self.permissions.clone()
    }
    fn mount(&mut self) -> Result<(), String> {
        self.mounted = true;
        Ok(())
    }
    fn unmount(&mut self) {
        self.unmounted = true;
    }
}

struct FailingPlugin;
impl Plugin for FailingPlugin {
    fn name(&self) -> &str {
        "bad-plugin"
    }
    fn permissions(&self) -> Permissions {
        Permissions::none()
    }
    fn mount(&mut self) -> Result<(), String> {
        Err("cannot read a signing key".into())
    }
}

#[test]
fn a_plugin_registers_once_with_exact_capabilities() {
    let registry = Registry::new();
    let plugin = TestPlugin {
        name: "chart-export".into(),
        permissions: Permissions::none().allow(Capability::Files),
        mounted: false,
        unmounted: false,
    };
    registry.register(Box::new(plugin)).unwrap();
    assert!(registry.contains("chart-export"));
    assert_eq!(registry.names(), ["chart-export"]);
    assert!(registry.require("chart-export", Capability::Files).is_ok());
    assert_eq!(
        registry.require("chart-export", Capability::Network),
        Err(PluginError::Permission {
            plugin: "chart-export".into(),
            capability: Capability::Network
        })
    );
}

#[test]
fn duplicate_bad_names_and_unknown_plugins_are_refused() {
    let registry = Registry::new();
    let plugin = TestPlugin {
        name: "Good".into(),
        permissions: Permissions::none(),
        mounted: false,
        unmounted: false,
    };
    assert_eq!(
        registry.register(Box::new(plugin)),
        Err(PluginError::BadName("Good".into()))
    );
    let a = TestPlugin {
        name: "a".into(),
        permissions: Permissions::none(),
        mounted: false,
        unmounted: false,
    };
    registry.register(Box::new(a)).unwrap();
    let b = TestPlugin {
        name: "a".into(),
        permissions: Permissions::none(),
        mounted: false,
        unmounted: false,
    };
    assert_eq!(
        registry.register(Box::new(b)),
        Err(PluginError::Duplicate("a".into()))
    );
    assert_eq!(
        registry.require("missing", Capability::Storage),
        Err(PluginError::Unknown("missing".into()))
    );
}

#[test]
fn a_mount_failure_leaves_no_plugin_and_unregister_calls_cleanup() {
    let registry = Registry::new();
    assert!(registry.register(Box::new(FailingPlugin)).is_err());
    assert!(!registry.contains("bad-plugin"));

    let plugin = TestPlugin {
        name: "cleanup".into(),
        permissions: Permissions::of(vec![Capability::Storage, Capability::Storage]),
        mounted: false,
        unmounted: false,
    };
    registry.register(Box::new(plugin)).unwrap();
    assert_eq!(
        registry.permissions("cleanup").unwrap().list(),
        [Capability::Storage]
    );
    assert!(registry.unregister("cleanup"));
    assert!(!registry.unregister("cleanup"));
}

#[test]
fn permissions_are_allow_lists_and_capabilities_are_named() {
    let none = Permissions::none();
    assert!(!none.allows(Capability::Network));
    let all = Permissions::of(vec![
        Capability::Shell,
        Capability::Network,
        Capability::Shell,
    ]);
    assert_eq!(all.list(), [Capability::Network, Capability::Shell]);
    assert_eq!(Capability::MediaDevices.name(), "media_devices");
}
