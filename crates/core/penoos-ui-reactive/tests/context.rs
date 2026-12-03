//! Context lookup through the owner tree: nearest provider wins, and errors are values.

use penoos_ui_reactive::{ReactiveError, Scope, provide, use_context};

#[derive(Debug, PartialEq)]
struct Theme(&'static str);

#[test]
fn descendant_finds_value_provided_by_ancestor() {
    let root = Scope::new();
    root.run(|| {
        provide(Theme("dark")).unwrap();
        let child = Scope::new();
        child.run(|| {
            let grandchild = Scope::new();
            grandchild.run(|| {
                assert_eq!(*use_context::<Theme>().unwrap(), Theme("dark"));
            });
            grandchild.dispose();
        });
        child.dispose();
    });
    root.dispose();
}

#[test]
fn nearest_provider_shadows_ancestor() {
    let root = Scope::new();
    root.run(|| {
        provide(Theme("dark")).unwrap();
        let child = Scope::new();
        child.run(|| {
            provide(Theme("light")).unwrap();
            assert_eq!(*use_context::<Theme>().unwrap(), Theme("light"));
        });
        // The ancestor keeps its own value outside the child.
        assert_eq!(*use_context::<Theme>().unwrap(), Theme("dark"));
        child.dispose();
    });
    root.dispose();
}

#[test]
fn missing_context_and_missing_owner_are_errors() {
    assert_eq!(use_context::<Theme>().unwrap_err(), ReactiveError::NoOwner);
    assert_eq!(provide(Theme("dark")), Err(ReactiveError::NoOwner));

    let scope = Scope::new();
    scope.run(|| {
        let err = use_context::<Theme>().unwrap_err();
        assert!(matches!(err, ReactiveError::ContextNotFound(name) if name.ends_with("Theme")));
    });
    scope.dispose();
}

#[test]
fn context_is_dropped_with_its_scope() {
    let root = Scope::new();
    let child = Scope::new();
    root.run(|| {
        child.run(|| provide(Theme("dark")).unwrap());
    });
    child.dispose();
    root.run(|| {
        assert!(matches!(
            use_context::<Theme>(),
            Err(ReactiveError::ContextNotFound(_))
        ));
    });
    root.dispose();
}
